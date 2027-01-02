//! Verify an X.509 certificate signature with a supplied public key.

use openssl::{
    pkey::{Id, PKey, Public},
    x509::X509,
};
use wasmtime::{Caller, Linker, Result};

use super::super::read_bytes;
use super::{GuestArray, Handle, Import, abi, object};
use unjw::wasm::archive_runtime::crypto::certificate_verify as status;

pub(super) fn verify(
    cert: &openssl::x509::X509Ref,
    key: &openssl::pkey::PKeyRef<Public>,
) -> Option<bool> {
    #[cfg(any(windows, target_os = "macos"))]
    {
        let certificate = cert.to_der().ok()?;
        let spki = key.public_key_to_der().ok()?;
        unjw_crypto::certificate::Certificate::parse(&certificate)?.verify_spki(&spki)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    cert.verify(key).ok()
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CertificateVerify.name(),
        |mut caller: Caller<'_, T>,
         certificate: Handle,
         key: Option<Handle>,
         bytes: Option<GuestArray>| {
            #[cfg(any(windows, target_os = "macos"))]
            {
                let owned;
                let guest;
                let spki: &[u8] = if let Some(key) = &key {
                    if let Some(rsa) = super::super::signature::keys::RsaPublic::get(&caller, key)? {
                        &rsa.encoded
                    } else {
                        owned = object::<PKey<Public>, _>(&caller, key)?.public_key_to_der()?;
                        &owned
                    }
                } else if let Some(bytes) = bytes {
                    let length = bytes.len(&caller)? as i32;
                    guest = read_bytes(&mut caller, &bytes, 0, length)?;
                    &guest
                } else {
                    return Ok(status::KEY);
                };
                let encoded = super::encoded_certificate(&caller, &certificate)?;
                Ok(unjw_crypto::certificate::Certificate::parse(&encoded)
                    .map_or(status::ALGORITHM, |cert| cert.verify_java(spki)))
            }
            #[cfg(not(any(windows, target_os = "macos")))]
            {
                let key = if let Some(key) = key {
                    Some(object::<PKey<Public>, _>(&caller, &key)?.clone())
                } else if let Some(bytes) = bytes {
                    let length = bytes.len(&caller)? as i32;
                    let encoded = read_bytes(&mut caller, &bytes, 0, length)?;
                    PKey::public_key_from_der(&encoded).ok()
                } else {
                    None
                };
                let Some(key) = key else {
                    return Ok(status::KEY);
                };
                let cert = object::<X509, _>(&caller, &certificate)?;
                let algorithm = cert
                    .signature_algorithm()
                    .object()
                    .nid()
                    .signature_algorithms();
                if let Some(algorithm) = algorithm {
                    let expected = Id::from_raw(algorithm.pkey.as_raw());
                    let rsa_family = matches!(expected, Id::RSA | Id::RSA_PSS)
                        && matches!(key.id(), Id::RSA | Id::RSA_PSS);
                    if algorithm.pkey.as_raw() != 0 && key.id() != expected && !rsa_family {
                        return Ok(status::KEY);
                    }
                }
                Ok(match verify(cert, &key) {
                    Some(true) => status::OK,
                    Some(false) => status::MISMATCH,
                    None => status::ALGORITHM,
                })
            }
        },
    )?;
    Ok(())
}
