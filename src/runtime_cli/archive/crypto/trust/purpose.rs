//! Enforce the TLS end-entity certificate usage after PKIX path validation.

use foreign_types::ForeignType;
use unjw::wasm::archive_runtime::{self as abi, Import};
use openssl_sys as ffi;
use wasmtime::{Caller, Linker, Result};

use super::{GuestArray, certificate, string};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::TlsTrustPurpose.name(),
        |mut caller: Caller<'_, T>, chain: GuestArray, auth: GuestArray, client: i32| {
            let Some(leaf) = certificate(&mut caller, &chain, 0)? else {
                return Ok(1);
            };
            let client = client != 0;
            let auth = string(&mut caller, &auth)?;
            let usage = if client {
                ffi::X509v3_KU_DIGITAL_SIGNATURE
            } else {
                match auth.as_str() {
                    "RSA" => ffi::X509v3_KU_KEY_ENCIPHERMENT,
                    "DH_DSS" | "DH_RSA" | "ECDH_ECDSA" | "ECDH_RSA" => ffi::X509v3_KU_KEY_AGREEMENT,
                    "DHE_DSS" | "DHE_RSA" | "ECDHE_ECDSA" | "ECDHE_RSA" | "RSA_EXPORT"
                    | "UNKNOWN" => ffi::X509v3_KU_DIGITAL_SIGNATURE,
                    _ => return Ok(1),
                }
            };
            let allowed_extended = if client {
                ffi::XKU_SSL_CLIENT | ffi::XKU_ANYEKU
            } else {
                ffi::XKU_SSL_SERVER | ffi::XKU_SGC | ffi::XKU_ANYEKU
            };
            let purpose = if client {
                ffi::X509_PURPOSE_SSL_CLIENT
            } else {
                ffi::X509_PURPOSE_SSL_SERVER
            };
            // SAFETY: The reference remains alive for OpenSSL's extension queries.
            let valid = unsafe {
                let pointer = leaf.as_ptr();
                let flags = ffi::X509_get_extension_flags(pointer);
                flags & ffi::EXFLAG_INVALID == 0
                    && (flags & ffi::EXFLAG_NSCERT == 0
                        || X509_check_purpose(pointer, purpose, 0) == 1)
            };
            let allowed = valid
                && leaf.key_usage().is_none_or(|bits| bits.bits() & usage != 0)
                && leaf.extended_key_usage().is_none_or(|bits| bits.bits() & allowed_extended != 0);
            Ok(i32::from(!allowed))
        },
    )?;
    Ok(())
}

unsafe extern "C" {
    fn X509_check_purpose(
        cert: *mut ffi::X509,
        purpose: std::ffi::c_int,
        ca: std::ffi::c_int,
    ) -> std::ffi::c_int;
}
