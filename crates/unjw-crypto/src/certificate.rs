//! Borrowed public X.509 fields for JAR signer metadata. OS verification
//! binds each signer to the exact certificate before the archive is exposed.
use crate::read_element as field;

pub(crate) fn encoded<'a>(input: &mut &'a [u8], tag: u8) -> Option<&'a [u8]> {
    let start = *input;
    field(input, tag)?;
    Some(&start[..start.len() - input.len()])
}

fn bits(mut input: &[u8]) -> Option<u32> {
    if input.first()? & 0x80 != 0 {
        return None;
    }
    if input.first() == Some(&0) {
        input = &input[1..];
    }
    let first = *input.first()?;
    if first == 0 {
        return None;
    }
    u32::try_from(input.len())
        .ok()?
        .checked_mul(8)?
        .checked_sub(first.leading_zeros())
}

const RSA: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x01\x01";
pub const PSS: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x01\x0a";
const EC: &[u8] = b"\x2a\x86\x48\xce\x3d\x02\x01";

pub struct Certificate<'a> {
    pub der: &'a [u8],
    pub issuer: &'a [u8],
    pub subject: &'a [u8],
    pub serial: &'a [u8],
    pub validity: &'a [u8],
    version: Option<&'a [u8]>,
    extensions: &'a [u8],
    /// Complete SubjectPublicKeyInfo, including any RSA-PSS parameters.
    pub subject_public_key_info: &'a [u8],
    tbs: &'a [u8],
    signature_algorithm: &'a [u8],
    signature: &'a [u8],
}

