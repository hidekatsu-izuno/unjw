//! Platform OpenSSL state owned by guest Java cryptography objects.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::MutexExt;
use crate::runtime_cli::archive::object::Payload as _;

mod alpn;
mod cipher;
mod der;
pub(in crate::runtime_cli) mod engine;
mod key_selection;
mod random;
pub(super) mod session;
mod settings;
pub(super) mod signature;
mod verification;
pub(super) use settings::{packet_size, server_names};
pub(super) mod socket;
mod trust;
pub(in crate::runtime_cli) use trust::pss_hashes;
pub(super) use trust::principal::validate_dn;

use std::sync::{Arc, Mutex};

use unjw::wasm::archive_runtime::{self as abi, Import, crypto as jca};
use openssl::{
    error::ErrorStack,
    hash::{Hasher, MessageDigest},
    md::{Md, MdRef},
    md_ctx::MdCtx,
    pkey::{PKey, Private},
    ssl::SslContext,
};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, error::Context};
use zeroize::Zeroizing;

pub(in crate::runtime_cli) use trust::certificate_array;

use super::http::{GuestArray, string};
use crate::runtime_cli::{
    http_io::{GuestBytes, bytes_array},
    tls,
};

use crate::runtime_cli::archive::Handle;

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

enum Digest {
    Hash(MessageDigest, Hasher),
    Mac(&'static MdRef, Option<Hmac>),
}

struct Hmac {
    key: PKey<Private>,
    context: MdCtx,
}

impl Digest {
    fn open(family: i32, algorithm: &str) -> Option<(i32, Self)> {
        let name = match family {
            jca::HASH => hash_name(&algorithm.to_ascii_uppercase())?,
            jca::HMAC => {
                let algorithm = algorithm.to_ascii_uppercase();
                hash_name(algorithm.strip_prefix("HMAC")?)?
            }
            jca::XML_DIGEST => xml_hash_name(algorithm)?,
            _ => return None,
        };
        let md = MessageDigest::from_name(name)?;
        // Probe the actual platform provider, which may disable individual algorithms.
        let hash = Hasher::new(md).ok()?;
        let digest = if family == jca::HMAC {
            let md = Md::from_nid(md.type_())?;
            Hmac::new(md, PKey::hmac(&[0]).ok()?).ok()?;
            Self::Mac(md, None)
        } else {
            Self::Hash(md, hash)
        };
        Some((md.size() as i32, digest))
    }

    fn init(&mut self, key: &[u8]) -> i32 {
        let Self::Mac(md, state) = self else {
            return jca::FAILED;
        };
        // HMAC zero-pads short keys to a full block. Use one zero byte for
        // the empty key so providers that require a key buffer can accept it.
        let key = if key.is_empty() { &[0] } else { key };
        match PKey::hmac(key).and_then(|key| Hmac::new(md, key)) {
            Ok(mac) => {
                *state = Some(mac);
                jca::OK
            }
            Err(_) => jca::INVALID_KEY,
        }
    }

    fn update(&mut self, input: &[u8]) -> i32 {
        match self {
            Self::Hash(_, hash) => status(hash.update(input)),
            Self::Mac(_, Some(mac)) => status(mac.context.digest_sign_update(input)),
            Self::Mac(_, None) => jca::UNINITIALIZED,
        }
    }

    fn finish(&mut self) -> (i32, Option<Vec<u8>>) {
        let result = match self {
            Self::Hash(_, hash) => hash.finish().map(|bytes| bytes.to_vec()),
            Self::Mac(md, Some(mac)) => mac.finish(md),
            Self::Mac(_, None) => return (jca::UNINITIALIZED, None),
        };
        match result {
            Ok(data) => (jca::OK, Some(data)),
            Err(_) => (jca::FAILED, None),
        }
    }

    fn reset(&mut self) -> i32 {
        match self {
            Self::Hash(md, hash) => status(Hasher::new(*md).map(|fresh| *hash = fresh)),
            Self::Mac(md, Some(mac)) => status(mac.reset(md)),
            Self::Mac(_, None) => jca::OK,
        }
    }
}

impl Hmac {
    fn new(md: &MdRef, key: PKey<Private>) -> std::result::Result<Self, ErrorStack> {
        let mut context = MdCtx::new()?;
        context.digest_sign_init(Some(md), &key)?;
        Ok(Self { key, context })
    }

    fn finish(&mut self, md: &MdRef) -> std::result::Result<Vec<u8>, ErrorStack> {
        let mut output = Vec::with_capacity(md.size());
        self.context.digest_sign_final_to_vec(&mut output)?;
        self.reset(md)?;
        Ok(output)
    }

    fn reset(&mut self, md: &MdRef) -> std::result::Result<(), ErrorStack> {
        *self = Self::new(md, self.key.clone())?;
        Ok(())
    }
}

fn hash_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "MD2" => "MD2",
        "MD5" => "MD5",
        "SHA" | "SHA1" | "SHA-1" => "SHA1",
        "SHA224" | "SHA-224" => "SHA224",
        "SHA256" | "SHA-256" => "SHA256",
        "SHA384" | "SHA-384" => "SHA384",
        "SHA512" | "SHA-512" => "SHA512",
        "SHA512/224" | "SHA-512/224" => "SHA512-224",
        "SHA512/256" | "SHA-512/256" => "SHA512-256",
        "SHA3-224" => "SHA3-224",
        "SHA3-256" => "SHA3-256",
        "SHA3-384" => "SHA3-384",
        "SHA3-512" => "SHA3-512",
        _ => return None,
    })
}

