//! Definite-length ASN.1 fields shared by parameter and certificate codecs.
//! Callers enforce their own constraints on tags and canonical encodings.

pub fn element(bytes: &[u8]) -> Option<(u8, usize, usize)> {
    let [tag, head, rest @ ..] = bytes else {
        return None;
    };
    let (start, length) = if *head < 128 {
        (2, usize::from(*head))
    } else {
        let octets = usize::from(*head & 127);
        if octets == 0 || octets > std::mem::size_of::<usize>() {
            return None;
        }
        let length = rest
            .get(..octets)?
            .iter()
            .fold(0usize, |acc, &byte| (acc << 8) | usize::from(byte));
        (2 + octets, length)
    };
    let end = start.checked_add(length)?;
    (end <= bytes.len()).then_some((*tag, start, end))
}

pub fn next_element<'a>(tail: &mut &'a [u8]) -> Option<(u8, &'a [u8])> {
    let (tag, start, end) = element(tail)?;
    let value = &tail[start..end];
    *tail = &tail[end..];
    Some((tag, value))
}

// Use strict length encoding only where the caller previously required
// byte-for-byte equality with a DER round trip.
pub fn canonical_field<'a>(tail: &mut &'a [u8], tag: u8) -> Option<&'a [u8]> {
    let (actual, start, end) = element(tail)?;
    if actual != tag || (start > 2 && (end - start < 128 || tail[2] == 0)) {
        return None;
    }
    let body = &tail[start..end];
    *tail = &tail[end..];
    Some(body)
}

pub fn der(tag: u8, body: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    append(tag, body, &mut bytes);
    bytes
}

pub fn append(tag: u8, body: &[u8], bytes: &mut Vec<u8>) {
    // Reserve the complete field, including long-form length bytes, before
    // writing any header. A fixed two-byte header reallocates at 128 bytes.
    let len = body.len();
    let octets = if len < 128 {
        0
    } else {
        size_of::<usize>() - (len.leading_zeros() / 8) as usize
    };
    bytes.reserve(2 + octets + len);
    bytes.push(tag);
    if octets == 0 {
        bytes.push(len as u8);
    } else {
        bytes.push(0x80 | octets as u8);
        bytes.extend_from_slice(&len.to_be_bytes()[size_of::<usize>() - octets..]);
    }
    bytes.extend_from_slice(body);
}

#[test]
fn der_length_boundaries() {
    for (len, header) in [
        (0, &[0x04, 0][..]),
        (127, &[0x04, 127]),
        (128, &[0x04, 0x81, 128]),
        (255, &[0x04, 0x81, 255]),
        (256, &[0x04, 0x82, 1, 0]),
        (65536, &[0x04, 0x83, 1, 0, 0]),
    ] {
        let body = vec![0x12; len];
        let mut bytes = der(0x04, &body);
        assert!(bytes.starts_with(header));
        append(0x05, &[], &mut bytes);
        let mut tail = bytes.as_slice();
        assert_eq!(canonical_field(&mut tail, 0x04), Some(body.as_slice()));
        assert_eq!(tail, &[0x05, 0]);
    }
}

/// The certificate and CRL accessors share this signed envelope. Keep
/// the TBS tag and length, but omit the signature BIT STRING padding count.
pub fn signed_fields(mut der: &[u8]) -> Option<(&[u8], &[u8])> {
    let mut body = canonical_field(&mut der, 0x30)?;
    let original = body;
    canonical_field(&mut body, 0x30)?;
    let tbs = &original[..original.len() - body.len()];
    canonical_field(&mut body, 0x30)?;
    let (&unused, signature) = canonical_field(&mut body, 3)?.split_first()?;
    if unused > 7 || !body.is_empty() || !der.is_empty() {
        return None;
    }
    Some((tbs, signature))
}

#[test]
fn signed_fields_borrow_the_exact_tbs() {
    let tbs = der(0x30, &[42; 130]);
    let algorithm = der(0x30, &[6, 1, 42]);
    let signed = |bits: &[u8]| der(0x30, &[&tbs[..], &algorithm, &der(3, bits)].concat());
    let valid = signed(&[0, 1, 2]);
    assert_eq!(signed_fields(&valid), Some((&tbs[..], &[1, 2][..])));
    assert!(signed_fields(&signed(&[])).is_none());
    assert!(signed_fields(&signed(&[8, 0])).is_none());
    assert!(signed_fields(&valid[..valid.len() - 1]).is_none());
    assert!(signed_fields(&[valid, vec![0]].concat()).is_none());
}

/// Borrow an X.509 extension and retain the outer OCTET STRING for Java's
/// getExtensionValue. Certificates, CRLs and revoked entries share this shape.
pub struct Extension<'a> {
    pub oid: &'a [u8],
    pub critical: bool,
    pub encoded: &'a [u8],
    pub value: &'a [u8],
}

impl<'a> Extension<'a> {
    pub fn next(rest: &mut &'a [u8]) -> Option<Self> {
        let mut body = canonical_field(rest, 0x30)?;
        let oid = canonical_field(&mut body, 6)?;
        if oid.last()? & 128 != 0
            || oid.first() == Some(&128)
            || oid.windows(2).any(|w| w[0] < 128 && w[1] == 128)
        {
            return None;
        }
        let critical = if body.first() == Some(&1) {
            match canonical_field(&mut body, 1)? {
                [0] => false,
                [255] => true,
                _ => return None,
            }
        } else {
            false
        };
        let encoded = body;
        let value = canonical_field(&mut body, 4)?;
        body.is_empty().then_some(Self {
            oid,
            critical,
            encoded,
            value,
        })
    }

