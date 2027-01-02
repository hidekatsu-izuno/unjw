//! Platform OpenSSL state owned by guest Java cryptography objects.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::MutexExt;
use crate::runtime_cli::archive::object::Payload as _;

mod alpn;
mod cipher;
use unjw_crypto::{Digest, der, hash_name, status};
pub(in crate::runtime_cli) mod engine;
mod key_selection;
mod random;
pub(super) mod session;
mod settings;
pub(super) mod signature;
mod verification;
pub(super) use engine::link as link_engine;
pub(super) use random::link as link_random;
pub(super) use settings::{packet_size, server_names};
pub(super) mod socket;
mod trust;
pub(super) use trust::principal::validate_dn;

use std::sync::{Arc, Mutex};

use unjw::wasm::archive_runtime::{self as abi, Import, crypto as jca};
use openssl::{
    error::ErrorStack,
    hash::MessageDigest,
    md::{Md, MdRef},
    md_ctx::MdCtx,
    pkey::{PKey, Private},
};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, error::Context};
use zeroize::Zeroizing;

pub(in crate::runtime_cli) use trust::{certificate_array, der_certificate_array};

use super::http::{GuestArray, string};
use crate::runtime_cli::{
    http_io::{GuestBytes, bytes_array},
    tls,
};

use crate::runtime_cli::archive::Handle;

// Only the crypto provider uses BIGNUM. All guest BigInteger handles share
// the same representation, including key components and certificate serials.
fn java_integer(n: &openssl::bn::BigNumRef) -> num_bigint::BigInt {
    use num_bigint::{BigInt, Sign};
    let sign = if n.is_negative() { Sign::Minus } else { Sign::Plus };
    BigInt::from_bytes_be(sign, &zeroize::Zeroizing::new(n.to_vec()))
}

fn provider_integer<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<openssl::bn::BigNum> {
    let n = super::big_integer::value(caller, handle)?;
    let bytes = zeroize::Zeroizing::new(n.magnitude().to_bytes_be());
    let mut result = openssl::bn::BigNum::from_slice(&bytes)?;
    result.set_negative(n.sign() == num_bigint::Sign::Minus);
    Ok(result)
}

pub(super) fn strings<T>(
    caller: &mut Caller<'_, T>,
    values: &GuestArray,
) -> Result<Vec<Option<String>>> {
    (0..values.len(&*caller)?)
        .map(|index| {
            let value = values.get(&mut *caller, index)?;
            let Some(value) = value.anyref().flatten() else {
                return Ok(None);
            };
            let value = value
                .rooted_struct(&mut *caller)?
                .context("expected a Java string")?;
            let field = value.payload_field(&mut *caller, 0)?;
            let units = field
                .anyref()
                .flatten()
                .context("Java string storage")?
                .rooted_array(&mut *caller)?
                .context("Java string character array")?;
            string(caller, &units).map(Some)
        })
        .collect()
}

use unjw_host_abi::xml_signature::xml_hash_name;

#[derive(Clone, Copy)]
enum Protocol {
    Default,
    Any,
    Tls12,
}

impl Protocol {
    fn parse(protocol: &str) -> Option<Self> {
        Some(match protocol.to_ascii_uppercase().as_str() {
            "DEFAULT" => Self::Default,
            "SSL" | "TLS" | "TLSV1.3" => Self::Any,
            "TLSV1.2" => Self::Tls12,
            _ => return None,
        })
    }

    fn protocols(self) -> i32 {
        match self {
            Self::Tls12 => jca::TLS_1_2,
            Self::Default | Self::Any => jca::TLS_1_2 | jca::TLS_1_3,
        }
    }
}

struct Tls {
    native_managers: bool,
    // Set only for contexts with platform trust, no client identity and
    // no guest callbacks. Recompute on each successful SSLContext.init.
    platform_client: bool,
    record_anchors: Option<Arc<[Vec<u8>]>>,
    // Built-in managers can also be used by the synchronous URL transport.
    // Keep its cache separate from contexts which delegate trust to Java.
    url_context: Option<(tls::JavaContext, bool)>,
    platform_trust: bool,
    policy: tls::policy::Policy,
    protocol: Protocol,
    context: Option<tls::JavaContext>,
    sessions: tls::SessionContexts,
    prefer_local_cipher_order: bool,
}

fn state<S: Send + 'static, T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Arc<Mutex<S>>> {
    crate::runtime_cli::archive::host_ref_opt::<Arc<Mutex<S>>, _>(caller, &handle)?
        .cloned()
        .context("invalid OpenSSL reference")
}

