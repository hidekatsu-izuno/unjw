//! OpenSSL PKCS#12 writing with a safe bag for each Java keystore entry.

use std::collections::BTreeSet;

#[cfg(not(any(windows, target_os = "macos")))]
use openssl::hash::MessageDigest;

use super::*;
use crate::runtime_cli::archive::crypto::trust::cert_path::{der, next_element};

#[cfg(not(any(windows, target_os = "macos")))]
const ITERATIONS: c_int = 10_000;
const TRUSTED_KEY_USAGE: &CStr = c"2.16.840.1.113894.746875.1.1";

unsafe extern "C" {
    fn PKCS12_SAFEBAG_create_cert(certificate: *mut ffi::X509) -> *mut RawBag;
    #[cfg(not(any(windows, target_os = "macos")))]
    fn PKCS12_SAFEBAG_create_pkcs8_encrypt(
        cipher: c_int,
        password: *const c_char,
        password_len: c_int,
        salt: *mut u8,
        salt_len: c_int,
        iterations: c_int,
        key: *mut ffi::PKCS8_PRIV_KEY_INFO,
    ) -> *mut RawBag;
    fn PKCS12_add_localkeyid(bag: *mut RawBag, id: *const u8, length: c_int) -> c_int;
    fn PKCS12_add_friendlyname_utf8(bag: *mut RawBag, name: *const c_char, length: c_int) -> c_int;
    fn PKCS12_add1_attr_by_txt(
        bag: *mut RawBag,
        oid: *const c_char,
        kind: c_int,
        value: *const u8,
        length: c_int,
    ) -> c_int;
    fn PKCS12_pack_p7data(bags: *mut ffi::OPENSSL_STACK) -> *mut ffi::PKCS7;
    fn PKCS12_pack_p7encdata(
        cipher: c_int,
        password: *const c_char,
        password_len: c_int,
        salt: *mut u8,
        salt_len: c_int,
        iterations: c_int,
        bags: *mut ffi::OPENSSL_STACK,
    ) -> *mut ffi::PKCS7;
    fn PKCS12_add_safes(safes: *mut ffi::OPENSSL_STACK, kind: c_int) -> *mut ffi::PKCS12;
    fn PKCS12_pbe_crypt(
        algorithm: *const ffi::X509_ALGOR,
        password: *const c_char,
        password_len: c_int,
        input: *const u8,
        input_len: c_int,
        output: *mut *mut u8,
        output_len: *mut c_int,
        encrypt: c_int,
    ) -> *mut u8;
}

pub(in crate::runtime_cli::archive::crypto::trust) fn protect(
    key: &PKey<Private>,
    password: Option<&str>,
) -> Result<ProtectedKey, ErrorStack> {
    let bag = encrypted_key(key, password.unwrap_or_default())?;
    ProtectedKey::from_bag(&bag)
}

