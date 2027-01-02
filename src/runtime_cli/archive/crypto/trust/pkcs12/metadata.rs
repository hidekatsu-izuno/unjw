//! Preserve PKCS #12 bag attributes independently of key/certificate storage.

use super::*;
use crate::runtime_cli::archive::crypto::trust::{
    cert_algorithm::oid_string,
    cert_path::{der, next_element},
    pkcs12_attribute, principal,
};

const FRIENDLY_NAME: &str = "1.2.840.113549.1.9.20";
const KEY_ID: &str = "1.2.840.113549.1.9.21";
const TRUSTED_USAGE: &str = "2.16.840.1.113894.746875.1.1";
const ANY_USAGE: &str = "2.5.29.37.0";

#[derive(Clone)]
pub(in crate::runtime_cli::archive::crypto::trust) struct Metadata {
    pub(super) alias: String,
    pub(super) key_id: Option<Vec<u8>>,
    usage: Option<(String, Vec<u8>)>,
    extra: Vec<Vec<u8>>,
}

impl Metadata {
    pub(in crate::runtime_cli::archive::crypto::trust) fn trusted(alias: String) -> Self {
        // The Java getter represents the trusted usage as text, while the bag stores an OID.
        let oid = der(0x06, &[0x55, 0x1d, 0x25, 0x00]);
        let usage = Some((ANY_USAGE.to_owned(), der(0x31, &oid)));
        Self {
            alias,
            key_id: None,
            usage,
            extra: Vec::new(),
        }
    }

    pub(in crate::runtime_cli::archive::crypto::trust) fn private(
        alias: String,
        created: i64,
    ) -> Self {
        Self {
            alias,
            key_id: Some(format!("Time {created}").into_bytes()),
            usage: None,
            extra: Vec::new(),
        }
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    pub(super) fn from_bag(
        bag: &BagRef,
        alias: String,
        key_id: Option<Vec<u8>>,
    ) -> Result<Self, ErrorStack> {
        let mut metadata = Self {
            alias,
            key_id,
            usage: None,
            extra: Vec::new(),
        };
        for attribute in attributes(bag) {
            let attribute = attribute.ok_or_else(ErrorStack::get)?;
            let (name, identifier, set) = attribute_fields(attribute)?;
            match name.as_str() {
                FRIENDLY_NAME | KEY_ID => {}
                TRUSTED_USAGE => metadata.usage = Some((usage_names(&set)?, set)),
                _ => metadata.extra.push(der(0x30, &[identifier, set].concat())),
            }
        }
        Ok(metadata)
    }

    pub(in crate::runtime_cli::archive::crypto::trust) fn visible(&self) -> Vec<Vec<u8>> {
        let mut values = self.extra.clone();
        values.extend(pkcs12_attribute::encode(FRIENDLY_NAME, &self.alias));
        if let Some(key) = self.key_id.as_deref() {
            values.extend(pkcs12_attribute::encode(
                KEY_ID,
                &pkcs12_attribute::hex_string(key),
            ));
        }
        if let Some((usage, _)) = self.usage.as_ref() {
            values.extend(pkcs12_attribute::encode(TRUSTED_USAGE, usage));
        }
        values
    }

    pub(super) fn attributes_der(&self, key_id: Option<&[u8]>) -> Result<Vec<u8>, ErrorStack> {
        let mut attrs = Vec::new();
        let name: Vec<u8> = self
            .alias
            .encode_utf16()
            .flat_map(u16::to_be_bytes)
            .collect();
        attrs.extend(attribute_der(FRIENDLY_NAME, &der(0x31, &der(0x1e, &name)))?);
        if let Some(key_id) = key_id {
            attrs.extend(attribute_der(KEY_ID, &der(0x31, &der(0x04, key_id)))?);
        }
        if let Some((_, set)) = &self.usage {
            attrs.extend(attribute_der(TRUSTED_USAGE, set)?);
        }
        for attribute in &self.extra {
            attrs.extend_from_slice(attribute);
        }
        Ok(attrs)
    }
}

fn attribute_der(name: &str, set: &[u8]) -> Result<Vec<u8>, ErrorStack> {
    let oid = pkcs12_attribute::oid_bytes(name).ok_or_else(ErrorStack::get)?;
    let mut attribute = der(0x06, &oid);
    attribute.extend_from_slice(set);
    Ok(der(0x30, &attribute))
}

// Both fields borrow the same bag. Do not serialize a complete attribute
// just to discover its OID: encoding its SET would also sort its members.
#[cfg(not(any(windows, target_os = "macos")))]
struct Attribute<'a> {
    oid: &'a [u8],
    raw: *mut ffi::X509_ATTRIBUTE,
}

#[cfg(not(any(windows, target_os = "macos")))]
fn attributes(bag: &BagRef) -> impl Iterator<Item = Option<Attribute<'_>>> {
    // SAFETY: The immutable bag owns its optional attribute stack.
    let (attrs, count) = unsafe {
        let attrs = PKCS12_SAFEBAG_get0_attrs(bag.as_ptr());
        let count = if attrs.is_null() {
            0
        } else {
            ffi::OPENSSL_sk_num(attrs)
        };
        (attrs, count)
    };
    (0..count).map(move |index| {
        // SAFETY: Each index is below the unchanged stack length. The OID
        // and its attribute are borrowed only while the bag is alive.
        unsafe {
            let raw = ffi::OPENSSL_sk_value(attrs, index).cast::<ffi::X509_ATTRIBUTE>();
            if raw.is_null() {
                return None;
            }
            let object = ffi::X509_ATTRIBUTE_get0_object(raw);
            if object.is_null() {
                return None;
            }
            let oid = principal::object_bytes(Asn1ObjectRef::from_ptr(object))?;
            Some(Attribute { oid, raw })
        }
    })
}

