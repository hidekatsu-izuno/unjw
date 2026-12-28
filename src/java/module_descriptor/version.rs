//! Token ordering for java.lang.module.ModuleDescriptor.Version.

use std::cmp::Ordering;

enum Token<'a> {
    Number(i32),
    Text(&'a [u16]),
}

pub struct Version<'a> {
    sequence: Vec<Token<'a>>,
    prerelease: Vec<Token<'a>>,
    build: Vec<Token<'a>>,
}

impl<'a> Version<'a> {
    pub fn parse(raw: &'a [u16]) -> Result<Self, &'static str> {
        let Some(&first) = raw.first() else {
            return Err("Empty version string");
        };
        if !digit(first) {
            return Err("Version string does not start with a number");
        }
        let mut rest = raw;
        let sequence = tokens(&mut rest, b".", b"-+");
        let prerelease = if let Some(tail) = rest.strip_prefix(&[u16::from(b'-')]) {
            if tail.is_empty() {
                return Err("Empty pre-release");
            }
            rest = tail;
            tokens(&mut rest, b".-", b"+")
        } else {
            Vec::new()
        };
        let build = if let Some((_, tail)) = rest.split_first() {
            if tail.is_empty() {
                return Err("Empty pre-release");
            }
            rest = tail;
            tokens(&mut rest, b".-+", b"")
        } else {
            Vec::new()
        };
        Ok(Self {
            sequence,
            prerelease,
            build,
        })
    }

    pub fn compare(&self, other: &Self) -> Ordering {
        compare_tokens(&self.sequence, &other.sequence)
            .then_with(|| self.prerelease.is_empty().cmp(&other.prerelease.is_empty()))
            .then_with(|| compare_tokens(&self.prerelease, &other.prerelease))
            .then_with(|| compare_tokens(&self.build, &other.build))
    }
}

fn digit(unit: u16) -> bool {
    (u16::from(b'0')..=u16::from(b'9')).contains(&unit)
}

fn separator(unit: u16, values: &[u8]) -> bool {
    u8::try_from(unit).is_ok_and(|unit| values.contains(&unit))
}

fn tokens<'a>(rest: &mut &'a [u16], skip: &[u8], stop: &[u8]) -> Vec<Token<'a>> {
    let mut tokens = Vec::new();
    while let Some(&first) = rest.first() {
        if separator(first, stop) {
            break;
        }
        if separator(first, skip) {
            *rest = &rest[1..];
            continue;
        }
        let numeric = digit(first);
        let length = rest[1..]
            .iter()
            .position(|&unit| digit(unit) != numeric || separator(unit, b".-+"))
            .map_or(rest.len(), |end| end + 1);
        let (token, tail) = rest.split_at(length);
        tokens.push(if numeric {
            Token::Number(token.iter().fold(0_i32, |value, &unit| {
                value
                    .wrapping_mul(10)
                    .wrapping_add(i32::from(unit - u16::from(b'0')))
            }))
        } else {
            Token::Text(token)
        });
        *rest = tail;
    }
    tokens
}

fn compare_tokens(left: &[Token<'_>], right: &[Token<'_>]) -> Ordering {
    for (left, right) in left.iter().zip(right) {
        let order = match (left, right) {
            (Token::Number(left), Token::Number(right)) => left.cmp(right),
            (Token::Text(left), Token::Text(right)) => left.cmp(right),
            (Token::Number(left), Token::Text(right)) => {
                left.to_string().encode_utf16().cmp(right.iter().copied())
            }
            (Token::Text(left), Token::Number(right)) => {
                left.iter().copied().cmp(right.to_string().encode_utf16())
            }
        };
        if !order.is_eq() {
            return order;
        }
    }
    let shared = left.len().min(right.len());
    if left[shared..]
        .iter()
        .chain(&right[shared..])
        .all(|token| matches!(token, Token::Number(0)))
    {
        Ordering::Equal
    } else {
        left.len().cmp(&right.len())
    }
}

/// Hash the same token sequences as compare_recorded, ignoring leading
/// zeroes during parsing and trailing zero tokens within each component.
pub fn hash_recorded(raw: &[u16]) -> i32 {
    fn mix(hash: i32, value: i32) -> i32 {
        hash.wrapping_mul(31).wrapping_add(value)
    }
    fn text_hash(text: &[u16]) -> i32 {
        text.iter().fold(0, |hash, &ch| mix(hash, i32::from(ch)))
    }
    let Ok(version) = Version::parse(raw) else {
        return text_hash(raw);
    };
    let mut hash = i32::from(version.prerelease.is_empty());
    for mut tokens in [version.sequence, version.prerelease, version.build] {
        while matches!(tokens.last(), Some(Token::Number(0))) {
            tokens.pop();
        }
        hash = mix(hash, tokens.len() as i32);
        for token in tokens {
            let value = match token {
                Token::Number(number) => number,
                Token::Text(text) => text_hash(text),
            };
            hash = mix(hash, value);
        }
    }
    hash
}

pub fn compare_recorded(left: Option<&[u16]>, right: Option<&[u16]>) -> Ordering {
    let parsed_left = left.and_then(|raw| Version::parse(raw).ok());
    let parsed_right = right.and_then(|raw| Version::parse(raw).ok());
    match (parsed_left, parsed_right) {
        (Some(left), Some(right)) => left.compare(&right),
        (Some(_), None) => Ordering::Greater,
        (None, Some(_)) => Ordering::Less,
        (None, None) => left.cmp(&right),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_numeric_tokens_and_ignores_trailing_zeroes() {
        let compare = |left: &str, right: &str| {
            let left: Vec<_> = left.encode_utf16().collect();
            let right: Vec<_> = right.encode_utf16().collect();
            compare_recorded(Some(&left), Some(&right))
        };
        assert_eq!(compare("2.9", "2.10"), Ordering::Less);
        assert_eq!(compare("2.1-ea", "2.1"), Ordering::Less);
        assert_eq!(compare("2.1", "2.1.0"), Ordering::Equal);
        assert_eq!(compare("2.1-early+2", "2.1-early+10"), Ordering::Less);
        assert_eq!(compare("nightly", "2.1"), Ordering::Less);
    }
}
