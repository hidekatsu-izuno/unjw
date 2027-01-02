//! Resolve only the identity matching an explicitly supplied public certificate.
//! The provider's private key handle never crosses the native boundary.
use crate::rsa::Scheme;

#[derive(Clone)]
pub struct SigningIdentity {
    certificate: std::sync::Arc<[u8]>,
    rsa: bool,
    bits: u32,
}

impl SigningIdentity {
    pub fn open(certificate: &[u8]) -> Option<Self> {
        if certificate.is_empty() || certificate.len() > 1024 * 1024 {
            return None;
        }
        use crate::certificate::{Certificate, PublicKey};
        let (rsa, bits) = match Certificate::parse(certificate)?.key()? {
            PublicKey::Rsa(_, bits, false) => (true, bits),
            PublicKey::Ec(_, bits) => (false, bits),
            _ => return None,
        };
        platform::operate(certificate, None, &[])?;
        Some(Self {
            certificate: certificate.into(),
            bits,
            rsa,
        })
    }
    pub fn certificate(&self) -> &[u8] {
        &self.certificate
    }
    pub fn bits(&self) -> u32 {
        self.bits
    }

    pub fn sign_p1363(&self, digest: &[u8]) -> Option<Vec<u8>> {
        if self.rsa || !matches!(self.bits, 256 | 384 | 521) {
            return None;
        }
        crate::ec::p1363(&self.sign(None, digest)?, (self.bits as usize).div_ceil(8))
    }

    pub fn algorithm(&self) -> &'static str {
        if self.rsa { "RSA" } else { "EC" }
    }

    pub fn sign(&self, rsa: Option<Scheme>, digest: &[u8]) -> Option<Vec<u8>> {
        if self.rsa != rsa.is_some()
            || !matches!(digest.len(), 20 | 28 | 32 | 48 | 64)
            || rsa.is_some_and(|s| s.len != digest.len())
        {
            return None;
        }
        platform::operate(&self.certificate, rsa, digest)
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    unsafe extern "C" {
        fn unjw_identity(
            cert: *const u8,
            len: usize,
            mode: i32,
            digest: *const u8,
            size: usize,
            output: *mut u8,
            cap: usize,
        ) -> i32;
    }
    pub(super) fn operate(cert: &[u8], rsa: Option<Scheme>, digest: &[u8]) -> Option<Vec<u8>> {
        let mode = match rsa {
            None => 2,
            Some(s) => i32::from(s.salt.is_some()),
        };
        let mut output = vec![0; 2048];
        // SAFETY: the synchronous Swift function borrows both byte slices and
        // checks the result against the output buffer capacity before copying.
        let count = unsafe {
            unjw_identity(
                cert.as_ptr(),
                cert.len(),
                mode,
                digest.as_ptr(),
                digest.len(),
                output.as_mut_ptr(),
                output.len(),
            )
        };
        let count = usize::try_from(count).ok()?;
        if count > output.len() || (count == 0) != digest.is_empty() {
            return None;
        }
        output.truncate(count);
        Some(output)
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::ptr::null;
    use windows_sys::Win32::Security::Cryptography::*;
    struct Certificate(*const CERT_CONTEXT);
    impl Drop for Certificate {
        fn drop(&mut self) {
            // SAFETY: each guard owns one Crypt32 context reference.
            unsafe {
                CertFreeCertificateContext(self.0);
            }
        }
    }
    pub(super) fn operate(cert: &[u8], rsa: Option<Scheme>, digest: &[u8]) -> Option<Vec<u8>> {
        // SAFETY: input size was bounded at registration. Crypt32 copies the bytes.
        let query = unsafe {
            CertCreateCertificateContext(X509_ASN_ENCODING, cert.as_ptr(), cert.len() as u32)
        };
        if query.is_null() {
            return None;
        }
        let query = Certificate(query);
        // SAFETY: MY is NUL terminated. A successful find retains a reference
        // independent of the store handle. No other certificate is requested.
        let found = unsafe {
            let store = CertOpenSystemStoreW(0, windows_sys::core::w!("MY"));
            if store.is_null() {
                return None;
            }
            let found = CertFindCertificateInStore(
                store,
                X509_ASN_ENCODING,
                0,
                CERT_FIND_EXISTING,
                query.0.cast(),
                null(),
            );
            CertCloseStore(store, 0);
            found
        };
        if found.is_null() {
            return None;
        }
        let found = Certificate(found);
        // SAFETY: the context owns the encoded bytes for its entire lifetime.
        let bytes = unsafe {
            std::slice::from_raw_parts((*found.0).pbCertEncoded, (*found.0).cbCertEncoded as usize)
        };
        if bytes != cert {
            return None;
        }
        let (mut handle, mut spec, mut owned) = (0, 0, 0);
        // SAFETY: output pointers are live; borrowed handles stay valid until
        // the certificate is dropped. Never fall back to a legacy provider.
        if unsafe {
            CryptAcquireCertificatePrivateKey(
                found.0,
                CRYPT_ACQUIRE_ONLY_NCRYPT_KEY_FLAG
                    | CRYPT_ACQUIRE_SILENT_FLAG
                    | CRYPT_ACQUIRE_COMPARE_KEY_FLAG,
                null(),
                &mut handle,
                &mut spec,
                &mut owned,
            )
        } == 0
        {
            return None;
        }
        let result = if spec != CERT_NCRYPT_KEY_SPEC {
            None
        } else if digest.is_empty() {
            Some(Vec::new())
        } else {
            sign(handle, rsa, digest)
        };
        if owned != 0 {
            // SAFETY: ONLY_NCRYPT guarantees that the returned handle is NCrypt.
            unsafe {
                NCryptFreeObject(handle);
            }
        }
        result
    }
    fn sign(handle: NCRYPT_KEY_HANDLE, rsa: Option<Scheme>, digest: &[u8]) -> Option<Vec<u8>> {
        let mut output = vec![0; 2048];
        let mut count = 0;
        // SAFETY: padding lives through the call, all lengths fit u32. No UI.
        let mut call = |padding, flags| unsafe {
            NCryptSignHash(
                handle,
                padding,
                digest.as_ptr(),
                digest.len() as u32,
                output.as_mut_ptr(),
                output.len() as u32,
                &mut count,
                flags | NCRYPT_SILENT_FLAG,
            )
        };
        let status = match rsa {
            Some(s) => crate::rsa::with_padding(s, call),
            None => call(null(), 0),
        };
        if status != 0 || count == 0 || count as usize > output.len() {
            return None;
        }
        output.truncate(count as usize);
        if rsa.is_some() {
            Some(output)
        } else {
            crate::ec::signature_der(&output)
        }
    }
}
#[test]
fn no_implicit_identity() {
    for bad in [&[][..], &[0x30, 0], b"MY"] {
        assert!(SigningIdentity::open(bad).is_none());
    }
}
