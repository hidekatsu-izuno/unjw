//! Check the signed RFC 3161 evidence. Establishing trust in the returned
//! TSA chain at the claimed time is a separate, mandatory OS policy check.
use super::Metadata;
use crate::{certificate::PublicKey, der::canonical_field as field, hash};
const TST: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x09\x10\x01\x04";
pub struct Evidence<'a> {
    pub time: &'a str,
    pub certificates: Vec<Vec<u8>>,
}

fn only(data: &[u8], tag: u8) -> Option<&[u8]> {
    let mut rest = data;
    let value = field(&mut rest, tag)?;
    rest.is_empty().then_some(value)
}
fn digest(input: &mut &[u8]) -> Option<&'static str> {
    let mut alg = field(input, 0x30)?;
    let id = field(&mut alg, 6)?;
    if !alg.is_empty() && alg != [5, 0] {
        return None;
    }
    match id.strip_prefix(b"\x60\x86\x48\x01\x65\x03\x04\x02")? {
        [1] => Some("SHA256"),
        [2] => Some("SHA384"),
        [3] => Some("SHA512"),
        _ => None,
    }
}
fn signer_binding(mut attrs: &[u8], cert: &[u8]) -> Option<()> {
    let mut content = false;
    let mut bound = false;
    while !attrs.is_empty() {
        let mut attr = field(&mut attrs, 0x30)?;
        let oid = field(&mut attr, 6)?;
        let set = only(attr, 0x31)?;
        match oid {
            b"\x2a\x86\x48\x86\xf7\x0d\x01\x09\x03" => {
                if content || only(set, 6)? != TST {
                    return None;
                }
                content = true;
            }
            // ESS signingCertificate and signingCertificateV2
            b"\x2a\x86\x48\x86\xf7\x0d\x01\x09\x10\x02\x0c"
            | b"\x2a\x86\x48\x86\xf7\x0d\x01\x09\x10\x02\x2f" => {
                if bound {
                    return None;
                }
                let mut ids = only(only(set, 0x30)?, 0x30)?;
                let mut id = field(&mut ids, 0x30)?;
                let name = if oid.last() == Some(&12) {
                    "SHA1"
                } else if id.first() == Some(&0x30) {
                    digest(&mut id)?
                } else {
                    "SHA256"
                };
                // Signer-only ESS records. More complex issuer or chain
                // restrictions require extra verification, so decline them.
                if !ids.is_empty() || only(id, 4)? != hash(name, &[cert]).ok()? {
                    return None;
                }
                bound = true;
            }
            _ => {}
        }
    }
    (content && bound).then_some(())
}

pub fn authenticate<'a>(token: &'a [u8], signature: &[u8]) -> Option<Evidence<'a>> {
    let meta = Metadata::parse(token)?;
    let [signer] = meta.signers.as_slice() else {
        return None;
    };
    if signature.is_empty() || !matches!(signer.sha2_or_sha3, Some(1..=3)) {
        return None;
    }
    let cert = meta.certs.get(signer.leaf)?;
    cert.tsa()?;
    match cert.key()? {
        PublicKey::Rsa(_, bits, _) if bits >= 2048 => {}
        PublicKey::Ec(_, bits) if bits >= 256 => {}
        _ => return None,
    }
    signer_binding(signer.attrs?, cert.der)?;
    let mut encapsulated = meta.encapsulated;
    if field(&mut encapsulated, 6)? != TST {
        return None;
    }
    let data = only(only(encapsulated, 0xa0)?, 4)?;
    let mut info = only(data, 0x30)?;
    if field(&mut info, 2)? != [1] || field(&mut info, 6)?.is_empty() {
        return None;
    }
    let mut imprint = field(&mut info, 0x30)?;
    let algorithm = digest(&mut imprint)?;
    if only(imprint, 4)? != hash(algorithm, &[signature]).ok()? {
        return None;
    }
    if field(&mut info, 2)?.is_empty() {
        return None;
    }
    let time = std::str::from_utf8(field(&mut info, 24)?).ok()?;
    for tag in [0x30, 1, 2, 0xa0] {
        if info.first() == Some(&tag) {
            field(&mut info, tag)?;
        }
    }
    if !info.is_empty() {
        return None;
    }
    let mut certificates = vec![cert.der.to_vec()];
    super::platform(token, data, &certificates, true)?;
    certificates.extend(
        meta.certs
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != signer.leaf)
            .map(|(_, c)| c.der.to_vec()),
    );
    Some(Evidence { time, certificates })
}

#[test]
fn signed_timestamp_is_bound_to_the_exact_signature() {
    let token = include_bytes!("../../tests/timestamp.der");
    let signature = b"test signature bytes";
    let evidence = authenticate(token, signature).unwrap();
    assert_eq!(evidence.time, "20270102095539Z");
    assert_eq!(evidence.certificates.len(), 2);
    assert!(authenticate(token, b"different").is_none());
    let mut changed = token.to_vec();
    *changed.last_mut().unwrap() ^= 1;
    assert!(authenticate(&changed, signature).is_none());
}
