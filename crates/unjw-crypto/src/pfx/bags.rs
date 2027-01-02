//! Borrow SafeBag fields without letting ASN.1 SET sorting change Java attribute order.
use crate::{der::der, only, read_element as field};
const BAG: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x0c\x0a\x01";
const X509: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x09\x16\x01";

pub struct Bag<'a> {
    pub kind: u8,
    pub value: &'a [u8],
    pub attributes: &'a [u8],
}

impl<'a> Bag<'a> {
    pub fn next(input: &mut &'a [u8]) -> Option<Self> {
        let mut body = field(input, 0x30)?;
        let oid = field(&mut body, 6)?;
        let kind = match oid.strip_prefix(BAG) {
            Some([n]) => *n,
            _ => 0,
        };
        let value = field(&mut body, 0xa0)?;
        let attributes = if body.is_empty() {
            body
        } else {
            only(body, 0x31)?
        };
        Some(Self {
            kind,
            value,
            attributes,
        })
    }

    pub fn certificate(&self) -> Option<&'a [u8]> {
        let mut cert = only(self.value, 0x30)?;
        if field(&mut cert, 6)? != X509 {
            return None;
        }
        only(only(cert, 0xa0)?, 4)
    }
}

pub fn encode(kind: u8, value: &[u8], attributes: &[u8]) -> Vec<u8> {
    let mut body = der(6, &[BAG, &[kind]].concat());
    body.extend(der(0xa0, value));
    if !attributes.is_empty() {
        body.extend(der(0x31, attributes));
    }
    der(0x30, &body)
}

pub fn certificate(value: &[u8], attributes: &[u8]) -> Vec<u8> {
    let mut body = der(6, X509);
    body.extend(der(0xa0, &der(4, value)));
    encode(3, &der(0x30, &body), attributes)
}

#[test]
fn bag_order_and_bounds() {
    let attrs = [0x30, 0, 0x30, 0];
    let encoded = certificate(&[1, 2, 3], &attrs);
    let mut input = encoded.as_slice();
    let cert = Bag::next(&mut input).unwrap();
    assert!(input.is_empty());
    assert_eq!(cert.kind, 3);
    assert_eq!(cert.certificate(), Some([1, 2, 3].as_slice()));
    assert_eq!(cert.attributes, attrs);
    for end in 0..encoded.len() {
        assert!(Bag::next(&mut &encoded[..end]).is_none());
    }
}
