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

#[cfg(windows)]
pub(crate) use platform::signature_der;
