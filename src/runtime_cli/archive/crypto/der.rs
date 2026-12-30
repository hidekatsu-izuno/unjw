//! Definite-length ASN.1 fields shared by parameter and certificate codecs.
//! Callers enforce their own constraints on tags and canonical encodings.

pub(super) fn element(bytes: &[u8]) -> Option<(u8, usize, usize)> {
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

pub(super) fn next_element<'a>(tail: &mut &'a [u8]) -> Option<(u8, &'a [u8])> {
    let (tag, start, end) = element(tail)?;
    let value = &tail[start..end];
    *tail = &tail[end..];
    Some((tag, value))
}

// Use strict length encoding only where the caller previously required
// byte-for-byte equality with a DER round trip.
pub(super) fn canonical_field<'a>(tail: &mut &'a [u8], tag: u8) -> Option<&'a [u8]> {
    let (actual, start, end) = element(tail)?;
    if actual != tag || (start > 2 && (end - start < 128 || tail[2] == 0)) {
        return None;
    }
    let body = &tail[start..end];
    *tail = &tail[end..];
    Some(body)
}

pub(super) fn der(tag: u8, body: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    append(tag, body, &mut bytes);
    bytes
}

pub(super) fn append(tag: u8, body: &[u8], bytes: &mut Vec<u8>) {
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
