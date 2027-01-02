//! Ephemeral NIST EC keys in uncompressed X9.63 form (04 || X || Y
//! followed by the fixed-width private scalar for a private key).
use zeroize::Zeroizing;
#[cfg(windows)]
#[path = "ec_cng.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "ec_apple.rs"]
mod platform;

pub fn width(bits: u32) -> Option<usize> {
    match bits {
        256 => Some(32),
        384 => Some(48),
        521 => Some(66),
        _ => None,
    }
}
fn check(key: &[u8], private: bool) -> Option<usize> {
    let size = key.len().checked_sub(1)?;
    let count = if private { 3 } else { 2 };
    let width = size / count;
    (key[0] == 4 && size == count * width && matches!(width, 32 | 48 | 66)).then_some(width)
}
pub fn accepts_public(key: &[u8]) -> bool {
    check(key, false).is_some_and(|n| platform::accepts_public(key, n))
}

pub fn generate(bits: u32) -> Option<Zeroizing<Vec<u8>>> {
    let n = width(bits)?;
    let key = platform::generate(bits, n)?;
    (check(&key, true)? == n).then_some(key)
}
pub fn agree(private: &[u8], peer: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let n = check(private, true)?;
    if n != check(peer, false)? {
        return None;
    }
    platform::agree(private, peer, n)
}
pub fn sign(private: &[u8], digest: &[u8]) -> Option<Vec<u8>> {
    let n = check(private, true)?;
    if !(16..=64).contains(&digest.len()) {
        return None;
    }
    platform::sign(private, digest, n)
}
pub fn verify(public: &[u8], digest: &[u8], sig: &[u8]) -> Option<bool> {
    let n = check(public, false)?;
    if !(16..=64).contains(&digest.len()) {
        return None;
    }
    if sig.is_empty() || sig.len() > 2 * n + 10 {
        return Some(false);
    }
    platform::verify(public, digest, sig, n)
}

use crate::der::{append, canonical_field, der};
/// Reject malformed DER separately from a well-formed, invalid signature.
pub fn canonical_signature(mut sig: &[u8]) -> bool {
    let Some(mut seq) = canonical_field(&mut sig, 0x30) else {
        return false;
    };
    for _ in 0..2 {
        let Some(integer) = canonical_field(&mut seq, 2) else {
            return false;
        };
        if matches!(integer, [] | [0, 0..=127, ..] | [255, 128..=255, ..]) {
            return false;
        }
    }
    seq.is_empty() && sig.is_empty()
}

#[cfg(test)]
#[test]
fn canonical_signature_requires_two_minimal_integers() {
    assert!(canonical_signature(&[48, 7, 2, 2, 0, 128, 2, 1, 1]));
    assert!(!canonical_signature(&[48, 7, 2, 2, 0, 127, 2, 1, 1]));
    assert!(!canonical_signature(&[48, 3, 2, 1, 1]));
    assert!(!canonical_signature(&[48, 6, 2, 1, 1, 2, 1, 1, 0]));
}

pub(crate) fn signature_der(raw: &[u8]) -> Option<Vec<u8>> {
    if !matches!(raw.len(), 64 | 96 | 132) {
        return None;
    }
    let n = raw.len() / 2;
    let mut seq = Vec::new();
    for part in raw.chunks_exact(n) {
        let part = &part[part.iter().position(|&v| v != 0)?..];
        if part[0] & 128 == 0 {
            append(2, part, &mut seq)
        } else {
            let mut pos = vec![0];
            pos.extend_from_slice(part);
            append(2, &pos, &mut seq)
        }
    }
    Some(der(0x30, &seq))
}
pub(crate) fn p1363(mut sig: &[u8], n: usize) -> Option<Vec<u8>> {
    let mut seq = canonical_field(&mut sig, 0x30)?;
    let mut raw = vec![0; 2 * n];
    for dest in raw.chunks_exact_mut(n) {
        let value = match canonical_field(&mut seq, 2)? {
            part @ [0, 128..=255, ..] => &part[1..],
            part @ [1..=127, ..] => part,
            _ => return None,
        };
        dest[n.checked_sub(value.len())?..].copy_from_slice(value);
    }
    (seq.is_empty() && sig.is_empty()).then_some(raw)
}

/// Java P1363 signatures have two unsigned components of the curve width.
pub fn sign_p1363(private: &[u8], digest: &[u8]) -> Option<Vec<u8>> {
    let n = check(private, true)?;
    if !(16..=64).contains(&digest.len()) {
        return None;
    }
    #[cfg(windows)]
    return platform::sign_raw(private, digest, n);
    #[cfg(target_os = "macos")]
    p1363(&platform::sign(private, digest, n)?, n)
}
pub fn verify_p1363(public: &[u8], digest: &[u8], raw: &[u8]) -> Option<bool> {
    let n = check(public, false)?;
    if !(16..=64).contains(&digest.len()) {
        return None;
    }
    if raw.len() != 2 * n || raw.chunks_exact(n).any(|v| v.iter().all(|&b| b == 0)) {
        return Some(false);
    }
    #[cfg(windows)]
    return platform::verify_raw(public, digest, raw, n);
    #[cfg(target_os = "macos")]
    platform::verify(public, digest, &signature_der(raw)?, n)
}
