//! Apple CommonCrypto, linked by libSystem. The context layouts in
//! CommonCrypto/CommonDigest.h are pointer-free and may be copied by value.
use crate::jca;
use std::ffi::c_void;

// All supported contexts fit CC_SHA512_CTX (26 uint64_t words). Initialize
// even padding so a snapshot never reads uninitialized bytes.
#[derive(Clone)]
struct Context([u64; 26]);

#[derive(Clone)]
pub(super) struct Hash {
    context: Context,
    length: usize,
    init: unsafe extern "C" fn(*mut c_void) -> i32,
    update: unsafe extern "C" fn(*mut c_void, *const u8, u32) -> i32,
    finish: unsafe extern "C" fn(*mut u8, *mut c_void) -> i32,
}

macro_rules! common_digest {
    ($size:literal,$init:ident,$update:ident,$finish:ident) => {{
        unsafe extern "C" {
            fn $init(c: *mut c_void) -> i32;
            fn $update(c: *mut c_void, bytes: *const u8, n: u32) -> i32;
            fn $finish(out: *mut u8, c: *mut c_void) -> i32;
        }
        Self {
            context: Context([0; 26]),
            length: $size,
            init: $init,
            update: $update,
            finish: $finish,
        }
    }};
}

impl Hash {
    pub fn open_digest(name: &str) -> Option<(i32, Self)> {
        let mut hash = match name {
            "MD2" => common_digest!(16, CC_MD2_Init, CC_MD2_Update, CC_MD2_Final),
            "MD5" => common_digest!(16, CC_MD5_Init, CC_MD5_Update, CC_MD5_Final),
            "SHA1" => common_digest!(20, CC_SHA1_Init, CC_SHA1_Update, CC_SHA1_Final),
            "SHA224" => common_digest!(28, CC_SHA224_Init, CC_SHA224_Update, CC_SHA224_Final),
            "SHA256" => common_digest!(32, CC_SHA256_Init, CC_SHA256_Update, CC_SHA256_Final),
            "SHA384" => common_digest!(48, CC_SHA384_Init, CC_SHA384_Update, CC_SHA384_Final),
            "SHA512" => common_digest!(64, CC_SHA512_Init, CC_SHA512_Update, CC_SHA512_Final),

            _ => return None,
        };
        (hash.reset() == jca::OK).then_some((hash.length as i32, hash))
    }
    pub fn try_clone(&self) -> Option<Self> {
        Some(self.clone())
    }
    pub fn reset(&mut self) -> i32 {
        // SAFETY: aligned, exclusive storage covering each CommonDigest context.
        if unsafe { (self.init)(self.context.0.as_mut_ptr().cast()) } == 1 {
            jca::OK
        } else {
            jca::FAILED
        }
    }
    pub fn update(&mut self, input: &[u8]) -> i32 {
        for bytes in input.chunks(u32::MAX as usize) {
            // SAFETY: matching initialized context and readable CC_LONG-sized chunk.
            if unsafe {
                (self.update)(
                    self.context.0.as_mut_ptr().cast(),
                    bytes.as_ptr(),
                    bytes.len() as u32,
                )
            } != 1
            {
                return jca::FAILED;
            }
        }
        jca::OK
    }
    pub fn finish(&mut self) -> (i32, Option<Vec<u8>>) {
        let mut bytes = vec![0; self.length];
        // SAFETY: the output length and context are paired with Final at creation.
        let result =
            unsafe { (self.finish)(bytes.as_mut_ptr(), self.context.0.as_mut_ptr().cast()) };
        if self.reset() != jca::OK || result != 1 {
            return (jca::FAILED, None);
        }
        (jca::OK, Some(bytes))
    }
}
