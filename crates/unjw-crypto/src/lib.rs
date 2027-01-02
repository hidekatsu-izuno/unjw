//! Provider-backed digests, MAC state, entropy and DER operations.
#[cfg(any(windows, target_os = "macos"))]
pub mod aes;
#[cfg(any(windows, target_os = "macos"))]
pub mod certificate;
pub mod cipher;
#[cfg(target_os = "macos")]
pub mod curve25519;
#[cfg(any(windows, target_os = "macos"))]
pub mod cms;
pub mod der;
pub mod usage;
pub mod signed_data;
#[cfg(any(windows, target_os = "macos"))]
pub mod ec;
pub mod entropy;
#[cfg(any(windows, target_os = "macos"))]
pub mod identity;
#[cfg(any(windows, target_os = "macos"))]
pub mod java_keys;
pub mod pbkdf2;
#[cfg(any(windows, target_os = "macos"))]
pub mod pbes2;
#[cfg(any(windows, target_os = "macos"))]
pub mod pfx;
pub mod pem;
#[cfg(any(windows, target_os = "macos"))]
pub mod rsa;
use der::next_element;
use unjw_host_abi::crypto as jca;

#[cfg(target_os = "macos")]
mod common_mac;
#[cfg(target_os = "macos")]
use common_mac::Mac;
mod digest;
pub use constant_time_eq::constant_time_eq as equal_bytes;
pub use digest::{Digest, Sha256, hash, hmac, sha1, sha256};
pub mod base64 {
    use ::base64::{Engine, engine::general_purpose::STANDARD};

    pub fn encode_block(input: &[u8]) -> String {
        STANDARD.encode(input)
    }

    pub fn decode_block(input: &str) -> Result<Vec<u8>, ::base64::DecodeError> {
        STANDARD.decode(input)
    }
}
#[cfg(windows)]
mod cng;
#[cfg(windows)]
pub mod dh;
#[cfg(windows)]
use cng::Mac;
#[cfg(not(any(windows, target_os = "macos")))]
mod openssl_mac;
#[cfg(not(any(windows, target_os = "macos")))]
use openssl_mac::Mac;

pub fn hash_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "MD2" => "MD2",
        "MD5" => "MD5",
        "SHA" | "SHA1" | "SHA-1" => "SHA1",
        "SHA224" | "SHA-224" => "SHA224",
        "SHA256" | "SHA-256" => "SHA256",
        "SHA384" | "SHA-384" => "SHA384",
        "SHA512" | "SHA-512" => "SHA512",
        "SHA512/224" | "SHA-512/224" => "SHA512-224",
        "SHA512/256" | "SHA-512/256" => "SHA512-256",
        "SHA3-224" => "SHA3-224",
        "SHA3-256" => "SHA3-256",
        "SHA3-384" => "SHA3-384",
        "SHA3-512" => "SHA3-512",
        _ => return None,
    })
}

pub fn status<E>(result: std::result::Result<(), E>) -> i32 {
    match result {
        Ok(()) => jca::OK,
        Err(_) => jca::FAILED,
    }
}

pub fn read_element<'a>(input: &mut &'a [u8], expected_tag: u8) -> Option<&'a [u8]> {
    let (tag, rest) = input.split_first()?;
    let (start, mut rest) = rest.split_first()?;
    if *tag != expected_tag {
        return None;
    }
    let len = if *start < 128 {
        usize::from(*start)
    } else {
        let len_bytes = usize::from(*start & 0x7f);
        let (bytes, suffix) = rest.split_at_checked(len_bytes)?;
        if bytes.first().copied()? == 0 {
            return None;
        }
        rest = suffix;
        let len = bytes.iter().try_fold(0usize, |len, &byte| {
            len.checked_mul(256)?.checked_add(usize::from(byte))
        })?;
        if len < 128 {
            return None;
        }
        len
    };
    let (value, suffix) = rest.split_at_checked(len)?;
    *input = suffix;
    Some(value)
}

fn only(input: &[u8], tag: u8) -> Option<&[u8]> {
    let mut tail = input;
    let value = read_element(&mut tail, tag)?;
    tail.is_empty().then_some(value)
}

fn digest(input: &[u8]) -> Option<&'static str> {
    let mut id = only(input, 0x30)?;
    let oid = read_element(&mut id, 6)?;
    if !id.is_empty() && id != [5, 0] {
        return None;
    }
    match oid {
        [0x2b, 0x0e, 3, 2, 26] => Some("SHA-1"),
        [0x60, 0x86, 0x48, 1, 0x65, 3, 4, 2, n] => [
            "SHA-256",
            "SHA-384",
            "SHA-512",
            "SHA-224",
            "SHA-512/224",
            "SHA-512/256",
            "SHA3-224",
            "SHA3-256",
            "SHA3-384",
            "SHA3-512",
        ]
        .get(usize::from(n.checked_sub(1)?))
        .copied(),
        _ => None,
    }
}

// RSASSA-PSS-params uses independent defaults for the message and MGF1 digests.
pub fn pss(input: &[u8]) -> Option<(&'static str, &'static str, i32)> {
    let mut fields = only(input, 0x30)?;
    let (mut hash, mut mask, mut salt) = ("SHA-1", "SHA-1", 20);
    if fields.first() == Some(&0xa0) {
        hash = digest(read_element(&mut fields, 0xa0)?)?;
    }
    if fields.first() == Some(&0xa1) {
        let mut mgf = only(read_element(&mut fields, 0xa1)?, 0x30)?;
        if read_element(&mut mgf, 6)? != [0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 1, 1, 8] {
            return None;
        }
        mask = digest(mgf)?;
    }
    if fields.first() == Some(&0xa2) {
        let bytes = only(read_element(&mut fields, 0xa2)?, 2)?;
        if bytes.len() > 4 || *bytes.first()? >= 128 || matches!(bytes, [0, 0..=127, ..]) {
            return None;
        }
        salt = bytes.iter().fold(0, |v, b| v * 256 + i32::from(*b));
    }
    if fields.first() == Some(&0xa3) && only(read_element(&mut fields, 0xa3)?, 2)? != [1] {
        return None;
    }
    fields.is_empty().then_some((hash, mask, salt))
}

pub fn algorithm(mut encoded: &[u8]) -> Option<(&[u8], &[u8])> {
    let (0x30, mut body) = next_element(&mut encoded)? else {
        return None;
    };
    next_element(&mut body)?;
    let (0x30, mut signature) = next_element(&mut body)? else {
        return None;
    };
    let (0x06, oid) = next_element(&mut signature)? else {
        return None;
    };
    Some((oid, signature))
}

pub fn pss_hashes(der: &[u8]) -> Option<(&'static str, &'static str)> {
    let (_, parameters) = algorithm(der)?;
    let (digest, mask, _) = pss(parameters)?;
    Some((digest, mask))
}
#[test]
fn digest_can_restart_after_finish() {
    let (len, mut digest) = Digest::open(jca::HASH, "SHA-256", |_| None).unwrap();
    assert_eq!(len, 32);
    for _ in 0..2 {
        assert_eq!(digest.update(b"abc"), jca::OK);
        assert_eq!(
            digest.finish(),
            (
                jca::OK,
                Some(vec![
                    0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d,
                    0xae, 0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10,
                    0xff, 0x61, 0xf2, 0x00, 0x15, 0xad
                ])
            )
        );
    }
}
