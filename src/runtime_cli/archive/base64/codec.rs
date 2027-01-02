//! Byte-level Base64 operations, independent of Wasm arrays.

const BASIC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const BASIC_DIGITS: [u8; 256] = digits(BASIC);
const URL_DIGITS: [u8; 256] = digits(URL);

const fn digits(alphabet: &[u8; 64]) -> [u8; 256] {
    let mut table = [u8::MAX; 256];
    let mut index = 0;
    while index < alphabet.len() {
        table[alphabet[index] as usize] = index as u8;
        index += 1;
    }
    table
}

pub fn alphabet(url: bool) -> &'static [u8; 64] {
    if url { URL } else { BASIC }
}

pub fn digit(byte: u8, url: bool) -> Option<u8> {
    let table = if url { &URL_DIGITS } else { &BASIC_DIGITS };
    let value = table[byte as usize];
    (value != u8::MAX).then_some(value)
}

pub fn invalid_separator(bytes: &[u8]) -> Option<u8> {
    bytes
        .iter()
        .copied()
        .find(|&byte| byte == b'=' || digit(byte, false).is_some())
}

pub fn encoded_length(size: usize, padding: bool, width: usize, newline: usize) -> Option<usize> {
    let tail = size % 3;
    let tail = if tail == 0 {
        0
    } else if padding {
        4
    } else {
        tail + 1
    };
    let length = (size / 3).checked_mul(4)?.checked_add(tail)?;
    if width == 0 || length == 0 {
        return Some(length);
    }
    length.checked_add(((length - 1) / width).checked_mul(newline)?)
}

pub fn encode(
    bytes: &[u8],
    url: bool,
    padding: bool,
    width: usize,
    newline: &[u8],
    output: &mut Vec<u8>,
) {
    let alphabet = alphabet(url);
    if width == 0 || newline.is_empty() {
        encode_line(bytes, alphabet, padding, output);
        return;
    }
    let mut lines = bytes.chunks(width / 4 * 3);
    if let Some(first) = lines.next() {
        encode_line(first, alphabet, padding, output);
        for line in lines {
            output.extend_from_slice(newline);
            encode_line(line, alphabet, padding, output);
        }
    }
}

fn encode_line(bytes: &[u8], alphabet: &[u8; 64], padding: bool, output: &mut Vec<u8>) {
    let (triplets, tail) = bytes.as_chunks::<3>();
    let start = output.len();
    output.resize(start + triplets.len() * 4, 0);
    let (quanta, _) = output[start..].as_chunks_mut::<4>();
    for (&[a, b, c], quantum) in triplets.iter().zip(quanta) {
        *quantum = [
            alphabet[(a >> 2) as usize],
            alphabet[((a & 3) << 4 | b >> 4) as usize],
            alphabet[((b & 15) << 2 | c >> 6) as usize],
            alphabet[(c & 63) as usize],
        ];
    }
    if !tail.is_empty() {
        let (encoded, length) = quantum(tail, alphabet, padding);
        output.extend_from_slice(&encoded[..length]);
    }
}

pub fn quantum(group: &[u8], alphabet: &[u8; 64], padding: bool) -> ([u8; 4], usize) {
    let a = group[0];
    let b = group.get(1).copied().unwrap_or(0);
    let c = group.get(2).copied().unwrap_or(0);
    let mut encoded = [
        alphabet[(a >> 2) as usize],
        alphabet[((a & 3) << 4 | b >> 4) as usize],
        b'=',
        b'=',
    ];
    if group.len() > 1 {
        encoded[2] = alphabet[((b & 15) << 2 | c >> 6) as usize];
    }
    if group.len() > 2 {
        encoded[3] = alphabet[(c & 63) as usize];
    }
    (encoded, if padding { 4 } else { group.len() + 1 })
}

#[derive(Debug)]
pub enum DecodeError {
    TooShort,
    Byte(u8),
    Padding,
    DanglingDigit,
    Trailing(usize),
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::TooShort => {
                f.write_str("Input byte[] should at least have 2 bytes for base64 bytes")
            }
            Self::Byte(byte) if byte >= 128 => {
                write!(f, "Illegal base64 character -{:x}", 256 - u16::from(byte))
            }
            Self::Byte(byte) => write!(f, "Illegal base64 character {byte:x}"),
            Self::Padding => f.write_str("Input byte array has wrong 4-byte ending unit"),
            Self::DanglingDigit => f.write_str("Last unit does not have enough valid bits"),
            Self::Trailing(offset) => {
                write!(f, "Input byte array has incorrect ending byte at {offset}")
            }
        }
    }
}

pub fn decoded_length(length: usize, padding: usize) -> usize {
    let padding = if padding == 0 {
        (4 - length % 4) % 4
    } else {
        padding
    };
    length.div_ceil(4) * 3 - padding
}

#[derive(Default)]
pub struct Decoder {
    bits: u32,
    digits: u8,
    padding: Padding,
}

