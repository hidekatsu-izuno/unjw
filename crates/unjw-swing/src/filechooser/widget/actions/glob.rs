//! Wildcards in the local Unix chooser. Keep the matching alphabet in UTF-16
//! code points, including isolated surrogate units. Pattern.CASE_INSENSITIVE
//! without UNICODE_CASE only folds ASCII.
#[derive(Debug)]
enum Part {
    Star,
    Any,
    Literal(u32),
    Class {
        negative: bool,
        ranges: Vec<(u32, u32)>,
    },
}

fn chars(units: &[u16]) -> impl Iterator<Item = u32> + '_ {
    char::decode_utf16(units.iter().copied()).map(|c| match c {
        Ok(c) => c as u32,
        Err(err) => err.unpaired_surrogate() as u32,
    })
}
fn fold(c: u32) -> u32 {
    if c <= 127 {
        (c as u8).to_ascii_lowercase() as u32
    } else {
        c
    }
}
fn parse(pattern: &[u16]) -> Option<Vec<Part>> {
    let mut parts = vec![];
    let mut input = chars(pattern).peekable();
    while let Some(c) = input.next() {
        match c {
            42 => {
                if !matches!(parts.last(), Some(Part::Star)) {
                    parts.push(Part::Star)
                }
            }
            63 => parts.push(Part::Any),
            92 => {
                let escaped = matches!(input.peek(), Some(42 | 63 | 91 | 93))
                    || (parts.is_empty() && input.peek() == Some(&126));
                parts.push(Part::Literal(if escaped { input.next()? } else { c }));
            }
            91 => {
                let negative = matches!(input.peek(), Some(33 | 94));
                if negative {
                    input.next();
                }
                let mut ranges = vec![];
                loop {
                    let start = input.next()?;
                    if start == 93 && !ranges.is_empty() {
                        break;
                    }
                    let mut end = start;
                    if input.peek() == Some(&45) {
                        input.next();
                        if input.peek() == Some(&93) {
                            ranges.push((45, 45));
                        } else {
                            end = input.next()?;
                            if end < start {
                                return None;
                            }
                        }
                    }
                    ranges.push((start, end));
                }
                parts.push(Part::Class { negative, ranges });
            }
            _ => parts.push(Part::Literal(c)),
        }
    }
    Some(parts)
}
fn dot(c: u32) -> bool {
    !matches!(c, 10 | 13 | 0x85 | 0x2028 | 0x2029)
}
impl Part {
    fn accepts(&self, c: u32) -> bool {
        match self {
            Self::Star | Self::Any => dot(c),
            Self::Literal(l) => fold(*l) == fold(c),
            Self::Class { negative, ranges } => {
                *negative
                    != ranges.iter().any(|&(a, b)| {
                        let range = a..=b;
                        range.contains(&c)
                            || (c <= 127
                                && (range.contains(&fold(c))
                                    || range.contains(&((c as u8).to_ascii_uppercase() as u32))))
                    })
            }
        }
    }
}
pub fn pattern(units: &[u16]) -> bool {
    units.iter().any(|&c| matches!(c, 42 | 63 | 91)) && parse(units).is_some()
}
pub fn matches(pattern: &[u16], name: &[u16]) -> bool {
    let Some(parts) = parse(pattern) else {
        return false;
    };
    // After consuming each character, row[i] means the first i pattern
    // parts matched. '*' can consume the character or skip to the next part.
    let mut row = vec![false; parts.len() + 1];
    row[0] = true;
    for (i, part) in parts.iter().enumerate() {
        row[i + 1] = row[i] && matches!(part, Part::Star);
    }
    for c in chars(name) {
        let mut previous = std::mem::replace(&mut row[0], false);
        for (i, part) in parts.iter().enumerate() {
            let accepts = if matches!(part, Part::Star) {
                row[i] || (row[i + 1] && dot(c))
            } else {
                previous && part.accepts(c)
            };
            previous = std::mem::replace(&mut row[i + 1], accepts);
        }
    }
    row[parts.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn utf(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }
    #[test]
    fn unix_file_patterns() {
        assert!(matches(&utf("a*[!0-9]?.txt"), &utf("Abc.😀.TXT")));
        assert!(!matches(&utf("a*[!0-9]?.txt"), &utf("abc5d.txt")));
        assert!(matches(&utf(r"\*.[a-c]"), &utf("*.C")));
        assert!(matches(&utf("***"), &utf("")));
        assert!(!pattern(&utf("name[")));
        assert!(!pattern(&utf("[z-a]")));
        assert!(!pattern(&utf("file.txt")));
    }
}
