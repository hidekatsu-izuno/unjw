use crate::{jca, status};
use foreign_types::ForeignType;
use openssl::{
    hash::MessageDigest,
    md::{Md, MdRef},
    md_ctx::MdCtx,
};

pub(super) struct Hash(&'static MdRef, MdCtx);

impl Hash {
    pub fn open_digest(name: &str) -> Option<(i32, Self)> {
        let md = Md::from_nid(MessageDigest::from_name(name)?.type_())?;
        let mut ctx = MdCtx::new().ok()?;
        ctx.digest_init(md).ok()?;
        Some((md.size() as i32, Self(md, ctx)))
    }
    pub fn try_clone(&self) -> Option<Self> {
        let copy = MdCtx::new().ok()?;
        // SAFETY: distinct live EVP contexts, destination freshly allocated.
        // Hasher::clone asserts on copy failure. Return failure to Java instead.
        if unsafe { openssl_sys::EVP_MD_CTX_copy_ex(copy.as_ptr(), self.1.as_ptr()) } != 1 {
            let _ = openssl::error::ErrorStack::get();
            return None;
        }
        Some(Self(self.0, copy))
    }
    pub fn update(&mut self, input: &[u8]) -> i32 {
        status(self.1.digest_update(input))
    }
    pub fn reset(&mut self) -> i32 {
        status(self.1.digest_init(self.0))
    }
    pub fn finish(&mut self) -> (i32, Option<Vec<u8>>) {
        let mut bytes = vec![0; self.0.size()];
        let n = self.1.digest_final(&mut bytes).ok();
        if self.reset() != jca::OK || n != Some(bytes.len()) {
            return (jca::FAILED, None);
        }
        (jca::OK, Some(bytes))
    }
}
