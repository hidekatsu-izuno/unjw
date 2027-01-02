//! Verify an RFC 3161 timestamp against the exact signature bytes at run time.
use foreign_types::{ForeignType, ForeignTypeRef};
use openssl::{
    asn1::{Asn1Time, Asn1TimeRef},
    pkcs7::Pkcs7,
    x509::verify::X509VerifyParam,
};
use openssl_sys as ffi;
use std::{
    ffi::{c_int, c_void},
    ptr::NonNull,
};

unsafe extern "C" {
    fn PKCS7_to_TS_TST_INFO(token: *mut ffi::PKCS7) -> *mut c_void;
    fn TS_TST_INFO_free(info: *mut c_void);
    fn TS_TST_INFO_get_time(info: *const c_void) -> *const ffi::ASN1_GENERALIZEDTIME;
    fn TS_TST_INFO_get_msg_imprint(info: *mut c_void) -> *mut c_void;
    fn TS_MSG_IMPRINT_get_algo(imprint: *mut c_void) -> *mut ffi::X509_ALGOR;
    fn TS_VERIFY_CTX_new() -> *mut c_void;
    fn TS_VERIFY_CTX_free(ctx: *mut c_void);
    fn TS_VERIFY_CTX_set_flags(ctx: *mut c_void, flags: c_int) -> c_int;
    fn TS_VERIFY_CTX_set_data(ctx: *mut c_void, data: *mut ffi::BIO) -> *mut ffi::BIO;
    fn TS_VERIFY_CTX_set_store(
        ctx: *mut c_void,
        store: *mut ffi::X509_STORE,
    ) -> *mut ffi::X509_STORE;
    fn TS_RESP_verify_token(ctx: *mut c_void, token: *mut ffi::PKCS7) -> c_int;
}

struct Info(NonNull<c_void>);
impl Drop for Info {
    fn drop(&mut self) {
        // SAFETY: PKCS7_to_TS_TST_INFO returns an owned decoded value.
        unsafe { TS_TST_INFO_free(self.0.as_ptr()) }
    }
}

struct Context(NonNull<c_void>);
impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: the context owns both the store and the borrowed-data BIO.
        unsafe { TS_VERIFY_CTX_free(self.0.as_ptr()) }
    }
}

fn generation_time(token: &Pkcs7) -> Option<i64> {
    // SAFETY: all borrowed fields are checked and consumed before info drops.
    unsafe {
        let info = Info(NonNull::new(PKCS7_to_TS_TST_INFO(token.as_ptr()))?);
        let imprint = NonNull::new(TS_TST_INFO_get_msg_imprint(info.0.as_ptr()))?;
        let alg = NonNull::new(TS_MSG_IMPRINT_get_algo(imprint.as_ptr()))?;
        let mut oid = std::ptr::null();
        ffi::X509_ALGOR_get0(
            &mut oid,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            alg.as_ptr(),
        );
        if oid.is_null()
            || !matches!(
                ffi::OBJ_obj2nid(oid),
                ffi::NID_sha256 | ffi::NID_sha384 | ffi::NID_sha512
            )
        {
            return None;
        }
        let raw = TS_TST_INFO_get_time(info.0.as_ptr());
        if raw.is_null() {
            return None;
        }
        let time = Asn1TimeRef::from_ptr(raw.cast_mut().cast());
        let diff = Asn1Time::from_unix(0).ok()?.diff(time).ok()?;
        Some(i64::from(diff.days) * 86400 + i64::from(diff.secs))
    }
}

pub(super) fn verified_time(data: &[u8]) -> Option<i64> {
    let result = verify(data);
    if result.is_none() {
        // An optional token failure must not leak into the next OpenSSL operation.
        let _ = openssl::error::ErrorStack::get();
    }
    result
}

fn verify(data: &[u8]) -> Option<i64> {
    let (len, data) = data.split_first_chunk::<4>()?;
    let (signature, der) = data.split_at_checked(u32::from_le_bytes(*len) as usize)?;
    if signature.is_empty() {
        return None;
    }
    let token = Pkcs7::from_der(der).ok()?;
    if token.to_der().ok()? != der {
        return None;
    }
    let seconds = generation_time(&token)?;
    let mut store = super::trust_store(None).ok()?;
    #[cfg(any(windows, target_os = "macos"))]
    if super::native_trust() {
        super::platform::timestamp_anchor(&token, seconds, &mut store)?;
    }
    let mut param = X509VerifyParam::new().ok()?;
    param.set_time(seconds.try_into().ok()?);
    param.set_auth_level(2);
    store.set_param(&param).ok()?;
    let store = store.build();
    // TS_VFY_SIGNATURE | TS_VFY_VERSION | TS_VFY_DATA | TS_VFY_SIGNER.
    // The stored token is independent of any online request/nonce.
    const FLAGS: c_int = 1 | 2 | 16 | 64;
    // SAFETY: OpenSSL takes ownership of store and BIO. The BIO borrows
    // signature, which remains live until after ctx is dropped on every exit.
    unsafe {
        let ctx = Context(NonNull::new(TS_VERIFY_CTX_new())?);
        let raw = ctx.0.as_ptr();
        let bio = NonNull::new(ffi::BIO_new_mem_buf(
            signature.as_ptr().cast(),
            signature.len().try_into().ok()?,
        ))?;
        TS_VERIFY_CTX_set_data(raw, bio.as_ptr());
        TS_VERIFY_CTX_set_store(raw, store.as_ptr());
        std::mem::forget(store);
        TS_VERIFY_CTX_set_flags(raw, FLAGS);
        (TS_RESP_verify_token(raw, token.as_ptr()) == 1).then_some(seconds * 1000)
    }
}
