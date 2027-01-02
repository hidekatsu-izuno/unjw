use crate::cng::Key;
use crate::der::{append, canonical_field, der};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{Foundation::STATUS_INVALID_SIGNATURE, Security::Cryptography::*};
use zeroize::Zeroizing;

fn params(n: usize, dh: bool) -> Option<(BCRYPT_ALG_HANDLE, u32, u32)> {
    Some(match (n, dh) {
        (32, false) => (
            BCRYPT_ECDSA_P256_ALG_HANDLE,
            BCRYPT_ECDSA_PRIVATE_P256_MAGIC,
            BCRYPT_ECDSA_PUBLIC_P256_MAGIC,
        ),
        (48, false) => (
            BCRYPT_ECDSA_P384_ALG_HANDLE,
            BCRYPT_ECDSA_PRIVATE_P384_MAGIC,
            BCRYPT_ECDSA_PUBLIC_P384_MAGIC,
        ),
        (66, false) => (
            BCRYPT_ECDSA_P521_ALG_HANDLE,
            BCRYPT_ECDSA_PRIVATE_P521_MAGIC,
            BCRYPT_ECDSA_PUBLIC_P521_MAGIC,
        ),
        (32, true) => (
            BCRYPT_ECDH_P256_ALG_HANDLE,
            BCRYPT_ECDH_PRIVATE_P256_MAGIC,
            BCRYPT_ECDH_PUBLIC_P256_MAGIC,
        ),
        (48, true) => (
            BCRYPT_ECDH_P384_ALG_HANDLE,
            BCRYPT_ECDH_PRIVATE_P384_MAGIC,
            BCRYPT_ECDH_PUBLIC_P384_MAGIC,
        ),
        (66, true) => (
            BCRYPT_ECDH_P521_ALG_HANDLE,
            BCRYPT_ECDH_PRIVATE_P521_MAGIC,
            BCRYPT_ECDH_PUBLIC_P521_MAGIC,
        ),
        _ => return None,
    })
}
fn import(data: &[u8], n: usize, dh: bool, private: bool) -> Option<Key> {
    let (alg, sk, pk) = params(n, dh)?;
    let (kind, magic) = if private {
        (BCRYPT_ECCPRIVATE_BLOB, sk)
    } else {
        (BCRYPT_ECCPUBLIC_BLOB, pk)
    };
    let mut blob = Zeroizing::new(Vec::with_capacity(7 + data.len()));
    blob.extend(magic.to_le_bytes());
    blob.extend((n as u32).to_le_bytes());
    blob.extend_from_slice(&data[1..]);
    let mut key = null_mut();
    // SAFETY: X, Y and optional d have the exact width selected by params.
    // Let the OS validate the key, including peer points.
    let rc = unsafe {
        BCryptImportKeyPair(
            alg,
            null_mut(),
            kind,
            &mut key,
            blob.as_ptr(),
            blob.len() as u32,
            0,
        )
    };
    (rc >= 0).then(|| Key(key))
}
pub(super) fn generate(bits: u32, n: usize) -> Option<Zeroizing<Vec<u8>>> {
    let (alg, magic, _) = params(n, false)?;
    let mut raw = null_mut();
    // SAFETY: supported pseudo-handle and matching bit count.
    if unsafe { BCryptGenerateKeyPair(alg, &mut raw, bits, 0) } < 0 {
        return None;
    }
    let key = Key(raw);
    let mut buf = Zeroizing::new(vec![0; 8 + 3 * n]);
    let mut used = 0;
    // SAFETY: the key is live, output includes the ECC header plus three components.
    unsafe {
        if BCryptFinalizeKeyPair(key.0, 0) < 0
            || BCryptExportKey(
                key.0,
                null_mut(),
                BCRYPT_ECCPRIVATE_BLOB,
                buf.as_mut_ptr(),
                buf.len() as u32,
                &mut used,
                0,
            ) < 0
        {
            return None;
        }
    }
    if used as usize != buf.len()
        || buf[..4] != magic.to_le_bytes()
        || buf[4..8] != (n as u32).to_le_bytes()
    {
        return None;
    }
    let mut key = Zeroizing::new(vec![4; 1 + 3 * n]);
    key[1..].copy_from_slice(&buf[8..]);
    Some(key)
}
pub(super) fn agree(private: &[u8], peer: &[u8], n: usize) -> Option<Zeroizing<Vec<u8>>> {
    let sk = import(private, n, true, true)?;
    let pk = import(peer, n, true, false)?;
    let mut secret = null_mut();
    let mut out = Zeroizing::new(vec![0; n]);
    let mut used = 0;
    // SAFETY: both keys use the same curve. Release the temporary shared
    // secret handle even if raw export fails.
    let status = unsafe {
        if BCryptSecretAgreement(sk.0, pk.0, &mut secret, 0) < 0 {
            return None;
        }
        let rc = BCryptDeriveKey(
            secret,
            BCRYPT_KDF_RAW_SECRET,
            null(),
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
pub(super) fn sign(private: &[u8], digest: &[u8], n: usize) -> Option<Vec<u8>> {
    let key = import(private, n, false, true)?;
    let mut raw = vec![0; 2 * n];
    let mut used = 0;
    // SAFETY: P1363 output is two fixed-width integers, no EC padding structure.
    let rc = unsafe {
        BCryptSignHash(
            key.0,
            null(),
            digest.as_ptr(),
            digest.len() as u32,
            raw.as_mut_ptr(),
            raw.len() as u32,
            &mut used,
            0,
        )
    };
    if rc < 0 || used as usize != raw.len() {
        return None;
    }
    signature_der(&raw)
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
fn p1363(mut sig: &[u8], n: usize) -> Option<Vec<u8>> {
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
pub(super) fn verify(public: &[u8], digest: &[u8], sig: &[u8], n: usize) -> Option<bool> {
    let key = import(public, n, false, false)?;
    let Some(raw) = p1363(sig, n) else {
        return Some(false);
    };
    // SAFETY: live public key and bounded hash and signature slices.
    let rc = unsafe {
        BCryptVerifySignature(
            key.0,
            null(),
            digest.as_ptr(),
            digest.len() as u32,
            raw.as_ptr(),
            raw.len() as u32,
            0,
        )
    };
    match rc {
        0 => Some(true),
        STATUS_INVALID_SIGNATURE => Some(false),
        _ => None,
    }
}
