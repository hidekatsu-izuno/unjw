//! OS-generated ephemeral RSA keys. The API uses PKCS #1 DER and
//! prehashed messages, with the encoded key material owned by the caller.
use zeroize::Zeroizing;
#[cfg(windows)]
#[path = "rsa_cng.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "rsa_apple.rs"]
mod platform;

use crate::der::{append, canonical_field, der};

fn integer(out: &mut Vec<u8>, value: &[u8]) -> Option<()> {
    let value = &value[value.iter().position(|&v| v != 0)?..];
    if value[0] & 128 == 0 {
        append(2, value, out)
    } else {
        let mut positive = Zeroizing::new(Vec::with_capacity(value.len() + 1));
        positive.push(0);
        positive.extend_from_slice(value);
        append(2, &positive, out)
    }
    Some(())
}
fn positive<'a>(rest: &mut &'a [u8]) -> Option<&'a [u8]> {
    let bytes = canonical_field(rest, 2)?;
    match bytes {
        [0, first, ..] if first & 128 != 0 => Some(&bytes[1..]),
        [first, ..] if (1..=127).contains(first) => Some(bytes),
        _ => None,
    }
}

pub fn public_der(modulus: &[u8], exponent: &[u8]) -> Option<Vec<u8>> {
    let mut fields = Vec::new();
    integer(&mut fields, modulus)?;
    integer(&mut fields, exponent)?;
    let encoded = der(0x30, &fields);
    platform::accepts_public(&encoded).then_some(encoded)
}

pub fn public_components(mut der: &[u8]) -> Option<(&[u8], &[u8])> {
    let original = der;
    let mut fields = canonical_field(&mut der, 0x30)?;
    let n = positive(&mut fields)?;
    let e = positive(&mut fields)?;
    (fields.is_empty() && der.is_empty() && platform::accepts_public(original)).then_some((n, e))
}

/// Validate a complete CRT key through the OS before retaining it for JCA.
pub fn private_bits(key: &[u8]) -> Option<u32> {
    let n = private_component(key, 0)?;
    let bits = u32::try_from(n.len()).ok()?.checked_mul(8)?.checked_sub(n.first()?.leading_zeros())?;
    ((512..=16384).contains(&bits) && platform::accepts_private(key)).then_some(bits)
}

/// Read a component of a two-prime PKCS #1 private key.
/// Component order is n, e, d, p, q, dP, dQ, qInv. No private bytes are copied.
pub fn private_component(mut key: &[u8], index: usize) -> Option<&[u8]> {
    let mut fields = canonical_field(&mut key, 0x30)?;
    if !key.is_empty() || canonical_field(&mut fields, 2)? != [0] {
        return None;
    }
    let mut result = None;
    for i in 0..8 {
        let value = positive(&mut fields)?;
        if i == index {
            result = Some(value);
        }
    }
    fields.is_empty().then_some(result).flatten()
}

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