#[derive(Clone, Copy)]
pub enum PublicKey<'a> {
    Rsa(&'a [u8], u32, bool),
    Ec(&'a [u8], u32),
    Dsa(u32),
    Ed25519(&'a [u8]),
    Ed448,
}

impl<'a> Certificate<'a> {
    pub fn parse(der: &'a [u8]) -> Option<Self> {
        let mut tail = der;
        let mut body = field(&mut tail, 0x30)?;
        if !tail.is_empty() {
            return None;
        }
        let tbs = encoded(&mut body, 0x30)?;
        let mut attrs = field(&mut &tbs[..], 0x30)?;
        let version = if attrs.first() == Some(&0xa0) {
            Some(field(&mut attrs, 0xa0)?)
        } else {
            None
        };
        let serial = field(&mut attrs, 2)?;
        let signature_algorithm = field(&mut attrs, 0x30)?;
        let issuer = field(&mut attrs, 0x30)?;
        let validity = field(&mut attrs, 0x30)?;
        let subject = field(&mut attrs, 0x30)?;
        let subject_public_key_info = encoded(&mut attrs, 0x30)?;
        if field(&mut body, 0x30)? != signature_algorithm {
            return None;
        }
        let signature = field(&mut body, 3)?.strip_prefix(&[0])?;
        if !body.is_empty() {
            return None;
        }
        Some(Self {
            der,
            issuer,
            subject,
            serial,
            validity,
            version,
            extensions: attrs,
            subject_public_key_info,
            tbs,
            signature_algorithm,
            signature,
        })
    }

    pub fn java_version(&self) -> Option<i32> {
        match self.version {
            None => Some(1),
            Some([2, 1, version @ 0..=2]) => Some(i32::from(*version) + 1),
            _ => None,
        }
    }

    pub fn key(&self) -> Option<PublicKey<'a>> {
        PublicKey::from_spki(self.subject_public_key_info)
    }

    fn decode_key(mut spki: &'a [u8]) -> Option<PublicKey<'a>> {
        let mut alg = field(&mut spki, 0x30)?;
        let oid = field(&mut alg, 6)?;
        let key = field(&mut spki, 3)?.strip_prefix(&[0])?;
        if !spki.is_empty() {
            return None;
        }
        match oid {
            RSA | PSS => {
                if oid == RSA && !alg.is_empty() && alg != [5, 0] {
                    return None;
                }
                if oid == PSS && !alg.is_empty() {
                    crate::pss(alg)?;
                }
                let mut sequence = crate::only(key, 0x30)?;
                let size = bits(field(&mut sequence, 2)?)?;
                bits(field(&mut sequence, 2)?)?;
                sequence
                    .is_empty()
                    .then_some(PublicKey::Rsa(key, size, oid == PSS))
            }
            EC => {
                let size: u32 = match field(&mut alg, 6)? {
                    b"\x2a\x86\x48\xce\x3d\x03\x01\x07" => 256,
                    b"\x2b\x81\x04\x00\x22" => 384,
                    b"\x2b\x81\x04\x00\x23" => 521,
                    _ => return None,
                };
                (alg.is_empty()
                    && key.first() == Some(&4)
                    && key.len() == 1 + 2 * size.div_ceil(8) as usize)
                    .then_some(PublicKey::Ec(key, size))
            }
            b"\x2a\x86\x48\xce\x38\x04\x01" => {
                let mut params = field(&mut alg, 0x30)?;
                Some(PublicKey::Dsa(bits(field(&mut params, 2)?)?))
            }
            b"\x2b\x65\x70" if alg.is_empty() && key.len() == 32 => Some(PublicKey::Ed25519(key)),
            b"\x2b\x65\x71" if alg.is_empty() && key.len() == 57 => Some(PublicKey::Ed448),
            _ => None,
        }
    }

    // RFC 3161 section 2.3 requires a critical, exclusive timestamp EKU.
    pub(crate) fn tsa(&self) -> Option<()> {
        let mut remaining = self.extensions;
        for tag in [0x81, 0x82] {
            if remaining.first() == Some(&tag) {
                field(&mut remaining, tag)?;
            }
        }
        let mut wrapper = field(&mut remaining, 0xa3)?;
        let mut extensions = field(&mut wrapper, 0x30)?;
        let mut found = false;
        while !extensions.is_empty() {
            let ext = crate::der::Extension::next(&mut extensions)?;
            if ext.oid != b"\x55\x1d\x25" {
                continue;
            }
            if found
                || !ext.critical
                || ext.value != b"\x30\x0a\x06\x08\x2b\x06\x01\x05\x05\x07\x03\x08"
            {
                return None;
            }
            found = true;
        }
        (found && remaining.is_empty() && wrapper.is_empty()).then_some(())
    }

    /// Additional minimums for a timestamp path accepted by the OS.
    pub fn acceptable_tsa_path(&self, anchor: bool) -> bool {
        let strong = matches!(
            self.key(),
            Some(
                PublicKey::Rsa(_, 2048.., _)
                    | PublicKey::Ec(_, 256..)
                    | PublicKey::Ed25519(_)
                    | PublicKey::Ed448
            )
        );
        if !strong || anchor {
            return strong;
        }
        let mut alg = self.signature_algorithm;
        match field(&mut alg, 6) {
            Some(PSS) => crate::pss(alg).is_some_and(|(hash, mgf, _)| {
                hash == mgf
                    && matches!(crate::hash_name(hash), Some("SHA256" | "SHA384" | "SHA512"))
            }),
            Some(
                [42, 134, 72, 134, 247, 13, 1, 1, 11..=13]
                | [42, 134, 72, 206, 61, 4, 3, 2..=4]
                | [43, 101, 112..=113],
            ) => true,
            _ => false,
        }
    }

    pub fn issued_by(&self, issuer: &Self) -> bool {
        self.issuer == issuer.subject
            && issuer.key().and_then(|key| self.verify_with_key(key)) == Some(true)
    }

    /// Check only the signature as required by Certificate.verify. Path,
    /// issuer name and validity checks belong to the caller.
    pub fn verify_spki(&self, spki: &[u8]) -> Option<bool> {
        self.verify_with_key(PublicKey::from_spki(spki)?)
    }

    /// Distinguish InvalidKeyException from an unsupported signature or a mismatch.
    pub fn verify_java(&self, spki: &[u8]) -> i32 {
        use unjw_host_abi::crypto::certificate_verify as status;
        let Some(key) = PublicKey::from_spki(spki) else {
            return status::KEY;
        };
        let Some(scheme) = self.signature_scheme() else {
            return status::ALGORITHM;
        };
        match (&scheme, &key) {
            #[cfg(target_os = "macos")]
            (Signature::Ed25519, PublicKey::Ed25519(_)) => {}
            (Signature::Rsa(_) | Signature::Pss(..), PublicKey::Rsa(..))
            | (Signature::Ecdsa(_), PublicKey::Ec(..)) => {}
            _ => return status::KEY,
        }
        match verify_signature(scheme, self.tbs, self.signature, key) {
            Some(true) => status::OK,
            Some(false) => status::MISMATCH,
            None => status::ALGORITHM,
        }
    }

    fn verify_with_key(&self, key: PublicKey<'_>) -> Option<bool> {
        verify_signature(self.signature_scheme()?, self.tbs, self.signature, key)
    }
}

impl<'a> PublicKey<'a> {
    pub fn from_spki(spki: &'a [u8]) -> Option<Self> {
        Certificate::decode_key(crate::only(spki, 0x30)?)
    }
}

/// Verify only a DER CertificateList signature. Selection, issuer eligibility,
/// critical extensions and freshness are enforced by the PKIX caller.
pub fn verify_crl(mut der: &[u8], spki: &[u8]) -> Option<bool> {
    let mut signed = field(&mut der, 0x30)?;
    let tbs = encoded(&mut signed, 0x30)?;
    let algorithm = field(&mut signed, 0x30)?;
    let signature = field(&mut signed, 3)?.strip_prefix(&[0])?;
    let key = PublicKey::from_spki(spki)?;
    if !der.is_empty() || !signed.is_empty() {
        return None;
    }
    let mut attrs = field(&mut &tbs[..], 0x30)?;
    if attrs.first() == Some(&2) && field(&mut attrs, 2)? != [1] {
        return None;
    }
    if field(&mut attrs, 0x30)? != algorithm {
        return None;
    }
    verify_signature(signature_scheme(algorithm)?, tbs, signature, key)
}

/// The parameters used by both platform signature verification and Java
/// certificate policy. A PSS mask digest is independent of the message digest.
pub enum Signature {
    Rsa(&'static str),
    Pss(&'static str, &'static str, i32),
    Ecdsa(&'static str),
    #[cfg(target_os = "macos")]
    Ed25519,
}

impl Certificate<'_> {
    pub fn signature_scheme(&self) -> Option<Signature> {
        signature_scheme(self.signature_algorithm)
    }
}

fn signature_scheme(mut alg: &[u8]) -> Option<Signature> {
    let oid = field(&mut alg, 6)?;
    if oid == PSS {
        let (hash, mask, salt) = crate::pss(alg)?;
        return Some(Signature::Pss(hash, mask, salt));
    }
    if let Some(id) = oid.strip_prefix(b"\x2a\x86\x48\x86\xf7\x0d\x01\x01") {
        if !alg.is_empty() && alg != [5, 0] {
            return None;
        }
        return Some(Signature::Rsa(match id {
            [5] => "SHA1",
            [11] => "SHA256",
            [12] => "SHA384",
            [13] => "SHA512",
            [14] => "SHA224",
            _ => return None,
        }));
    }
    if !alg.is_empty() {
        return None;
    }
    #[cfg(target_os = "macos")]
    if oid == b"\x2b\x65\x70" {
        return Some(Signature::Ed25519);
    }
    Some(Signature::Ecdsa(
        match oid.strip_prefix(b"\x2a\x86\x48\xce\x3d\x04")? {
            [1] => "SHA1",
            [3, 1] => "SHA224",
            [3, 2] => "SHA256",
            [3, 3] => "SHA384",
            [3, 4] => "SHA512",
            _ => return None,
        },
    ))
}

fn verify_signature(
    scheme: Signature,
    tbs: &[u8],
    signature: &[u8],
    key: PublicKey<'_>,
) -> Option<bool> {
    match key {
        #[cfg(target_os = "macos")]
        PublicKey::Ed25519(public) if matches!(scheme, Signature::Ed25519) => {
            crate::curve25519::verify(public, tbs, signature)
        }
        PublicKey::Rsa(public, _, false) => {
            let (name, salt) = match scheme {
                Signature::Rsa(name) => (name, None),
                Signature::Pss(hash, mask, salt) if hash == mask => {
                    (hash, Some(u32::try_from(salt).ok()?))
                }
                _ => return None,
            };
            let digest = crate::hash(name, &[tbs]).ok()?;
            crate::rsa::Scheme::new(name, salt)?.verify(public, &digest, signature)
        }
        PublicKey::Ec(public, _) => {
            let Signature::Ecdsa(name) = scheme else {
                return None;
            };
            let digest = crate::hash(name, &[tbs]).ok()?;
            crate::ec::verify(public, &digest, signature)
        }
        _ => None,
    }
}
