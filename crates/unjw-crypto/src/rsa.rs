//! OS-generated ephemeral RSA keys. The API uses PKCS #1 DER and
//! prehashed messages, with the encoded key material owned by the caller.
use zeroize::Zeroizing;
#[cfg(windows)]
#[path = "rsa_cng.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "rsa_apple.rs"]
mod platform;

pub struct Pair {
    pub private: Zeroizing<Vec<u8>>,
    pub public: Vec<u8>,
}
pub fn generate(bits: u32) -> Option<Pair> {
    if !(512..=16384).contains(&bits) || bits % 8 != 0 {
        return None;
    }
    platform::generate(bits)
}
#[derive(Clone, Copy)]
pub struct Scheme {
    hash: &'static str,
    pub(crate) len: usize,
    pub(crate) salt: Option<u32>,
}
impl Scheme {
    pub fn new(hash: &str, salt: Option<u32>) -> Option<Self> {
        let hash = crate::hash_name(hash)?;
        let len = match hash {
            "SHA1" => 20,
            "SHA256" => 32,
            "SHA384" => 48,
            "SHA512" => 64,
            #[cfg(target_os = "macos")]
            "SHA224" => 28,
            #[cfg(windows)]
            "MD5" if salt.is_none() => 16,
            _ => return None,
        };
        #[cfg(target_os = "macos")]
        if salt.is_some_and(|n| n as usize != len) {
            return None;
        }
        Some(Self { hash, len, salt })
    }
    pub fn digest_len(&self) -> usize {
        self.len
    }

    pub fn sign(&self, private: &[u8], digest: &[u8]) -> Option<Vec<u8>> {
        if digest.len() != self.len {
            return None;
        }
        platform::sign(*self, private, digest)
    }
    pub fn verify(&self, public: &[u8], digest: &[u8], signature: &[u8]) -> Option<bool> {
        if digest.len() != self.len {
            return None;
        }
        platform::verify(*self, public, digest, signature)
    }
}

#[cfg(windows)]
pub(crate) use platform::with_padding;
