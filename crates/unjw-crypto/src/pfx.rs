//! PKCS#12 password integrity and SafeContents framing (RFC 7292).
//! Only the authenticated octets are passed to the bag decoder.
pub mod bags;
use crate::{
    der::der,
    only,
    pbes2::{self, number},
    read_element as field,
};
use zeroize::Zeroizing;

const DATA: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x07\x01";
const ENCRYPTED: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x07\x06";
const SHA256: &[u8] = b"\x60\x86\x48\x01\x65\x03\x04\x02\x01";
type Bytes = Zeroizing<Vec<u8>>;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Format,
    Password,
}

fn expand(input: &[u8], width: usize) -> Option<Bytes> {
    let size = input.len().div_ceil(width).checked_mul(width)?;
    Some(Zeroizing::new(
        input.iter().copied().cycle().take(size).collect(),
    ))
}

// Appendix B, ID=3. The MAC key is exactly one hash output, so there
// are no subsequent diversifier blocks. All hashing is performed by the OS.
fn mac(
    name: &str,
    salt: &[u8],
    rounds: u32,
    pass: Option<&str>,
    contents: &[u8],
) -> Option<Vec<u8>> {
    if !(1..=5_000_000).contains(&rounds) {
        return None;
    }
    let width = match name {
        "SHA384" | "SHA512" => 128,
        _ => 64,
    };
    let mut encoded = Bytes::default();
    if let Some(text) = pass {
        for unit in text.encode_utf16().chain([0]) {
            encoded.extend_from_slice(&unit.to_be_bytes());
        }
    }
    let salt = expand(salt, width)?;
    let password = expand(&encoded, width)?;
    let mut block =
        Zeroizing::new(crate::hash(name, &[&[3; 128][..width], &salt, &password]).ok()?);
    for _ in 1..rounds {
        block = Zeroizing::new(crate::hash(name, &[&block]).ok()?);
    }
    crate::hmac(&format!("Hmac{name}"), &block, &[contents]).ok()
}

fn verify(data: &[u8], contents: &[u8], password: &str) -> Option<bool> {
    let mut info = only(data, 0x30)?;
    let mut digest = field(&mut info, 0x30)?;
    let mut alg = field(&mut digest, 0x30)?;
    let oid = field(&mut alg, 6)?;
    if !alg.is_empty() && alg != [5, 0] {
        return None;
    }
    let name = match oid {
        b"\x2b\x0e\x03\x02\x1a" => "SHA1",
        SHA256 => "SHA256",
        b"\x60\x86\x48\x01\x65\x03\x04\x02\x02" => "SHA384",
        b"\x60\x86\x48\x01\x65\x03\x04\x02\x03" => "SHA512",
        b"\x60\x86\x48\x01\x65\x03\x04\x02\x04" => "SHA224",
        _ => return None,
    };
    let expected = only(digest, 4)?;
    let salt = field(&mut info, 4)?;
    let rounds = if info.is_empty() {
        1
    } else {
        number(&mut info)?
    };
    if !info.is_empty() {
        return None;
    }
    let actual = mac(name, salt, rounds, Some(password), contents)?;
    if crate::equal_bytes(&actual, expected) {
        return Some(true);
    }
    // Historical encoders also use a zero-length byte string for "".
    Some(
        password.is_empty()
            && crate::equal_bytes(&mac(name, salt, rounds, None, contents)?, expected),
    )
}

fn content<'a>(input: &mut &'a [u8]) -> Option<(&'static [u8], &'a [u8])> {
    let mut info = field(input, 0x30)?;
    let kind = match field(&mut info, 6)? {
        DATA => DATA,
        ENCRYPTED => ENCRYPTED,
        _ => return None,
    };
    Some((kind, only(info, 0xa0)?))
}

