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

/// A provider failure must never be represented by an all-zero digest.
pub fn hash(name: &str, parts: &[&[u8]]) -> std::io::Result<Vec<u8>> {
    compute(name, None, parts)
}
pub fn hmac(name: &str, key: &[u8], parts: &[&[u8]]) -> std::io::Result<Vec<u8>> {
    compute(name, Some(key), parts)
}
fn compute(name: &str, key: Option<&[u8]>, parts: &[&[u8]]) -> std::io::Result<Vec<u8>> {
    let failure = || std::io::Error::other(format!("native digest provider failed for {name}"));
    let family = if key.is_some() { jca::HMAC } else { jca::HASH };
    let (length, mut digest) = Digest::open(family, name, |_| None).ok_or_else(failure)?;
    if let Some(bytes) = key
        && digest.init(bytes) != jca::OK
    {
        return Err(failure());
    }
    for part in parts {
        if digest.update(part) != jca::OK {
            return Err(failure());
        }
    }
    match digest.finish() {
        (jca::OK, Some(out)) if out.len() == length as usize => Ok(out),
        _ => Err(failure()),
    }
}
pub fn sha1(parts: &[&[u8]]) -> std::io::Result<[u8; 20]> {
    let data = zeroize::Zeroizing::new(hash("SHA-1", parts)?);
    data.as_slice()
        .try_into()
        .map_err(|_| std::io::Error::other("invalid SHA-1 output length"))
}

/// Fixed-size archive digests. Propagate provider errors before publishing an index.
pub struct Sha256(Digest);

impl Sha256 {
    pub fn new() -> std::io::Result<Self> {
        let (_, state) = Digest::open(jca::HASH, "SHA-256", |_| None)
            .ok_or_else(|| std::io::Error::other("SHA-256 unavailable"))?;
        Ok(Self(state))
    }

    pub fn update(&mut self, data: &[u8]) -> std::io::Result<()> {
        match self.0.update(data) {
            jca::OK => Ok(()),
            _ => Err(std::io::Error::other("SHA-256 update failed")),
        }
    }

    pub fn finish(mut self) -> std::io::Result<[u8; 32]> {
        match self.0.finish() {
            (jca::OK, Some(bytes)) => bytes
                .try_into()
                .map_err(|_| std::io::Error::other("invalid SHA-256 output length")),
            _ => Err(std::io::Error::other("SHA-256 finalization failed")),
        }
    }
}

pub fn sha256(bytes: &[u8]) -> std::io::Result<[u8; 32]> {
    let mut state = Sha256::new()?;
    state.update(bytes)?;
    state.finish()
}

#[test]
fn archive_digest_matches_split_updates() -> std::io::Result<()> {
    let mut digest = Sha256::new()?;
    digest.update(b"a")?;
    digest.update(b"")?;
    digest.update(b"bc")?;
    assert_eq!(digest.finish()?, sha256(b"abc")?);
    Ok(())
}