#[derive(Default)]
enum Padding {
    #[default]
    None,
    SecondRequired,
    Finished,
}

impl Decoder {
    // Only complete quanta may reach the destination before padding has been
    // checked. A second '=' can be the first byte in the next guest range.
    pub fn push(
        &mut self,
        bytes: &[u8],
        url: bool,
        mime: bool,
        base: usize,
        output: &mut Vec<u8>,
    ) -> Result<(), DecodeError> {
        let mut next = 0;
        while next < bytes.len() {
            // Resume full quanta after MIME separators or a split group.
            if self.digits == 0 && matches!(self.padding, Padding::None) {
                next += decode_prefix(&bytes[next..], url, output);
                if next == bytes.len() {
                    break;
                }
            }
            let index = next;
            let byte = bytes[index];
            next += 1;
            match self.padding {
                Padding::SecondRequired => {
                    if byte != b'=' {
                        if mime && digit(byte, url).is_none() {
                            continue;
                        }
                        return Err(DecodeError::Padding);
                    }
                    self.finish(output)?;
                    continue;
                }
                Padding::Finished => {
                    if !mime || digit(byte, url).is_some() {
                        return Err(DecodeError::Trailing(base + index + usize::from(mime)));
                    }
                    continue;
                }
                Padding::None => {}
            }
            if let Some(value) = digit(byte, url) {
                self.bits = self.bits << 6 | u32::from(value);
                self.digits += 1;
                if self.digits == 4 {
                    output.extend_from_slice(&self.bits.to_be_bytes()[1..]);
                    self.bits = 0;
                    self.digits = 0;
                }
            } else if byte == b'=' {
                match self.digits {
                    0 => return Err(DecodeError::Padding),
                    2 => self.padding = Padding::SecondRequired,
                    _ => self.finish(output)?,
                }
            } else if !mime {
                return Err(DecodeError::Byte(byte));
            } else {
                // Skip a MIME separator in one pass. Padding must still go
                // through the state machine, even within an incomplete group.
                while next < bytes.len() && bytes[next] != b'=' && digit(bytes[next], url).is_none()
                {
                    next += 1;
                }
            }
        }
        Ok(())
    }

    pub fn end(&mut self, output: &mut Vec<u8>) -> Result<(), DecodeError> {
        match self.padding {
            Padding::SecondRequired => Err(DecodeError::Padding),
            Padding::Finished => Ok(()),
            Padding::None => self.finish(output),
        }
    }

    fn finish(&mut self, output: &mut Vec<u8>) -> Result<(), DecodeError> {
        match self.digits {
            1 => return Err(DecodeError::DanglingDigit),
            2 => output.push((self.bits >> 4) as u8),
            3 => output.extend_from_slice(&[(self.bits >> 10) as u8, (self.bits >> 2) as u8]),
            _ => {}
        }
        self.padding = Padding::Finished;
        Ok(())
    }
}

fn decode_prefix(bytes: &[u8], url: bool, output: &mut Vec<u8>) -> usize {
    let table = if url { &URL_DIGITS } else { &BASIC_DIGITS };
    let mut consumed = 0;
    for &[a, b, c, d] in bytes.as_chunks::<4>().0 {
        let [a, b, c, d] = [
            table[a as usize],
            table[b as usize],
            table[c as usize],
            table[d as usize],
        ];
        if (a | b | c | d) >= 64 {
            break;
        }
        output.extend_from_slice(&[a << 2 | b >> 4, b << 4 | c >> 2, c << 6 | d]);
        consumed += 4;
    }
    consumed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streaming_decode_at_every_split() {
        let expected = [0xfb, 0xff, 0xfd, 0x55, 0x00];
        for (url, padded, line, encoded) in [
            (false, true, 4, &b"+//9\r\nVQA="[..]),
            (true, false, 0, &b"-__9VQA"[..]),
        ] {
            let mut actual = Vec::new();
            encode(&expected, url, padded, line, b"\r\n", &mut actual);
            assert_eq!(actual, encoded);
            assert_eq!(
                encoded_length(expected.len(), padded, line, 2),
                Some(actual.len())
            );
            for split in 0..=encoded.len() {
                let mut dec = Decoder::default();
                let mut out = Vec::new();
                dec.push(&encoded[..split], url, !url, 0, &mut out).unwrap();
                dec.push(&encoded[split..], url, !url, split, &mut out)
                    .unwrap();
                dec.end(&mut out).unwrap();
                assert_eq!(out, expected);
            }
        }
    }
    #[test]
    fn truncated_quantum_and_illegal_separator() {
        assert_eq!(invalid_separator(b"\n+"), Some(b'+'));
        let mut decoder = Decoder::default();
        let mut out = Vec::new();
        decoder.push(b"A", false, false, 0, &mut out).unwrap();
        assert!(decoder.end(&mut out).is_err());
    }
}
