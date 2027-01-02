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
fn signer_binding(mut attrs: &[u8], cert: &[u8], expected: &[u8]) -> Option<()> {
    let mut message = false;
    let mut previous: Option<&[u8]> = None;
    let mut content = false;
    let mut bound = false;
    while !attrs.is_empty() {
        let before = attrs;
        let mut attr = field(&mut attrs, 0x30)?;
        let encoded = &before[..before.len() - attrs.len()];
        if previous.is_some_and(|value| value >= encoded) {
            return None;
        }
        previous = Some(encoded);
        let oid = field(&mut attr, 6)?;
        let set = only(attr, 0x31)?;
        match oid {
            b"\x2a\x86\x48\x86\xf7\x0d\x01\x09\x03" => {
                if content || only(set, 6)? != TST {
                    return None;
                }
                content = true;
            }
            b"\x2a\x86\x48\x86\xf7\x0d\x01\x09\x04" => {
                if message || only(set, 4)? != expected {
                    return None;
                }
                message = true;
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
    (content && bound && message).then_some(())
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
    // RFC 5652 section 5.4 signs the SET OF encoding (not the implicit
    // context tag). Verify it directly with SecKey/CNG for id-ct-TSTInfo.
    let (name, rsa_oid, ec_oid) = match signer.sha2_or_sha3? {
        1 => ("SHA256", 11, 2),
        2 => ("SHA384", 12, 3),
        3 => ("SHA512", 13, 4),
        _ => return None,
    };
    let attrs = signer.attrs?;
    signer_binding(attrs, cert.der, &hash(name, &[data]).ok()?)?;
    let signed = crate::der::der(0x31, attrs);
    let digest = hash(name, &[&signed]).ok()?;
    let mut alg = signer.signature_algorithm;
    let oid = field(&mut alg, 6)?;
    let valid = match cert.key()? {
        PublicKey::Rsa(key, _, false) => {
            let salt = if oid == crate::certificate::PSS {
                let (hash, mask, size) = crate::pss(alg)?;
                if crate::hash_name(hash) != Some(name) || crate::hash_name(mask) != Some(name) {
                    return None;
                }
                Some(u32::try_from(size).ok()?)
            } else {
                let [id] = oid.strip_prefix(b"\x2a\x86\x48\x86\xf7\x0d\x01\x01")? else {
                    return None;
                };
                if (*id != 1 && *id != rsa_oid) || (!alg.is_empty() && alg != [5, 0]) {
                    return None;
                }
                None
            };
            crate::rsa::Scheme::new(name, salt)?.verify(key, &digest, signer.signature)?
        }
        PublicKey::Ec(key, _)
            if alg.is_empty() && oid.strip_prefix(b"\x2a\x86\x48\xce\x3d\x04\x03")? == [ec_oid] =>
        {
            crate::ec::verify(key, &digest, signer.signature)?
        }
        _ => return None,
    };
    if !valid {
        return None;
    }
    #[cfg(windows)]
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
