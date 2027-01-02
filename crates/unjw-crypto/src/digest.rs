//! Streaming digests use the native provider, including XML digest URIs.
#[cfg(windows)]
use super::cng::Mac as Hash;
use super::{Mac, hash_name, jca};
#[cfg(target_os = "macos")]
#[path = "common_crypto.rs"]
mod native;
#[cfg(not(any(windows, target_os = "macos")))]
#[path = "openssl_digest.rs"]
mod native;
#[cfg(not(windows))]
use native::Hash;

pub struct Digest(State);
enum State {
    Hash(Hash),
    Mac(Mac),
}

impl Digest {
    pub fn open(
        family: i32,
        algorithm: &str,
        xml_hash_name: fn(&str) -> Option<&'static str>,
    ) -> Option<(i32, Self)> {
        let name = match family {
            jca::HASH => hash_name(&algorithm.to_ascii_uppercase())?,
            jca::HMAC => {
                let name = hash_name(algorithm.to_ascii_uppercase().strip_prefix("HMAC")?)?;
                let (len, mac) = Mac::open(name)?;
                return Some((len, Self(State::Mac(mac))));
            }
            jca::XML_DIGEST => xml_hash_name(algorithm)?,
            _ => return None,
        };
        let (len, hash) = Hash::open_digest(name)?;
        Some((len, Self(State::Hash(hash))))
    }

    pub fn try_clone_hash(&self) -> Option<Self> {
        match &self.0 {
            State::Hash(h) => Some(Self(State::Hash(h.try_clone()?))),
            State::Mac(_) => None,
        }
    }

    pub fn init(&mut self, key: &[u8]) -> i32 {
        let State::Mac(mac) = &mut self.0 else {
            return jca::FAILED;
        };
        // HMAC pads both the empty key and a single zero byte identically.
        mac.init(if key.is_empty() { &[0] } else { key })
    }

    pub fn update(&mut self, input: &[u8]) -> i32 {
        match &mut self.0 {
            State::Hash(h) => h.update(input),
            State::Mac(m) => m.update(input),
        }
    }

    pub fn finish(&mut self) -> (i32, Option<Vec<u8>>) {
        match &mut self.0 {
            State::Hash(h) => h.finish(),
            State::Mac(m) => m.finish(),
        }
    }

    pub fn reset(&mut self) -> i32 {
        match &mut self.0 {
            State::Hash(h) => h.reset(),
            State::Mac(m) => m.reset(),
        }
    }
}
