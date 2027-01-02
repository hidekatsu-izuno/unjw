//! Certificate trust material for Java KeyStore and JSSE.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use crate::runtime_cli::MutexExt;
use crate::runtime_cli::archive::object::{Payload as _, PayloadAllocator, PayloadType as _};

mod anchor;
mod cert_algorithm;
mod cert_details;
mod cert_path;
mod cert_verify;
mod crl;
mod domain_store;
mod jks;
mod keys;
mod path_builder;
mod pkcs12;
mod pkcs12_attribute;
pub(super) mod principal;
mod purpose;
mod validator;

pub(super) use keys::manager_identities;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
};

use unjw::wasm::archive_runtime::{self as abi, Import, crypto as jca};
use openssl::{
    pkey::{PKey, Private},
    x509::{CrlStatus, X509, X509Crl},
};
#[cfg(not(any(windows, target_os = "macos")))]
use openssl::{
    stack::Stack,
    x509::{X509PurposeId, X509StoreContext},
};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, ExternRef, Linker, Result, Rooted, StructRef, Val,
    error::Context,
};
use zeroize::Zeroizing;

use super::{GuestArray, Handle, state, string};
use crate::runtime_cli::{
    archive::{
        http::{char_array, units},
        structured::take_bytes,
    },
    http_io::bytes_array,
    tls,
};

#[derive(Default)]
struct KeyStore {
    signing: bool,
    entries: Option<BTreeMap<String, Entry>>,
    domain: Option<domain_store::Domain>,
    jks: bool,
    requested_jks: bool,
    compatible: bool,
    case_exact: bool,
}

struct Entry {
    created: i64,
    contents: EntryContents,
    bag: Option<pkcs12::Metadata>,
}

enum EntryContents {
    Trusted(X509),
    Private { key: ProtectedKey, chain: Vec<X509> },
}

enum ProtectedKey {
    #[cfg(any(windows, target_os = "macos"))]
    Signing(crate::runtime_cli::signing::Identity),
    Pkcs12(pkcs12::ProtectedKey),
    Jks(Zeroizing<Vec<u8>>),
}

impl ProtectedKey {
    fn recover(&self, password: Option<&[u16]>) -> Option<PKey<Private>> {
        match self {
            #[cfg(any(windows, target_os = "macos"))]
            Self::Signing(_) => None,
            Self::Pkcs12(key) => {
                let password =
                    password.map(|units| Zeroizing::new(String::from_utf16_lossy(units)));
                key.recover(password.as_deref().map(String::as_str)).ok()
            }
            Self::Jks(key) => jks::recover(key, password?).ok(),
        }
    }
}

impl Entry {
    fn certificate(&self) -> Option<&X509> {
        match &self.contents {
            EntryContents::Trusted(certificate) => Some(certificate),
            EntryContents::Private { chain, .. } => chain.first(),
        }
    }
}

fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_millis().min(i64::MAX as u128) as i64)
        .unwrap_or_default()
}

// Provider lookup initializes java.security before creating a PKIX engine.
// Re-read the immutable snapshot at each operation for Security.setProperty.
fn restrictions(runtime: &super::super::Runtime) -> Option<Arc<tls::policy::Rules>> {
    let rules = runtime.security_settings.get()?.policy().snapshot();
    rules.certificates.active().then_some(rules)
}

pub(super) enum Trust {
    Platform,
    Anchors(tls::JavaAnchors),
}

impl Trust {
    pub(super) fn anchors(&self) -> Option<tls::JavaAnchors> {
        match self {
            Self::Platform => None,
            Self::Anchors(certs) => Some(certs.clone()),
        }
    }

