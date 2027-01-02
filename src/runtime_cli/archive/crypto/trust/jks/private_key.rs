//! Decode and encode the JKS EncryptedPrivateKeyInfo wrapper.

use crate::runtime_cli::entropy::rand_bytes;
use openssl::pkey::{PKey, Private};
use zeroize::Zeroizing;

use super::super::cert_path::{der, next_element};
use super::{DIGEST, Failure, password_bytes};

const KEY_PROTECTOR: &[u8] = &[0x2b, 0x06, 0x01, 0x04, 0x01, 0x2a, 0x02, 0x11, 0x01, 0x01];

pub(in crate::runtime_cli::archive::crypto::trust) fn recover(
    encoded: &[u8],
    password: &[u16],
) -> Result<PKey<Private>, Failure> {
    let protected = protected_value(encoded)?;
    let (salt, rest) = protected.split_at(DIGEST);
    let (encrypted, expected) = rest.split_at(rest.len() - DIGEST);
    let password = password_bytes(password);
    let mut clear = Zeroizing::new(encrypted.to_vec());
    mask(&mut clear, &password, salt)?;
    let integrity = hash(&password, &clear)?;
    if !unjw_crypto::equal_bytes(expected, &integrity) {
        return Err(Failure::Password);
    }
    PKey::private_key_from_pkcs8(&clear).map_err(|_| Failure::Format)
}

pub(in crate::runtime_cli::archive::crypto::trust) fn valid_key(encoded: &[u8]) -> bool {
    protected_value(encoded).is_ok()
}

fn protected_value(encoded: &[u8]) -> Result<&[u8], Failure> {
    let mut encoded = encoded;
    let mut sequence = field(&mut encoded, 0x30)?;
    if !encoded.is_empty() {
        return Err(Failure::Format);
    }
    let mut algorithm = field(&mut sequence, 0x30)?;
    if field(&mut algorithm, 0x06)? != KEY_PROTECTOR || !matches!(algorithm, [] | [0x05, 0]) {
        return Err(Failure::Format);
    }
    let protected = field(&mut sequence, 0x04)?;
    if !sequence.is_empty() || protected.len() < 2 * DIGEST {
        return Err(Failure::Format);
    }
    Ok(protected)
}

pub(in crate::runtime_cli::archive::crypto::trust) fn protect(
    key: &PKey<Private>,
    password: &[u16],
) -> Result<Vec<u8>, Failure> {
    let data = Zeroizing::new(key.private_key_to_pkcs8().map_err(|_| Failure::Format)?);
    protect_pkcs8(data, password)
}

pub(in crate::runtime_cli::archive::crypto::trust) fn protect_pkcs8(
    mut data: Zeroizing<Vec<u8>>,
    password: &[u16],
) -> Result<Vec<u8>, Failure> {
    let password = password_bytes(password);
    let mut salt = [0; DIGEST];
    rand_bytes(&mut salt).map_err(|_| Failure::Format)?;
    let integrity = hash(&password, &data)?;
    mask(&mut data, &password, &salt)?;
    let mut bytes = Vec::with_capacity(data.len() + 2 * DIGEST);
    bytes.extend(salt);
    bytes.extend(&*data);
    bytes.extend(integrity);
    let mut identifier = der(0x06, KEY_PROTECTOR);
    identifier.extend([0x05, 0x00]);
    let mut sequence = der(0x30, &identifier);
    sequence.extend(der(0x04, &bytes));
    Ok(der(0x30, &sequence))
}

fn field<'a>(bytes: &mut &'a [u8], expected: u8) -> Result<&'a [u8], Failure> {
    let (tag, value) = next_element(bytes).ok_or(Failure::Format)?;
    if tag == expected {
        Ok(value)
    } else {
        Err(Failure::Format)
    }
}

fn hash(secret: &[u8], tail: &[u8]) -> Result<[u8; DIGEST], Failure> {
    unjw_crypto::sha1(&[secret, tail]).map_err(|_| Failure::Format)
}

fn mask(bytes: &mut [u8], password: &[u8], salt: &[u8]) -> Result<(), Failure> {
    let mut digest = Zeroizing::new([0; DIGEST]);
    digest.copy_from_slice(salt);
    for chunk in bytes.chunks_mut(DIGEST) {
        *digest = hash(password, &*digest)?;
        for (byte, mask) in chunk.iter_mut().zip(digest.iter()) {
            *byte ^= mask;
        }
    }
    Ok(())
}
