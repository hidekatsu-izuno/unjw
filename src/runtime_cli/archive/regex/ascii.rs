//! A bounded cache of byte regexes for the nonempty ASCII subset of Java Pattern.
use std::{
    collections::VecDeque,
    fmt::Write,
    sync::{Arc, Mutex, OnceLock},
};

use unjw::wasm::archive_runtime::regex as abi;
use regex::bytes::{Regex, RegexBuilder};

use super::{
    classes::{Property, Set},
    parse::{self, Anchor, Atom, Node},
};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Full,
    Search,
}

pub(super) struct Key {
    source: Box<[u16]>,
    flags: i32,
    release: i32,
    full_fast: OnceLock<Option<Arc<Regex>>>,
    search_fast: OnceLock<Option<Arc<Regex>>>,
}

struct Entry {
    key: Arc<Key>,
    mode: Mode,
    uses: u8,
    compiled: Option<Option<Arc<Regex>>>,
}

// Bound both cold entries and compiled data. A failed translation is cached
// too. Never hold the cache lock while parsing, compiling or running a regex.
static CACHE: Mutex<VecDeque<Entry>> = Mutex::new(VecDeque::new());

impl Key {
    pub fn new(source: &[u16], flags: i32, release: i32) -> Option<Arc<Self>> {
        (1..=256).contains(&source.len()).then(|| {
            Arc::new(Self {
                source: source.into(),
                flags,
                release,
                full_fast: OnceLock::new(),
                search_fast: OnceLock::new(),
            })
        })
    }

    pub fn get_fast(self: &Arc<Self>, mode: Mode, len: usize) -> Option<&Arc<Regex>> {
        let slot = match mode {
            Mode::Full => &self.full_fast,
            Mode::Search => &self.search_fast,
        };
        if let Some(cached) = slot.get() {
            return cached.as_ref();
        }
        let compiled = self.get(mode, len)?;
        let _ = slot.set(Some(compiled));
        slot.get().and_then(|v| v.as_ref())
    }

    pub fn get(self: &Arc<Self>, mode: Mode, len: usize) -> Option<Arc<Regex>> {
        let slot = match mode {
            Mode::Full => &self.full_fast,
            Mode::Search => &self.search_fast,
        };
        if let Some(cached) = slot.get() {
            return cached.clone();
        }
        let mut cache = CACHE.lock().ok()?;
        let same = |e: &Entry| {
            e.mode == mode
                && (Arc::ptr_eq(&e.key, self)
                    || e.key.flags == self.flags
                        && e.key.release == self.release
                        && e.key.source == self.source)
        };
        let mut entry = match cache.iter().position(same) {
            Some(i) => cache.remove(i)?,
            None => Entry {
                key: self.clone(),
                mode,
                uses: 0,
                compiled: None,
            },
        };
        entry.uses = entry.uses.saturating_add(1);
        let build = entry.compiled.is_none() && (len >= 1024 || entry.uses >= 3);
        let result = entry.compiled.clone().flatten();
        cache.push_front(entry);
        cache.truncate(32);
        drop(cache);
        if !build {
            return result;
        }

        let regex = self.build(mode).map(Arc::new);
        if let Ok(mut cache) = CACHE.lock()
            && let Some(entry) = cache.iter_mut().find(|entry| same(entry))
        {
            entry.compiled = Some(regex.clone());
        }
        let _ = slot.set(regex.clone());
        regex
    }

    fn build(&self, mode: Mode) -> Option<Regex> {
        let parsed = parse::parse(&self.source, self.flags, self.release).ok()?;
        let mut pattern = String::new();
        if mode == Mode::Full {
            pattern.push_str(r"\A(?:");
        }
        emit(&parsed.node, &mut pattern, false, mode == Mode::Full)?;
        if mode == Mode::Full {
            pattern.push_str(r")\z");
        }
        let regex = RegexBuilder::new(&pattern)
            .unicode(false)
            .size_limit(128 * 1024)
            .dfa_size_limit(64 * 1024)
            .build()
            .ok()?;
        (regex.captures_len() == parsed.groups + 1).then_some(regex)
    }
}

// Only valid for Mode::Full. Every accepted atom consumes ASCII, so a
// single wider unit rules out a full match, even if its low byte matches.
pub(super) fn full_input(text: &[u16]) -> Option<Vec<u8>> {
    if !encoding_rs::mem::is_basic_latin(text) {
        return None;
    }
    Some(pack(text))
}

// Search continues after non-ASCII units. Preserve Latin-1 values exactly
// when possible, including 0x80..=0xff, which no translated atom accepts.
pub(super) fn latin1(text: &[u16]) -> Option<Vec<u8>> {
    encoding_rs::mem::is_utf16_latin1(text).then(|| pack(text))
}

fn pack(text: &[u16]) -> Vec<u8> {
    let mut bytes = vec![0; text.len()];
    encoding_rs::mem::convert_utf16_to_latin1_lossy(text, &mut bytes);
    bytes
}

// No Unicode scalar conversion: even an unpaired surrogate takes one slot.
// Every generated atom excludes the sentinel byte.
pub(super) fn project(text: &[u16]) -> Vec<u8> {
    text.iter().map(|&unit| unit.min(128) as u8).collect()
}

