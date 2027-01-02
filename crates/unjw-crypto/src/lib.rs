//! Provider-backed digests, MAC state, entropy and DER operations.
pub mod der;
pub mod entropy;
use der::next_element;
use unjw_host_abi::crypto as jca;
use openssl::{
    error::ErrorStack,
    hash::{Hasher, MessageDigest},
    md::{Md, MdRef},
    md_ctx::MdCtx,
    pkey::{PKey, Private},
};

pub enum Digest {
    Hash(MessageDigest, Hasher),
    Mac(&'static MdRef, Option<Hmac>),
}

pub struct Hmac {
    key: PKey<Private>,
    context: MdCtx,
}

impl Digest {
    pub fn open(family: i32, algorithm: &str, xml_hash_name: fn(&str) -> Option<&'static str>) -> Option<(i32, Self)> {
        let name = match family {
            jca::HASH => hash_name(&algorithm.to_ascii_uppercase())?,
            jca::HMAC => {
                let algorithm = algorithm.to_ascii_uppercase();
                hash_name(algorithm.strip_prefix("HMAC")?)?
            }
            jca::XML_DIGEST => xml_hash_name(algorithm)?,
            _ => return None,
        };
        let md = MessageDigest::from_name(name)?;
        // Probe the actual platform provider, which may disable individual algorithms.
        let hash = Hasher::new(md).ok()?;
        let digest = if family == jca::HMAC {
            let md = Md::from_nid(md.type_())?;
            Hmac::new(md, PKey::hmac(&[0]).ok()?).ok()?;
            Self::Mac(md, None)
        } else {
            Self::Hash(md, hash)
        };
        Some((md.size() as i32, digest))
    }

    pub fn init(&mut self, key: &[u8]) -> i32 {
        let Self::Mac(md, state) = self else {
            return jca::FAILED;
        };
        // HMAC zero-pads short keys to a full block. Use one zero byte for
        // the empty key so providers that require a key buffer can accept it.
        let key = if key.is_empty() { &[0] } else { key };
        match PKey::hmac(key).and_then(|key| Hmac::new(md, key)) {
            Ok(mac) => {
                *state = Some(mac);
                jca::OK
            }
            Err(_) => jca::INVALID_KEY,
        }
    }

    pub fn update(&mut self, input: &[u8]) -> i32 {
        match self {
            Self::Hash(_, hash) => status(hash.update(input)),
            Self::Mac(_, Some(mac)) => status(mac.context.digest_sign_update(input)),
            Self::Mac(_, None) => jca::UNINITIALIZED,
        }
    }

    pub fn finish(&mut self) -> (i32, Option<Vec<u8>>) {
        let result = match self {
            Self::Hash(_, hash) => hash.finish().map(|bytes| bytes.to_vec()),
            Self::Mac(md, Some(mac)) => mac.finish(md),
            Self::Mac(_, None) => return (jca::UNINITIALIZED, None),
        };
        match result {
            Ok(data) => (jca::OK, Some(data)),
            Err(_) => (jca::FAILED, None),
        }
    }

    pub fn reset(&mut self) -> i32 {
        match self {
            Self::Hash(md, hash) => status(Hasher::new(*md).map(|fresh| *hash = fresh)),
            Self::Mac(md, Some(mac)) => status(mac.reset(md)),
            Self::Mac(_, None) => jca::OK,
        }
    }
}

impl Hmac {
    fn new(md: &MdRef, key: PKey<Private>) -> std::result::Result<Self, ErrorStack> {
        let mut context = MdCtx::new()?;
        context.digest_sign_init(Some(md), &key)?;
        Ok(Self { key, context })
    }

    pub fn finish(&mut self, md: &MdRef) -> std::result::Result<Vec<u8>, ErrorStack> {
        let mut output = Vec::with_capacity(md.size());
        self.context.digest_sign_final_to_vec(&mut output)?;
        self.reset(md)?;
        Ok(output)
    }

    pub fn reset(&mut self, md: &MdRef) -> std::result::Result<(), ErrorStack> {
        *self = Self::new(md, self.key.clone())?;
        Ok(())
    }
}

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

pub fn pss_hashes(cert: &openssl::x509::X509Ref) -> Option<(&'static str, &'static str)> {
    let der = cert.to_der().ok()?;
    let (_, parameters) = algorithm(&der)?;
    let (digest, mask, _) = pss(parameters)?;
    Some((digest, mask))
}
#[test]
fn digest_can_restart_after_finish() {
    let (len, mut digest) = Digest::open(jca::HASH, "SHA-256", |_| None).unwrap();
    assert_eq!(len, 32);
    for _ in 0..2 {
        assert_eq!(digest.update(b"abc"), jca::OK);
        assert_eq!(digest.finish(), (jca::OK, Some(openssl::sha::sha256(b"abc").to_vec())));
    }
}
