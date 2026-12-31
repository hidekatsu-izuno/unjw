//! Maven version ordering and hard version requirements. Maven versions are
//! not SemVer. Compare decimal strings without restricting their magnitude.
use super::{Result, component, ensure};
use std::cmp::Ordering;

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Part {
    Qualifier(u8, String),
    Number(bool, usize, String),
}

impl Part {
    fn parse(value: &str, dot: bool, followed_by_number: bool) -> Self {
        if value.bytes().all(|b| b.is_ascii_digit()) {
            let n = value.trim_start_matches('0');
            return Self::Number(dot, n.len(), n.into());
        }
        let value = value.to_ascii_lowercase();
        let rank = match value.as_str() {
            "alpha" => 0,
            "a" if followed_by_number => 0,
            "beta" => 1,
            "b" if followed_by_number => 1,
            "milestone" => 2,
            "m" if followed_by_number => 2,
            "rc" | "cr" => 3,
            "snapshot" => 4,
            "ga" | "final" | "release" => 5,
            "sp" => 6,
            _ => return Self::Qualifier(7, value),
        };
        Self::Qualifier(rank, String::new())
    }

    fn cmp_null(&self) -> Ordering {
        match self {
            Self::Qualifier(rank, _) => rank.cmp(&5),
            Self::Number(_, len, _) => len.cmp(&0),
        }
    }
}

fn parts(value: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut dot = true;
    let mut digit = false;
    for (offset, ch) in value.char_indices() {
        let sep = matches!(ch, '.' | '-' | '_');
        if sep || (start < offset && digit != ch.is_ascii_digit()) {
            parts.push(Part::parse(
                &value[start..offset],
                dot,
                !sep && ch.is_ascii_digit(),
            ));
            dot = ch == '.';
            if !dot {
                while parts
                    .last()
                    .is_some_and(|p| p.cmp_null() == Ordering::Equal)
                {
                    parts.pop();
                }
            }
            start = offset + usize::from(sep);
        }
        digit = ch.is_ascii_digit();
    }
    parts.push(Part::parse(&value[start..], dot, false));
    while parts
        .last()
        .is_some_and(|p| p.cmp_null() == Ordering::Equal)
    {
        parts.pop();
    }
    parts
}

pub(in crate::cli_config::project) fn compare(left: &str, right: &str) -> Ordering {
    let l = parts(left);
    let r = parts(right);
    for i in 0..l.len().max(r.len()) {
        let order = match (l.get(i), r.get(i)) {
            (Some(a), Some(b)) => a.cmp(b),
            (Some(a), None) => a.cmp_null(),
            (None, Some(b)) => b.cmp_null().reverse(),
            _ => unreachable!(),
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    Ordering::Equal
}

pub(super) struct Range<'a>(Vec<Interval<'a>>);
struct Interval<'a> {
    lower: &'a str,
    upper: &'a str,
    include_lower: bool,
    include_upper: bool,
}

impl<'a> Range<'a> {
    pub(super) fn parse(mut spec: &'a str) -> Result<Self> {
        let mut intervals = vec![];
        loop {
            let Some((end, closing)) = spec.match_indices([']', ')']).next() else {
                anyhow::bail!("invalid Maven version range {spec}")
            };
            ensure!(
                end > 0 && spec.starts_with(['[', '(']),
                "invalid Maven version range {spec}"
            );
            let include_lower = spec.starts_with('[');
            let include_upper = closing == "]";
            let inner = &spec[1..end];
            let (lower, upper) = if let Some((l, r)) = inner.split_once(',') {
                (l.trim(), r.trim())
            } else {
                ensure!(
                    include_lower && include_upper && !inner.trim().is_empty(),
                    "invalid exact version {spec}"
                );
                (inner.trim(), inner.trim())
            };
            ensure!(
                (lower.is_empty() || component(lower)) && (upper.is_empty() || component(upper)),
                "invalid version range {spec}"
            );
            if !lower.is_empty() && !upper.is_empty() {
                ensure!(
                    compare(lower, upper) != Ordering::Greater,
                    "reversed version range {spec}"
                );
            }
            intervals.push(Interval {
                lower,
                upper,
                include_lower,
                include_upper,
            });
            let rest = spec[end + 1..].trim();
            if rest.is_empty() {
                break;
            }
            spec = rest
                .strip_prefix(',')
                .ok_or_else(|| anyhow::anyhow!("invalid range union {spec}"))?
                .trim();
        }
        Ok(Self(intervals))
    }

    pub(super) fn exact(&self) -> Option<&'a str> {
        let [v] = self.0.as_slice() else { return None };
        (v.include_lower && v.include_upper && v.lower == v.upper && !v.lower.is_empty())
            .then_some(v.lower)
    }

    pub(super) fn contains(&self, value: &str) -> bool {
        self.0.iter().any(|v| {
            (v.lower.is_empty()
                || match compare(value, v.lower) {
                    Ordering::Less => false,
                    Ordering::Greater => true,
                    Ordering::Equal => v.include_lower,
                })
                && (v.upper.is_empty()
                    || match compare(value, v.upper) {
                        Ordering::Less => true,
                        Ordering::Greater => false,
                        Ordering::Equal => v.include_upper,
                    })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qualifier_order_and_numeric_parts() {
        for pair in [
            "1-alpha",
            "1-b1",
            "1-m1",
            "1-rc1",
            "1-SNAPSHOT",
            "1",
            "1-sp",
            "1-foo",
            "1-1",
            "1.1",
            "1.10",
            "1.9999999999999999999999",
        ]
        .windows(2)
        {
            assert!(compare(pair[0], pair[1]).is_lt(), "{pair:?}");
        }
        for other in ["1.0", "1-ga", "1-final", "1.0.0-release"] {
            assert_eq!(compare("1", other), Ordering::Equal);
        }
    }
    #[test]
    fn union_and_bounds() {
        let r = Range::parse("(,1.1),(1.1,2.0]").unwrap();
        assert!(r.contains("1.0") && r.contains("2"));
        assert!(!r.contains("1.1.0") && !r.contains("2.1"));
        assert_eq!(Range::parse("[1.1]").unwrap().exact(), Some("1.1"));
        for invalid in ["[1.1", "[2,1]", "(1)", "[1],", "[1,2,3]"] {
            assert!(Range::parse(invalid).is_err());
        }
    }
}