    #[cfg(any(windows, target_os = "macos"))]
    fn issuers(&self) -> Result<Vec<CertificateDer>> {
        Ok(match self {
            Self::Anchors(certs) => certs.iter()
                .map(|der| CertificateDer(Arc::from(der.as_slice()))).collect(),
            Self::Platform => tls::platform::issuers().into_iter()
                .map(|der| CertificateDer(der.into())).collect(),
        })
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn issuers(&self) -> Result<Vec<X509>> {
        if let Self::Anchors(certs) = self {
            return Ok(certs.to_vec());
        }
        let store = tls::trust_store(None)?.build();
        // This store is local and remains unchanged while its certificates are copied.
        #[allow(deprecated)]
        Ok(store
            .objects()
            .iter()
            .filter_map(|entry| entry.x509().map(ToOwned::to_owned))
            .collect())
    }

    #[cfg(any(windows, target_os = "macos"))]
    fn verify(&self, chain: Vec<Vec<u8>>, client: bool, path: Option<&mut Vec<CertificateDer>>, rules: Option<&tls::policy::Rules>) -> Result<bool> {
        let anchors = self.anchors();
        let Some(verified) = tls::platform::trusted_peer(&chain, anchors.as_deref(), client) else {
            return Ok(false);
        };
        let usage = if client { tls::certificates::Usage::Client } else { tls::certificates::Usage::Server };
        let now = jiff::Timestamp::now().as_millisecond();
        if let Some(rules) = rules
            && verified.iter().take(verified.len().saturating_sub(1)).any(|der| {
                !rules.certificates.permits_native(der, now, usage, anchors.is_none())
            })
        {
            return Ok(false);
        }
        if let Some(path) = path {
            path.extend(verified.into_iter().map(|der| CertificateDer(der.into())));
        }
        Ok(true)
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn verify(&self, chain: Vec<X509>, client: bool, path: Option<&mut Vec<X509>>, rules: Option<&tls::policy::Rules>) -> Result<bool> {
        let mut certificates = chain.into_iter();
        let Some(leaf) = certificates.next() else {
            return Ok(false);
        };
        let mut others = Stack::new()?;
        for certificate in certificates {
            others.push(certificate)?;
        }
        let mut store = tls::trust_store(self.anchors().as_deref())?;
        let purpose = if client {
            X509PurposeId::SSL_CLIENT
        } else {
            X509PurposeId::SSL_SERVER
        };
        store.set_purpose(purpose)?;
        let mut context = X509StoreContext::new()?;
        Ok(context.init(&store.build(), &leaf, &others, |verify| {
            let valid = verify.verify_cert()?;
            if valid && let Some(rules) = rules {
                let Some(chain) = verify.chain() else { return Ok(false) };
                let usage = if client {
                    tls::certificates::Usage::Client
                } else {
                    tls::certificates::Usage::Server
                };
                let now = jiff::Timestamp::now().as_millisecond();
                // OpenSSL's verified chain ends with the selected trust anchor.
                if chain.iter().take(chain.len().saturating_sub(1)).any(|cert| {
                    !rules.certificates.permits(cert, now, usage, matches!(self, Self::Platform))
                }) {
                    return Ok(false);
                }
            }
            if valid
                && let Some(path) = path
                && let Some(verified) = verify.chain()
            {
                path.extend(verified.iter().map(|cert| cert.to_owned()));
            }
            Ok(valid)
        })?)
    }
}

pub(super) fn object<'a, V: 'static, T>(caller: &'a Caller<'_, T>, ref_: &Handle) -> Result<&'a V> {
    crate::runtime_cli::archive::host_ref::<V, _>(caller, &ref_, "invalid TLS state")
}

pub(super) fn manager<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a Trust> {
    object(caller, handle)
}

fn password<T>(
    caller: &mut Caller<'_, T>,
    chars: Option<GuestArray>,
) -> Result<Option<Zeroizing<String>>> {
    Ok(
        password_units(caller, chars)?
            .map(|units| Zeroizing::new(String::from_utf16_lossy(&units))),
    )
}

fn password_units<T>(
    caller: &mut Caller<'_, T>,
    chars: Option<GuestArray>,
) -> Result<Option<Zeroizing<Vec<u16>>>> {
    chars
        .map(|chars| units(caller, &chars).map(Zeroizing::new))
        .transpose()
}

fn protect_entry<T>(
    caller: &mut Caller<'_, T>,
    key: Option<Handle>,
    encoded: Option<GuestArray>,
    password: Option<&[u16]>,
    is_jks: bool,
) -> Result<Option<ProtectedKey>> {
    let key = if let Some(key) = key {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(rsa) = super::signature::keys::GeneratedRsa::get(caller, &key)? {
            let Some(bytes) = rsa.pkcs8() else { return Ok(None) };
            if is_jks {
                return Ok(password.and_then(|pw| jks::protect_pkcs8(bytes, pw).ok())
                    .map(|data| ProtectedKey::Jks(Zeroizing::new(data))));
            }
            let password = password.map(|units| Zeroizing::new(String::from_utf16_lossy(units)));
            return Ok(pkcs12::protect_pkcs8(&bytes, password.as_deref().map(String::as_str)).ok());
        }
        let Ok(private) = object::<PKey<Private>, _>(caller, &key) else { return Ok(None) };
        private.clone()
    } else if let Some(encoded) = encoded {
        let len = i32::try_from(encoded.len(&*caller)?)?;
        let bytes = super::read_bytes(caller, &encoded, 0, len)?;
        if is_jks {
            return Ok(jks::valid_key(&bytes).then_some(ProtectedKey::Jks(bytes)));
        }
        let Ok(key) = PKey::private_key_from_pkcs8(&bytes) else {
            return Ok(None);
        };
        key
    } else {
        return Ok(None);
    };
    if is_jks {
        return Ok(password
            .and_then(|password| jks::protect(&key, password).ok())
            .map(|encoded| ProtectedKey::Jks(Zeroizing::new(encoded))));
    }
    let password = password.map(|units| Zeroizing::new(String::from_utf16_lossy(units)));
    Ok(
        pkcs12::protect(&key, password.as_deref().map(String::as_str))
            .ok()
            .map(ProtectedKey::Pkcs12),
    )
}

fn insert_private<T>(
    mut caller: Caller<'_,T>, handle: Handle, name: GuestArray, chain: Option<GuestArray>,
    make_key: impl FnOnce(&mut Caller<'_,T>,bool)->Result<Option<ProtectedKey>>,
) -> Result<i32> {
    let name = string(&mut caller, &name)?;
    let Some(chain) = chain else {
        return Ok(jca::FAILED);
    };
    let Some(chain) = certificates(&mut caller, &chain)? else {
        return Ok(jca::FAILED);
    };
    if !valid_key_chain(&chain)? {
        return Ok(jca::FAILED);
    }
    let state = state::<KeyStore, _>(&caller, &handle)?;
    if state.lock_unpoisoned().signing { return Ok(jca::FAILED); }
    let jks = state.lock_unpoisoned().jks;
    let Some(key) = make_key(&mut caller, jks)? else {
        return Ok(jca::FAILED);
    };
    let mut state = state.lock_unpoisoned();
    let Some((entries, name)) = state.writable(&name) else {
        return Ok(jca::UNINITIALIZED);
    };
    let created = now_millis();
    let bag = (!jks).then(|| pkcs12::Metadata::private(name.clone(), created));
    let contents = EntryContents::Private { key, chain };
    entries.insert(
        name,
        Entry {
            created,
            contents,
            bag,
        },
    );
    Ok(jca::OK)
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
) -> Result<()> {
    domain_store::link(linker, runtime)?;
    pkcs12_attribute::link(linker, runtime)?;
    purpose::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsSessionChain.name(),
        |mut caller: Caller<'_, T>,
         session: Option<Handle>,
         peer: i32,
         array: GuestArray,
         template: Rooted<StructRef>| {
            let Some(session) = session.as_ref() else {
                return Ok(None);
            };
            let session = object::<Arc<tls::Session>, _>(&caller, session)?.clone();
            #[cfg(any(windows, target_os = "macos"))]
            if let Some(chain) = session.native_chain(peer != 0) {
                if chain.is_empty() {
                    return Ok(None);
                }
                return der_certificate_array(&mut caller, &array, &template, chain).map(Some);
            }
            let certificates = session.try_chain(peer != 0)?.to_vec();
            if certificates.is_empty() {
                return Ok(None);
            }
            certificate_array(&mut caller, &array, &template, certificates).map(Some)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TrustAlgorithm.name(),
        |mut caller: Caller<'_, T>, kind: i32, algorithm: GuestArray| {
            let name = string(&mut caller, &algorithm)?.to_ascii_uppercase();
            let supported = match kind {
                jca::PKCS12_KEYSTORE => name == "PKCS12",
                jca::X509_CERTIFICATES => matches!(name.as_str(), "X.509" | "X509"),
                jca::X509_TRUST_MANAGER => {
                    matches!(
                        name.as_str(),
                        "PKIX" | "SUNX509" | "SUNPKIX" | "X509" | "X.509"
                    )
                }
                jca::X509_KEY_MANAGER => matches!(name.as_str(), "NEWSUNX509" | "SUNX509" | "PKIX"),
                _ => false,
            };
            Ok(if supported { jca::OK } else { jca::UNSUPPORTED })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreOpen.name(),
        |mut caller: Caller<'_, T>| {
            ExternRef::new(&mut caller, Arc::new(Mutex::new(KeyStore::default())))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreOpenCompatible.name(),
        |mut caller: Caller<'_, T>, flags: i32| {
            let store = KeyStore {
                signing: flags & jca::KEYSTORE_SIGNING != 0,
                requested_jks: flags & jca::KEYSTORE_JKS != 0,
                compatible: flags & jca::KEYSTORE_COMPATIBLE != 0,
                case_exact: flags & jca::KEYSTORE_CASE_EXACT != 0,
                ..KeyStore::default()
            };
            ExternRef::new(&mut caller, Arc::new(Mutex::new(store)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreProbe.name(),
        |mut caller: Caller<'_, T>, data: GuestArray| {
            let length = data.len(&caller)? as usize;
            data.with_i8_range(&mut caller, 0, length, |bytes| {
                if jks::matches(bytes) {
                    1i32
                } else if pkcs12::matches(bytes) {
                    2i32
                } else {
                    0i32
                }
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreLoad.name(),
        move |mut caller: Caller<'_, T>,
         handle: Handle,
         stream: Option<Handle>,
         password: Option<GuestArray>| {
            let state = state::<KeyStore, _>(&caller, &handle)?;
            if state.lock_unpoisoned().signing {
                if stream.is_some() || password.is_some() {
                    return Ok(jca::FAILED);
                }
                #[cfg(any(windows, target_os = "macos"))]
                {
                    let keys = &runtime(caller.data_mut()).signing_keys.entries;
                    if keys.is_empty() { return Ok(jca::FAILED); }
                    let Some(entries) = keys.iter().map(|(name, identity)| {
                        let contents = EntryContents::Private {
                            key: ProtectedKey::Signing(identity.clone()),
                            chain: vec![X509::from_der(identity.certificate()).ok()?],
                        };
                        Some((name.clone(), Entry { created: now_millis(), contents, bag: None }))
                    }).collect::<Option<_>>() else { return Ok(jca::FAILED); };
                    state.lock_unpoisoned().entries = Some(entries);
                    return Ok(jca::OK);
                }
                #[cfg(not(any(windows, target_os = "macos")))]
                return Ok(jca::FAILED);
            }
            let (requested_jks, compatible) = {
                let state = state.lock_unpoisoned();
                (state.requested_jks, state.compatible)
            };
            let bytes = stream
                .as_ref()
                .map(|stream| take_bytes(&caller, stream).map(Zeroizing::new))
                .transpose()?;
            let is_jks = match (&bytes, compatible) {
                (Some(bytes), true) => jks::matches(bytes),
                _ => requested_jks,
            };
            if is_jks {
                let records = if let Some(bytes) = bytes {
                    let password = password_units(&mut caller, password)?;
                    match jks::entries(&bytes, password.as_deref().map(Vec::as_slice)) {
                        Ok(records) => records,
                        Err(jks::Failure::Format) => return Ok(jca::JKS_FORMAT),
                        Err(jks::Failure::Password) => return Ok(jca::JKS_STORE_PASSWORD),
                    }
                } else {
                    BTreeMap::new()
                };
                state.lock_unpoisoned().initialize_jks(records);
                return Ok(jca::OK);
            }
            let entries = if let Some(bytes) = bytes {
                let password = self::password(&mut caller, password)?;
                match pkcs12::entries(&bytes, password.as_ref().map(|p| p.as_str())) {
                    Ok(entries) => entries,
                    Err(pkcs12::LoadError::Password) => return Ok(jca::PKCS12_STORE_PASSWORD),
                    Err(_) if requested_jks => return Ok(jca::JKS_FORMAT),
                    Err(_) => return Ok(jca::FAILED),
                }
            } else {
                BTreeMap::new()
            };
            let mut state = state.lock_unpoisoned();
            state.jks = false;
            state.initialize(entries);
            Ok(jca::OK)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreSize.name(),
        |caller: Caller<'_, T>, handle: Handle| {
            let state = state::<KeyStore, _>(&caller, &handle)?;
            let state = state.lock_unpoisoned();
            Ok(state.size().map_or(-1, |size| size as i32))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreCreationDate.name(),
        |mut caller: Caller<'_, T>, handle: Handle, alias: GuestArray| {
            let alias = string(&mut caller, &alias)?;
            let store = state::<KeyStore, _>(&caller, &handle)?;
            let store = store.lock_unpoisoned();
            let date = store.lookup(&alias, |_| true).map(|entry| entry.created);
            Ok((i32::from(date.is_some()), date.unwrap_or_default()))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreStore.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         chars: Option<GuestArray>,
         template: GuestArray| {
            let password = password_units(&mut caller, chars)?;
            let state = state::<KeyStore, _>(&caller, &handle)?;
            let encoded = {
                let state = state.lock_unpoisoned();
                if state.signing { return Ok((jca::FAILED, None)); }
                let Some(entries) = &state.entries else {
                    return Ok((jca::UNINITIALIZED, None));
                };
                if state.jks {
                    let Some(password) = password.as_deref() else {
                        return Ok((jca::JKS_NULL_PASSWORD, None));
                    };
                    state.write_jks(password).ok()
                } else {
                    let password = password
                        .as_ref()
                        .map(|units| Zeroizing::new(String::from_utf16_lossy(units)));
                    pkcs12::encode(entries, password.as_deref().map(String::as_str)).ok()
                }
            };
            match encoded {
                Some(encoded) => Ok((
                    jca::OK,
                    Some(bytes_array(&mut caller, &template, &encoded)?),
                )),
                None => Ok((jca::FAILED, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreSetProtectedKey.name(),
        |caller: Caller<'_, T>, handle: Handle, name: GuestArray, encoded: GuestArray, chain: Option<GuestArray>| {
            insert_private(caller, handle, name, chain, |caller, jks| {
                let len = i32::try_from(encoded.len(&*caller)?)?;
                let bytes = super::read_bytes(caller, &encoded, 0, len)?;
                Ok(if jks {
                    jks::valid_key(&bytes).then_some(ProtectedKey::Jks(bytes))
                } else {
                    pkcs12::ProtectedKey::from_encrypted(&bytes).map(ProtectedKey::Pkcs12)
                })
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreSetPrivateKey.name(),
        |caller: Caller<'_, T>,
         handle: Handle,
         name: GuestArray,
         key: Option<Handle>,
         encoded: Option<GuestArray>,
         chars: Option<GuestArray>,
         chain: Option<GuestArray>| {
            insert_private(caller, handle, name, chain, |caller, jks| {
                let password = password_units(caller, chars)?;
                protect_entry(caller,key,encoded,password.as_deref().map(Vec::as_slice),jks)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreCertificate.name(),
        |mut caller: Caller<'_, T>, handle: Handle, alias: GuestArray| {
            let alias = string(&mut caller, &alias)?;
            let state = state::<KeyStore, _>(&caller, &handle)?;
            let certificate = state
                .lock_unpoisoned()
                .lookup(&alias, |entry| entry.certificate().is_some())
                .and_then(Entry::certificate)
                .cloned();
            certificate
                .map(|certificate| ExternRef::new(&mut caller, certificate))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreSetCertificate.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         alias: GuestArray,
         certificate: Option<Handle>| {
            let input_alias = string(&mut caller, &alias)?;
            let cert = certificate
                .as_ref()
                .map(|cert| decoded_certificate(&caller, cert))
                .transpose()?;
            let state = state::<KeyStore, _>(&caller, &handle)?;
            let mut state = state.lock_unpoisoned();
            if state.signing { return Ok(jca::FAILED); }
            let bag_alias = state.unqualify_alias(&input_alias).unwrap_or(&input_alias);
            let bag = (!state.jks && cert.is_some())
                .then(|| pkcs12::Metadata::trusted(bag_alias.to_owned()));
            let Some((entries, alias)) = state.writable(&input_alias) else {
                return Ok(jca::UNINITIALIZED);
            };
            if let Some(cert) = cert {
                if matches!(
                    entries.get(&alias).map(|entry| &entry.contents),
                    Some(EntryContents::Private { .. })
                ) {
                    return Ok(jca::FAILED);
                }
                entries.insert(
                    alias,
                    Entry {
                        created: now_millis(),
                        contents: EntryContents::Trusted(cert),
                        bag,
                    },
                );
            } else {
                entries.remove(&alias);
            }
            Ok(jca::OK)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreReadAttributes.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         alias: GuestArray,
         bytes: GuestArray,
         array: GuestArray| {
            let alias = string(&mut caller, &alias)?;
            let store = state::<KeyStore, _>(&caller, &handle)?;
            let attributes = store.lock_unpoisoned().entry_attributes(&alias);
            let array_type = array.ty(&caller)?;
            let array = ArrayRefPre::new(&mut caller, array_type);
            let values = attributes
                .iter()
                .map(|encoded| {
                    let value = bytes_array(&mut caller, &bytes, encoded)?;
                    Ok(Val::AnyRef(Some(value.to_anyref().into())))
                })
                .collect::<Result<Vec<_>>>()?;
            ArrayRef::new_fixed(&mut caller, &array, &values)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreUnqualifyAlias.name(),
        |mut caller: Caller<'_, T>, handle: Handle, alias: GuestArray, template: GuestArray| {
            let alias = string(&mut caller, &alias)?;
            let store = state::<KeyStore, _>(&caller, &handle)?;
            let store = store.lock_unpoisoned();
            store
                .unqualify_alias(&alias)
                .map(|alias| char_array(&mut caller, &template, alias.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::KeyStoreAliases.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         chars: GuestArray,
         array: GuestArray,
         string: Rooted<StructRef>| {
            let store = state::<KeyStore, _>(&caller, &handle)?;
            let aliases = store
                .lock_unpoisoned()
                .entries()
                .map(|(alias, _)| alias.encode_utf16().collect())
                .collect();
            crate::runtime_cli::archive::command_line::strings(
                &mut caller,
                chars,
                array,
                string,
                aliases,
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateRead.name(),
        |mut caller: Caller<'_, T>, stream: Handle| {
            let bytes = take_bytes(&caller, &stream)?;
            #[cfg(any(windows, target_os = "macos"))]
            let cert = CertificateDer::parse(&bytes).or_else(|| {
                let pem = unjw_crypto::pem::certificates(std::str::from_utf8(&bytes).ok()?)?;
                CertificateDer::parse(pem.first()?)
            });
            #[cfg(not(any(windows, target_os = "macos")))]
            let cert = X509::from_der(&bytes)
                .or_else(|_| X509::from_pem(&bytes))
                .ok();
            cert.map(|cert| ExternRef::new(&mut caller, cert))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateEncode.name(),
        |mut caller: Caller<'_, T>, certificate: Handle, template: GuestArray| {
            let bytes = encoded_certificate(&caller, &certificate)?;
            bytes_array(&mut caller, &template, &bytes)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateCompare.name(),
        |caller: Caller<'_, T>, left: Handle, right: Handle| {
            #[cfg(any(windows, target_os = "macos"))]
            let equal = encoded_certificate(&caller, &left)? == encoded_certificate(&caller, &right)?;
            #[cfg(not(any(windows, target_os = "macos")))]
            let equal = object::<X509, _>(&caller, &left)? == object::<X509, _>(&caller, &right)?;
            Ok(i32::from(equal))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateHash.name(),
        |caller: Caller<'_, T>, certificate: Handle| {
            let encoding = encoded_certificate(&caller, &certificate)?;
            Ok(encoding.iter().copied().fold(1i32, |hash, byte| {
                hash.wrapping_mul(31).wrapping_add(i32::from(byte as i8))
            }))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateBasicConstraints.name(),
        |caller: Caller<'_, T>, certificate: Handle| {
            let der = encoded_certificate(&caller, &certificate)?;
            Ok(cert_path::constraints(&der).unwrap_or(-1))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsTrustManager.name(),
        |mut caller: Caller<'_, T>, store: Option<Handle>| {
            let trust = if let Some(store) = store {
                let store = state::<KeyStore, _>(&caller, &store)?;
                let state = store.lock_unpoisoned();
                if state.size().is_none() {
                    return Ok(None);
                }
                let mut anchors = Vec::new();
                for certificate in state.entries().filter_map(|(_, entry)| entry.certificate()) {
                    if !anchors.contains(certificate) {
                        anchors.push(certificate.clone());
                    }
                }
                #[cfg(any(windows, target_os = "macos"))]
                let anchors = anchors.iter().map(|cert| cert.to_der())
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                Trust::Anchors(anchors.into())
            } else {
                Trust::Platform
            };
            Ok(Some(ExternRef::new(&mut caller, trust)?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsTrustIssuers.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         array: GuestArray,
         template: Rooted<StructRef>| {
            let issuers = manager(&caller, &handle)?.issuers()?;
            certificate_array(&mut caller, &array, &template, issuers)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsTrustCheck.name(),
        move |mut caller: Caller<'_, T>, handle: Handle, chain: GuestArray, client: i32| {
            let Some(chain) = trust_input(&mut caller, &chain)? else {
                return Ok(jca::FAILED);
            };
            let rules = restrictions(runtime(caller.data_mut()));
            let accepted = manager(&caller, &handle)?
                .verify(chain, client != 0, None, rules.as_deref())
                .unwrap_or(false);
            Ok(if accepted { jca::OK } else { jca::FAILED })
        },
    )?;
    // Return the verified path including the selected trust anchor. An
    // empty array is a validation failure, never a successful empty chain.
    linker.func_wrap(
        abi::MODULE,
        Import::TlsTrustPath.name(),
        move |mut caller: Caller<'_, T>,
         handle: Handle,
         chain: GuestArray,
         client: i32,
         template: Rooted<StructRef>| {
            let rules = restrictions(runtime(caller.data_mut()));
            let mut path = Vec::new();
            if let Some(input) = trust_input(&mut caller, &chain)?
                && !manager(&caller, &handle)?
                    .verify(input, client != 0, Some(&mut path), rules.as_deref())
                    .unwrap_or(false)
            {
                path.clear();
            }
            certificate_array(&mut caller, &chain, &template, path)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TlsTrustEndpoint.name(),
        |mut caller: Caller<'_, T>,
         chain: GuestArray,
         algorithm: GuestArray,
         peer: Option<GuestArray>,
         names: Option<GuestArray>| {
            let algorithm = string(&mut caller, &algorithm)?;
            if !algorithm.eq_ignore_ascii_case("HTTPS") || chain.len(&caller)? == 0 {
                return Ok(jca::FAILED);
            }
            let Some(leaf) = certificate(&mut caller, &chain, 0)? else {
                return Ok(jca::FAILED);
            };
            let peer = peer
                .as_ref()
                .map(|peer| string(&mut caller, peer))
                .transpose()?;
            let sni = match names {
                Some(names) => requested_hostname(&mut caller, &names)?,
                None => None,
            };
            let matched = tls::verification::matches_endpoint(&leaf, peer.as_deref(), sni);
            Ok(if matched { jca::OK } else { jca::FAILED })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateSerial.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            #[cfg(any(windows, target_os = "macos"))]
            if let Some(cert) = certificate_fields(&caller, &handle)? {
                let serial = num_bigint::BigInt::from_signed_bytes_be(cert.serial);
                return ExternRef::new(&mut caller, serial);
            }
            let serial = decoded_certificate(&caller, &handle)?
                .serial_number()
                .to_bn()?;
            ExternRef::new(&mut caller, crate::runtime_cli::archive::crypto::java_integer(&serial))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CrlEncode.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let bytes = object::<Arc<X509Crl>, _>(&caller, &handle)?.to_der()?;
            bytes_array(&mut caller, &template, &bytes)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CrlRevoked.name(),
        |caller: Caller<'_, T>, crl: Handle, certificate: Handle| {
            let crl = object::<Arc<X509Crl>, _>(&caller, &crl)?;
            let cert = decoded_certificate(&caller, &certificate)?;
            Ok(i32::from(matches!(
                crl.get_by_cert(&cert),
                CrlStatus::Revoked(_)
            )))
        },
    )?;
    cert_path::link(linker)?;
    cert_details::link(linker)?;
    crl::link(linker)?;
    cert_algorithm::link(linker)?;
    anchor::link(linker)?;
    validator::link(linker, runtime)?;
    path_builder::link(linker, runtime)?;
    cert_verify::link(linker)?;
    principal::link(linker)?;
    keys::link(linker)
}

/// A parsed certificate carries no trust decision. Keep one DER encoding
/// for the guest and materialize a library object only when needed.
#[cfg(any(windows, target_os = "macos"))]
pub(super) struct CertificateDer(pub(super) Arc<[u8]>);

#[cfg(any(windows, target_os = "macos"))]
impl CertificateDer {
    pub(super) fn accepts(bytes: &[u8]) -> bool {
        unjw_crypto::certificate::Certificate::parse(bytes)
            .and_then(|cert| cert.java_version()).is_some()
            && unjw_net::accepts_certificate_der(bytes)
    }

    fn parse(bytes: &[u8]) -> Option<Self> {
        Self::accepts(bytes).then(|| Self(bytes.into()))
    }
}

#[cfg(any(windows, target_os = "macos"))]
type Encoding = Arc<[u8]>;
#[cfg(not(any(windows, target_os = "macos")))]
type Encoding = Vec<u8>;

#[cfg(any(windows, target_os = "macos"))]
pub(super) fn certificate_fields<'a, T>(
    caller: &'a Caller<'_, T>, handle: &Handle,
) -> Result<Option<unjw_crypto::certificate::Certificate<'a>>> {
    Ok(crate::runtime_cli::archive::host_ref_opt::<CertificateDer, _>(caller, handle)?
        .and_then(|cert| unjw_crypto::certificate::Certificate::parse(&cert.0)))
}

pub(super) fn encoded_certificate<T>(
    caller: &Caller<'_, T>, handle: &Handle,
) -> Result<Encoding> {
    optional_encoding(caller, handle)?.context("expected a Java certificate")
}

fn optional_encoding<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Option<Encoding>> {
    use crate::runtime_cli::archive::host_ref_opt;
    #[cfg(any(windows, target_os = "macos"))]
    if let Some(der) = host_ref_opt::<CertificateDer, _>(caller, handle)? {
        return Ok(Some(der.0.clone()));
    }
    Ok(host_ref_opt::<X509, _>(caller, handle)?
        .map(|cert| cert.to_der().map(Encoding::from)).transpose()?)
}

fn optional_certificate<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Option<X509>> {
    use crate::runtime_cli::archive::host_ref_opt;
    #[cfg(any(windows, target_os = "macos"))]
    if let Some(der) = host_ref_opt::<CertificateDer, _>(caller, handle)? {
        return Ok(Some(X509::from_der(&der.0)?));
    }
    Ok(host_ref_opt::<X509, _>(caller, handle)?.cloned())
}

pub(super) fn decoded_certificate<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<X509> {
    optional_certificate(caller, handle)?.context("expected a Java certificate")
}

/// Convert verified DER chains only when an application asks for Java objects.
pub(in crate::runtime_cli) fn der_certificate_array<T>(
    caller: &mut Caller<'_, T>,
    array: &GuestArray,
    template: &Rooted<StructRef>,
    certificates: &[Arc<[u8]>],
) -> Result<GuestArray> {
    #[cfg(any(windows, target_os = "macos"))]
    let values = certificates.iter().cloned().map(CertificateDer).collect();
    #[cfg(not(any(windows, target_os = "macos")))]
    let values = certificates.iter().map(|der| X509::from_der(der.as_ref()))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    certificate_array(caller, array, template, values)
}

pub(in crate::runtime_cli) fn certificate_array<T, Cert: Send + Sync + 'static>(
    caller: &mut Caller<'_, T>,
    array: &GuestArray,
    template: &Rooted<StructRef>,
    certificates: Vec<Cert>,
) -> Result<GuestArray> {
    let array_type = array.ty(&*caller)?;
    let cert_type = template.ty(&*caller)?;
    let array = ArrayRefPre::new(&mut *caller, array_type);
    let cert = PayloadAllocator::new(&mut *caller, cert_type);
    let mut values = Vec::with_capacity(certificates.len());
    for certificate in certificates {
        let certificate = ExternRef::new(&mut *caller, certificate)?;
        let certificate =
            PayloadAllocator::allocate(&mut *caller, &cert, &[Val::ExternRef(Some(certificate.into()))])?;
        values.push(Val::AnyRef(Some(certificate.to_anyref().into())));
    }
    ArrayRef::new_fixed(caller, &array, &values)
}

fn valid_key_chain(chain: &[X509]) -> Result<bool> {
    if chain.is_empty() {
        return Ok(false);
    }
    let mut encoded = BTreeSet::new();
    for cert in chain {
        if !encoded.insert(cert.to_der()?) {
            return Ok(false);
        }
    }
    for pair in chain.windows(2) {
        if !pair[0]
            .issuer_name()
            .try_cmp(pair[1].subject_name())?
            .is_eq()
        {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(not(any(windows, target_os = "macos")))]
use self::certificates as trust_input;

#[cfg(any(windows, target_os = "macos"))]
fn trust_input<T>(caller: &mut Caller<'_, T>, chain: &GuestArray) -> Result<Option<Vec<Vec<u8>>>> {
    let count = chain.len(&*caller)?;
    let mut input = Vec::with_capacity(count as usize);
    for index in 0..count {
        let Some(handle) = certificate_handle(caller, chain, index)? else { return Ok(None) };
        use crate::runtime_cli::archive::host_ref_opt;
        if let Some(der) = host_ref_opt::<CertificateDer, _>(caller, &handle)? {
            input.push(der.0.to_vec());
        } else if let Some(cert) = host_ref_opt::<X509, _>(caller, &handle)? {
            input.push(cert.to_der()?);
        } else {
            return Ok(None);
        }
    }
    Ok(Some(input))
}

pub(super) fn certificates<T>(
    caller: &mut Caller<'_, T>,
    chain: &GuestArray,
) -> Result<Option<Vec<X509>>> {
    let mut certificates = Vec::new();
    for index in 0..chain.len(&*caller)? {
        let Some(certificate) = certificate(caller, chain, index)? else {
            return Ok(None);
        };
        certificates.push(certificate);
    }
    Ok(Some(certificates))
}

fn certificate<T>(
    caller: &mut Caller<'_, T>,
    chain: &GuestArray,
    index: u32,
) -> Result<Option<X509>> {
    let Some(handle) = certificate_handle(caller, chain, index)? else { return Ok(None) };
    optional_certificate(caller, &handle)
}

fn certificate_handle<T>(
    caller: &mut Caller<'_, T>,
    chain: &GuestArray,
    index: u32,
) -> Result<Option<Handle>> {
    let value = chain.get(&mut *caller, index)?;
    let Some(value) = value.anyref().flatten() else {
        return Ok(None);
    };
    let Some(value) = value.rooted_struct(&mut *caller)? else {
        return Ok(None);
    };
    if value.ty(&*caller)?.payload_field(0).is_none() {
        return Ok(None);
    }
    let field = value.payload_field(&mut *caller, 0)?;
    let Some(handle) = field.externref().flatten() else {
        return Ok(None);
    };
    Ok(Some(handle.to_rooted(&mut *caller)?))
}

fn requested_hostname<T>(caller: &mut Caller<'_, T>, names: &GuestArray) -> Result<Option<String>> {
    for index in 0..names.len(&*caller)? {
        let name = names.get(&mut *caller, index)?;
        let Some(name) = name.anyref().flatten() else {
            continue;
        };
        let Some(name) = name.rooted_struct(&mut *caller)? else {
            continue;
        };
        if name.ty(&*caller)?.payload_field(1).is_none()
            || name.payload_field(&mut *caller, 0)?.i32() != Some(0)
        {
            continue;
        }
        let encoded = name.payload_field(&mut *caller, 1)?;
        if let Some(encoded) = encoded.anyref().flatten()
            && let Some(encoded) = encoded.rooted_array(&mut *caller)?
        {
            let bytes = super::session::sni::byte_values(caller, &encoded)?;
            if let Some(host) = std::str::from_utf8(&bytes).ok().and_then(tls::ascii_host) {
                return Ok(Some(host));
            }
        }
    }
    Ok(None)
}
