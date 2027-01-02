use super::{Bytes, jce};
use zeroize::Zeroize;
unsafe extern "C" {
    fn unjw_apple_gcm(
        encrypt: i32,
        key: *const u8,
        key_len: usize,
        iv: *const u8,
        iv_len: usize,
        aad: *const u8,
        aad_len: usize,
        input: *const u8,
        len: usize,
        out: *mut u8,
        capacity: usize,
    ) -> i32;
}
pub struct Gcm {
    encrypt: bool,
    done: bool,
    aad: Bytes,
    data: Bytes,
}
impl Gcm {
    pub fn new(encrypt: bool, iv_len: usize, tag_size: usize) -> Result<Self, i32> {
        if iv_len < 12 || tag_size != 16 {
            return Err(jce::PARAMETERS);
        }
        Ok(Self {
            encrypt,
            done: false,
            aad: Bytes::default(),
            data: Bytes::default(),
        })
    }
    pub fn buffered(&self) -> usize {
        self.data.len()
    }
    pub fn transfer(
        &mut self,
        key: &[u8],
        iv: &[u8],
        action: i32,
        input: &[u8],
        capacity: usize,
    ) -> Result<Bytes, i32> {
        if self.done {
            return Err(jce::STATE);
        }
        if !matches!(key.len(), 16 | 24 | 32) {
            return Err(jce::KEY);
        }
        if iv.len() < 12 {
            return Err(jce::PARAMETERS);
        }
        if action == jce::AAD {
            if !self.data.is_empty() {
                return Err(jce::STATE);
            }
            if input.len() > i32::MAX as usize - self.aad.len() {
                return Err(jce::PROVIDER);
            }
            self.aad.extend_from_slice(input);
            return Ok(Bytes::default());
        }
        let len = self
            .data
            .len()
            .checked_add(input.len())
            .filter(|&n| n <= i32::MAX as usize - 16)
            .ok_or(jce::PROVIDER)?;
        if action == jce::UPDATE {
            self.data.extend_from_slice(input);
            return Ok(Bytes::default());
        }
        let size = if self.encrypt {
            len + 16
        } else {
            len.checked_sub(16).ok_or(jce::BAD_TAG)?
        };
        if capacity < size {
            return Err(jce::BUFFER);
        }
        let source = if self.data.is_empty() {
            input
        } else {
            self.data.extend_from_slice(input);
            self.data.as_slice()
        };
        let mut output = Bytes::new(vec![0; size]);
        // SAFETY: the bridge consumes each borrowed slice synchronously. The
        // writable output is separate, with the exact authenticated size.
        let code = unsafe {
            unjw_apple_gcm(
                i32::from(self.encrypt),
                key.as_ptr(),
                key.len(),
                iv.as_ptr(),
                iv.len(),
                self.aad.as_ptr(),
                self.aad.len(),
                source.as_ptr(),
                len,
                output.as_mut_ptr(),
                size,
            )
        };
        self.done = self.encrypt;
        self.data.zeroize();
        self.aad.zeroize();
        match code {
            0 => Ok(output),
            1 => Err(jce::BAD_TAG),
            2 => Err(jce::PARAMETERS),
            _ => Err(jce::PROVIDER),
        }
    }
}
