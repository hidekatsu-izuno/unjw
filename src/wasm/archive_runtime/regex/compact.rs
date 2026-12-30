//! Compact ASCII full matches. Each run is (low, high, count).
//! Pass at most eight runs in three little-endian words without guest
//! allocations. A zero count denotes unused trailing space. Leading zero
//! instead denotes (0, low, high, separator, literal alternatives...) with
//! one or more suffix characters. The separator cannot occur in a prefix.
pub const LIMIT: usize = 255;

pub fn compile(source: &[u16]) -> Option<[i64; 3]> {
    if source.is_empty() || source.len() > LIMIT {
        return None;
    }
    let mut bytes = [0u8; LIMIT];
    for (slot, &unit) in bytes.iter_mut().zip(source) {
        *slot = u8::try_from(unit).ok().filter(u8::is_ascii)?;
    }
    let mut rest = &bytes[..source.len()];
    let mut program = [0u8; 24];
    if let Some(group) = rest.strip_prefix(b"(?:") {
        let end = group.iter().position(|&b| b == b')')?;
        let choices = &group[..end];
        let [sep @ (b':' | b'/' | b'-' | b'_' | b' '), suffix @ ..] = &group[end + 1..] else {
            return None;
        };
        let (lo, hi) = match suffix {
            [b'\\', b'd', b'+'] => (b'0', b'9'),
            [b'[', lo, b'-', hi, b']', b'+']
                if lo.is_ascii_alphanumeric() && hi.is_ascii_alphanumeric() && lo <= hi =>
            {
                (*lo, *hi)
            }
            _ => return None,
        };
        if choices.len() > 20
            || choices
                .split(|&c| c == b'|')
                .any(|word| word.is_empty() || !word.iter().all(u8::is_ascii_alphanumeric))
        {
            return None;
        }
        program[..4].copy_from_slice(&[0, lo, hi, *sep]);
        program[4..4 + choices.len()].copy_from_slice(choices);
        return Some(pack(program));
    }
    let mut used = 0;
    let mut len = 0u8;
    while !rest.is_empty() {
        let (lo, hi) = match *rest.first()? {
            b'[' => {
                let [b'[', start, b'-', end, b']', tail @ ..] = rest else {
                    return None;
                };
                if !start.is_ascii_alphanumeric() || !end.is_ascii_alphanumeric() || start > end {
                    return None;
                }
                rest = tail;
                (*start, *end)
            }
            b'\\' if rest.get(1) == Some(&b'd') => {
                rest = &rest[2..];
                (b'0', b'9')
            }
            c if c.is_ascii_alphanumeric() || matches!(c, b' ' | b'-' | b':' | b'/' | b'_') => {
                rest = &rest[1..];
                (c, c)
            }
            _ => return None,
        };
        let mut count = 1;
        if let Some(mut digits) = rest.strip_prefix(b"{") {
            count = 0u8;
            while let Some((&d, tail)) = digits.split_first().filter(|(d, _)| d.is_ascii_digit()) {
                count = count.checked_mul(10)?.checked_add(d - b'0')?;
                digits = tail;
            }
            if count == 0 {
                return None;
            }
            rest = digits.strip_prefix(b"}")?;
        }
        len = len.checked_add(count)?;
        if used != 0 && program[used - 3..used - 1] == [lo, hi] {
            program[used - 1] += count;
        } else {
            program
                .get_mut(used..used + 3)?
                .copy_from_slice(&[lo, hi, count]);
            used += 3;
        }
    }
    Some(pack(program))
}

fn pack(program: [u8; 24]) -> [i64; 3] {
    std::array::from_fn(|i| i64::from_le_bytes(program[i * 8..i * 8 + 8].try_into().unwrap()))
}

pub fn matches<U: Copy + Into<u16>>(words: [i64; 3], mut text: &[U]) -> bool {
    let mut program = [0u8; 24];
    for (dst, word) in program.chunks_exact_mut(8).zip(words) {
        dst.copy_from_slice(&word.to_le_bytes());
    }
    if program[0] == 0 {
        let Some(end) = text
            .iter()
            .take(21)
            .position(|&c| c.into() == u16::from(program[3]))
        else {
            return false;
        };
        let choices = program[4..].split(|&c| c == 0).next().unwrap();
        return end != 0
            && end + 1 < text.len()
            && choices.split(|&c| c == b'|').any(|word| {
                word.iter()
                    .copied()
                    .map(u16::from)
                    .eq(text[..end].iter().copied().map(Into::<u16>::into))
            })
            && matches_tail(words[0], &text[end + 1..]);
    }
    for run in program.chunks_exact(3) {
        let [lo, hi, count] = [run[0], run[1], run[2]];
        if count == 0 {
            break;
        }
        let Some((prefix, tail)) = text.split_at_checked(usize::from(count)) else {
            return false;
        };
        if !prefix
            .iter()
            .all(|&c| (u16::from(lo)..=u16::from(hi)).contains(&c.into()))
        {
            return false;
        }
        text = tail;
    }
    text.is_empty()
}

// A fixed program fits in the first buffer. In the variable form, every
// later chunk belongs entirely to the final character class.
pub fn variable(first: i64) -> bool {
    first as u8 == 0
}

pub fn matches_tail<U: Copy + Into<u16>>(first: i64, text: &[U]) -> bool {
    let [_, lo, hi, ..] = first.to_le_bytes();
    text.iter()
        .all(|&c| (u16::from(lo)..=u16::from(hi)).contains(&c.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn units(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn alternatives_require_a_separator_and_nonempty_tail() {
        for pattern in [
            "(?:A|):[0-9]+",
            "(?:a.*|b):[0-9]+",
            "(?:A|B):[z-a]+",
            "(?:A|B):[0-9]*",
            "(?:A|B):[0-9]+$",
            "(?:A|B).\\d+",
        ] {
            assert!(compile(&units(pattern)).is_none());
        }
        let plan = compile(&units("(?:A|AA):\\d+")).unwrap();
        for text in ["A:1", "AA:00"] {
            assert!(matches(plan, &units(text)));
        }
        for text in ["", ":1", "AA:", "A:1:", "A:１", "AAA:1"] {
            assert!(!matches(plan, &units(text)));
        }
    }

    #[test]
    fn accepts_only_complete_representable_runs() {
        for source in [
            "",
            "a*",
            "a{0}",
            "a{256}",
            "a{255}b",
            "a{2,3}",
            "a{2}+",
            "a{",
            "a{}",
            "[z-a]",
            "[a-zA-Z]",
            "[^a]",
            "a|b",
            "a.b",
            "(?i)a",
            "é",
            "abcdefghi",
        ] {
            assert!(compile(&units(source)).is_none(), "{source}");
        }
        let plan = compile(&units("ab[0-9]de[A-Z]gh")).unwrap();
        assert!(matches(plan, &units("ab0deZgh")));
        assert!(!matches(plan, &units("ab0dezgh")));
        assert!(!matches(plan, &units("ab0deZghx")));
        assert!(!matches(plan, &units("ab0deZg")));
        assert!(!matches([i64::MAX; 3], &[] as &[u16]));
    }
}
