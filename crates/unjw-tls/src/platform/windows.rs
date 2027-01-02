//! Use the current user's chain engine (including inherited machine roots).
use std::{ptr, slice};
use windows_sys::Win32::Security::Cryptography::*;

struct Store(HCERTSTORE);
struct Cert(*const CERT_CONTEXT);
struct Chain(*const CERT_CHAIN_CONTEXT);

impl Drop for Store {
    fn drop(&mut self) {
        // SAFETY: This guard owns a store opened successfully.
        unsafe {
            CertCloseStore(self.0, 0);
        }
    }
}
impl Drop for Cert {
    fn drop(&mut self) {
        // SAFETY: This guard owns a created or enumerated certificate.
        unsafe {
            CertFreeCertificateContext(self.0);
        }
    }
}
impl Drop for Chain {
    fn drop(&mut self) {
        // SAFETY: This guard owns a chain returned by a successful lookup.
        unsafe {
            CertFreeCertificateChain(self.0);
        }
    }
}

/// # Safety
/// The encoding buffer must remain readable for cbCertEncoded bytes while
/// the certificate context is borrowed.
unsafe fn der(cert: &CERT_CONTEXT) -> Option<Vec<u8>> {
    let length = cert.cbCertEncoded as usize;
    if cert.pbCertEncoded.is_null() || length == 0 || length > isize::MAX as usize {
        return None;
    }
    // SAFETY: The caller holds the CryptoAPI context owning the checked range.
    Some(unsafe { slice::from_raw_parts(cert.pbCertEncoded, length) }.to_vec())
}

pub(super) fn issuers() -> Option<Vec<Vec<u8>>> {
    // SAFETY: The store name is static. Enumeration consumes the previous
    // context and returns one owned reference on each successful call.
    unsafe {
        let store = CertOpenStore(
            CERT_STORE_PROV_SYSTEM_W,
            0,
            0,
            CERT_SYSTEM_STORE_CURRENT_USER
                | CERT_STORE_OPEN_EXISTING_FLAG
                | CERT_STORE_READONLY_FLAG,
            windows_sys::core::w!("ROOT").cast(),
        );
        if store.is_null() {
            return None;
        }
        let store = Store(store);
        let mut result = Vec::new();
        let mut cert = ptr::null();
        loop {
            // Each call releases the previous context, including the last one.
            cert = CertEnumCertificatesInStore(store.0, cert);
            if cert.is_null() {
                break;
            }
            let current = Cert(cert);
            result.push(der(&*current.0)?);
            // Transfer this reference to the next CertEnumCertificatesInStore.
            std::mem::forget(current);
        }
        Some(result)
    }
}

pub(super) fn evaluate(input: &[Vec<u8>], client: bool) -> Option<Vec<Vec<u8>>> {
    evaluate_at(input, client, None)
}

pub(super) fn evaluate_at(
    input: &[Vec<u8>],
    client: bool,
    timestamp: Option<i64>,
) -> Option<Vec<Vec<u8>>> {
    let (first, rest) = input.split_first()?;
    // SAFETY: All input lengths are checked. Store, leaf and chain owners
    // outlive queries and all nested accesses use validated counts.
    unsafe {
        let store = CertOpenStore(CERT_STORE_PROV_MEMORY, 0, 0, 0, ptr::null());
        if store.is_null() {
            return None;
        }
        let store = Store(store);
        for bytes in rest {
            if CertAddEncodedCertificateToStore(
                store.0,
                X509_ASN_ENCODING,
                bytes.as_ptr(),
                bytes.len().try_into().ok()?,
                CERT_STORE_ADD_ALWAYS,
                ptr::null_mut(),
            ) == 0
            {
                return None;
            }
        }
        let leaf = CertCreateCertificateContext(
            X509_ASN_ENCODING,
            first.as_ptr(),
            first.len().try_into().ok()?,
        );
        if leaf.is_null() {
            return None;
        }
        let leaf = Cert(leaf);
        let mut usage = if timestamp.is_some() {
            szOID_PKIX_KP_TIMESTAMP_SIGNING
        } else if client {
            szOID_PKIX_KP_CLIENT_AUTH
        } else {
            szOID_PKIX_KP_SERVER_AUTH
        }
        .cast_mut();
        let params = CERT_CHAIN_PARA {
            cbSize: size_of::<CERT_CHAIN_PARA>() as u32,
            RequestedUsage: CERT_USAGE_MATCH {
                dwType: USAGE_MATCH_TYPE_AND,
                Usage: CTL_USAGE {
                    cUsageIdentifier: 1,
                    rgpszUsageIdentifier: &mut usage,
                },
            },
            ..Default::default()
        };
        let when = if let Some(seconds) = timestamp {
            let ticks = u64::try_from(seconds.checked_add(11644473600)?)
                .ok()?
                .checked_mul(10_000_000)?;
            Some(windows_sys::Win32::Foundation::FILETIME {
                dwLowDateTime: ticks as u32,
                dwHighDateTime: (ticks >> 32) as u32,
            })
        } else {
            None
        };
        let mut chain = ptr::null_mut();
        if CertGetCertificateChain(
            ptr::null_mut(),
            leaf.0,
            when.as_ref().map_or(ptr::null(), ptr::from_ref),
            store.0,
            &params,
            CERT_CHAIN_CACHE_ONLY_URL_RETRIEVAL | CERT_CHAIN_DISABLE_AUTH_ROOT_AUTO_UPDATE,
            ptr::null(),
            &mut chain,
        ) == 0
            || chain.is_null()
        {
            return None;
        }
        let chain = Chain(chain);
        let mut ssl = HTTPSPolicyCallbackData {
            Anonymous: HTTPSPolicyCallbackData_0 {
                cbSize: size_of::<HTTPSPolicyCallbackData>() as u32,
            },
            dwAuthType: if client {
                AUTHTYPE_CLIENT
            } else {
                AUTHTYPE_SERVER
            },
            ..Default::default()
        };
        let policy = CERT_CHAIN_POLICY_PARA {
            cbSize: size_of::<CERT_CHAIN_POLICY_PARA>() as u32,
            pvExtraPolicyPara: if timestamp.is_some() {
                ptr::null_mut()
            } else {
                ptr::from_mut(&mut ssl).cast()
            },
            ..Default::default()
        };
        let mut status = CERT_CHAIN_POLICY_STATUS {
            cbSize: size_of::<CERT_CHAIN_POLICY_STATUS>() as u32,
            ..Default::default()
        };
        if CertVerifyCertificateChainPolicy(
            if timestamp.is_some() {
                CERT_CHAIN_POLICY_BASE
            } else {
                CERT_CHAIN_POLICY_SSL
            },
            chain.0,
            &policy,
            &mut status,
        ) == 0
            || status.dwError != 0
            || (*chain.0).cChain == 0
        {
            return None;
        }
        let path = (*(*chain.0).rgpChain.as_ref()?).as_ref()?;
        let count = path.cElement as usize;
        if path.rgpElement.is_null()
            || count == 0
            || count > isize::MAX as usize / size_of::<usize>()
        {
            return None;
        }
        (0..count)
            .map(|i| {
                let element = (*path.rgpElement.add(i)).as_ref()?;
                der(element.pCertContext.as_ref()?)
            })
            .collect()
    }
}
