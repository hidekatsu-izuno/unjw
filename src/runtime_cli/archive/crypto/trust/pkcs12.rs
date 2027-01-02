//! Java PKCS#12 key recovery and association of keys with certificate chains.

use std::{
    collections::BTreeMap,
    ffi::{CStr, c_char, c_int, c_long},
    ptr,
};

use foreign_types::{ForeignType, ForeignTypeRef, foreign_type};
use openssl::{
    asn1::{Asn1Object, Asn1ObjectRef},
    error::ErrorStack,
    pkcs7::Pkcs7Ref,
    pkcs12::Pkcs12,
    pkey::{PKey, Private},
    stack::{Stack, StackRef, Stackable},
    x509::X509,
};
use openssl_sys as ffi;
use zeroize::Zeroizing;

use super::{Entry, EntryContents, now_millis};

#[cfg(all(unjw_openssl3, not(any(windows, target_os = "macos"))))]
mod legacy;
mod metadata;
#[cfg(any(windows, target_os = "macos"))]
mod native;
#[cfg(not(any(windows, target_os = "macos")))]
mod store;
pub(super) use metadata::Metadata;
#[cfg(any(windows, target_os = "macos"))]
pub(super) use native::{encode, protect, protect_pkcs8};
#[cfg(not(any(windows, target_os = "macos")))]
pub(super) use store::{encode, protect};

#[cfg(not(any(windows, target_os = "macos")))]
pub enum RawBag {}

#[cfg(not(any(windows, target_os = "macos")))]
unsafe extern "C" {
    fn PKCS12_mac_present(file: *const ffi::PKCS12) -> c_int;
    fn PKCS12_verify_mac(file: *mut ffi::PKCS12, pass: *const c_char, len: c_int) -> c_int;
    fn PKCS12_unpack_authsafes(file: *const ffi::PKCS12) -> *mut ffi::OPENSSL_STACK;
    fn PKCS12_unpack_p7data(safe: *mut ffi::PKCS7) -> *mut ffi::OPENSSL_STACK;
    fn PKCS12_unpack_p7encdata(
        safe: *mut ffi::PKCS7,
        pass: *const c_char,
        len: c_int,
    ) -> *mut ffi::OPENSSL_STACK;
    fn PKCS12_SAFEBAG_free(bag: *mut RawBag);
    fn PKCS12_SAFEBAG_get_nid(bag: *const RawBag) -> c_int;
    fn PKCS12_SAFEBAG_get1_cert(bag: *const RawBag) -> *mut ffi::X509;
    fn PKCS12_SAFEBAG_get0_safes(bag: *const RawBag) -> *const ffi::OPENSSL_STACK;
    fn PKCS12_SAFEBAG_get0_attrs(bag: *const RawBag) -> *const ffi::OPENSSL_STACK;
    fn PKCS12_get_friendlyname(bag: *mut RawBag) -> *mut c_char;
    fn PKCS12_SAFEBAG_get0_attr(bag: *const RawBag, nid: c_int) -> *const ffi::ASN1_TYPE;
    fn ASN1_TYPE_get_octetstring(
        value: *const ffi::ASN1_TYPE,
        out: *mut u8,
        length: c_int,
    ) -> c_int;
    fn i2d_PKCS12_SAFEBAG(bag: *const RawBag, out: *mut *mut u8) -> c_int;
    fn d2i_PKCS12_SAFEBAG(bag: *mut *mut RawBag, input: *mut *const u8, len: c_long)
    -> *mut RawBag;
    #[cfg(not(any(windows, target_os = "macos")))]
    fn PKCS12_decrypt_skey(
        bag: *const RawBag,
        pass: *const c_char,
        len: c_int,
    ) -> *mut ffi::PKCS8_PRIV_KEY_INFO;
}

#[cfg(not(any(windows, target_os = "macos")))]
foreign_type! {
    type CType = RawBag;
    fn drop = PKCS12_SAFEBAG_free;
    pub struct Bag;
    pub struct BagRef;
}

#[cfg(not(any(windows, target_os = "macos")))]
impl BagRef {
    fn to_der(&self) -> Result<Vec<u8>, ErrorStack> {
        // SAFETY: The bag is borrowed unchanged for the size query and write.
        metadata::der_output(|output| unsafe { i2d_PKCS12_SAFEBAG(self.as_ptr(), output) })
    }

