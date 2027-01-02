use super::{Bytes, jce};
use zeroize::Zeroize;
#[cfg(target_os = "macos")]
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
    tag_size: usize,
    aad: Bytes,
    data: Bytes,
}
impl Gcm {
    pub fn new(encrypt: bool, iv_len: usize, tag_size: usize) -> Result<Self, i32> {
        #[cfg(windows)]
        if iv_len != 12 || !(12..=16).contains(&tag_size) {
            return Err(jce::PARAMETERS);
        }
        #[cfg(target_os = "macos")]
        if iv_len < 12 || tag_size != 16 {
            return Err(jce::PARAMETERS);
        }
        Ok(Self {
            encrypt,
            done: false,
            tag_size,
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
        if iv.len() < 12 || cfg!(windows) && iv.len() != 12 {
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
            len + self.tag_size
        } else {
            match len.checked_sub(self.tag_size) {
                Some(n) => n,
                None => {
                    self.data.zeroize();
                    self.aad.zeroize();
                    return Err(jce::BAD_TAG);
                }
            }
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
        #[cfg(windows)]
        let result = windows_gcm(
            self.encrypt,
            key,
            iv,
            &mut self.aad,
            source,
            self.tag_size,
            &mut output,
        );
        #[cfg(target_os = "macos")]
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
        #[cfg(windows)]
        {
            result.map(|()| output)
        }
        #[cfg(target_os = "macos")]
        match code {
            0 => Ok(output),
            1 => Err(jce::BAD_TAG),
            2 => Err(jce::PARAMETERS),
            _ => Err(jce::PROVIDER),
        }
    }
}

#[cfg(windows)]
fn windows_gcm(
    encrypt: bool,
    key: &[u8],
    iv: &[u8],
    aad: &mut [u8],
    input: &[u8],
    tag_size: usize,
    output: &mut [u8],
) -> Result<(), i32> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{Foundation::STATUS_AUTH_TAG_MISMATCH, Security::Cryptography::*};
    let handle = super::WindowsKey::new(BCRYPT_AES_GCM_ALG_HANDLE, key)?;
    let mut nonce: [u8; 12] = iv.try_into().map_err(|_| jce::PARAMETERS)?;
    let mut tag = [0u8; 16];
    let data = if encrypt {
        input
    } else {
        let (data, auth) = input.split_at(output.len());
        tag[..tag_size].copy_from_slice(auth);
        data
    };
    let mut info = BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO {
        cbSize: std::mem::size_of::<BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO>() as u32,
        dwInfoVersion: BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO_VERSION,
        pbNonce: nonce.as_mut_ptr(),
        cbNonce: 12,
        pbAuthData: if aad.is_empty() {
            null_mut()
        } else {
            aad.as_mut_ptr()
        },
        cbAuthData: aad.len() as u32,
        pbTag: tag.as_mut_ptr(),
        cbTag: tag_size as u32,
        ..Default::default()
    };
    let operation = if encrypt {
        BCryptEncrypt
    } else {
        BCryptDecrypt
    };
    let mut written = 0;
    let size = data.len() as u32;
    // SAFETY: lengths are bounded by the JCE limit. Both pointers are null for
    // tag-only calls. Output is private and zeroized on authentication failure.
    let status = unsafe {
        operation(
            handle.0,
            if size == 0 { null() } else { data.as_ptr() },
            size,
            (&mut info as *mut BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO).cast(),
            null_mut(),
            0,
            if size == 0 {
                null_mut()
            } else {
                output.as_mut_ptr()
            },
            size,
            &mut written,
            0,
        )
    };
    if status == STATUS_AUTH_TAG_MISMATCH {
        return Err(jce::BAD_TAG);
    }
    if status < 0 || written != size {
        return Err(jce::PROVIDER);
    }
    if encrypt {
        output[data.len()..].copy_from_slice(&tag[..tag_size]);
    }
    Ok(())
}
