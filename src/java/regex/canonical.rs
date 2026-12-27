//! CANON_EQ keeps offsets in the original input. Never expand a sequence of
//! combining marks into all permutations or normalize the whole search region.
use crate::wasm::archive_runtime::regex as abi;
use icu_normalizer::{ComposingNormalizerBorrowed as Nfc, DecomposingNormalizerBorrowed as Nfd};

use super::{
    classes::{Set, equivalent},
    point_at,
};
use crate::java::{case_data::CaseData, grapheme::Grapheme};

pub struct Literal {
    nfd: Box<[char]>,
    flags: i32,
}

impl Literal {
    pub fn compile(cluster: &[u16], flags: i32) -> Option<Self> {
        let original = String::from_utf16(cluster).ok()?;
        let nfd = Nfd::new_nfd().normalize(&original);
        // Even a single normalized scalar can have other spellings. For
        // example, both the Greek capital omega and the ohm sign decompose to Ω.
        Some(Self {
            nfd: nfd.chars().collect(),
            flags,
        })
    }

    pub fn consume(
        &self,
        text: &[u16],
        start: usize,
        case: &CaseData,
        hit: &mut bool,
    ) -> Option<usize> {
        // Decomposition does not delete code points. The NFD length fixes
        // the only possible end, even if canonical ordering moves marks.
        let normalizer = Nfd::new_nfd();
        let mut end = start;
        let mut remaining = self.nfd.len();
        while remaining != 0 {
            if end == text.len() {
                *hit = true;
                return None;
            }
            let (point, width) = point_at(text, end);
            let ch = char::from_u32(point)?;
            let mut decomposition = normalizer.normalize_iter(std::iter::once(ch));
            let first = decomposition.next()?;
            if end == start && !equivalent(self.nfd[0] as u32, first as u32, self.flags, case) {
                return None;
            }
            let count = 1 + decomposition.count();
            remaining = remaining.checked_sub(count)?;
            end += width;
        }
        let input = char::decode_utf16(text[start..end].iter().copied()).map(|c| c.unwrap());
        let mut normalized = normalizer.normalize_iter(input);
        for &expected in &self.nfd {
            let actual = normalized.next()?;
            if !equivalent(expected as u32, actual as u32, self.flags, case) {
                return None;
            }
            // ASCII-only case folding cannot change a composed non-ASCII letter.
            if actual != expected
                && self.flags & abi::UNICODE_CASE == 0
                && text[start..end].iter().all(|&unit| unit >= 128)
            {
                return None;
            }
        }
        Some(end)
    }
}

// Character classes and Unicode properties try composed prefixes longest
// first. Save shorter alternatives for a later backtrack. A single Unicode
// scalar decomposes canonically to at most four scalars.
pub fn class_ends(
    set: &Set,
    text: &[u16],
    start: usize,
    case: &CaseData,
    mut accept: impl FnMut(usize),
) {
    let (point, width) = point_at(text, start);
    let mut end = start + width;
    let boundary = Grapheme::new(case.release).next(&text[..text.len().min(start + 10)], start);
    if end == boundary {
        if set.contains(point, case) {
            accept(end);
        }
        return;
    }
    for _ in 1..4 {
        if end >= boundary {
            break;
        }
        end += point_at(&text[..boundary], end).1;
        let Ok(prefix) = String::from_utf16(&text[start..end]) else {
            break;
        };
        let mut nfc = Nfc::new_nfc().normalize_iter(prefix.chars());
        if let Some(ch) = nfc.next()
            && nfc.next().is_none()
            && set.contains(ch as u32, case)
        {
            accept(end);
        }
    }
}

// Only materialize alternatives for legacy matching, escapes and diagnostics.
// Quoted literals use Literal above, including on Java 8.
pub fn rewrite(source: &[u16], release: i32, expand: bool) -> Option<Vec<u16>> {
    if release == 8 && expand {
        return legacy(source);
    }
    let rules = Grapheme::new(release);
    let mut out = Vec::with_capacity(source.len());
    let mut at = 0;
    let mut budget = 16384usize;
    let mut scan_classes = true;
    while at < source.len() {
        if source[at..].starts_with(&[92, 81]) {
            let tail = &source[at + 2..];
            let end = tail
                .windows(2)
                .position(|w| w == [92, 69])
                .map_or(source.len(), |n| at + 4 + n);
            out.extend_from_slice(&source[at..end]);
            at = end;
            continue;
        }
        if scan_classes && source[at] == 91 {
            let Some(end) = class_end(source, at) else {
                // Avoid rescanning the rest of a malformed nested class.
                scan_classes = false;
                continue;
            };
            let input = &source[at..end];
            if let Ok(text) = String::from_utf16(input) {
                out.extend(Nfc::new_nfc().normalize(&text).encode_utf16());
            } else {
                out.extend_from_slice(input);
            }
            at = end;
            continue;
        }
        if source[at] == 92 && matches!(source.get(at + 1), Some(91 | 92)) {
            out.extend_from_slice(&source[at..at + 2]);
            at += 2;
            continue;
        }
        if !expand || matches!(source[at], 36 | 40..=43 | 46 | 63 | 91..=94 | 123..=125) {
            out.push(source[at]);
            at += 1;
            continue;
        }
        let end = rules.next(source, at);
        let cluster = &source[at..end];
        at = end;
        if cluster.len() == 1 && cluster[0] < 128 {
            out.push(cluster[0]);
            continue;
        }
        let Ok(original) = String::from_utf16(cluster) else {
            out.extend_from_slice(cluster);
            continue;
        };
        let nfd = Nfd::new_nfd().normalize(&original);
        let mut choices = vec![original.clone()];
        if nfd.chars().nth(1).is_some_and(|ch| {
            super::classes::query(
                ch as u32,
                release,
                crate::java::identifier::CharacterProperty::Type,
            ) == 6
        }) {
            let case = CaseData::load(release).ok()?;
            let mut chars = nfd.chars();
            let first = chars.next()?;
            let mut marks = chars.collect::<Vec<_>>();
            if marks.len() > 12 {
                return None;
            }
            alternatives(first, &mut marks, &case, &mut choices, &mut budget)?;
        } else {
            let nfc = Nfc::new_nfc().normalize(&original);
            if original != nfd {
                choices.push(nfd.to_string());
            }
            if original != nfc && nfd != nfc {
                choices.push(nfc.to_string());
            }
        }
        if choices.len() == 1 {
            out.extend_from_slice(cluster);
        } else {
            out.extend("(?:".encode_utf16());
            for (i, value) in choices.iter().enumerate() {
                if i != 0 {
                    out.push(124);
                }
                out.extend(value.encode_utf16());
            }
            out.push(41);
        }
    }
    Some(out)
}

