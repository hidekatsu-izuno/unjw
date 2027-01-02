//! BCrypt supplies both CFB widths. CTR and OFB use BCrypt AES block
//! encryption with the counter and feedback rules of NIST SP 800-38A.
use super::{super::WindowsKey, BLOCK, Bytes, Mode, jce};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Security::Cryptography::*;
use zeroize::Zeroizing;

pub(super) struct Context {
    key: WindowsKey,
    mode: Mode,
    encrypt: bool,
    iv: Zeroizing<[u8; BLOCK]>,
    mask: Zeroizing<[u8; BLOCK]>,
    offset: usize,
}
// SAFETY: this context owns its only BCrypt key. It is not thread-affine,
// and moving ownership never allows concurrent mutation.
unsafe impl Send for Context {}
impl Context {
    pub(super) fn open(
        mode: Mode,
        encrypt: bool,
        iv: [u8; BLOCK],
        key: &[u8],
    ) -> Result<Self, i32> {
        let key = match mode {
            Mode::Cfb | Mode::Cfb8 => {
                let k = WindowsKey::new(BCRYPT_AES_CFB_ALG_HANDLE, key)?;
                let width = if matches!(mode, Mode::Cfb) { 16u32 } else { 1 };
                // SAFETY: the live CFB key receives one DWORD, copied synchronously.
                if unsafe {
                    BCryptSetProperty(
                        k.0,
                        BCRYPT_MESSAGE_BLOCK_LENGTH,
                        width.to_ne_bytes().as_ptr(),
                        4,
                        0,
                    )
                } < 0
                {
                    return Err(jce::PROVIDER);
                }
                k
            }
            _ => WindowsKey::new(BCRYPT_AES_ECB_ALG_HANDLE, key)?,
        };
        Ok(Self {
            key,
            mode,
            encrypt,
            iv: Zeroizing::new(iv),
            mask: Zeroizing::default(),
            offset: BLOCK,
        })
    }
    pub(super) fn process(&mut self, source: &[u8], _last: bool) -> Result<Bytes, i32> {
        let n = source.len();
        let mut out = Bytes::new(Vec::with_capacity(n.next_multiple_of(BLOCK)));
        if n == 0 {
            return Ok(out);
        }
        out.extend_from_slice(source);
        match self.mode {
            Mode::Cfb | Mode::Cfb8 => {
                // Only the final CFB128 segment can be short. Extra bytes are
                // discarded with the cryptor, never fed into another update.
                if matches!(self.mode, Mode::Cfb) {
                    out.resize(n.next_multiple_of(BLOCK), 0)
                }
                transform(&self.key, self.encrypt, Some(&mut self.iv), &mut out)?;
                out.truncate(n);
            }
            Mode::Ofb => {
                for chunk in out.chunks_mut(BLOCK) {
                    transform(&self.key, true, None, &mut self.iv[..])?;
                    xor(chunk, &self.iv[..]);
                }
            }
            Mode::Ctr => {
                let mut rest = out.as_mut_slice();
                if self.offset < BLOCK {
                    let count = rest.len().min(BLOCK - self.offset);
                    xor(&mut rest[..count], &self.mask[self.offset..]);
                    self.offset += count;
                    rest = &mut rest[count..];
                }
                let mut counter = u128::from_be_bytes(*self.iv);
                // Batch full counters to keep the provider call cost bounded.
                let mut masks = Zeroizing::new([0u8; 4096]);
                for part in rest.chunks_mut(masks.len()) {
                    let used = part.len().next_multiple_of(BLOCK);
                    for block in masks[..used].chunks_exact_mut(BLOCK) {
                        block.copy_from_slice(&counter.to_be_bytes());
                        counter = counter.wrapping_add(1);
                    }
                    transform(&self.key, true, None, &mut masks[..used])?;
                    xor(part, &masks[..used]);
                    if part.len() != used {
                        self.mask.copy_from_slice(&masks[used - BLOCK..used]);
                        self.offset = part.len() % BLOCK;
                    }
                }
                *self.iv = counter.to_be_bytes();
            }
        }
        Ok(out)
    }
}
fn xor(data: &mut [u8], mask: &[u8]) {
    for (a, b) in data.iter_mut().zip(mask) {
        *a ^= b;
    }
}
fn transform(
    key: &WindowsKey,
    encrypt: bool,
    iv: Option<&mut [u8; BLOCK]>,
    data: &mut [u8],
) -> Result<(), i32> {
    let (iv, len) = iv.map_or((null_mut(), 0), |v| (v.as_mut_ptr(), BLOCK as u32));
    let mut written = 0;
    let op = if encrypt {
        BCryptEncrypt
    } else {
        BCryptDecrypt
    };
    let size = u32::try_from(data.len()).map_err(|_| jce::PROVIDER)?;
    let ptr = data.as_mut_ptr();
    // SAFETY: BCrypt permits identical input/output addresses. The live
    // key and separate mutable IV are used synchronously without padding.
    let status = unsafe {
        op(
            key.0,
            ptr,
            size,
            null(),
            iv,
            len,
            ptr,
            size,
            &mut written,
            0,
        )
    };
    if status < 0 || written != size {
        return Err(jce::PROVIDER);
    }
    Ok(())
}
