//! Native PKCS#12 contents. Only materialize a Java key on getKey().
use super::*;
use std::collections::BTreeSet;
use unjw_crypto::{
    pfx::{
        self,
        bags::{self, Bag},
    },
    read_element as field,
};

pub(in crate::runtime_cli::archive::crypto::trust) fn protect(
    key: &PKey<Private>,
    password: Option<&str>,
) -> Result<ProtectedKey, ErrorStack> {
    let clear = Zeroizing::new(key.private_key_to_pkcs8()?);
    protect_pkcs8(&clear, password)
}

pub(in crate::runtime_cli::archive::crypto::trust) fn protect_pkcs8(
    clear: &[u8], password: Option<&str>,
) -> Result<ProtectedKey, ErrorStack> {
    let encrypted = unjw_crypto::pbes2::encrypt(clear, password.unwrap_or_default().as_bytes())
        .ok_or_else(ErrorStack::get)?;
    Ok(ProtectedKey::Shrouded(ProtectedKey::shrouded_bag(
        &encrypted,
    )))
}

type KeyBag = (Option<String>, Option<Vec<u8>>, ProtectedKey, Metadata);
pub(super) fn decode(
    bytes: &[u8],
    password: Option<&str>,
) -> Result<(Vec<CertificateBag>, Vec<KeyBag>), LoadError> {
    let contents = pfx::read(bytes, password).map_err(|e| match e {
        pfx::Error::Format => LoadError::Format,
        pfx::Error::Password => LoadError::Password,
    })?;
    let mut certificates = Vec::new();
    let mut keys = Vec::new();
    for safe in contents {
        let mut pending = vec![(safe.as_slice(), 0usize)];
        while let Some((mut group, index)) = pending.pop() {
            let mut rest = if index == 0 {
                let body = field(&mut group, 0x30).ok_or(LoadError::Format)?;
                if !group.is_empty() {
                    return Err(LoadError::Format);
                }
                body
            } else {
                group
            };
            if rest.is_empty() {
                continue;
            }
            let start = rest;
            let bag = Bag::next(&mut rest).ok_or(LoadError::Format)?;
            let encoded = &start[..start.len() - rest.len()];
            if !rest.is_empty() {
                pending.push((rest, index + 1));
            }
            if bag.kind == 6 {
                pending.push((bag.value, 0));
                continue;
            }
            if !matches!(bag.kind, 1..=3) {
                continue;
            }
            let (alias, mut metadata) = Metadata::parse(bag.attributes)?;
            let local_id = metadata.key_id.clone();
            if bag.kind == 3 {
                let certificate = X509::from_der(bag.certificate().ok_or(LoadError::Format)?)?;
                let metadata = if metadata.is_trusted() {
                    if local_id.is_none() && index == 0 && keys.len() == 1 {
                        metadata.key_id = Some(b"01".to_vec());
                    }
                    Some(metadata)
                } else {
                    None
                };
                certificates.push(CertificateBag {
                    alias,
                    local_id,
                    certificate,
                    metadata,
                });
            } else {
                let value = Zeroizing::new(encoded.to_vec());
                let key = if bag.kind == 1 {
                    ProtectedKey::Plain(value)
                } else {
                    ProtectedKey::Shrouded(value)
                };
                keys.push((alias, local_id, key, metadata));
            }
        }
    }
    Ok((certificates, keys))
}

pub(in crate::runtime_cli::archive::crypto::trust) fn encode(
    entries: &BTreeMap<String, Entry>,
    password: Option<&str>,
) -> Result<Vec<u8>, ErrorStack> {
    let mut keys = Vec::new();
    let mut certs = Vec::new();
    let mut issuers = BTreeSet::new();
    for (name, entry) in entries {
        match &entry.contents {
            EntryContents::Trusted(cert) => {
                let default = Metadata::trusted(name.clone());
                let metadata = entry.bag.as_ref().unwrap_or(&default);
                certs.extend(bags::certificate(
                    &cert.to_der()?,
                    &metadata.attributes_der(metadata.key_id.as_deref())?,
                ));
            }
            EntryContents::Private { key, chain } => {
                let super::super::ProtectedKey::Pkcs12(key) = key else {
                    return Err(ErrorStack::get());
                };
                let converted;
                let data = match key {
                    ProtectedKey::Shrouded(bytes) => bytes,
                    ProtectedKey::Plain(_) => {
                        converted = protect(&key.recover(None)?, password)?;
                        let ProtectedKey::Shrouded(bytes) = &converted else {
                            return Err(ErrorStack::get());
                        };
                        bytes
                    }
                };
                let encrypted = Bag::next(&mut data.as_slice()).ok_or_else(ErrorStack::get)?;
                let default = Metadata::private(name.clone(), entry.created);
                let metadata = entry.bag.as_ref().unwrap_or(&default);
                let id = metadata.key_id.as_deref().or(default.key_id.as_deref());
                keys.extend(bags::encode(
                    2,
                    encrypted.value,
                    &metadata.attributes_der(id)?,
                ));
                if let Some((leaf, chain)) = chain.split_first() {
                    let attrs = Metadata::private(metadata.alias.clone(), entry.created)
                        .attributes_der(id)?;
                    certs.extend(bags::certificate(&leaf.to_der()?, &attrs));
                    for issuer in chain {
                        let der = issuer.to_der()?;
                        if issuers.insert(der.clone()) {
                            certs.extend(bags::certificate(&der, &[]));
                        }
                    }
                }
            }
        }
    }
    pfx::write(&keys, &certs, password).ok_or_else(ErrorStack::get)
}
