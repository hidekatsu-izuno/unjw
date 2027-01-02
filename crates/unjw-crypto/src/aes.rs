//! JCE AES/ECB and AES/CBC. Apply padding only on final, and commit
//! chaining state only after the caller's output capacity has been checked.
#[path = "gcm.rs"]
pub mod gcm;
#[cfg(target_os = "macos")]
#[path = "common_stream.rs"]
pub mod stream;
use unjw_host_abi::crypto::cipher as jce;
use zeroize::{Zeroize, Zeroizing};
const BLOCK: usize = 16;
type Bytes = Zeroizing<Vec<u8>>;

pub struct Blocks {
    initial: Option<[u8; BLOCK]>,
    iv: Option<[u8; BLOCK]>,
    tail: Bytes,
    encrypt: bool,
    padding: bool,
}
impl Blocks {
    pub fn new(iv: Option<[u8; BLOCK]>, encrypt: bool, padding: bool) -> Self {
        Self {
            initial: iv,
            iv,
            tail: Bytes::default(),
            encrypt,
            padding,
        }
    }
    pub fn buffered(&self) -> usize {
        self.tail.len()
    }

    pub fn transfer(
        &mut self,
        key: &[u8],
        input: &[u8],
        last: bool,
        capacity: usize,
        nio: bool,
    ) -> Result<Bytes, i32> {
        if !matches!(key.len(), 16 | 24 | 32) {
            return Err(jce::KEY);
        }
        let total = input
            .len()
            .checked_add(self.tail.len())
            .filter(|&n| n <= i32::MAX as usize - BLOCK)
            .ok_or(jce::PROVIDER)?;
        let max = if self.padding && self.encrypt {
            (total / BLOCK + 1) * BLOCK
        } else {
            total
        };
        if nio && capacity < max {
            return Err(jce::BUFFER);
        }
        let unpad = self.padding && !self.encrypt;
        let process = if last {
            if (!self.padding || !self.encrypt) && total % BLOCK != 0 {
                return Err(jce::BLOCK);
            }
            if capacity < max && (!unpad || max.saturating_sub(BLOCK) > capacity) {
                return Err(jce::BUFFER);
            }
            total
        } else {
            let n = total.saturating_sub(if unpad { BLOCK } else { 0 }) / BLOCK * BLOCK;
            if n > capacity {
                return Err(jce::BUFFER);
            }
            if n == 0 {
                self.tail.extend_from_slice(input);
                return Ok(Bytes::default());
            }
            n
        };
        let mut joined = Bytes::default();
        let data = if self.tail.is_empty() {
            input
        } else {
            joined.reserve(total);
            joined.extend_from_slice(&self.tail);
            joined.extend_from_slice(input);
            &joined[..]
        };
        let (blocks, rest) = data.split_at(process);
        let pad = last && self.padding && self.encrypt;
        let mut out = Bytes::new(vec![0; process + if pad { BLOCK } else { 0 }]);
        if process != 0 || pad {
            let n = crypt(key, self.iv, self.encrypt, pad, blocks, &mut out)?;
            if n > out.len() || (!pad && n != process) {
                return Err(jce::PROVIDER);
            }
            // Native providers differ on malformed padding. Always decrypt
            // raw blocks and validate before releasing the last plaintext.
            let n = if last && unpad {
                unpadded_len(&out[..n])?
            } else {
                n
            };
            if n > capacity {
                return Err(jce::BUFFER);
            }
            out[n..].zeroize();
            out.truncate(n);
        } else {
            out.clear()
        }
        if last {
            self.iv = self.initial
        } else if let Some(iv) = &mut self.iv {
            let ciphertext = if self.encrypt { out.as_slice() } else { blocks };
            iv.copy_from_slice(&ciphertext[process - BLOCK..]);
        }
        self.tail = Bytes::new(rest.to_vec());
        Ok(out)
    }
}

fn unpadded_len(bytes: &[u8]) -> Result<usize, i32> {
    let block = bytes.last_chunk::<BLOCK>().ok_or(jce::BLOCK)?;
    let count = block[BLOCK - 1];
    // Check all 16 positions without a data-dependent loop bound or index.
    let mut bad = count.wrapping_sub(1) >> 4;
    for (i, &byte) in block.iter().rev().enumerate() {
        let mask = 0u8.wrapping_sub(u8::from((i as u8) < count));
        bad |= (byte ^ count) & mask;
    }
    if bad != 0 {
        return Err(jce::BAD_PADDING);
    }
    Ok(bytes.len() - usize::from(count))
}

