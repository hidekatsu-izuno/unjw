//! CommonCrypto/CommonHMAC.h. Never copy the opaque CCHmacContext.
use crate::jca;
use zeroize::{Zeroize, Zeroizing};

#[repr(C, align(8))]
struct Context([u32; 96]);
impl Drop for Context {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}
unsafe extern "C" {
    fn CCHmacInit(ctx: *mut Context, algorithm: u32, key: *const u8, len: usize);
    fn CCHmacUpdate(ctx: *mut Context, input: *const u8, len: usize);
    fn CCHmacFinal(ctx: *mut Context, output: *mut u8);
}
pub(super) struct Mac {
    algorithm: u32,
    length: usize,
    state: Option<Box<(Context, Zeroizing<Vec<u8>>)>>,
}

impl Mac {
    pub fn open(name: &str) -> Option<(i32, Self)> {
        let (algorithm, length) = match name {
            "SHA1" => (0, 20),
            "MD5" => (1, 16),
            "SHA256" => (2, 32),
            "SHA384" => (3, 48),
            "SHA512" => (4, 64),
            "SHA224" => (5, 28),
            _ => return None,
        };
        Some((
            length as i32,
            Self {
                algorithm,
                length,
                state: None,
            },
        ))
    }
    pub fn init(&mut self, key: &[u8]) -> i32 {
        self.state = Some(Box::new((Context([0; 96]), Zeroizing::new(key.to_vec()))));
        self.reset()
    }
    pub fn reset(&mut self) -> i32 {
        if let Some((ctx, key)) = self.state.as_deref_mut() {
            // SAFETY: CC_HMAC_CONTEXT_SIZE words and a live key of the given length.
            unsafe { CCHmacInit(ctx, self.algorithm, key.as_ptr(), key.len()) }
        }
        jca::OK
    }
    pub fn update(&mut self, input: &[u8]) -> i32 {
        let Some((ctx, _)) = self.state.as_deref_mut() else {
            return jca::UNINITIALIZED;
        };
        // SAFETY: initialized exclusive context, input is borrowed synchronously.
        unsafe { CCHmacUpdate(ctx, input.as_ptr(), input.len()) }
        jca::OK
    }
    pub fn finish(&mut self) -> (i32, Option<Vec<u8>>) {
        let Some((ctx, _)) = self.state.as_deref_mut() else {
            return (jca::UNINITIALIZED, None);
        };
        let mut bytes = vec![0; self.length];
        // SAFETY: length is fixed by the algorithm selected at open.
        unsafe { CCHmacFinal(ctx, bytes.as_mut_ptr()) }
        self.reset();
        (jca::OK, Some(bytes))
    }
}
