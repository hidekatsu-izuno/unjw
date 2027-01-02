//! Security.framework evaluates system and local trust settings for the TLS role.
use std::{ffi::c_void, ptr, slice};

type Ref = *const c_void;
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFDateCreate(allocator: Ref, seconds: f64) -> Ref;
    fn CFRelease(value: Ref);
    fn CFDataCreate(allocator: Ref, bytes: *const u8, length: isize) -> Ref;
    fn CFDataGetLength(data: Ref) -> isize;
    fn CFDataGetBytePtr(data: Ref) -> *const u8;
    fn CFArrayCreate(allocator: Ref, values: *const Ref, count: isize, callbacks: Ref) -> Ref;
    fn CFArrayGetCount(array: Ref) -> isize;
    fn CFArrayGetValueAtIndex(array: Ref, index: isize) -> Ref;
}

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    fn SecCertificateCreateWithData(allocator: Ref, data: Ref) -> Ref;
    fn SecCertificateCopyData(cert: Ref) -> Ref;
    fn SecPolicyCreateBasicX509() -> Ref;
    fn SecTrustSetAnchorCertificates(trust: Ref, anchors: Ref) -> i32;
    fn SecTrustSetAnchorCertificatesOnly(trust: Ref, only: u8) -> i32;
    fn SecTrustSetVerifyDate(trust: Ref, date: Ref) -> i32;
    fn SecPolicyCreateSSL(server: u8, hostname: Ref) -> Ref;
    fn SecTrustCreateWithCertificates(certs: Ref, policy: Ref, trust: *mut Ref) -> i32;
    fn SecTrustSetNetworkFetchAllowed(trust: Ref, allowed: u8) -> i32;
    fn SecTrustEvaluateWithError(trust: Ref, error: *mut Ref) -> bool;
    fn SecTrustGetCertificateCount(trust: Ref) -> isize;
    fn SecTrustGetCertificateAtIndex(trust: Ref, index: isize) -> Ref;
    fn SecTrustCopyAnchorCertificates(anchors: *mut Ref) -> i32;
}

// Only Create/Copy results carry a release obligation. Get results are borrowed.
struct Owned(Ref);
impl Owned {
    fn new(value: Ref) -> Option<Self> {
        (!value.is_null()).then(|| Self(value))
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: This guard owns one non-null Create or Copy result.
        unsafe { CFRelease(self.0) }
    }
}

/// # Safety
/// The argument must be a live SecCertificateRef for the duration of the copy.
unsafe fn der(cert: Ref) -> Option<Vec<u8>> {
    if cert.is_null() {
        return None;
    }
    // SAFETY: The caller supplies a live SecCertificate. Owned retains the
    // copied CFData throughout the bounded read of its bytes.
    unsafe {
        let data = Owned::new(SecCertificateCopyData(cert))?;
        let size = CFDataGetLength(data.0);
        if size <= 0 {
            return None;
        }
        let bytes = CFDataGetBytePtr(data.0);
        if bytes.is_null() {
            return None;
        }
        Some(slice::from_raw_parts(bytes, size as usize).to_vec())
    }
}

pub(super) fn issuers() -> Option<Vec<Vec<u8>>> {
    // SAFETY: The owned anchor array keeps every in-range certificate live.
    unsafe {
        let mut anchors = ptr::null();
        if SecTrustCopyAnchorCertificates(&mut anchors) != 0 {
            return None;
        }
        let anchors = Owned::new(anchors)?;
        (0..CFArrayGetCount(anchors.0))
            .map(|i| der(CFArrayGetValueAtIndex(anchors.0, i)))
            .collect()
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
    evaluate_with(
        input,
        timestamp.is_none().then_some(client),
        timestamp,
        None,
    )
}

pub(super) fn build_path(
    input: &[Vec<u8>],
    roots: &[Vec<u8>],
    when: Option<i64>,
) -> Option<Vec<Vec<u8>>> {
    if roots.is_empty() {
        return None;
    }
    evaluate_with(input, None, when, Some(roots))
}

pub(super) fn evaluate_peer(
    input: &[Vec<u8>],
    roots: &[Vec<u8>],
    client: bool,
) -> Option<Vec<Vec<u8>>> {
    if roots.is_empty() {
        return None;
    }
    evaluate_with(input, Some(client), None, Some(roots))
}

fn evaluate_with(
    input: &[Vec<u8>],
    tls_client: Option<bool>,
    timestamp: Option<i64>,
    roots: Option<&[Vec<u8>]>,
) -> Option<Vec<Vec<u8>>> {
    if input.is_empty() {
        return None;
    }
    // SAFETY: Counts are checked, and the certificate guards outlive the
    // borrowing array and trust object. Only in-range indices are read.
    unsafe {
        let mut certificates = Vec::with_capacity(input.len());
        for bytes in input.iter().chain(roots.unwrap_or_default()) {
            let data = Owned::new(CFDataCreate(
                ptr::null(),
                bytes.as_ptr(),
                bytes.len().try_into().ok()?,
            ))?;
            certificates.push(Owned::new(SecCertificateCreateWithData(
                ptr::null(),
                data.0,
            ))?);
        }
        // The array borrows these references. Keep certificates alive until after trust drops.
        let refs: Vec<_> = certificates.iter().map(|cert| cert.0).collect();
        let array = Owned::new(CFArrayCreate(
            ptr::null(),
            refs.as_ptr(),
            input.len().try_into().ok()?,
            ptr::null(),
        ))?;
        let anchors = if let Some(roots) = roots {
            Some(Owned::new(CFArrayCreate(
                ptr::null(),
                refs[input.len()..].as_ptr(),
                roots.len().try_into().ok()?,
                ptr::null(),
            ))?)
        } else {
            None
        };
        // Endpoint identification remains subject to JSSE's SSLParameters.
        let policy = Owned::new(match tls_client {
            Some(client) => SecPolicyCreateSSL(u8::from(!client), ptr::null()),
            None => SecPolicyCreateBasicX509(),
        })?;
        let mut trust = ptr::null();
        if SecTrustCreateWithCertificates(array.0, policy.0, &mut trust) != 0 {
            return None;
        }
        let trust = Owned::new(trust)?;
        if let Some(anchors) = &anchors
            && (SecTrustSetAnchorCertificates(trust.0, anchors.0) != 0
                || SecTrustSetAnchorCertificatesOnly(trust.0, 1) != 0)
        {
            return None;
        }
        if let Some(seconds) = timestamp {
            let date = Owned::new(CFDateCreate(ptr::null(), seconds as f64 - 978307200.0))?;
            if SecTrustSetVerifyDate(trust.0, date.0) != 0 {
                return None;
            }
        }
        if SecTrustSetNetworkFetchAllowed(trust.0, 0) != 0
            || !SecTrustEvaluateWithError(trust.0, ptr::null_mut())
        {
            return None;
        }
        (0..SecTrustGetCertificateCount(trust.0))
            .map(|i| der(SecTrustGetCertificateAtIndex(trust.0, i)))
            .collect()
    }
}
