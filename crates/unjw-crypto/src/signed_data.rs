//! Borrow the fields of a DER CMS SignedData container. Reading a certificate
//! collection does not authenticate it. JAR callers separately verify each signer.
use crate::{only, read_element as field};

pub struct SignedData<'a> {
    pub encapsulated: &'a [u8],
    pub certificates: Option<&'a [u8]>,
    pub crls: Option<&'a [u8]>,
    pub signers: &'a [u8],
}

impl<'a> SignedData<'a> {
    pub fn parse(data: &'a [u8]) -> Option<Self> {
        let mut outer = only(data, 0x30)?;
        if field(&mut outer, 6)? != b"\x2a\x86\x48\x86\xf7\x0d\x01\x07\x02" {
            return None;
        }
        let mut body = only(only(outer, 0xa0)?, 0x30)?;
        if !matches!(field(&mut body, 2)?, [1..=5]) {
            return None;
        }
        let mut digests = field(&mut body, 0x31)?;
        while !digests.is_empty() {
            let mut algorithm = field(&mut digests, 0x30)?;
            field(&mut algorithm, 6)?;
        }
        let encapsulated = field(&mut body, 0x30)?;
        let mut content = encapsulated;
        field(&mut content, 6)?;
        if !content.is_empty() {
            only(content, 0xa0)?;
        }
        let certificates = if body.first() == Some(&0xa0) {
            Some(field(&mut body, 0xa0)?)
        } else {
            None
        };
        let crls = if body.first() == Some(&0xa1) {
            Some(field(&mut body, 0xa1)?)
        } else {
            None
        };
        let signers = only(body, 0x31)?;
        Some(Self {
            encapsulated,
            certificates,
            crls,
            signers,
        })
    }

    pub fn entries<T>(
        mut set: &[u8],
        mut decode: impl FnMut(&[u8]) -> Option<T>,
    ) -> Option<Vec<T>> {
        let mut entries = Vec::new();
        while !set.is_empty() {
            let before = set;
            field(&mut set, 0x30)?;
            entries.push(decode(&before[..before.len() - set.len()])?);
        }
        Some(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::der::der;

    #[test]
    fn certificate_collections_allow_no_signers_but_require_complete_sets() {
        let mut body = vec![2, 1, 1, 49, 0];
        body.extend(der(48, b"\x06\x09\x2a\x86\x48\x86\xf7\x0d\x01\x07\x01"));
        body.extend(der(160, &[48, 0, 48, 0]));
        body.extend(der(161, &[48, 0]));
        body.extend([49, 0]);
        let mut outer = b"\x06\x09\x2a\x86\x48\x86\xf7\x0d\x01\x07\x02".to_vec();
        outer.extend(der(160, &der(48, &body)));
        let mut bytes = der(48, &outer);
        let signed = SignedData::parse(&bytes).unwrap();
        assert!(signed.signers.is_empty());
        assert_eq!(
            SignedData::entries(signed.certificates.unwrap(), |_| Some(()))
                .unwrap()
                .len(),
            2
        );
        assert_eq!(signed.crls, Some(&[48, 0][..]));
        assert!(SignedData::entries(&[48, 0, 48, 1], |_| Some(())).is_none());
        for n in 0..bytes.len() {
            assert!(SignedData::parse(&bytes[..n]).is_none());
        }
        bytes.push(0);
        assert!(SignedData::parse(&bytes).is_none());
    }
}