pub(super) fn full_pattern(source: &[u16], release: i32) -> Option<String> {
    let parsed = parse::parse(source, 0, release).ok()?;
    let mut pattern = String::from(r"\A(?:");
    emit(&parsed.node, &mut pattern, false, true)?;
    pattern.push_str(r")\z");
    Some(pattern)
}

fn emit(node: &Node, out: &mut String, repeated: bool, at_full_end: bool) -> Option<()> {
    match node {
        Node::Atom(Atom::Rune(set)) => {
            out.push('[');
            ranges(set, out)?;
            out.push(']');
        }
        Node::Atom(Atom::Anchor(Anchor::Start, _)) => {
            out.push_str(r"\A");
        }
        Node::Atom(Atom::Anchor(Anchor::LineStart, flags))
            if flags & abi::MULTILINE == 0 =>
        {
            out.push_str(r"\A");
        }
        Node::Atom(Atom::Anchor(Anchor::FinalEnd, _)) => {
            out.push_str(r"\z");
        }
        Node::Atom(Atom::Anchor(Anchor::LineEnd, flags))
            if at_full_end && flags & abi::MULTILINE == 0 =>
        {
            // In Mode::Full (\A(?:...)\z), a trailing non-multiline `$` immediately
            // preceding `\z` can only match at `\z` (never before a trailing newline).
            out.push_str(r"\z");
        }
        Node::Sequence(nodes) if !nodes.is_empty() => {
            let last = nodes.len() - 1;
            for (i, node) in nodes.iter().enumerate() {
                emit(node, out, repeated, at_full_end && i == last)?;
            }
        }
        Node::Choice(nodes) if !nodes.is_empty() => {
            out.push_str("(?:");
            for (i, node) in nodes.iter().enumerate() {
                if i != 0 {
                    out.push('|');
                }
                emit(node, out, repeated, at_full_end)?;
            }
            out.push(')');
        }
        Node::Group(_, node) if !repeated => {
            out.push('(');
            emit(node, out, false, at_full_end)?;
            out.push(')');
        }
        Node::Repeat {
            node,
            min,
            max,
            greedy: true,
            ..
        } if *min > 0 => {
            out.push_str("(?:");
            emit(node, out, true, false)?;
            out.push(')');
            if *max == usize::MAX {
                write!(out, "{{{min},}}").ok()?;
            } else {
                write!(out, "{{{min},{max}}}").ok()?;
            }
        }
        _ => return None,
    }
    Some(())
}

fn ranges(set: &Set, out: &mut String) -> Option<()> {
    match set {
        Set::Range(lo, hi, flags)
            if lo <= hi && *hi < 128 && flags & abi::CASE_INSENSITIVE == 0 =>
        {
            write!(out, r"\x{lo:02x}").ok()?;
            if hi != lo {
                write!(out, r"-\x{hi:02x}").ok()?;
            }
        }
        Set::Union(sets) if !sets.is_empty() => {
            for set in sets {
                ranges(set, out)?;
            }
        }
        Set::Property(Property::Word) => out.push_str("a-zA-Z0-9_"),
        _ => return None,
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(source: &str) -> Arc<Key> {
        Key::new(&source.encode_utf16().collect::<Vec<_>>(), 0, 25).unwrap()
    }

    #[test]
    fn ascii_regex_uses_java_offsets_and_group_numbers() {
        let re = key(r"(?<level>WARN|INFO):([0-9]+)|(ERR)")
            .build(Mode::Search)
            .unwrap();
        let input = project(&"名💻INFO:17".encode_utf16().collect::<Vec<_>>());
        let captures = re.captures(&input).unwrap();
        assert_eq!(captures.get(0).unwrap().range(), 3..10);
        assert_eq!(captures.get(1).unwrap().range(), 3..7);
        assert_eq!(captures.get(2).unwrap().range(), 8..10);
        assert!(captures.get(3).is_none());
        let choice = key("a|ab");
        assert_eq!(
            choice
                .build(Mode::Search)
                .unwrap()
                .find(b"ab")
                .unwrap()
                .end(),
            1
        );
        assert!(choice.build(Mode::Full).unwrap().is_match(b"ab"));
        assert!(!choice.build(Mode::Full).unwrap().is_match(b"abc"));
    }

    #[test]
    fn ascii_regex_falls_back_for_unsupported_nodes() {
        for pat in [
            r"(a)+",
            r"a*",
            r"a?",
            r"(?i)a",
            r"\D",
            r"(?U)\d",
            r"(?=a)",
            r"(a)\1",
            r"\p{L}",
            r"a++",
            r"a+?",
            r"[^b]",
            r"a|",
            ".",
            "名",
            r"a{99999999}",
        ] {
            assert!(key(pat).build(Mode::Search).is_none(), "{pat}");
        }
    }

    #[test]
    fn ascii_regex_reuses_only_matching_modes() {
        let k = key(r"[A-F]{2}\d+");
        assert!(k.get(Mode::Full, 5).is_none());
        assert!(k.get(Mode::Full, 5).is_none());
        let re = k.get(Mode::Full, 5).unwrap();
        assert!(re.is_match(b"AD123"));
        assert!(!re.is_match(b"!AD123"));
        assert!(k.get(Mode::Search, 4096).unwrap().is_match(b"!AD123"));
    }
}