#[cfg(not(any(windows, target_os = "macos")))]
pub(super) fn trusted_certificate(bag: &BagRef, trusted: &[u8]) -> bool {
    attributes(bag).flatten().any(|a| a.oid == trusted)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn attribute_fields(
    Attribute {
        oid,
        raw: attribute,
    }: Attribute<'_>,
) -> Result<(String, Vec<u8>, Vec<u8>), ErrorStack> {
    let name = oid_string(oid).map_err(|_| ErrorStack::get())?;
    if matches!(name.as_str(), FRIENDLY_NAME | KEY_ID) {
        return Ok((name, Vec::new(), Vec::new()));
    }
    let mut members = Vec::new();
    // Serializing the whole OpenSSL attribute sorts the SET, while Java exposes the
    // member order from the input bag.
    // SAFETY: The checked attribute is owned by the live bag.
    for index in 0..unsafe { ffi::X509_ATTRIBUTE_count(attribute) } {
        // SAFETY: The index is in range and the attribute has not changed.
        let member = unsafe { ffi::X509_ATTRIBUTE_get0_type(attribute, index) };
        if member.is_null() {
            return Err(ErrorStack::get());
        }
        // SAFETY: The member is non-null and remains live during both DER calls.
        members.extend(der_output(|output| unsafe {
            ffi::i2d_ASN1_TYPE(member, output)
        })?);
    }
    Ok((name, der(0x06, oid), der(0x31, &members)))
}

fn usage_names(encoded: &[u8]) -> Result<String, ErrorStack> {
    let mut set = next_element(&mut &*encoded).ok_or_else(ErrorStack::get)?.1;
    let mut usages = Vec::new();
    while !set.is_empty() {
        let (0x06, oid) = next_element(&mut set).ok_or_else(ErrorStack::get)? else {
            return Err(ErrorStack::get());
        };
        usages.push(oid_string(oid).map_err(|_| ErrorStack::get())?);
    }
    if usages.len() == 1 {
        return Ok(usages.remove(0));
    }
    Ok(format!("[{}]", usages.join(", ")))
}

#[cfg(not(any(windows, target_os = "macos")))]
pub(super) fn der_output(encode: impl Fn(*mut *mut u8) -> c_int) -> Result<Vec<u8>, ErrorStack> {
    let length = encode(ptr::null_mut());
    if length <= 0 {
        return Err(ErrorStack::get());
    }
    let mut bytes = Zeroizing::new(vec![0; length as usize]);
    let mut output = bytes.as_mut_ptr();
    if encode(&mut output) != length {
        return Err(ErrorStack::get());
    }
    Ok(std::mem::take(&mut *bytes))
}

#[cfg(any(windows, target_os = "macos"))]
impl Metadata {
    pub(super) fn parse(mut attrs: &[u8]) -> Result<(Option<String>, Self), ErrorStack> {
        use unjw_crypto::read_element as field;
        let mut alias = None;
        let mut result = Self {
            alias: String::new(),
            key_id: None,
            usage: None,
            extra: Vec::new(),
        };
        while !attrs.is_empty() {
            let mut attr = field(&mut attrs, 0x30).ok_or_else(ErrorStack::get)?;
            let oid = field(&mut attr, 6).ok_or_else(ErrorStack::get)?;
            let name = super::super::cert_algorithm::checked_oid(oid, oid.len())
                .ok_or_else(ErrorStack::get)?;
            let encoded = attr;
            let mut values = field(&mut attr, 0x31).ok_or_else(ErrorStack::get)?;
            if !attr.is_empty() || values.is_empty() {
                return Err(ErrorStack::get());
            }
            match name.as_str() {
                FRIENDLY_NAME if alias.is_none() => {
                    let bytes = field(&mut values, 0x1e).ok_or_else(ErrorStack::get)?;
                    if !values.is_empty() || bytes.len() % 2 != 0 {
                        return Err(ErrorStack::get());
                    }
                    let units = bytes
                        .chunks_exact(2)
                        .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
                        .collect::<Vec<_>>();
                    result.alias = String::from_utf16(&units).map_err(|_| ErrorStack::get())?;
                    alias = Some(result.alias.clone());
                }
                KEY_ID if result.key_id.is_none() => {
                    result.key_id =
                        Some(field(&mut values, 4).ok_or_else(ErrorStack::get)?.to_vec());
                    if !values.is_empty() {
                        return Err(ErrorStack::get());
                    }
                }
                TRUSTED_USAGE if result.usage.is_none() => {
                    result.usage = Some((usage_names(encoded)?, encoded.to_vec()));
                }
                FRIENDLY_NAME | KEY_ID | TRUSTED_USAGE => return Err(ErrorStack::get()),
                _ => result.extra.push(attribute_der(&name, encoded)?),
            }
        }
        Ok((alias, result))
    }

    pub(super) fn is_trusted(&self) -> bool {
        self.usage.is_some()
    }
}