pub(super) fn ssl_context<T>(
    caller: &Caller<'_, T>,
    handle: &Handle,
) -> Result<(Option<(tls::JavaContext, i32)>, Arc<tls::policy::Rules>, bool, bool, Option<Arc<[Vec<u8>]>>)> {
    let state = state::<Tls, _>(caller, handle)?;
    let tls = state.lock_unpoisoned();
    Ok((
        tls.context.clone().map(|context| (context, tls.protocol.protocols())),
        tls.policy.snapshot(),
        tls.platform_trust,
        tls.platform_client,
        tls.record_anchors.clone(),
    ))
}

// The URL transport does not run delegated JSSE tasks. Never detach a
// Java trust/key manager from the context which requires its callbacks.
pub(super) fn url_tls<T>(
    caller: &Caller<'_, T>,
    handle: &Handle,
) -> Result<Option<crate::runtime_cli::http_tls::ClientTls>> {
    use crate::runtime_cli::http_tls::{ClientContext, ClientTls};
    let state = state::<Tls, _>(caller, handle)?;
    let tls = state.lock_unpoisoned();
    let (context, platform_trust) = if tls.native_managers {
        let Some(context) = tls.context.clone() else { return Ok(None) };
        (context, tls.platform_trust)
    } else if let Some(snapshot) = tls.url_context.clone() {
        snapshot
    } else if matches!(tls.protocol, Protocol::Default) {
        // Default is initialized at creation and always uses platform trust.
        let context = tls::JavaContext::new(tls.protocol.protocols(), None, &[], None)?;
        (context, true)
    } else {
        return Ok(None);
    };
    Ok(Some(ClientTls {
        context: ClientContext::Java(Some((context, tls.protocol.protocols()))),
        policy: Some(tls.policy.snapshot()),
        platform_trust,
        default_client: tls.platform_client,
        anchors: tls.record_anchors.clone(),
        ..ClientTls::default()
    }))
}

fn ssl_settings<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Option<settings::Settings>> {
    let state = state::<Tls, _>(caller, handle)?;
    let tls = state.lock_unpoisoned();
    Ok(tls.context.clone().map(|context| {
        let mut settings = settings::Settings::new(context, tls.protocol.protocols());
        settings.policy = tls.policy.clone();
        settings.platform_trust = tls.platform_trust;
        #[cfg(any(windows, target_os = "macos"))]
        {
            settings.default_client = tls.platform_client || tls.record_anchors.is_some();
            settings.record_anchors = tls.record_anchors.clone();
        }
        settings.prefer_local_cipher_order = tls.prefer_local_cipher_order;
        settings
    }))
}

fn open_context<T>(
    mut caller: Caller<'_, T>,
    protocol: GuestArray,
    prefer_local_cipher_order: bool,
    peer_trust: bool,
    policy: tls::policy::Policy,
) -> Result<(i32, Option<Handle>)> {
    let protocol = string(&mut caller, &protocol)?;
    let Some(protocol) = Protocol::parse(&protocol) else {
        return Ok((jca::UNSUPPORTED, None));
    };
    let sessions = tls::SessionContexts::default();
    let context = if matches!(protocol, Protocol::Default) {
        let result = if peer_trust {
            tls::context_with_java_trust(
                protocol.protocols(),
                Some(&[]),
                &sessions,
                tls::verification::Roles::Both,
            ).map(tls::JavaContext::from)
        } else {
            tls::JavaContext::new(protocol.protocols(), None, &[], Some(&sessions))
        };
        match result {
            Ok(context) => Some(context),
            Err(_) => return Ok((jca::FAILED, None)),
        }
    } else {
        None
    };
    let state = Arc::new(Mutex::new(Tls {
        native_managers: !peer_trust,
        record_anchors: None,
        platform_client: !peer_trust && matches!(protocol, Protocol::Default),
        url_context: None,
        platform_trust: !peer_trust,
        policy,
        protocol,
        context,
        sessions,
        prefer_local_cipher_order,
    }));
    Ok((jca::OK, Some(ExternRef::new(&mut caller, state)?)))
}

enum Keys {
    Native(Option<Handle>),
    Java,
}

enum Trust {
    Builtin(Handle),
    Native {
        manager: Option<Handle>,
        explicit: bool,
    },
    Java(tls::verification::Roles),
}