fn class_end(source: &[u16], start: usize) -> Option<usize> {
    let mut depth = 0;
    for (i, &unit) in source.iter().enumerate().skip(start) {
        if i > start && source[i - 1] == 92 {
            continue;
        }
        if unit == 91 {
            depth += 1;
        }
        if unit == 93 {
            depth -= 1;
            if depth == 0 {
                return Some(i + 1);
            }
        }
    }
    None
}

fn alternatives(
    base: char,
    marks: &mut [char],
    case: &CaseData,
    choices: &mut Vec<String>,
    budget: &mut usize,
) -> Option<()> {
    fn visit(
        base: char,
        marks: &mut [char],
        at: usize,
        case: &CaseData,
        choices: &mut Vec<String>,
        budget: &mut usize,
    ) -> Option<()> {
        *budget = budget.checked_sub(1)?;
        if at == marks.len() {
            let value: String = std::iter::once(base).chain(marks.iter().copied()).collect();
            if case.release == 8 || !choices.contains(&value) {
                if choices.len() >= 256 {
                    return None;
                }
                choices.push(value);
            }
            if let Some((&mut first, rest)) = marks.split_first_mut() {
                let mut pair = Nfc::new_nfc().normalize_iter([base, first].into_iter());
                let composed = pair.next()?;
                if let Some(second) = pair.next() {
                    // Java 8 retains duplicate alternatives when NFC changes
                    // the starter and leaves one final combining character.
                    if case.release == 8 && rest.is_empty() && (base, first) != (composed, second) {
                        choices.push(String::from_iter([composed, second]));
                    }
                } else {
                    alternatives(composed, rest, case, choices, budget)?;
                }
            }
            return Some(());
        }
        for i in at..marks.len() {
            let class = case.combining(marks[i] as u32);
            if marks[at..i]
                .iter()
                .any(|&ch| case.combining(ch as u32) == class)
            {
                continue;
            }
            marks[at..=i].rotate_right(1);
            visit(base, marks, at + 1, case, choices, budget)?;
            marks[at..=i].rotate_left(1);
        }
        Some(())
    }
    visit(base, marks, 0, case, choices, budget)
}

// Java 8 decomposes the entire source and includes the first non-mark
// following a run of marks in the alternatives outside character classes.
fn legacy(source: &[u16]) -> Option<Vec<u16>> {
    let text = String::from_utf16(source).ok()?;
    let mut chars: Vec<char> = Nfd::new_nfd().normalize_iter(text.chars()).collect();
    let case = CaseData::load(8).ok()?;
    let mark = |ch: char| {
        super::classes::query(
            ch as u32,
            8,
            crate::java::identifier::CharacterProperty::Type,
        ) == 6
    };
    let mut budget = 16384;
    let mut out = String::new();
    let mut i = 0;
    let mut class = None;
    let mut suffix = String::new();
    while i < chars.len() {
        let ch = chars[i];
        let escaped = i != 0 && chars[i - 1] == '\\';
        if ch == '[' && !escaped && class.is_none() {
            class = Some(out.len());
        } else if ch == ']'
            && !escaped
            && let Some(start) = class.take()
        {
            out.push(']');
            if !suffix.is_empty() {
                out.insert_str(start, "(?:");
                out.push_str(&suffix);
                out.push(')');
                suffix.clear();
            }
            i += 1;
            continue;
        } else if mark(ch) && !out.is_empty() {
            let base = out.pop()?;
            let start = i;
            while i < chars.len() && mark(chars[i]) {
                i += 1;
            }
            if class.is_none() && i < chars.len() {
                i += 1;
            }
            if i - start > 12 {
                return None;
            }
            let mut choices = Vec::new();
            alternatives(base, &mut chars[start..i], &case, &mut choices, &mut budget)?;
            if class.is_some() {
                suffix.push('|');
                suffix.push_str(&choices.join("|"));
            } else {
                out.push_str("(?:");
                out.push_str(&choices.join("|"));
                out.push(')');
            }
            continue;
        }
        out.push(ch);
        i += 1;
    }
    Some(out.encode_utf16().collect())
}
