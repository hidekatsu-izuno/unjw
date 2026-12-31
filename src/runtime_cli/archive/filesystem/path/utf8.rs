//! UnixPath orders and hashes unsigned UTF-8 bytes. NioPathNew has already
//! rejected unpaired surrogates, so equal UTF-16 prefixes encode identically.

fn chars(units: &[u16]) -> impl Iterator<Item = char> + '_ {
    char::decode_utf16(units.iter().copied()).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
}

pub(super) fn compare(a: &[u16], b: &[u16]) -> i32 {
    let Some(mut i) = a.iter().zip(b).position(|(x, y)| x != y) else {
        let len = |units: &[u16]| chars(units).map(char::len_utf8).sum::<usize>() as i32;
        let common = a.len().min(b.len());
        return len(&a[common..]).wrapping_sub(len(&b[common..]));
    };
    if a[i] < 128 && b[i] < 128 {
        return i32::from(a[i]) - i32::from(b[i]);
    }
    // Two supplementary characters can share just their high surrogate.
    if i > 0 && (0xd800..=0xdbff).contains(&a[i - 1]) {
        i -= 1;
    }
    let first = |units: &[u16]| chars(units).next().unwrap_or(char::REPLACEMENT_CHARACTER);
    let mut left = [0; 4];
    let mut right = [0; 4];
    first(&a[i..])
        .encode_utf8(&mut left)
        .bytes()
        .zip(first(&b[i..]).encode_utf8(&mut right).bytes())
        .find_map(|(x, y)| (x != y).then(|| i32::from(x) - i32::from(y)))
        .unwrap_or(0)
}

pub(super) fn hash(path: &[u16]) -> i32 {
    let add = |h: i32, b: u8| h.wrapping_mul(31).wrapping_add(i32::from(b));
    chars(path).fold(0, |h, c| {
        if c.is_ascii() {
            add(h, c as u8)
        } else {
            c.encode_utf8(&mut [0; 4]).bytes().fold(h, add)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_unsigned_encoded_bytes() {
        let mut paths = vec![String::new(), "prefix".into()];
        for scalar in [
            1, 127, 128, 129, 2047, 2048, 0xd7ff, 0xe000, 0xffff, 0x10000, 0x10001, 0x10040,
            0x10400, 0x10ffff,
        ] {
            let ch = char::from_u32(scalar).unwrap();
            paths.push(format!("prefix{ch}"));
            paths.push(format!("prefix{ch}/𐀀/日"));
        }
        for a in &paths {
            let left: Vec<_> = a.encode_utf16().collect();
            assert_eq!(
                hash(&left),
                a.bytes()
                    .fold(0i32, |n, b| n.wrapping_mul(31).wrapping_add(i32::from(b)))
            );
            for b in &paths {
                let right: Vec<_> = b.encode_utf16().collect();
                let expected = a
                    .bytes()
                    .zip(b.bytes())
                    .find_map(|(x, y)| (x != y).then(|| i32::from(x) - i32::from(y)))
                    .unwrap_or(a.len() as i32 - b.len() as i32);
                assert_eq!(compare(&left, &right), expected, "{a:?} {b:?}");
            }
        }
    }
}
