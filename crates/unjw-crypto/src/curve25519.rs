//! CryptoKit raw keys. Private values and shared secrets are wiped on drop.
use zeroize::Zeroizing;

unsafe extern "C" {
    fn unjw_curve_generate(signing: i32, secret: *mut u8, public: *mut u8);
    fn unjw_x25519(secret: *const u8, peer: *const u8, shared: *mut u8) -> i32;
    fn unjw_ed_sign(secret: *const u8, msg: *const u8, size: usize, sig: *mut u8) -> i32;
    fn unjw_ed_verify(public: *const u8, msg: *const u8, size: usize, sig: *const u8) -> i32;
}

type Secret = Zeroizing<[u8; 32]>;

pub fn generate(signing: bool) -> (Secret, [u8; 32]) {
    let mut secret = Secret::default();
    let mut public = [0; 32];
    // SAFETY: two distinct 32-byte outputs, written synchronously.
    unsafe { unjw_curve_generate(signing.into(), secret.as_mut_ptr(), public.as_mut_ptr()) };
    (secret, public)
}

pub fn agree(secret: &[u8], peer: &[u8]) -> Option<Secret> {
    if secret.len() != 32 || peer.len() != 32 {
        return None;
    }
    let mut shared = Secret::default();
    // SAFETY: both inputs and the distinct output are live for 32 bytes.
    let status = unsafe { unjw_x25519(secret.as_ptr(), peer.as_ptr(), shared.as_mut_ptr()) };
    (status == 1 && !crate::equal_bytes(&shared[..], &[0; 32])).then_some(shared)
}

pub fn sign(secret: &[u8], message: &[u8]) -> Option<Vec<u8>> {
    if secret.len() != 32 {
        return None;
    }
    let mut signature = vec![0; 64];
    // SAFETY: checked 32-byte key, borrowed message and separate 64-byte output.
    let status = unsafe {
        unjw_ed_sign(
            secret.as_ptr(),
            message.as_ptr(),
            message.len(),
            signature.as_mut_ptr(),
        )
    };
    (status == 1).then_some(signature)
}

pub fn verify(public: &[u8], message: &[u8], signature: &[u8]) -> Option<bool> {
    if public.len() != 32 || signature.len() != 64 {
        return None;
    }
    // SAFETY: all buffers are borrowed for the call with checked lengths.
    match unsafe {
        unjw_ed_verify(
            public.as_ptr(),
            message.as_ptr(),
            message.len(),
            signature.as_ptr(),
        )
    } {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

#[test]
fn cryptokit_curve25519() {
    let (sk, pk) = generate(true);
    for msg in [b"".as_slice(), b"hello"] {
        let sig = sign(&sk[..], msg).unwrap();
        assert_eq!(verify(&pk, msg, &sig), Some(true));
        assert_eq!(verify(&pk, b"different", &sig), Some(false));
        assert_eq!(verify(&pk, msg, &sig[..63]), None);
    }
    let (a, ap) = generate(false);
    let (b, bp) = generate(false);
    assert!(agree(&a[..], &bp).unwrap() == agree(&b[..], &ap).unwrap());
    assert!(agree(&a[..], &[0; 32]).is_none());
}