pub(in crate::runtime_cli::archive::crypto::trust) fn encode(
    entries: &BTreeMap<String, Entry>,
    password: Option<&str>,
) -> Result<Vec<u8>, ErrorStack> {
    let mut key_bags = Vec::new();
    let mut cert_bags = Vec::new();
    let mut issuer_certs = BTreeSet::new();
    for (name, entry) in entries {
        match &entry.contents {
            EntryContents::Trusted(cert) => {
                let bag = certificate(cert)?;
                let encoded = if let Some(metadata) = &entry.bag {
                    ordered_bag(&bag, metadata, metadata.key_id.as_deref())?
                } else {
                    friendly_name(&bag, name)?;
                    trusted(&bag)?;
                    bag.to_der()?
                };
                cert_bags.extend(encoded);
            }
            EntryContents::Private { key, chain } => {
                let super::super::ProtectedKey::Pkcs12(key) = key else {
                    return Err(ErrorStack::get());
                };
                let bag = match key {
                    ProtectedKey::Plain(_) => {
                        encrypted_key(&key.recover(None)?, password.unwrap_or_default())?
                    }
                    ProtectedKey::Shrouded(encoded) => ProtectedKey::decode_bag(encoded)?,
                };
                let local_id = local_key_id(&bag);
                let missing_id = local_id.is_none();
                let id = if let Some(existing) = local_id {
                    existing
                } else {
                    let id = entry
                        .bag
                        .as_ref()
                        .and_then(|metadata| metadata.key_id.clone())
                        .unwrap_or_else(|| format!("Time {}", entry.created).into_bytes());
                    id
                };
                let encoded = if let Some(metadata) = &entry.bag {
                    ordered_bag(&bag, metadata, Some(&id))?
                } else {
                    if alias(&bag).is_none() {
                        friendly_name(&bag, name)?;
                    }
                    if missing_id {
                        key_id(&bag, &id)?;
                    }
                    bag.to_der()?
                };
                if let Some((leaf, chain)) = chain.split_first() {
                    let leaf_bag = certificate(leaf)?;
                    friendly_name(
                        &leaf_bag,
                        entry.bag.as_ref().map_or(name.as_str(), |bag| &bag.alias),
                    )?;
                    key_id(&leaf_bag, &id)?;
                    cert_bags.extend(leaf_bag.to_der()?);
                    for cert in chain {
                        if issuer_certs.insert(cert.to_der()?) {
                            let issuer = certificate(cert)?;
                            cert_bags.extend(issuer.to_der()?);
                        }
                    }
                }
                key_bags.extend(encoded);
            }
        }
    }

    #[cfg(any(windows, target_os = "macos"))]
    return unjw_crypto::pfx::write(&key_bags, &cert_bags, password).ok_or_else(ErrorStack::get);
    #[cfg(not(any(windows, target_os = "macos")))]
    encode_safes(key_bags, cert_bags, password)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn encode_safes(
    key_bags: Vec<u8>,
    cert_bags: Vec<u8>,
    password: Option<&str>,
) -> Result<Vec<u8>, ErrorStack> {
    let pass = password.map(Password::new).transpose()?;
    let mut safes = Stack::<Safe>::new()?;
    if !key_bags.is_empty() {
        safes.push(data_safe(&key_bags, None)?)?;
    }
    safes.push(data_safe(&cert_bags, pass)?)?;

    // OpenSSL copies the serialized safe contents into its PKCS12 object.
    // SAFETY: The input stack stays live while its entries are copied.
    let pointer = unsafe { PKCS12_add_safes(safes.as_ptr(), ffi::NID_pkcs7_data) };
    if pointer.is_null() {
        return Err(ErrorStack::get());
    }
    // SAFETY: The constructor returned a non-null owned file.
    let file = unsafe { Pkcs12::from_ptr(pointer) };
    if let Some(password) = pass {
        let (pass, len) = password.parts();
        // SAFETY: The file is live, password length checked and salt generated internally.
        success(unsafe {
            ffi::PKCS12_set_mac(
                file.as_ptr(),
                pass,
                len,
                ptr::null_mut(),
                0,
                ITERATIONS,
                MessageDigest::sha256().as_ptr(),
            )
        })?;
    }
    file.to_der()
}

fn ordered_bag(
    bag: &BagRef,
    metadata: &Metadata,
    key_id: Option<&[u8]>,
) -> Result<Vec<u8>, ErrorStack> {
    let encoded = bag.to_der()?;
    let (_, body) = next_element(&mut encoded.as_slice()).ok_or_else(ErrorStack::get)?;
    let mut rest = body;
    next_element(&mut rest).ok_or_else(ErrorStack::get)?;
    next_element(&mut rest).ok_or_else(ErrorStack::get)?;
    let mut updated = body[..body.len() - rest.len()].to_vec();
    updated.extend(der(0x31, &metadata.attributes_der(key_id)?));
    Ok(der(0x30, &updated))
}

#[cfg(any(windows, target_os = "macos"))]
fn encrypted_key(key: &PKey<Private>, password: &str) -> Result<Bag, ErrorStack> {
    let clear = Zeroizing::new(key.private_key_to_pkcs8()?);
    let encrypted = unjw_crypto::pbes2::encrypt(&clear, password.as_bytes())
        .ok_or_else(ErrorStack::get)?;
    ProtectedKey::decode_bag(&ProtectedKey::shrouded_bag(&encrypted))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn encrypted_key(key: &PKey<Private>, password: &str) -> Result<Bag, ErrorStack> {
    let (pass, len) = Password::new(password)?.parts();
    // SAFETY: The conversion borrows key and returns independently owned data.
    let pkcs8 = unsafe { ffi::EVP_PKEY2PKCS8(key.as_ptr()) };
    if pkcs8.is_null() {
        return Err(ErrorStack::get());
    }
    // Bag creation encrypts the input and leaves ownership of the PKCS8 structure with us.
    // SAFETY: The password covers len bytes. The bag does not retain pkcs8.
    let bag = unsafe {
        let bag = PKCS12_SAFEBAG_create_pkcs8_encrypt(
            ffi::NID_aes_256_cbc,
            pass,
            len,
            ptr::null_mut(),
            0,
            ITERATIONS,
            pkcs8,
        );
        ffi::PKCS8_PRIV_KEY_INFO_free(pkcs8);
        bag
    };
    owned_bag(bag)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn data_safe(bags: &[u8], password: Option<Password<'_>>) -> Result<Safe, ErrorStack> {
    let empty = Stack::<Bag>::new()?;
    // Let OpenSSL allocate the content object and generate the PBE parameters.
    // SAFETY: The stack and optional password live through the selected pack call.
    let pointer = unsafe {
        match password.map(Password::parts) {
            Some((pass, len)) => PKCS12_pack_p7encdata(
                ffi::NID_aes_256_cbc,
                pass,
                len,
                ptr::null_mut(),
                0,
                ITERATIONS,
                empty.as_ptr(),
            ),
            None => PKCS12_pack_p7data(empty.as_ptr()),
        }
    };
    if pointer.is_null() {
        return Err(ErrorStack::get());
    }
    // SAFETY: Exactly one owner adopts the checked packing result.
    let safe = unsafe { Safe::from_ptr(pointer) };
    let encoded = der(0x30, bags);
    // Using the opaque SafeContents bytes retains the original order of attribute values.
    if let Some(password) = password {
        replace_encrypted_contents(&safe, password, &encoded)?;
    } else {
        let length = c_int::try_from(encoded.len()).map_err(|_| ErrorStack::get())?;
        // The data packing function initialized the data arm of this owned PKCS7.
        // SAFETY: Only the unencrypted packing branch reaches this union access.
        let contents = unsafe { (*safe.as_ptr()).d.data };
        if contents.is_null() {
            return Err(ErrorStack::get());
        }
        // SAFETY: The checked target copies length bytes from encoded.
        success(unsafe { ffi::ASN1_OCTET_STRING_set(contents, encoded.as_ptr(), length) })?;
    }
    Ok(safe)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn replace_encrypted_contents(
    safe: &SafeRef,
    password: Password<'_>,
    contents: &[u8],
) -> Result<(), ErrorStack> {
    let (pass, pass_len) = password.parts();
    let length = c_int::try_from(contents.len()).map_err(|_| ErrorStack::get())?;
    // The encrypted data packing function initialized this union arm and both fields.
    // SAFETY: The encrypted packer initialized this arm. Check each nested pointer.
    let content = unsafe {
        let encrypted = (*safe.as_ptr())
            .d
            .encrypted
            .as_ref()
            .ok_or_else(ErrorStack::get)?;
        encrypted.enc_data.as_ref().ok_or_else(ErrorStack::get)?
    };
    if content.algorithm.is_null() || content.enc_data.is_null() {
        return Err(ErrorStack::get());
    }
    let mut encrypted_len = 0;
    // SAFETY: Both input lengths come from live slices and the algorithm is present.
    let encrypted = unsafe {
        PKCS12_pbe_crypt(
            content.algorithm,
            pass,
            pass_len,
            contents.as_ptr(),
            length,
            ptr::null_mut(),
            &mut encrypted_len,
            1,
        )
    };
    if encrypted.is_null() {
        return Err(ErrorStack::get());
    }
    // The setter copies the bytes. Release the temporary buffer through OpenSSL.
    // SAFETY: Copy the owned output before releasing it with its matching allocator.
    let status = unsafe {
        let status = ffi::ASN1_OCTET_STRING_set(content.enc_data, encrypted, encrypted_len);
        ffi::OPENSSL_free(encrypted.cast());
        status
    };
    success(status)
}

fn certificate(certificate: &X509) -> Result<Bag, ErrorStack> {
    // SAFETY: The borrowed certificate is live and the result transfers ownership.
    owned_bag(unsafe { PKCS12_SAFEBAG_create_cert(certificate.as_ptr()) })
}

fn owned_bag(bag: *mut RawBag) -> Result<Bag, ErrorStack> {
    if bag.is_null() {
        Err(ErrorStack::get())
    } else {
        // SAFETY: Only successful owning constructors supply non-null pointers here.
        Ok(unsafe { Bag::from_ptr(bag) })
    }
}

fn friendly_name(bag: &BagRef, name: &str) -> Result<(), ErrorStack> {
    let (name, len) = Password::new(name)?.parts();
    // SAFETY: The UTF-8 borrow covers the explicit byte length.
    success(unsafe { PKCS12_add_friendlyname_utf8(bag.as_ptr(), name, len) })
}

fn key_id(bag: &BagRef, id: &[u8]) -> Result<(), ErrorStack> {
    let len = c_int::try_from(id.len()).map_err(|_| ErrorStack::get())?;
    // SAFETY: The checked length describes the entire live ID slice.
    success(unsafe { PKCS12_add_localkeyid(bag.as_ptr(), id.as_ptr(), len) })
}

fn trusted(bag: &BagRef) -> Result<(), ErrorStack> {
    // A length of -1 tells the attribute writer to copy the supplied ASN.1 object.
    // SAFETY: This built-in NID resolves to a borrowed OpenSSL object.
    let usage = unsafe { ffi::OBJ_nid2obj(ffi::NID_anyExtendedKeyUsage) };
    if usage.is_null() {
        return Err(ErrorStack::get());
    }
    // SAFETY: The non-null OID is copied into the live bag as an ASN.1 object.
    success(unsafe {
        PKCS12_add1_attr_by_txt(
            bag.as_ptr(),
            TRUSTED_KEY_USAGE.as_ptr(),
            ffi::V_ASN1_OBJECT,
            usage.cast(),
            -1,
        )
    })
}

fn success(result: c_int) -> Result<(), ErrorStack> {
    if result == 1 {
        Ok(())
    } else {
        Err(ErrorStack::get())
    }
}
