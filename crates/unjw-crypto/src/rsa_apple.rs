use super::{Pair, Scheme};
use zeroize::Zeroizing;
unsafe extern "C" {
    fn unjw_sec_accepts_rsa_private(bytes: *const u8, len: usize) -> i32;
    fn unjw_sec_generate(
        bits: i32,
        private: *mut u8,
        private_cap: usize,
        private_len: *mut usize,
        public: *mut u8,
        public_cap: usize,
        public_len: *mut usize,
    ) -> i32;
    fn unjw_sec_signature(
        sign: i32,
        pss: i32,
        key: *const u8,
        key_len: usize,
        digest: *const u8,
        digest_len: usize,
        sig: *mut u8,
        sig_len: usize,
    ) -> i32;
}
pub(super) fn generate(bits: u32) -> Option<Pair> {
    let mut private = Zeroizing::new(vec![0; bits as usize + 256]);
    let mut public = vec![0; bits as usize / 8 + 128];
    let (mut n, mut m) = (0, 0);
    // SAFETY: the bridge checks both capacities before copying DER and
    // writes the lengths synchronously into distinct usize values.
    let code = unsafe {
        unjw_sec_generate(
            bits as i32,
            private.as_mut_ptr(),
            private.len(),
            &mut n,
            public.as_mut_ptr(),
            public.len(),
            &mut m,
        )
    };
    if code != 0 || !(1..=private.len()).contains(&n) || !(1..=public.len()).contains(&m) {
        return None;
    }
    private.truncate(n);
    public.truncate(m);
    Some(Pair { private, public })
}
pub(super) fn sign(s: Scheme, key: &[u8], digest: &[u8]) -> Option<Vec<u8>> {
    let mut sig = vec![0; 2048];
    // SAFETY: the key and digest are borrowed synchronously and output
    // capacity is checked by the bridge before copying.
    let len = unsafe {
        unjw_sec_signature(
            1,
            s.salt.is_some() as i32,
            key.as_ptr(),
            key.len(),
            digest.as_ptr(),
            digest.len(),
            sig.as_mut_ptr(),
            sig.len(),
        )
    };
    if len <= 0 || len as usize > sig.len() {
        return None;
    }
    sig.truncate(len as usize);
    Some(sig)
}
pub(super) fn verify(s: Scheme, key: &[u8], digest: &[u8], signature: &[u8]) -> Option<bool> {
    if signature.len() > 2048 || signature.is_empty() {
        return Some(false);
    }
    let mut sig = signature.to_vec();
    // SAFETY: all inputs remain live, with an exclusive signature buffer.
    let code = unsafe {
        unjw_sec_signature(
            0,
            s.salt.is_some() as i32,
            key.as_ptr(),
            key.len(),
            digest.as_ptr(),
            digest.len(),
            sig.as_mut_ptr(),
            sig.len(),
        )
    };
    match code {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

pub(super) fn accepts_private(bytes: &[u8]) -> bool {
    // SAFETY: SecKeyCreateWithData imports a bounded buffer synchronously.
    !bytes.is_empty() && unsafe { unjw_sec_accepts_rsa_private(bytes.as_ptr(), bytes.len()) == 1 }
}

pub(super) fn accepts_public(bytes: &[u8]) -> bool {
    crate::java_keys::accepts_public(bytes, false)
}
