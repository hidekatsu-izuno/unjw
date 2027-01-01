//! Whole-array UTF-8 conversions. Stop on malformed input so the caller
//! can apply the JDK release's error lengths and replacement rules.
#![forbid(unsafe_code)]

/// Encode complete UTF-16, preserving an initial BOM as ordinary text.
pub fn encode_utf8(units: &[u16]) -> Option<Vec<u8>> {
    let mut bytes = vec![0; units.len().checked_mul(3)?];
    let mut at = 0;
    let mut input = units.iter().copied();
    let trail = |v: u32| 0x80 | (v as u8 & 0x3f);
    while let Some(unit) = input.next() {
        let x = u32::from(unit);
        if x < 0x80 {
            bytes[at] = x as u8;
            at += 1;
        } else if x < 0x800 {
            bytes[at..at + 2].copy_from_slice(&[0xc0 | (x >> 6) as u8, trail(x)]);
            at += 2;
        } else if !(0xd800..=0xdfff).contains(&x) {
            bytes[at..at + 3].copy_from_slice(&[0xe0 | (x >> 12) as u8, trail(x >> 6), trail(x)]);
            at += 3;
        } else {
            let low = input.next()?.wrapping_sub(0xdc00);
            if x >= 0xdc00 || low >= 1024 {
                return None;
            }
            let point = 0x10000 + ((x - 0xd800) << 10) + u32::from(low);
            bytes[at..at + 4].copy_from_slice(&[
                0xf0 | (point >> 18) as u8,
                trail(point >> 12),
                trail(point >> 6),
                trail(point),
            ]);
            at += 4;
        }
    }
    bytes.truncate(at);
    Some(bytes)
}

/// Append a complete UTF-8 string. On failure keep only the original prefix.
pub fn append_utf8(input: &[u8], out: &mut Vec<u16>) -> bool {
    let start = out.len();
    let Some(limit) = start.checked_add(input.len()) else {
        return false;
    };
    out.resize(limit, 0);
    let count = decode(input, &mut out[start..]);
    out.truncate(start + count.unwrap_or(0));
    count.is_some()
}

// There is room for one code unit per input byte. Each iteration consumes
// one scalar, checking continuation bytes and the shortest possible encoding.
fn decode(mut src: &[u8], dst: &mut [u16]) -> Option<usize> {
    let mut w = 0;
    while let Some((&a, rest)) = src.split_first() {
        if a < 0x80 {
            dst[w] = u16::from(a);
            src = rest;
        } else if (0xe0..=0xef).contains(&a) {
            let [b, c, tail @ ..] = rest else { return None };
            let ch = (u16::from(a & 15) << 12) | (u16::from(b & 63) << 6) | u16::from(c & 63);
            if b & 0xc0 != 0x80 || c & 0xc0 != 0x80 || ch < 0x800 || (0xd800..=0xdfff).contains(&ch)
            {
                return None;
            }
            dst[w] = ch;
            src = tail;
        } else if (0xc2..=0xdf).contains(&a) {
            let [b, tail @ ..] = rest else { return None };
            if b & 0xc0 != 0x80 {
                return None;
            }
            dst[w] = (u16::from(a & 31) << 6) | u16::from(b & 63);
            src = tail;
        } else if (0xf0..=0xf4).contains(&a) {
            let [b, c, d, tail @ ..] = rest else {
                return None;
            };
            if b & 0xc0 != 0x80 || c & 0xc0 != 0x80 || d & 0xc0 != 0x80 {
                return None;
            }
            let point = (u32::from(a & 7) << 18)
                | (u32::from(b & 63) << 12)
                | (u32::from(c & 63) << 6)
                | u32::from(d & 63);
            let pair = point.wrapping_sub(0x10000);
            if pair >= 0x100000 {
                return None;
            }
            dst[w] = 0xd800 | (pair >> 10) as u16;
            w += 1;
            dst[w] = 0xdc00 | (pair as u16 & 1023);
            src = tail;
        } else {
            return None;
        }
        w += 1;
    }
    Some(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_unicode_scalar_round_trips_with_a_prefix() {
        let text: String = (0..=0x10ffff).filter_map(char::from_u32).collect();
        let units: Vec<_> = text.encode_utf16().collect();
        assert_eq!(encode_utf8(&units).as_deref(), Some(text.as_bytes()));
        let mut out = vec![0xfeff];
        assert!(append_utf8(text.as_bytes(), &mut out));
        assert_eq!(out[0], 0xfeff);
        assert_eq!(&out[1..], units);
    }

    #[test]
    fn malformed_sequences_do_not_publish_partial_output() {
        for bad in [
            &b"\x80"[..],
            b"\xc0\x80",
            b"\xc1\xbf",
            b"\xc2",
            b"\xdf\x7f",
            b"\xe0\x9f\xbf",
            b"\xed\xa0\x80",
            b"\xed\xbf\xbf",
            b"\xe1\x80",
            b"\xe1\x80\xc0",
            b"\xe1\x7f\x80",
            b"\xf0\x8f\xbf\xbf",
            b"\xf4\x90\x80\x80",
            b"\xf1\x80\x80",
            b"\xf1\x80\xff\x80",
            b"\xf1\x80\x80\x00",
            b"\xf1\xff\x80\x80",
            b"\xf5\x80\x80\x80",
            b"\xff",
        ] {
            let mut out = vec![0x1234];
            let mut input = vec![b'a'; 4096];
            input.extend_from_slice(bad);
            assert!(!append_utf8(&input, &mut out));
            assert_eq!(out, [0x1234]);
        }
        for bad in [
            &[0xd800][..],
            &[0xdbff, 0],
            &[0xd800, 0xd800],
            &[0xdc00, 0xdfff],
        ] {
            assert!(encode_utf8(bad).is_none());
        }
    }
}