fn decrypt(input: &[u8], password: &str) -> Option<Bytes> {
    let mut wrapper = only(input, 0x30)?;
    if field(&mut wrapper, 2)? != [0] {
        return None;
    }
    let mut info = only(wrapper, 0x30)?;
    if field(&mut info, 6)? != DATA {
        return None;
    }
    let alg = field(&mut info, 0x30)?;
    let ciphertext = only(info, 0x80)?;
    pbes2::decrypt(
        &seq(&[der(0x30, alg), der(4, ciphertext)]),
        password.as_bytes(),
    )
}

// Probe the same envelope as load without running a password KDF,
// decrypting a safe or allocating copies of the authenticated contents.
fn envelope(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let mut file = only(bytes, 0x30)?;
    if field(&mut file, 2)? != [3] {
        return None;
    }
    let (kind, wrapped) = content(&mut file)?;
    if kind != DATA {
        return None;
    }
    let auth = only(wrapped, 4)?;
    only(auth, 0x30)?;
    if !file.is_empty() {
        let mut mac = only(file, 0x30)?;
        let mut digest = field(&mut mac, 0x30)?;
        let mut algorithm = field(&mut digest, 0x30)?;
        field(&mut algorithm, 6)?;
        only(digest, 4)?;
        field(&mut mac, 4)?;
        if !mac.is_empty() {
            only(mac, 2)?;
        }
    }
    Some((auth, file))
}

pub fn matches(bytes: &[u8]) -> bool {
    envelope(bytes).is_some()
}

pub fn read(bytes: &[u8], password: Option<&str>) -> Result<Vec<Bytes>, Error> {
    use Error::Format;
    let (auth, file) = envelope(bytes).ok_or(Format)?;
    if !file.is_empty()
        && let Some(pass) = password
        && !verify(file, auth, pass).ok_or(Format)?
    {
        return Err(Error::Password);
    }
    let mut safes = only(auth, 0x30).ok_or(Format)?;
    let mut out = Vec::new();
    while !safes.is_empty() {
        let (kind, data) = content(&mut safes).ok_or(Format)?;
        let clear = match (kind, password) {
            (DATA, _) => Zeroizing::new(only(&data, 4).ok_or(Format)?.to_vec()),
            (ENCRYPTED, None) => continue,
            (ENCRYPTED, Some(pass)) => decrypt(&data, pass).ok_or(Format)?,
            _ => return Err(Format),
        };
        only(&clear, 0x30).ok_or(Format)?;
        out.push(clear);
    }
    Ok(out)
}

fn seq(fields: &[Vec<u8>]) -> Vec<u8> {
    der(0x30, &fields.concat())
}
fn data(bytes: &[u8]) -> Vec<u8> {
    seq(&[der(6, DATA), der(0xa0, &der(4, bytes))])
}

pub fn write(keys: &[u8], certs: &[u8], password: Option<&str>) -> Option<Vec<u8>> {
    let mut safes = Vec::new();
    if !keys.is_empty() {
        safes.extend(data(&der(0x30, keys)));
    }
    let clear = der(0x30, certs);
    if let Some(pass) = password {
        let encrypted = pbes2::encrypt(&clear, pass.as_bytes())?;
        let mut blob = only(&encrypted, 0x30)?;
        let alg = field(&mut blob, 0x30)?;
        let info = seq(&[der(6, DATA), der(0x30, alg), der(0x80, only(blob, 4)?)]);
        let body = seq(&[der(2, &[0]), info]);
        safes.extend(seq(&[der(6, ENCRYPTED), der(0xa0, &body)]));
    } else {
        safes.extend(data(&clear));
    }
    let auth = der(0x30, &safes);
    let mut file = der(2, &[3]);
    file.extend(data(&auth));
    if let Some(pass) = password {
        let mut salt = [0; 20];
        crate::entropy::rand_bytes(&mut salt).ok()?;
        const COUNT: u16 = 10_000;
        let tag = mac("SHA256", &salt, COUNT.into(), Some(pass), &auth)?;
        let alg = seq(&[der(6, SHA256), der(5, &[])]);
        let digest = seq(&[alg, der(4, &tag)]);
        file.extend(seq(&[digest, der(4, &salt), der(2, &COUNT.to_be_bytes())]));
    }
    Some(der(0x30, &file))
}
