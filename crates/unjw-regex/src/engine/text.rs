//! Immutable input in Java char coordinates. Latin-1 has exactly one byte per char.
use super::{Finder, Grapheme, OnceCell, find_prefix, point_at};
use std::{ops::Range, sync::OnceLock};

#[derive(Clone, Copy, PartialEq)]
pub enum Text<'a> {
    Latin1(&'a [u8]),
    Utf16(&'a [u16]),
}

impl<'a> Text<'a> {
    pub fn len(self) -> usize {
        match self {
            Self::Latin1(s) => s.len(),
            Self::Utf16(s) => s.len(),
        }
    }

    // Replacement output is always a Java char array. Widen only the
    // selected spans, without materializing the entire Latin-1 input.
    pub fn append_range(self, range: Range<usize>, out: &mut Vec<u16>) -> bool {
        if range.start > range.end || range.end > self.len() {
            return false;
        }
        match self {
            Self::Utf16(s) => out.extend_from_slice(&s[range]),
            Self::Latin1(s) => {
                let start = out.len();
                out.resize(start + range.len(), 0);
                encoding_rs::mem::convert_latin1_to_utf16(&s[range], &mut out[start..]);
            }
        }
        true
    }

    pub(super) fn get(self, i: usize) -> Option<u16> {
        match self {
            Self::Latin1(s) => s.get(i).copied().map(u16::from),
            Self::Utf16(s) => s.get(i).copied(),
        }
    }

    pub(super) fn slice(self, range: Range<usize>) -> Self {
        match self {
            Self::Latin1(s) => Self::Latin1(&s[range]),
            Self::Utf16(s) => Self::Utf16(&s[range]),
        }
    }

    pub(super) fn point(self, i: usize, end: usize) -> (u32, usize) {
        match self {
            Self::Latin1(s) => (u32::from(s[i]), 1),
            Self::Utf16(s) => point_at(&s[..end], i),
        }
    }

    pub(super) fn literal(self, at: usize, units: &[u16]) -> bool {
        match self {
            Self::Latin1(s) => s[at..at + units.len()]
                .iter()
                .copied()
                .map(u16::from)
                .eq(units.iter().copied()),
            Self::Utf16(s) => &s[at..at + units.len()] == units,
        }
    }

    pub(super) fn scan(self, mut at: usize, limit: usize, low: u16, high: u16) -> usize {
        match self {
            Self::Latin1(s) => {
                while at < limit && (low..=high).contains(&u16::from(s[at])) {
                    at += 1;
                }
            }
            Self::Utf16(s) => {
                while at < limit && (low..=high).contains(&s[at]) {
                    at += 1;
                }
            }
        }
        at
    }

    pub(super) fn next_cluster(self, release: i32, at: usize, end: usize) -> usize {
        match self {
            // CR/LF is the only multi-unit grapheme within Latin-1.
            Self::Latin1(s) => at + 1 + usize::from(s[at] == 13 && at + 1 < end && s[at + 1] == 10),
            Self::Utf16(s) => Grapheme::new(release).next(&s[..end], at),
        }
    }

    // Only the canonical equivalence routines require contiguous UTF-16.
    pub(super) fn canonical(self, cache: &'a OnceCell<Vec<u16>>) -> &'a [u16] {
        match self {
            Self::Latin1(s) => cache.get_or_init(|| s.iter().copied().map(u16::from).collect()),
            Self::Utf16(s) => s,
        }
    }
}

pub(super) struct Prefix {
    wide: Box<Finder<'static>>,
    narrow: OnceLock<Option<Box<Finder<'static>>>>,
}

impl Prefix {
    pub(super) fn new(wide: Box<Finder<'static>>) -> Self {
        Self {
            wide,
            narrow: OnceLock::new(),
        }
    }

    pub(super) fn find(&self, text: Text<'_>) -> Option<usize> {
        match text {
            Text::Utf16(s) => find_prefix(&self.wide, s),
            Text::Latin1(s) => self
                .narrow
                .get_or_init(|| {
                    let bytes = self
                        .wide
                        .needle()
                        .chunks_exact(2)
                        .map(|b| u8::try_from(u16::from_ne_bytes([b[0], b[1]])))
                        .collect::<Result<Vec<_>, _>>()
                        .ok()?;
                    Some(Box::new(Finder::new(&bytes).into_owned()))
                })
                .as_ref()?
                .find(s),
        }
    }
}