fn initialize_tls<T>(
    caller: &Caller<'_, T>,
    handle: Handle,
    trust: Trust,
    keys: Keys,
) -> Result<i32> {
    let state = state::<Tls, _>(caller, &handle)?;
    let mut ssl = state.lock_unpoisoned();
    if matches!(ssl.protocol, Protocol::Default) {
        return Ok(jca::FAILED);
    }
    let protocols = ssl.protocol.protocols();
    let native_managers = matches!(&keys, Keys::Native(_)) && matches!(&trust, Trust::Native { .. });
    let identities = match keys {
        Keys::Native(keys) => Some(
            keys.as_ref()
                .map(|manager| trust::manager_identities(caller, manager))
                .transpose()?
                .unwrap_or_default(),
        ),
        Keys::Java => None,
    };
    let mut platform_trust = false;
    #[cfg(any(windows, target_os = "macos"))]
    let record_anchors = if identities.as_ref().is_some_and(|keys| keys.is_empty()) {
        // Only the built-in manager can be represented by a frozen DER set.
        // Guest callbacks and per-socket constraints still require JSSE tasks.
        let anchors = match &trust {
            Trust::Builtin(manager) | Trust::Native { manager: Some(manager), .. } =>
                trust::manager(caller, manager)?.anchors(),
            Trust::Native { manager: None, explicit: true } => Some([].as_slice()),
            _ => None,
        };
        match anchors {
            Some(certs) => {
                let Ok(der) = certs.iter().map(|cert| cert.to_der())
                    .collect::<std::result::Result<Vec<_>, _>>() else {
                    return Ok(jca::FAILED);
                };
                Some(Arc::<[Vec<u8>]>::from(der))
            }
            None => None,
        }
    } else {
        None
    };
    let mut url_context = None;
    let result = match trust {
        Trust::Builtin(manager) => {
            let anchors = trust::manager(caller, &manager)?.anchors();
            let Some(keys) = identities.as_deref() else { return Ok(jca::FAILED) };
            let Ok(native) = tls::JavaContext::new(protocols, anchors, keys, None) else {
                return Ok(jca::FAILED);
            };
            url_context = Some((native, anchors.is_none()));
            tls::context_with_java_trust(protocols, Some(keys), &ssl.sessions, tls::verification::Roles::Both).map(tls::JavaContext::from)
        }
        Trust::Java(roles) => {
            tls::context_with_java_trust(protocols, identities.as_deref(), &ssl.sessions, roles).map(tls::JavaContext::from)
        }
        Trust::Native { manager, explicit } => {
            let anchors = if let Some(manager) = &manager {
                trust::manager(caller, manager)?.anchors()
            } else if explicit {
                Some([].as_slice())
            } else {
                None
            };
            platform_trust = anchors.is_none();
            if let Some(identities) = &identities {
                tls::JavaContext::new(protocols, anchors, identities, Some(&ssl.sessions))
            } else {
                tls::context_with_java_keys(protocols, anchors, &ssl.sessions).map(tls::JavaContext::from)
            }
        }
    }
    .map(|context| {
        ssl.context = Some(context);
        ssl.native_managers = native_managers;
        ssl.platform_client = native_managers && platform_trust
            && identities.as_ref().is_some_and(|keys| keys.is_empty());
        #[cfg(any(windows, target_os = "macos"))]
        { ssl.record_anchors = record_anchors; }
        ssl.url_context = url_context;
        ssl.platform_trust = platform_trust;
    });
    Ok(status(result))
}

// Synchronous operations may read directly from the packed guest array.
// Only owned results can survive the borrow or a subsequent guest call.
fn with_bytes<T, R>(
    caller: &mut Caller<'_, T>,
    array: &GuestArray,
    start: i32,
    len: i32,
    read: impl FnOnce(&[u8]) -> R,
) -> Result<R> {
    array.with_i8_range(caller, u32::try_from(start)?, usize::try_from(len)?, read)
}

fn read_bytes<T>(
    caller: &mut Caller<'_, T>,
    array: &GuestArray,
    start: i32,
    len: i32,
) -> Result<Zeroizing<Vec<u8>>> {
    with_bytes(caller, array, start, len, |bytes| {
        Zeroizing::new(bytes.to_vec())
    })
}