    pub fn find(mut rest: &'a [u8], oid: &[u8]) -> Option<Self> {
        while !rest.is_empty() {
            let entry = Self::next(&mut rest)?;
            if entry.oid == oid {
                return Some(entry);
            }
        }
        None
    }
}

pub fn certificate_extensions(der: &[u8]) -> Option<&[u8]> {
    checked_extensions(der).filter(|list| !list.is_empty())
}

// Distinguish an absent extension list from malformed DER for usage checks.
pub(crate) fn checked_extensions(mut der: &[u8]) -> Option<&[u8]> {
    let mut body = canonical_field(&mut der, 0x30)?;
    let mut tbs = canonical_field(&mut body, 0x30)?;
    if tbs.first() == Some(&0xa0) {
        canonical_field(&mut tbs, 0xa0)?;
    }
    for tag in [2, 0x30, 0x30, 0x30, 0x30, 0x30] {
        canonical_field(&mut tbs, tag)?;
    }
    for tag in [0x81, 0x82] {
        if tbs.first() == Some(&tag) {
            canonical_field(&mut tbs, tag)?;
        }
    }
    if tbs.is_empty() && der.is_empty() {
        return Some(&[]);
    }
    let mut wrapper = canonical_field(&mut tbs, 0xa3)?;
    let list = canonical_field(&mut wrapper, 0x30)?;
    (der.is_empty() && tbs.is_empty() && wrapper.is_empty() && !list.is_empty()).then_some(list)
}

#[test]
fn extension_criticality_and_value() {
    for (flag, expected) in [(0, false), (255, true)] {
        let blob = [0x30, 9, 6, 1, 42, 1, 1, flag, 4, 1, 123];
        let ext = Extension::find(&blob, &[42]).unwrap();
        assert_eq!(ext.critical, expected);
        assert_eq!(ext.value, [123]);
        assert_eq!(ext.encoded, [4, 1, 123]);
        for n in 0..blob.len() {
            assert!(Extension::find(&blob[..n], &[42]).is_none());
        }
    }
    assert!(Extension::find(&[0x30, 9, 6, 1, 42, 1, 1, 1, 4, 1, 123], &[42]).is_none());
}

/// The extension list in a CertificateList or one revokedCertificates entry.
/// Empty means absent, while malformed fields fail the entire lookup.
pub fn crl_extensions(mut der: &[u8], entry: bool) -> Option<&[u8]> {
    let mut outer = canonical_field(&mut der, 0x30)?;
    if !der.is_empty() {
        return None;
    }
    let mut fields = if entry {
        canonical_field(&mut outer, 2)?;
        outer
    } else {
        let mut tbs = canonical_field(&mut outer, 0x30)?;
        if tbs.first() == Some(&2) {
            canonical_field(&mut tbs, 2)?;
        }
        canonical_field(&mut tbs, 0x30)?;
        canonical_field(&mut tbs, 0x30)?;
        tbs
    };
    let time = |input: &mut &[u8]| {
        let tag = *input.first()?;
        if !matches!(tag, 0x17 | 0x18) {
            return None;
        }
        canonical_field(input, tag).map(|_| ())
    };
    time(&mut fields)?;
    if !entry {
        if matches!(fields.first(), Some(0x17 | 0x18)) {
            time(&mut fields)?;
        }
        if fields.first() == Some(&0x30) {
            canonical_field(&mut fields, 0x30)?;
        }
        if fields.is_empty() {
            return Some(&[]);
        }
        let wrapper = canonical_field(&mut fields, 0xa0)?;
        if !fields.is_empty() || wrapper.is_empty() {
            return None;
        }
        fields = wrapper;
    }
    if fields.is_empty() {
        return Some(&[]);
    }
    let extensions = canonical_field(&mut fields, 0x30)?;
    (fields.is_empty() && !extensions.is_empty()).then_some(extensions)
}

/// Direct, complete CRLs cannot contain deltaCRLIndicator, issuingDistributionPoint
/// or a critical extension for which this validator has no handler.
pub fn complete_crl(der: &[u8]) -> bool {
    let Some(mut list) = crl_extensions(der, false) else {
        return false;
    };
    while !list.is_empty() {
        let Some(ext) = Extension::next(&mut list) else {
            return false;
        };
        if ext.critical || matches!(ext.oid, [85, 29, 27 | 28]) {
            return false;
        }
    }
    true
}

#[test]
fn crl_extension_boundaries() {
    fn make(id: u8, critical: bool) -> Vec<u8> {
        let mut fields = vec![2, 1, 1, 48, 0, 48, 0, 23, 0, 24, 0, 48, 0];
        let mut ext = vec![6, 3, 85, 29, id];
        if critical {
            ext.extend([1, 1, 255]);
        }
        ext.extend([4, 3, 2, 1, 1]);
        fields.extend(der(0xa0, &der(48, &der(48, &ext))));
        der(48, &der(48, &fields))
    }
    let valid = make(20, false);
    assert!(complete_crl(&valid));
    assert!(!complete_crl(&make(20, true)));
    assert!(!complete_crl(&make(27, false)));
    assert!(!complete_crl(&make(28, false)));
    assert!(!complete_crl(&valid[..valid.len() - 1]));
    assert!(complete_crl(&der(48, &der(48, &[48, 0, 48, 0, 23, 0]))));
    assert_eq!(
        crl_extensions(&[48, 5, 2, 1, 1, 23, 0], true),
        Some([].as_slice())
    );
}