    fn nid(&self) -> c_int {
        // SAFETY: The borrowed bag remains live for the type query.
        unsafe { PKCS12_SAFEBAG_get_nid(self.as_ptr()) }
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
impl Stackable for Bag {
    type StackType = ffi::OPENSSL_STACK;
}

#[cfg(not(any(windows, target_os = "macos")))]
foreign_type! {
    type CType = ffi::PKCS7;
    fn drop = ffi::PKCS7_free;
    pub struct Safe;
    pub struct SafeRef;
}

#[cfg(not(any(windows, target_os = "macos")))]
impl Stackable for Safe {
    type StackType = ffi::OPENSSL_STACK;
}

pub(super) enum ProtectedKey {
    Plain(Zeroizing<Vec<u8>>),
    Shrouded(Zeroizing<Vec<u8>>),
}

pub(super) fn matches(bytes: &[u8]) -> bool {
    #[cfg(any(windows, target_os = "macos"))]
    { unjw_crypto::pfx::matches(bytes) }
    #[cfg(not(any(windows, target_os = "macos")))]
    { Pkcs12::from_der(bytes).is_ok() }
}

impl ProtectedKey {
    // Preserve the caller's encrypted PKCS#8 bytes inside a shrouded key bag.
    pub(super) fn from_encrypted(mut input: &[u8]) -> Option<Self> {
        use super::cert_path::next_element;
        let encoded = input;
        let (0x30, _info) = next_element(&mut input)? else { return None };
        if !input.is_empty() { return None; }
        #[cfg(any(windows, target_os = "macos"))]
        {
            let mut fields = _info;
            let mut algorithm = unjw_crypto::read_element(&mut fields, 0x30)?;
            unjw_crypto::read_element(&mut algorithm, 6)?;
            unjw_crypto::read_element(&mut fields, 4)?;
            if !fields.is_empty() { return None; }
        }
        let encoded = Self::shrouded_bag(encoded);
        #[cfg(not(any(windows, target_os = "macos")))]
        Self::decode_bag(&encoded).ok()?;
        Some(Self::Shrouded(encoded))
    }

    fn shrouded_bag(encoded: &[u8]) -> Zeroizing<Vec<u8>> {
        use super::cert_path::der;
        // pkcs8ShroudedKeyBag, 1.2.840.113549.1.12.10.1.2
        let mut body = der(6, &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 1, 12, 10, 1, 2]);
        body.extend(der(0xa0, encoded));
        Zeroizing::new(der(0x30, &body))
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn from_bag(bag: &BagRef) -> Result<Self, ErrorStack> {
        let encoded = Zeroizing::new(bag.to_der()?);
        match bag.nid() {
            ffi::NID_keyBag => Ok(Self::Plain(encoded)),
            ffi::NID_pkcs8ShroudedKeyBag => Ok(Self::Shrouded(encoded)),
            _ => Err(ErrorStack::get()),
        }
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn decode_bag(encoded: &[u8]) -> Result<Bag, ErrorStack> {
        let length = c_long::try_from(encoded.len()).map_err(|_| ErrorStack::get())?;
        let mut input = encoded.as_ptr();
        // SAFETY: The checked input length covers exactly the borrowed DER.
        let bag = unsafe { d2i_PKCS12_SAFEBAG(ptr::null_mut(), &mut input, length) };
        if bag.is_null() {
            return Err(ErrorStack::get());
        }
        // SAFETY: The decoder returned a new non-null bag for this owner.
        Ok(unsafe { Bag::from_ptr(bag) })
    }

    pub(super) fn recover(&self, password: Option<&str>) -> Result<PKey<Private>, ErrorStack> {
        let (encoded, encrypted) = match self {
            Self::Plain(encoded) => (encoded, false),
            Self::Shrouded(encoded) => (encoded, true),
        };
        // The explicit bagValue precedes optional bag attributes.
        let mut body = encoded.as_slice();
        let mut body = unjw_crypto::read_element(&mut body, 0x30).ok_or_else(ErrorStack::get)?;
        unjw_crypto::read_element(&mut body, 6).ok_or_else(ErrorStack::get)?;
        let pkcs8 = unjw_crypto::read_element(&mut body, 0xa0).ok_or_else(ErrorStack::get)?;
        if !encrypted {
            return PKey::private_key_from_pkcs8(pkcs8);
        }
        #[cfg(any(windows, target_os = "macos"))]
        {
            let pass = password.unwrap_or_default().as_bytes();
            let clear = unjw_crypto::pbes2::decrypt(pkcs8, pass).ok_or_else(ErrorStack::get)?;
            PKey::private_key_from_pkcs8(&clear)
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        Self::decrypt_bag(encoded, password)
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn decrypt_bag(encoded: &[u8], password: Option<&str>) -> Result<PKey<Private>, ErrorStack> {
        let bag = Self::decode_bag(encoded)?;
        let key = {
            let (pass, len) = Password::new(password.unwrap_or_default())?.parts();
            // SAFETY: The live bag and checked password cover the entire call.
            let mut p8 = unsafe { PKCS12_decrypt_skey(bag.as_ptr(), pass, len) };
            if p8.is_null() && len == 0 {
                // SAFETY: A null password has a zero length.
                p8 = unsafe { PKCS12_decrypt_skey(bag.as_ptr(), ptr::null(), 0) };
                if !p8.is_null() {
                    let _ = ErrorStack::get();
                }
            }
            if p8.is_null() {
                return Err(ErrorStack::get());
            }
            // Decryption returns a new PKCS#8 value, independent from the key we construct.
            // SAFETY: Decryption returned a non-null PKCS#8 value.
            let key = unsafe { ffi::EVP_PKCS82PKEY(p8) };
            // SAFETY: The conversion borrows its input. Release the owned value once.
            unsafe { ffi::PKCS8_PRIV_KEY_INFO_free(p8) };
            key
        };
        if key.is_null() {
            return Err(ErrorStack::get());
        }
        // SAFETY: Conversion produced a new non-null key, now owned by PKey.
        Ok(unsafe { PKey::from_ptr(key) })
    }
}

struct CertificateBag {
    local_id: Option<Vec<u8>>,
    alias: Option<String>,
    certificate: X509,
    metadata: Option<Metadata>,
}

#[derive(Debug)]
pub(super) enum LoadError {
    Password,
    Format,
}

impl From<ErrorStack> for LoadError {
    fn from(_: ErrorStack) -> Self {
        Self::Format
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn read_bags(bytes: &[u8], password: Option<&str>) -> Result<Vec<Stack<Bag>>, LoadError> {
    let file = Pkcs12::from_der(bytes)?;
    let mut password = password.map(Password::new).transpose()?;
    if let Some(candidate) = password
        // SAFETY: The parsed file is live throughout the query.
        && unsafe { PKCS12_mac_present(file.as_ptr()) } != 0
        && !candidate.verifies(&file)
    {
        // OpenSSL distinguishes an empty password from a historically null password.
        let _ = ErrorStack::get();
        if !candidate.value.is_some_and(str::is_empty) || !Password::NULL.verifies(&file) {
            let _ = ErrorStack::get();
            return Err(LoadError::Password);
        }
        password = Some(Password::NULL);
    }

    // Each unpack function transfers ownership of the stack and its elements.
    // SAFETY: The parsed file is borrowed only while unpacking.
    let safes = unsafe { PKCS12_unpack_authsafes(file.as_ptr()) };
    if safes.is_null() {
        return Err(ErrorStack::get().into());
    }
    // SAFETY: Take the non-null stack and its owned PKCS7 entries once.
    let safes = unsafe { Stack::<Safe>::from_ptr(safes) };
    let mut groups = Vec::new();
    for safe in &safes {
        // The Pkcs7Ref borrows the safe for the duration of the iteration.
        // SAFETY: SafeRef borrows exactly one PKCS7 from the live stack.
        let kind = unsafe { Pkcs7Ref::from_ptr(safe.as_ptr()) }
            .type_()
            .map(|oid| oid.nid().as_raw());
        let bags = match (kind, password) {
            // SAFETY: Only the data variant is passed to the data unpacker.
            (Some(ffi::NID_pkcs7_data), _) => unsafe { PKCS12_unpack_p7data(safe.as_ptr()) },
            (Some(ffi::NID_pkcs7_encrypted), Some(pass)) => encrypted_bags(safe, pass),
            // A null Java password leaves encrypted certificate bags unread.
            (Some(ffi::NID_pkcs7_encrypted), None) => continue,
            _ => return Err(ErrorStack::get().into()),
        };
        if bags.is_null() {
            return Err(ErrorStack::get().into());
        }
        // SAFETY: Both unpackers transfer an owned stack of bags on success.
        let bags = unsafe { Stack::<Bag>::from_ptr(bags) };
        groups.push(bags);
    }
    Ok(groups)
}

pub(super) fn entries(
    bytes: &[u8],
    password: Option<&str>,
) -> Result<BTreeMap<String, Entry>, LoadError> {
    #[cfg(any(windows, target_os = "macos"))]
    let (certificates, keys) = native::decode(bytes, password)?;
    #[cfg(not(any(windows, target_os = "macos")))]
    let (certificates, keys) = {
        let trusted = Asn1Object::from_str("2.16.840.1.113894.746875.1.1")?;
        let mut certificates = Vec::new();
        let mut keys = Vec::new();
        for bags in read_bags(bytes, password)? {
            let mut pending: Vec<_> = bags.iter().enumerate().rev().collect();
            while let Some((index, bag)) = pending.pop() {
                match bag.nid() {
                    ffi::NID_certBag => {
                        // SAFETY: The matched certBag remains live during extraction.
                        let pointer = unsafe { PKCS12_SAFEBAG_get1_cert(bag.as_ptr()) };
                        if pointer.is_null() {
                            return Err(ErrorStack::get().into());
                        }
                        // SAFETY: The checked get1 pointer transfers one certificate reference.
                        let certificate = unsafe { X509::from_ptr(pointer) };
                        let alias = alias(bag);
                        let local_id = local_key_id(bag);
                        let metadata = if metadata::trusted_certificate(bag, trusted.as_slice()) {
                            let id = local_id.clone().or_else(|| {
                                (index == 0 && keys.len() == 1).then(|| b"01".to_vec())
                            });
                            Some(Metadata::from_bag(
                                bag,
                                alias.clone().unwrap_or_default(),
                                id,
                            )?)
                        } else {
                            None
                        };
                        certificates.push(CertificateBag {
                            local_id,
                            alias,
                            certificate,
                            metadata,
                        });
                    }
                    ffi::NID_keyBag | ffi::NID_pkcs8ShroudedKeyBag => {
                        let alias = alias(bag);
                        let local_id = local_key_id(bag);
                        let metadata = Metadata::from_bag(
                            bag,
                            alias.clone().unwrap_or_default(),
                            local_id.clone(),
                        )?;
                        keys.push((alias, local_id, ProtectedKey::from_bag(bag)?, metadata));
                    }
                    ffi::NID_safeContentsBag => {
                        // SAFETY: The safeContentsBag tag selects the nested stack.
                        let nested = unsafe { PKCS12_SAFEBAG_get0_safes(bag.as_ptr()) };
                        if !nested.is_null() {
                            // Nested bags borrow their parent and are kept alive by the owned outer stack.
                            pending.extend(
                                // SAFETY: The parent stack outlives every pending borrowed bag.
                                unsafe { StackRef::<Bag>::from_ptr(nested.cast_mut()) }
                                    .iter()
                                    .enumerate()
                                    .rev(),
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
        (certificates, keys)
    };
    let mut entries = BTreeMap::new();
    let mut unnamed = 0;
    let mut entry_name = |alias: Option<String>| {
        alias.map(|name| name.to_lowercase()).unwrap_or_else(|| {
            unnamed += 1;
            unnamed.to_string()
        })
    };
    for certificate in &certificates {
        let Some(mut metadata) = certificate.metadata.clone() else {
            continue;
        };
        let name = entry_name(certificate.alias.clone());
        if certificate.alias.is_none() {
            metadata.alias.clone_from(&name);
        }
        entries.insert(
            name,
            Entry {
                created: now_millis(),
                contents: EntryContents::Trusted(certificate.certificate.clone()),
                bag: Some(metadata),
            },
        );
    }
    let single_anonymous_key = keys.len() == 1;
    for (alias, id, key, mut metadata) in keys {
        let alias_matches = |bag: &CertificateBag| {
            alias
                .as_deref()
                .zip(bag.alias.as_deref())
                .is_some_and(|(key, cert)| key.to_lowercase() == cert.to_lowercase())
        };
        let id_matches = |bag: &CertificateBag| id.is_some() && id == bag.local_id;
        let leaf = certificates
            .iter()
            .find(|bag| id_matches(bag) && alias_matches(bag))
            .or_else(|| certificates.iter().rfind(|bag| id_matches(bag)))
            .or_else(|| certificates.iter().rfind(|bag| alias_matches(bag)))
            .or_else(|| {
                (single_anonymous_key && certificates.len() == 1).then(|| &certificates[0])
            });
        let chain = leaf.map_or_else(Vec::new, |leaf| certificate_chain(leaf, &certificates));
        let key = super::ProtectedKey::Pkcs12(key);
        let created = id
            .as_deref()
            .and_then(creation_date)
            .unwrap_or_else(now_millis);
        let contents = EntryContents::Private { key, chain };
        let anonymous = alias.is_none();
        let name = entry_name(alias);
        if anonymous {
            metadata.alias.clone_from(&name);
        }
        if single_anonymous_key && metadata.key_id.is_none() {
            metadata.key_id = Some(b"01".to_vec());
        }
        entries.insert(
            name,
            Entry {
                created,
                contents,
                bag: Some(metadata),
            },
        );
    }
    Ok(entries)
}

fn creation_date(local_key_id: &[u8]) -> Option<i64> {
    let text = std::str::from_utf8(local_key_id.strip_prefix(b"Time ")?).ok()?;
    text.parse().ok()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn encrypted_bags(safe: &SafeRef, password: Password<'_>) -> *mut ffi::OPENSSL_STACK {
    let (pass, len) = password.parts();
    // SAFETY: The caller matched encrypted data and the password borrow covers len.
    let bags = unsafe { PKCS12_unpack_p7encdata(safe.as_ptr(), pass, len) };
    #[cfg(unjw_openssl3)]
    if bags.is_null()
        && let Some(legacy) = legacy::unpack_rc2(safe, password)
    {
        return legacy;
    }
    bags
}

// Keep the source borrow through the FFI call, including the NULL vs empty
// distinction. The outer Option<Password> means verification was not requested.
#[derive(Clone, Copy)]
#[cfg(not(any(windows, target_os = "macos")))]
struct Password<'a> {
    value: Option<&'a str>,
    length: c_int,
}

#[cfg(not(any(windows, target_os = "macos")))]
impl<'a> Password<'a> {
    const NULL: Self = Self {
        value: None,
        length: 0,
    };

    fn new(value: &'a str) -> Result<Self, ErrorStack> {
        let length = c_int::try_from(value.len()).map_err(|_| ErrorStack::get())?;
        Ok(Self {
            value: Some(value),
            length,
        })
    }

    fn parts(self) -> (*const c_char, c_int) {
        let pointer = match self.value {
            None => ptr::null(),
            Some("") => c"".as_ptr(),
            Some(value) => value.as_ptr().cast(),
        };
        (pointer, self.length)
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn verifies(self, file: &Pkcs12) -> bool {
        let (pass, len) = self.parts();
        // SAFETY: file and the length-checked UTF-8 borrow remain live.
        unsafe { PKCS12_verify_mac(file.as_ptr(), pass, len) == 1 }
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn local_key_id(bag: &BagRef) -> Option<Vec<u8>> {
    // SAFETY: The local ID attribute is borrowed from the live bag.
    let attribute = unsafe { PKCS12_SAFEBAG_get0_attr(bag.as_ptr(), ffi::NID_localKeyID) };
    if attribute.is_null() {
        return None;
    }
    // SAFETY: A null output with zero capacity queries the required length.
    let len = unsafe { ASN1_TYPE_get_octetstring(attribute, ptr::null_mut(), 0) };
    if len <= 0 {
        return None;
    }
    let mut id = vec![0; len as usize];
    // SAFETY: The output has exactly the requested writable length.
    (unsafe { ASN1_TYPE_get_octetstring(attribute, id.as_mut_ptr(), len) } == len).then_some(id)
}

fn certificate_chain(leaf: &CertificateBag, certificates: &[CertificateBag]) -> Vec<X509> {
    let mut chain = vec![leaf.certificate.clone()];
    while let Some(child) = chain.last() {
        if child
            .subject_name()
            .try_cmp(child.issuer_name())
            .is_ok_and(|ord| ord.is_eq())
        {
            break;
        }
        let issuer = certificates
            .iter()
            .map(|bag| &bag.certificate)
            .find(|candidate| {
                !chain.contains(candidate)
                    && child
                        .issuer_name()
                        .try_cmp(candidate.subject_name())
                        .is_ok_and(|ord| ord.is_eq())
                    && candidate
                        .public_key()
                        .is_ok_and(|key| super::cert_verify::verify(child, &key).unwrap_or(false))
            });
        match issuer {
            Some(issuer) => chain.push(issuer.clone()),
            None => break,
        }
    }
    chain
}

#[cfg(not(any(windows, target_os = "macos")))]
fn alias(bag: &BagRef) -> Option<String> {
    // SAFETY: This call borrows a live bag and returns an owned string.
    let pointer = unsafe { PKCS12_get_friendlyname(bag.as_ptr()) };
    if pointer.is_null() {
        return None;
    }
    // SAFETY: The non-null, owned friendly name is terminated and allocated
    // by OpenSSL. Its guard frees the original even during conversion failure.
    let name = unsafe { openssl::string::OpensslString::from_ptr(pointer) };
    // SAFETY: Borrow the terminated bytes only while the OpenSSL guard lives.
    Some(
        unsafe { CStr::from_ptr(name.as_ptr()) }
            .to_string_lossy()
            .into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime_cli::tls::test_contexts;

    #[test]
    fn plain_key_bag_recovery_ignores_attributes_and_store_password() {
        use super::super::cert_path::der;
        let (_, server) = test_contexts();
        let key = server.private_key().unwrap();
        let pkcs8 = Zeroizing::new(key.private_key_to_pkcs8().unwrap());
        let mut body = Zeroizing::new(der(
            6,
            &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 1, 12, 10, 1, 1],
        ));
        body.extend(Zeroizing::new(der(0xa0, &pkcs8)).iter().copied());
        body.extend(der(
            0x31,
            &Metadata::private("alias".into(), 42)
                .attributes_der(None)
                .unwrap(),
        ));
        let encoded = Zeroizing::new(der(0x30, &body));
        #[cfg(not(any(windows, target_os = "macos")))]
        let stored = ProtectedKey::from_bag(&ProtectedKey::decode_bag(&encoded).unwrap()).unwrap();
        #[cfg(any(windows, target_os = "macos"))]
        let stored = ProtectedKey::Plain(encoded);
        assert!(matches!(stored, ProtectedKey::Plain(_)));
        assert!(stored.recover(Some("unused")).unwrap().public_eq(key));
        assert!(stored.recover(None).unwrap().public_eq(key));
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn password_bytes_distinguish_absent_empty_and_embedded_nul() {
        assert_eq!(Password::NULL.parts(), (ptr::null(), 0));
        let (empty, length) = Password::new("").unwrap().parts();
        assert!(!empty.is_null());
        assert_eq!(length, 0);
        let text = "a\0日";
        let (pointer, length) = Password::new(text).unwrap().parts();
        assert_eq!(pointer, text.as_ptr().cast());
        assert_eq!(length, 5);
    }

    #[test]
    fn tls_keystore_checks_mac_and_does_not_trust_unmarked_certificate_bags() {
        let (_, server) = test_contexts();
        let mut certificates_without_trust = Stack::new().unwrap();
        certificates_without_trust
            .push(server.certificate().unwrap().to_owned())
            .unwrap();
        let archive = Pkcs12::builder()
            .ca(certificates_without_trust)
            .build2("test-password")
            .unwrap()
            .to_der()
            .unwrap();

        assert!(entries(&archive, Some("wrong-password")).is_err());
        assert!(entries(&archive, Some("test-password")).unwrap().is_empty());
    }
}