pub(super) fn xml_hash_name(uri: &str) -> Option<&'static str> {
    Some(match uri {
        "http://www.w3.org/2000/09/xmldsig#sha1" => "SHA1",
        "http://www.w3.org/2001/04/xmldsig-more#sha224" => "SHA224",
        "http://www.w3.org/2001/04/xmlenc#sha256" => "SHA256",
        "http://www.w3.org/2001/04/xmldsig-more#sha384" => "SHA384",
        "http://www.w3.org/2001/04/xmlenc#sha512" => "SHA512",
        "http://www.w3.org/2001/04/xmlenc#ripemd160" => "RIPEMD160",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-224" => "SHA3-224",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-256" => "SHA3-256",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-384" => "SHA3-384",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-512" => "SHA3-512",
        _ => return None,
    })
}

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
    platform_trust: bool,
    policy: tls::policy::Policy,
    protocol: Protocol,
    context: Option<Arc<SslContext>>,
    sessions: tls::SessionContexts,
    prefer_local_cipher_order: bool,
}

fn status<E>(result: std::result::Result<(), E>) -> i32 {
    match result {
        Ok(()) => jca::OK,
        Err(_) => jca::FAILED,
    }
}

fn state<S: Send + 'static, T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Arc<Mutex<S>>> {
    crate::runtime_cli::archive::host_ref_opt::<Arc<Mutex<S>>, _>(caller, &handle)?
        .cloned()
        .context("invalid OpenSSL reference")
}

pub(super) fn ssl_context<T>(
    caller: &Caller<'_, T>,
    handle: &Handle,
) -> Result<(Option<(Arc<SslContext>, i32)>, Arc<tls::policy::Rules>, bool)> {
    let state = state::<Tls, _>(caller, handle)?;
    let tls = state.lock_unpoisoned();
    Ok((
        tls.context.clone().map(|context| (context, tls.protocol.protocols())),
        tls.policy.snapshot(),
        tls.platform_trust,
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
    if !tls.native_managers {
        return Ok(None);
    }
    Ok(tls.context.as_ref().map(|context| ClientTls {
        context: ClientContext::Java(Some((Arc::clone(context), tls.protocol.protocols()))),
        policy: Some(tls.policy.snapshot()),
        platform_trust: tls.platform_trust,
        ..ClientTls::default()
    }))
}

fn ssl_settings<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Option<settings::Settings>> {
    let state = state::<Tls, _>(caller, handle)?;
    let tls = state.lock_unpoisoned();
    Ok(tls.context.as_deref().cloned().map(|context| {
        let mut settings = settings::Settings::new(context, tls.protocol.protocols());
        settings.policy = tls.policy.clone();
        settings.platform_trust = tls.platform_trust;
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
            )
        } else {
            tls::context_with_sessions(protocol.protocols(), None, &[], Some(&sessions))
        };
        match result {
            Ok(context) => Some(Arc::new(context)),
            Err(_) => return Ok((jca::FAILED, None)),
        }
    } else {
        None
    };
    let state = Arc::new(Mutex::new(Tls {
        native_managers: !peer_trust,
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
    let result = match trust {
        Trust::Java(roles) => {
            tls::context_with_java_trust(protocols, identities.as_deref(), &ssl.sessions, roles)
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
                tls::context_with_sessions(protocols, anchors, identities, Some(&ssl.sessions))
            } else {
                tls::context_with_java_keys(protocols, anchors, &ssl.sessions)
            }
        }
    }
    .map(|context| {
        ssl.context = Some(Arc::new(context));
        ssl.native_managers = native_managers;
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

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::DigestOpen.name(),
        |mut caller: Caller<'_, T>, family: i32, algorithm: GuestArray| {
            let algorithm = string(&mut caller, &algorithm)?;
            let Some((length, digest)) = Digest::open(family, &algorithm) else {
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
            let copy = match &*state.lock_unpoisoned() {
                Digest::Hash(md, hash) => Digest::Hash(*md, hash.clone()),
                Digest::Mac(..) => return Ok(None),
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
        Import::TlsInitJavaPeerTrust.name(),
        |caller: Caller<'_, T>, handle: Handle, identities: Option<Handle>, java_keys: i32| {
            let keys = if java_keys == 0 { Keys::Native(identities) } else { Keys::Java };
            initialize_tls(&caller, handle, Trust::Java(tls::verification::Roles::Both), keys)
        },
    )?;
    trust::link(linker, runtime)?;
    session::link(linker, runtime)?;
    cipher::link(linker)?;
    random::link(linker)?;
    signature::link(linker)?;
    alpn::link(linker)?;
    key_selection::link(linker)?;
    verification::link(linker)?;
    socket::link(linker, runtime)?;
    engine::link(linker)
}
