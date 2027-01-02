//! Decode the Java boolean form of the X.509 key-usage extension.

use openssl::x509::X509;
use unjw_crypto::der::{Extension, certificate_extensions};

use super::*;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateKeyUsage.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let cert = object::<X509, _>(&caller, &handle)?;
            let usage = key_usage(&cert.to_der()?);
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

pub(in crate::runtime_cli::archive::crypto::trust) fn extension(
    der: &[u8],
    id: u8,
) -> Option<Extension<'_>> {
    // All callers use a single-octet final arc in the 2.5.29 namespace.
    Extension::find(certificate_extensions(der)?, &[0x55, 0x1d, id])
}

fn key_usage(der: &[u8]) -> Option<Vec<u8>> {
    let mut encoded = extension(der, 15)?.value;
    let value = unjw_crypto::der::canonical_field(&mut encoded, 3)?;
    if !encoded.is_empty() {
        return None;
    }
    bit_string(value, 9)
}

pub(in crate::runtime_cli::archive::crypto) fn can_verify(der: &[u8]) -> bool {
    let Some(mut list) = certificate_extensions(der) else {
        return true;
    };
    let mut seen = false;
    while !list.is_empty() {
        let Some(ext) = Extension::next(&mut list) else {
            return false;
        };
        if ext.oid != [0x55, 0x1d, 15] {
            continue;
        }
        if seen {
            return false;
        }
        seen = true;
        if ext.critical {
            let mut encoded = ext.value;
            let Some(bits) = unjw_crypto::der::canonical_field(&mut encoded, 3) else {
                return false;
            };
            if !encoded.is_empty() || !matches!(bits, [0..=7, first, ..] if first & 0x80 != 0) {
                return false;
            }
        }
    }
    true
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

#[cfg(test)]
mod tests {
    use super::{can_verify, key_usage, unique_id};

    #[test]
    fn critical_usage_requires_digital_signature() {
        let mut der = [
            0x30, 35, 0x30, 33, 2, 1, 1, 0x30, 0, 0x30, 0, 0x30, 0, 0x30, 0, 0x30, 0, 0xa3, 18,
            0x30, 16, 0x30, 14, 6, 3, 85, 29, 15, 1, 1, 255, 4, 4, 3, 2, 7, 128,
        ];
        assert!(can_verify(&der));
        assert_eq!(key_usage(&der).unwrap(), [1, 0, 0, 0, 0, 0, 0, 0, 0]);
        der[35] = 5;
        der[36] = 32;
        assert!(!can_verify(&der));
        assert_eq!(key_usage(&der).unwrap(), [0, 0, 1, 0, 0, 0, 0, 0, 0]);
        der[30] = 0;
        assert!(can_verify(&der));
    }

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