pub(super) fn link_digest<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DigestOpen.name(),
        |mut caller: Caller<'_, T>, family: i32, algorithm: GuestArray| {
            let algorithm = string(&mut caller, &algorithm)?;
            let Some((length, digest)) = Digest::open(family, &algorithm, xml_hash_name) else {
                return Ok((0, None));
            };
            let handle = ExternRef::new(&mut caller, Arc::new(Mutex::new(digest)))?;
            Ok((length, Some(handle)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DigestInit.name(),
        |mut caller: Caller<'_, T>, handle: Handle, key: GuestArray| {
            let state = state::<Digest, _>(&caller, &handle)?;
            let length = key.len(&caller)? as i32;
            with_bytes(&mut caller, &key, 0, length, |bytes| {
                state.lock_unpoisoned().init(bytes)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DigestUpdate.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         array: Option<GuestArray>,
         offset: i32,
         length: i32| {
            let state = state::<Digest, _>(&caller, &handle)?;
            let mut digest = state.lock_unpoisoned();
            let Some(array) = array else {
                return Ok(digest.update(&[offset as u8]));
            };
            with_bytes(&mut caller, &array, offset, length, |bytes| {
                digest.update(bytes)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DigestFinish.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let state = state::<Digest, _>(&caller, &handle)?;
            let (status, output) = state.lock_unpoisoned().finish();
            let output = output
                .map(|bytes| bytes_array(&mut caller, &template, &bytes))
                .transpose()?;
            Ok((status, output))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DigestClone.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let state = state::<Digest, _>(&caller, &handle)?;
            let Some(copy) = state.lock_unpoisoned().try_clone_hash() else {
                return Ok(None);
            };
            Ok(Some(ExternRef::new(&mut caller, Arc::new(Mutex::new(copy)))?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::DigestReset.name(),
        |caller: Caller<'_, T>, handle: Handle| {
            let state = state::<Digest, _>(&caller, &handle)?;
            let status = state.lock_unpoisoned().reset();
            Ok(status)
        },
    )?;
    Ok(())
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::TlsOpenConfigured.name(),
        move |mut caller: Caller<'_, T>, protocol: GuestArray, order: i32, trust: i32, release: i32| {
            let policy = super::language::security::Settings::tls(runtime(caller.data_mut()), release);
            open_context(caller, protocol, order != 0, trust != 0, policy)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsOpen.name(),
        |caller: Caller<'_, T>, protocol: GuestArray| open_context(caller, protocol, false, false, Default::default()),
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsOpenWithCipherOrder.name(),
        |caller: Caller<'_, T>, protocol: GuestArray, cipher_order: i32| {
            open_context(caller, protocol, cipher_order != 0, false, Default::default())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsOpenWithPeerTrust.name(),
        |caller: Caller<'_, T>, protocol: GuestArray, cipher_order: i32| {
            open_context(caller, protocol, cipher_order != 0, true, Default::default())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsInit.name(),
        |caller: Caller<'_, T>, handle: Handle| {
            initialize_tls(
                &caller,
                handle,
                Trust::Native {
                    manager: None,
                    explicit: false,
                },
                Keys::Native(None),
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsProtocols.name(),
        |caller: Caller<'_, T>, handle: Handle| {
            let state = state::<Tls, _>(&caller, &handle)?;
            let tls = state.lock_unpoisoned();
            Ok(tls.context.as_ref().map_or(0, |_| tls.protocol.protocols()))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsInitManagers.name(),
        |caller: Caller<'_, T>,
         handle: Handle,
         manager: Option<Handle>,
         explicit: i32,
         identities: Option<Handle>| {
            initialize_tls(
                &caller,
                handle,
                Trust::Native {
                    manager,
                    explicit: explicit != 0,
                },
                Keys::Native(identities),
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsInitJavaKeys.name(),
        |caller: Caller<'_, T>, handle: Handle, manager: Option<Handle>, explicit: i32| {
            initialize_tls(
                &caller,
                handle,
                Trust::Native {
                    manager,
                    explicit: explicit != 0,
                },
                Keys::Java,
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsInitBuiltinPeerTrust.name(),
        |caller: Caller<'_, T>, handle: Handle, identities: Option<Handle>, manager: Handle| {
            initialize_tls(&caller, handle, Trust::Builtin(manager), Keys::Native(identities))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsInitJavaPeerTrust.name(),
        |caller: Caller<'_, T>, handle: Handle, identities: Option<Handle>, java_keys: i32| {
            let keys = if java_keys == 0 { Keys::Native(identities) } else { Keys::Java };
            initialize_tls(&caller, handle, Trust::Java(tls::verification::Roles::Both), keys)
        },
    )?;
    trust::link(linker, runtime)?;
    session::link(linker, runtime)?;
    cipher::link(linker)?;
    signature::link(linker)?;
    alpn::link(linker)?;
    key_selection::link(linker)?;
    verification::link(linker)?;
    Ok(())
}
