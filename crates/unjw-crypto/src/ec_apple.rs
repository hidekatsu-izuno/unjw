use zeroize::Zeroizing;

unsafe extern "C" {
    fn unjw_ec_generate(bits: i32, output: *mut u8, size: usize) -> i32;
    fn unjw_ec_derive(
        private: *const u8,
        private_len: usize,
        peer: *const u8,
        peer_len: usize,
        out: *mut u8,
        size: usize,
    ) -> i32;
    fn unjw_ec_signature(
        sign: i32,
        key: *const u8,
        key_len: usize,
        digest: *const u8,
        digest_len: usize,
        sig: *mut u8,
        cap: usize,
    ) -> i32;
}
pub(super) fn generate(bits: u32, n: usize) -> Option<Zeroizing<Vec<u8>>> {
    let mut out = Zeroizing::new(vec![0; 1 + 3 * n]);
    // SAFETY: bridge checks the exact X9.63 output length before copying.
    let code = unsafe { unjw_ec_generate(bits as i32, out.as_mut_ptr(), out.len()) };
    (code == 0).then_some(out)
}
pub(super) fn agree(private: &[u8], peer: &[u8], n: usize) -> Option<Zeroizing<Vec<u8>>> {
    let mut out = Zeroizing::new(vec![0; n]);
    // SAFETY: both checked input keys live for this call, and the bridge
    // only publishes a secret of the specified field width.
    let code = unsafe {
        unjw_ec_derive(
            private.as_ptr(),
            private.len(),
            peer.as_ptr(),
            peer.len(),
            out.as_mut_ptr(),
            n,
        )
    };
    (code == 0).then_some(out)
}
pub(super) fn sign(private: &[u8], digest: &[u8], n: usize) -> Option<Vec<u8>> {
    let mut out = vec![0; 2 * n + 10];
    // SAFETY: inputs are immutable; the bridge checks DER capacity.
    let rc = unsafe {
        unjw_ec_signature(
            1,
            private.as_ptr(),
            private.len(),
            digest.as_ptr(),
            digest.len(),
            out.as_mut_ptr(),
            out.len(),
        )
    };
    if rc <= 0 || rc as usize > out.len() {
        return None;
    }
    out.truncate(rc as usize);
    Some(out)
}
pub(super) fn verify(public: &[u8], digest: &[u8], sig: &[u8], _: usize) -> Option<bool> {
    let mut bytes = sig.to_vec();
    // SAFETY: all three counted buffers remain live for this synchronous call.
    let rc = unsafe {
        unjw_ec_signature(
            0,
            public.as_ptr(),
            public.len(),
            digest.as_ptr(),
            digest.len(),
            bytes.as_mut_ptr(),
            bytes.len(),
        )
    };
    match rc {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

pub(super) fn accepts_public(bytes: &[u8], _: usize) -> bool {
    crate::java_keys::accepts_public(bytes, true)
}
