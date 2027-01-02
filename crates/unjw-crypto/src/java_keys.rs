//! Java key encodings at the OS-provider boundary. The public key part
//! of an EC private key may be absent in Java PKCS #8 output.
use crate::{
    der::{append, der},
    ec, hash, read_element as field, rsa,
};
use zeroize::Zeroizing;

const RSA: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x01\x01";
const EC: &[u8] = b"\x2a\x86\x48\xce\x3d\x02\x01";
const CURVES: [(usize, &[u8]); 3] = [
    (32, b"\x2a\x86\x48\xce\x3d\x03\x01\x07"),
    (48, b"\x2b\x81\x04\x00\x22"),
    (66, b"\x2b\x81\x04\x00\x23"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Rsa,
    Ec(usize),
}

impl Kind {
    fn algorithm(self) -> Option<Vec<u8>> {
        let mut body = Vec::new();
        match self {
            Self::Rsa => {
                append(6, RSA, &mut body);
                append(5, &[], &mut body);
            }
            Self::Ec(n) => {
                append(6, EC, &mut body);
                append(6, CURVES.iter().find(|(w, _)| *w == n)?.1, &mut body);
            }
        }
        Some(der(0x30, &body))
    }

    pub fn spki(self, public: &[u8]) -> Option<Vec<u8>> {
        let mut body = self.algorithm()?;
        let mut subject = vec![0];
        subject.extend_from_slice(public);
        append(3, &subject, &mut body);
        Some(der(0x30, &body))
    }

    pub fn pkcs8(self, private: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let mut body = Zeroizing::new(Vec::with_capacity(private.len() + 64));
        body.extend([2, 1, 0]);
        body.extend(self.algorithm()?);
        match self {
            Self::Rsa => append(4, private, &mut body),
            Self::Ec(n) => {
                if private.len() != 1 + 3 * n || private.first() != Some(&4) {
                    return None;
                }
                let mut seq = Zeroizing::new(Vec::with_capacity(n + 8));
                seq.extend([2, 1, 1]);
                append(4, &private[1 + 2 * n..], &mut seq);
                let key = Zeroizing::new(der(0x30, &seq));
                append(4, &key, &mut body);
            }
        }
        Some(Zeroizing::new(der(0x30, &body)))
    }
}

/// RFC 4055 permits an unrestricted PSS key with absent parameters.
/// Retain the PSS identifier so this key cannot be used for PKCS #1 v1.5.
pub fn pss_pkcs8(private: &[u8]) -> Zeroizing<Vec<u8>> {
    let mut oid = Vec::new();
    append(6, crate::certificate::PSS, &mut oid);
    let mut body = Zeroizing::new(Vec::with_capacity(private.len() + 64));
    body.extend([2, 1, 0]);
    append(0x30, &oid, &mut body);
    append(4, private, &mut body);
    Zeroizing::new(der(0x30, &body))
}

fn algorithm(input: &mut &[u8]) -> Option<Kind> {
    let mut alg = field(input, 0x30)?;
    match field(&mut alg, 6)? {
        RSA if alg.is_empty() || alg == [5, 0] => Some(Kind::Rsa),
        EC => {
            let oid = field(&mut alg, 6)?;
            let n = CURVES.iter().find(|(_, id)| *id == oid)?.0;
            alg.is_empty().then_some(Kind::Ec(n))
        }
        _ => None,
    }
}

pub fn public(mut bytes: &[u8]) -> Option<(Kind, &[u8])> {
    let mut seq = field(&mut bytes, 0x30)?;
    let kind = algorithm(&mut seq)?;
    let key = field(&mut seq, 3)?.strip_prefix(&[0])?;
    if !seq.is_empty() || !bytes.is_empty() {
        return None;
    }
    if let Kind::Ec(n) = kind
        && (key.len() != 1 + 2 * n || key.first() != Some(&4))
    {
        return None;
    }
    Some((kind, key))
}

pub fn private_payload(bytes: &[u8]) -> Option<(Kind, &[u8])> {
    let mut tail = bytes;
    let mut seq = field(&mut tail, 0x30)?;
    if !tail.is_empty() || field(&mut seq, 2)? != [0] {
        return None;
    }
    let kind = algorithm(&mut seq)?;
    let key = field(&mut seq, 4)?;
    seq.is_empty().then_some((kind, key))
}

pub fn private(bytes: &[u8]) -> Option<(Kind, Zeroizing<Vec<u8>>)> {
    let (kind, mut key) = private_payload(bytes)?;
    let Kind::Ec(n) = kind else {
        return Some((kind, Zeroizing::new(key.to_vec())));
    };
    let mut sec = field(&mut key, 0x30)?;
    if !key.is_empty() || field(&mut sec, 2)? != [1] {
        return None;
    }
    let scalar = field(&mut sec, 4)?;
    if scalar.len() != n {
        return None;
    }
    if sec.first() == Some(&0xa0) {
        let mut id = field(&mut sec, 0xa0)?;
        if !CURVES.contains(&(n, field(&mut id, 6)?)) || !id.is_empty() {
            return None;
        }
    }
    let encoded = if !sec.is_empty() {
        let mut bits = field(&mut sec, 0xa1)?;
        let point = field(&mut bits, 3)?.strip_prefix(&[0])?;
        if !bits.is_empty() || !sec.is_empty() || point.len() != 1 + 2 * n {
            return None;
        }
        Some(point)
    } else {
        None
    };
    let mut full = Zeroizing::new(vec![0; 1 + 3 * n]);
    full[0] = 4;
    full[1 + 2 * n..].copy_from_slice(scalar);
    #[cfg(windows)]
    {
        let canonical = kind.pkcs8(&full)?;
        public_part(&canonical, &mut full[1..1 + 2 * n])?;
    }
    #[cfg(target_os = "macos")]
    public_part(scalar, &mut full[..1 + 2 * n])?;
    if encoded.is_some_and(|p| p != &full[..1 + 2 * n]) {
        return None;
    }
    Some((kind, full))
}

pub fn sign(name: &str, pkcs8: &[u8], message: &[u8]) -> Option<Vec<u8>> {
    let (hash_name, method) = name.split_once("with")?;
    let digest = hash(hash_name, &[message]).ok()?;
    let (kind, key) = private(pkcs8)?;
    match (kind, method) {
        (Kind::Rsa, "RSA") => rsa::Scheme::new(hash_name, None)?.sign(&key, &digest),
        (Kind::Ec(_), "ECDSAinP1363Format") => ec::sign_p1363(&key, &digest),
        _ => None,
    }
}
pub fn verify(name: &str, spki: &[u8], message: &[u8], sig: &[u8]) -> Option<bool> {
    let (hash_name, method) = name.split_once("with")?;
    let digest = hash(hash_name, &[message]).ok()?;
    let (kind, key) = public(spki)?;
    match (kind, method) {
        (Kind::Rsa, "RSA") => rsa::Scheme::new(hash_name, None)?.verify(key, &digest, sig),
        (Kind::Ec(_), "ECDSAinP1363Format") => ec::verify_p1363(key, &digest, sig),
        _ => None,
    }
}

#[cfg(windows)]
fn public_part(pkcs8: &[u8], out: &mut [u8]) -> Option<()> {
    use windows_sys::Win32::Security::Cryptography::*;
    struct Owned(usize);
    impl Drop for Owned {
        fn drop(&mut self) {
            // SAFETY: successful acquisition transfers one handle to the guard.
            unsafe {
                NCryptFreeObject(self.0);
            }
        }
    }
    let mut provider = 0;
    // SAFETY: static provider name and valid out pointer.
    if unsafe { NCryptOpenStorageProvider(&mut provider, MS_KEY_STORAGE_PROVIDER, 0) } != 0 {
        return None;
    }
    let provider = Owned(provider);
    let mut key = 0;
    // SAFETY: PKCS #8 length is checked. No name or storage parameters are
    // supplied, so the software KSP imports only an ephemeral key.
    if unsafe {
        NCryptImportKey(
            provider.0,
            0,
            NCRYPT_PKCS8_PRIVATE_KEY_BLOB,
            std::ptr::null(),
            &mut key,
            pkcs8.as_ptr(),
            pkcs8.len().try_into().ok()?,
            NCRYPT_SILENT_FLAG,
        )
    } != 0
    {
        return None;
    }
    let key = Owned(key);
    let mut blob = vec![0; 8 + out.len()];
    let mut used = 0;
    // SAFETY: the public-only ECC blob contains an eight-byte header and X,Y.
    if unsafe {
        NCryptExportKey(
            key.0,
            0,
            BCRYPT_ECCPUBLIC_BLOB,
            std::ptr::null(),
            blob.as_mut_ptr(),
            blob.len() as u32,
            &mut used,
            NCRYPT_SILENT_FLAG,
        )
    } != 0
        || used as usize != blob.len()
    {
        return None;
    }
    out.copy_from_slice(&blob[8..]);
    Some(())
}
#[cfg(target_os = "macos")]
fn public_part(scalar: &[u8], out: &mut [u8]) -> Option<()> {
    unsafe extern "C" {
        fn unjw_ec_public(scalar: *const u8, n: usize, out: *mut u8, len: usize) -> i32;
    }
    // SAFETY: non-overlapping live buffers. CryptoKit checks the scalar
    // and the result length before copying the uncompressed public point.
    (unsafe { unjw_ec_public(scalar.as_ptr(), scalar.len(), out.as_mut_ptr(), out.len()) } == 0)
        .then_some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xml_keys_round_trip() {
        let pair = rsa::generate(2048).unwrap();
        let (n, e) = rsa::public_components(&pair.public).unwrap();
        assert_eq!(rsa::private_bits(&pair.private), Some(2048));
        assert!(rsa::private_bits(&pair.public).is_none());
        assert_eq!(rsa::private_component(&pair.private, 0), Some(n));
        assert_eq!(rsa::private_component(&pair.private, 1), Some(e));
        for i in 2..8 {
            assert!(rsa::private_component(&pair.private, i).is_some());
        }
        assert!(rsa::private_component(&pair.private, 8).is_none());
        assert!(rsa::private_component(&pair.private[1..], 0).is_none());
        let check = |kind: Kind, sk: &[u8], pk: &[u8], name: &str| {
            let secret = kind.pkcs8(sk).unwrap();
            let spki = kind.spki(pk).unwrap();
            let signature = sign(name, &secret, b"test").unwrap();
            assert_eq!(verify(name, &spki, b"test", &signature), Some(true));
            assert_eq!(verify(name, &spki, b"changed", &signature), Some(false));
            assert!(private(&secret[..secret.len() - 1]).is_none());
        };
        check(Kind::Rsa, &pair.private, &pair.public, "SHA256withRSA");
        for bits in [256, 384, 521] {
            let key = ec::generate(bits).unwrap();
            let n = ec::width(bits).unwrap();
            check(
                Kind::Ec(n),
                &key,
                &key[..1 + 2 * n],
                "SHA256withECDSAinP1363Format",
            );
        }
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn accepts_public(bytes: &[u8], ec: bool) -> bool {
    unsafe extern "C" {
        fn unjw_sec_accepts_public(data: *const u8, len: usize, ec: i32) -> i32;
    }
    // SAFETY: Swift copies only this borrowed range during the synchronous call.
    !bytes.is_empty()
        && unsafe { unjw_sec_accepts_public(bytes.as_ptr(), bytes.len(), i32::from(ec)) == 1 }
}