#[cfg(target_os = "macos")]
fn crypt(
    key: &[u8],
    iv: Option<[u8; 16]>,
    encrypt: bool,
    padding: bool,
    input: &[u8],
    out: &mut [u8],
) -> Result<usize, i32> {
    unsafe extern "C" {
        fn CCCrypt(
            op: u32,
            algorithm: u32,
            options: u32,
            key: *const u8,
            key_len: usize,
            iv: *const u8,
            input: *const u8,
            len: usize,
            out: *mut u8,
            capacity: usize,
            written: *mut usize,
        ) -> i32;
    }
    // kCCAlgorithmAES = 0, kCCOptionPKCS7Padding = 1, kCCOptionECBMode = 2.
    let options = u32::from(padding) | if iv.is_none() { 2 } else { 0 };
    let mut written = 0;
    // SAFETY: key length validated, CBC IV is one block, input and output
    // are disjoint and all buffers remain live through the synchronous call.
    let result = unsafe {
        CCCrypt(
            u32::from(!encrypt),
            0,
            options,
            key.as_ptr(),
            key.len(),
            iv.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()),
            input.as_ptr(),
            input.len(),
            out.as_mut_ptr(),
            out.len(),
            &mut written,
        )
    };
    match result {
        0 => Ok(written),
        _ => Err(jce::PROVIDER),
    }
}

#[cfg(windows)]
fn crypt(
    key: &[u8],
    mut iv: Option<[u8; 16]>,
    encrypt: bool,
    padding: bool,
    input: &[u8],
    out: &mut [u8],
) -> Result<usize, i32> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Security::Cryptography::*;
    let algorithm = if iv.is_some() {
        BCRYPT_AES_CBC_ALG_HANDLE
    } else {
        BCRYPT_AES_ECB_ALG_HANDLE
    };
    let handle = WindowsKey::new(algorithm, key)?;
    let (ptr, len) = iv
        .as_mut()
        .map_or((null_mut(), 0), |b| (b.as_mut_ptr(), 16));
    let mut written = 0;
    let op = if encrypt {
        BCryptEncrypt
    } else {
        BCryptDecrypt
    };
    // SAFETY: the temporary IV is writable. Both lengths fit ULONG and
    // the output is disjoint. The key is released by Drop.
    let status = unsafe {
        let result = op(
            handle.0,
            input.as_ptr(),
            input.len() as u32,
            null(),
            ptr,
            len,
            out.as_mut_ptr(),
            out.len() as u32,
            &mut written,
            if padding { BCRYPT_BLOCK_PADDING } else { 0 },
        );
        result
    };
    if status >= 0 {
        Ok(written as usize)
    } else {
        Err(jce::PROVIDER)
    }
}

#[cfg(windows)]
struct WindowsKey(windows_sys::Win32::Security::Cryptography::BCRYPT_KEY_HANDLE);
#[cfg(windows)]
impl WindowsKey {
    fn new(
        algorithm: windows_sys::Win32::Security::Cryptography::BCRYPT_ALG_HANDLE,
        key: &[u8],
    ) -> Result<Self, i32> {
        use std::ptr::null_mut;
        use windows_sys::Win32::Security::Cryptography::BCryptGenerateSymmetricKey;
        if !matches!(key.len(), 16 | 24 | 32) {
            return Err(jce::KEY);
        }
        let mut handle = null_mut();
        // SAFETY: system pseudo-handle, validated key, provider-owned key object.
        if unsafe {
            BCryptGenerateSymmetricKey(
                algorithm,
                &mut handle,
                null_mut(),
                0,
                key.as_ptr(),
                key.len() as u32,
                0,
            )
        } < 0
        {
            return Err(jce::PROVIDER);
        }

        Ok(Self(handle))
    }
}
#[cfg(windows)]
impl Drop for WindowsKey {
    fn drop(&mut self) {
        // SAFETY: only successful creation constructs this unique key owner.
        unsafe {
            windows_sys::Win32::Security::Cryptography::BCryptDestroyKey(self.0);
        }
    }
}
