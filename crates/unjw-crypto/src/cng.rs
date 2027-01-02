//! Windows BCrypt streaming digests and HMAC. Keep a pristine hash so reset does
//! not retain an extra copy of the key or replay the input.
use super::jca;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Security::Cryptography::*;

pub(super) struct Algorithm(pub(super) BCRYPT_ALG_HANDLE);
impl Drop for Algorithm {
    fn drop(&mut self) {
        // SAFETY: exclusively owned real provider handle, never a pseudo-handle.
        unsafe {
            BCryptCloseAlgorithmProvider(self.0, 0);
        }
    }
}

struct Hash(BCRYPT_HASH_HANDLE);
impl Drop for Hash {
    fn drop(&mut self) {
        // SAFETY: only successful creates and duplicates construct Hash.
        unsafe {
            BCryptDestroyHash(self.0);
        }
    }
}
impl Hash {
    fn duplicate(&self) -> Option<Self> {
        let mut handle = null_mut();
        // SAFETY: self is live, output is writable, CNG owns the object buffer.
        let status = unsafe { BCryptDuplicateHash(self.0, &mut handle, null_mut(), 0, 0) };
        (status >= 0).then(|| Self(handle))
    }
}
impl Algorithm {
    pub(super) fn open(name: &str, flags: u32) -> Option<Self> {
        let mut handle = null_mut();
        let wide: Vec<_> = name.encode_utf16().chain([0]).collect();
        // SAFETY: name is a terminated string and output lives through this call.
        let status =
            unsafe { BCryptOpenAlgorithmProvider(&mut handle, wide.as_ptr(), null(), flags) };
        (status >= 0).then(|| Self(handle))
    }
    fn create(&self, key: &[u8]) -> Option<Hash> {
        let mut handle = null_mut();
        let size = u32::try_from(key.len()).ok()?;
        let secret = if key.is_empty() { null() } else { key.as_ptr() };
        // SAFETY: CNG allocates its own storage and consumes the key synchronously.
        let status =
            unsafe { BCryptCreateHash(self.0, &mut handle, null_mut(), 0, secret, size, 0) };
        (status >= 0).then(|| Hash(handle))
    }
    fn size(&self) -> Option<u32> {
        let mut bytes = [0u8; 4];
        let mut written = 0;
        // SAFETY: the output buffer covers exactly one DWORD.
        let status = unsafe {
            BCryptGetProperty(
                self.0,
                BCRYPT_HASH_LENGTH,
                bytes.as_mut_ptr(),
                4,
                &mut written,
                0,
            )
        };
        let n = u32::from_ne_bytes(bytes);
        (status >= 0 && written == 4 && (1..=64).contains(&n)).then_some(n)
    }
}

pub(super) struct Mac {
    // Destroy hashes before closing their algorithm provider.
    current: Option<Hash>,
    initial: Option<Hash>,
    provider: std::sync::Arc<Algorithm>,
    keyed: bool,
    length: u32,
}

// SAFETY: the immutable BCrypt provider is shared only to keep its handle
// alive across duplicates. Each thread mutates its own exclusive hash handles.
unsafe impl Send for Mac {}

impl Mac {
    pub fn open_digest(name: &str) -> Option<(i32, Self)> {
        let provider = std::sync::Arc::new(Algorithm::open(name, 0)?);
        let length = provider.size()?;
        let current = Some(provider.create(&[])?);
        Some((
            length as i32,
            Self {
                current,
                initial: None,
                keyed: false,
                provider,
                length,
            },
        ))
    }
    pub fn try_clone(&self) -> Option<Self> {
        Some(Self {
            current: Some(self.current.as_ref()?.duplicate()?),
            initial: None,
            keyed: false,
            provider: self.provider.clone(),
            length: self.length,
        })
    }

    pub fn open(name: &str) -> Option<(i32, Self)> {
        let provider = std::sync::Arc::new(Algorithm::open(name, BCRYPT_ALG_HANDLE_HMAC_FLAG)?);
        let length = provider.size()?;
        provider.create(&[0])?.duplicate()?;
        Some((
            length as i32,
            Self {
                current: None,
                initial: None,
                keyed: true,
                provider,
                length,
            },
        ))
    }
    pub fn init(&mut self, key: &[u8]) -> i32 {
        let Some(h) = self.provider.create(key) else {
            return jca::INVALID_KEY;
        };
        let Some(copy) = h.duplicate() else {
            return jca::FAILED;
        };
        self.initial = Some(h);
        self.current = Some(copy);
        jca::OK
    }
    pub fn update(&mut self, input: &[u8]) -> i32 {
        let Some(h) = &mut self.current else {
            return jca::UNINITIALIZED;
        };
        for part in input.chunks(u32::MAX as usize) {
            // SAFETY: each slice covers the given length and the hash is exclusive.
            if unsafe { BCryptHashData(h.0, part.as_ptr(), part.len() as u32, 0) } < 0 {
                return jca::FAILED;
            }
        }
        jca::OK
    }
    pub fn finish(&mut self) -> (i32, Option<Vec<u8>>) {
        let Some(h) = self.current.take() else {
            return (jca::UNINITIALIZED, None);
        };
        if self.reset() != jca::OK {
            return (jca::FAILED, None);
        }
        let mut output = vec![0; self.length as usize];
        // SAFETY: length came from BCRYPT_HASH_LENGTH and h is consumed once.
        if unsafe { BCryptFinishHash(h.0, output.as_mut_ptr(), self.length, 0) } < 0 {
            return (jca::FAILED, None);
        }
        (jca::OK, Some(output))
    }
    pub fn reset(&mut self) -> i32 {
        if !self.keyed {
            self.current = self.provider.create(&[]);
            return if self.current.is_some() {
                jca::OK
            } else {
                jca::FAILED
            };
        }
        let Some(h) = &self.initial else {
            return jca::OK;
        };
        let Some(copy) = h.duplicate() else {
            return jca::FAILED;
        };
        self.current = Some(copy);
        jca::OK
    }
}

pub(super) struct Key(pub(super) BCRYPT_KEY_HANDLE);
impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: only generated or imported owned key handles are wrapped.
        unsafe {
            BCryptDestroyKey(self.0);
        }
    }
}

pub(super) fn agree(sk: Key, pk: Key, n: usize) -> Option<zeroize::Zeroizing<Vec<u8>>> {
    use zeroize::Zeroizing;
    let mut secret = null_mut();
    let mut out = Zeroizing::new(vec![0; n]);
    let mut used = 0;
    // SAFETY: the caller supplies two owned keys for the same group. Release the temporary shared
    // secret handle even if raw export fails.
    let status = unsafe {
        if BCryptSecretAgreement(sk.0, pk.0, &mut secret, 0) < 0 {
            return None;
        }
        let rc = BCryptDeriveKey(
            secret,
            BCRYPT_KDF_RAW_SECRET,
            std::ptr::null(),
            out.as_mut_ptr(),
            n as u32,
            &mut used,
            0,
        );
        BCryptDestroySecret(secret);
        rc
    };
    if status < 0 || used as usize != n {
        return None;
    }
    out.reverse(); // BCrypt RAW_SECRET is little endian, JCE uses big endian.
    Some(out)
}
