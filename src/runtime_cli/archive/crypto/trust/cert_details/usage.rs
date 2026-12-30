//! Decode the Java boolean form of the X.509 key-usage extension.

use foreign_types::ForeignTypeRef;
use openssl::x509::{X509, X509Ref};
use openssl_sys as ffi;

use super::*;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateKeyUsage.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let cert = object::<X509, _>(&caller, &handle)?;
            let usage = key_usage(cert);
            usage
                .map(|usage| bytes_array(&mut caller, &template, &usage))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateUniqueId.name(),
        |mut caller: Caller<'_, T>, handle: Handle, subject: i32, template: GuestArray| {
            let encoded = object::<X509, _>(&caller, &handle)?.to_der()?;
            unique_id(&encoded, subject != 0)
                .map(|bits| bytes_array(&mut caller, &template, &bits))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateDescription.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let description = object::<X509, _>(&caller, &handle)?.to_text()?;
            crate::runtime_cli::archive::http::char_array(
                &mut caller,
                &template,
                String::from_utf8_lossy(&description).encode_utf16(),
            )
        },
    )?;
    Ok(())
}

// OpenSSL preserves the optional implicit BIT STRINGs in the encoded
// TBSCertificate. Unlike KeyUsage they do not have a nine-bit minimum.
fn unique_id(mut encoded: &[u8], subject: bool) -> Option<Vec<u8>> {
    use super::super::cert_path::next_element;
    let (0x30, mut certificate) = next_element(&mut encoded)? else {
        return None;
    };
    let (0x30, mut tbs) = next_element(&mut certificate)? else {
        return None;
    };
    if tbs.first() == Some(&0xa0) {
        next_element(&mut tbs)?;
    }
    // serial, signature, issuer, validity, subject, subjectPublicKeyInfo
    for _ in 0..6 {
        next_element(&mut tbs)?;
    }
    let wanted = if subject { 0x82 } else { 0x81 };
    while matches!(tbs.first(), Some(0x81 | 0x82)) {
        let (tag, value) = next_element(&mut tbs)?;
        if tag == wanted {
            return bit_string(value, 0);
        }
    }
    None
}

fn key_usage(cert: &X509Ref) -> Option<Vec<u8>> {
    let mut encoded = extension(cert, ffi::NID_key_usage)?;
    let (tag, value) = super::super::cert_path::next_element(&mut encoded)?;
    if tag != 3 || !encoded.is_empty() {
        return None;
    }
    bit_string(value, 9)
}

fn bit_string(value: &[u8], minimum: usize) -> Option<Vec<u8>> {
    let (&unused, bytes) = value.split_first()?;
    if unused >= 8 {
        return None;
    }
    let bit_count = (bytes.len() * 8).checked_sub(usize::from(unused))?;
    let mut result = vec![0; bit_count.max(minimum)];
    for (bit, enabled) in result.iter_mut().take(bit_count).enumerate() {
        *enabled = u8::from(bytes[bit / 8] & (0x80 >> (bit % 8)) != 0);
    }
    Some(result)
}

pub(in crate::runtime_cli::archive::crypto::trust) fn extension_index(
    cert: &X509Ref,
    nid: i32,
) -> i32 {
    // SAFETY: certificate points to a live X509 object.
    unsafe { ffi::X509_get_ext_by_NID(cert.as_ptr(), nid, -1) }
}

pub(in crate::runtime_cli::archive::crypto) fn extension_is_critical(
    cert: &X509Ref,
    nid: i32,
) -> bool {
    let index = extension_index(cert, nid);
    if index < 0 {
        return false;
    }
    // SAFETY: The extension at this index is borrowed from the same live certificate.
    unsafe {
        let ext = ffi::X509_get_ext(cert.as_ptr(), index);
        !ext.is_null() && ffi::X509_EXTENSION_get_critical(ext) != 0
    }
}

pub(in crate::runtime_cli::archive::crypto::trust) fn extension(
    cert: &X509Ref,
    nid: i32,
) -> Option<&[u8]> {
    extension_at(cert, extension_index(cert, nid))
}

pub(super) fn extension_at(cert: &X509Ref, index: i32) -> Option<&[u8]> {
    // SAFETY: extension and string pointers borrow storage from the live certificate.
    unsafe {
        if index < 0 {
            return None;
        }
        let extension = ffi::X509_get_ext(cert.as_ptr(), index);
        if extension.is_null() {
            return None;
        }
        let octets = ffi::X509_EXTENSION_get_data(extension);
        if octets.is_null() {
            return None;
        }
        let len = ffi::ASN1_STRING_length(octets.cast());
        let data = ffi::ASN1_STRING_get0_data(octets.cast());
        if len == 0 {
            return Some(&[]);
        }
        if len < 0 || data.is_null() {
            return None;
        }
        Some(std::slice::from_raw_parts(data, len as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::unique_id;

    #[test]
    fn implicit_identifiers_preserve_bit_counts() {
        // A minimal DER envelope for the field walker. Six required fields
        // precede the two optional IMPLICIT BIT STRINGs and extensions.
        let der = [
            0x30, 25, 0x30, 23, 2, 1, 1, 0x30, 0, 0x30, 0, 0x30, 0, 0x30, 0, 0x30, 0, 0x81, 2, 5,
            0xa0, 0x82, 2, 2, 0x48, 0xa3, 0,
        ];
        assert_eq!(unique_id(&der, false), Some(vec![1, 0, 1]));
        assert_eq!(unique_id(&der, true), Some(vec![0, 1, 0, 0, 1, 0]));
        assert_eq!(unique_id(&der[..16], false), None);
    }
}
