//! OpenJDK's rule tables for word, line, sentence, and legacy character breaks.

use super::super::string_case::point_at;
use unjw::wasm::archive_runtime::break_iterator as abi;

const BMP_BLOCK_BITS: usize = 7;
const IGNORE: u8 = u8::MAX;

struct Machine {
    states: &'static [u8],
    reverse: &'static [u8],
    accepting: &'static [u8],
    lookahead: &'static [u8],
    dictionary_categories: &'static [u8],
    categories: usize,
}

pub(in crate::runtime_cli::archive) struct Rules {
    machine: &'static Machine,
    root: &'static [u16; 0x110000 / 4096],
    pub checksum: i64,
}

include!(concat!(env!("OUT_DIR"), "/break_rules.rs"));

impl Rules {
    pub fn load(release_index: usize, kind: i32, thai: bool) -> Self {
        load_rules(release_index, kind, thai)
    }

    fn category(&self, code: u32) -> u8 {
        let code = code as usize;
        let group = self.root[code >> 12] as usize;
        let page = GROUPS[group][(code >> 8) & 15] as usize;
        let block = PAGES[page][(code >> 4) & 15] as usize;
        BLOCKS[block][code & 15]
    }

    fn is_dictionary_category(&self, category: u8) -> bool {
        self.machine
            .dictionary_categories
            .get(usize::from(category))
            .is_some_and(|&flag| flag != 0)
    }

    pub(super) fn is_dictionary_character(&self, code: u32) -> bool {
        self.is_dictionary_category(self.category(code))
    }

    pub fn next(&self, text: &[u16], begin: usize) -> usize {
        self.scan(text, begin, false).0
    }

    // An apostrophe within a word follows the same line-break rules as
    // ASCII apostrophe. Leave closing quotation marks in their own class.
    fn category_at(&self, text: &[u16], at: usize, code: u32, line: bool) -> u8 {
        let alphanumeric = |cp| char::from_u32(cp).is_some_and(char::is_alphanumeric);
        if line
            && code == 0x2019
            && at > 0
            && at + 1 < text.len()
            && alphanumeric(super::super::string_case::point_before(text, at).0)
            && alphanumeric(point_at(text, at + 1).0)
        {
            return self.category(u32::from(b'\''));
        }
        self.category(code)
    }

    // Find a safe forward restart before the requested offset, without
    // assuming the left edge of a partial window is itself a boundary.
    pub(super) fn restart(&self, text: &[u16], mut cursor: usize, line: bool) -> Option<usize> {
        let mut state = 1;
        let mut right = 0;
        while cursor > 0 {
            let (code, width) = super::super::string_case::point_before(text, cursor);
            let before = cursor - width;
            if before == 0 || code == 0xffff {
                return None;
            }
            let category = self.category_at(text, before, code, line);
            if category != IGNORE {
                state = usize::from(
                    self.machine.reverse[state * self.machine.categories + usize::from(category)],
                );
                if state == 0 {
                    return Some(if right == IGNORE { before } else { cursor });
                }
            }
            right = category;
            cursor = before;
        }
        None
    }

    pub(super) fn scan(&self, text: &[u16], begin: usize, line: bool) -> (usize, usize, bool) {
        let mut cursor = begin;
        let mut boundary = begin + point_at(text, begin).1;
        let mut dictionary_chars = 0;
        let mut pending = None;
        let mut state = 1;
        while cursor < text.len() && state != 0 {
            let (code, width) = point_at(text, cursor);
            if code == 0xffff {
                state = 0;
                break;
            }
            let category = self.category_at(text, cursor, code, line);
            cursor += width;
            if category != IGNORE {
                dictionary_chars += usize::from(self.is_dictionary_category(category));
                let index = state * self.machine.categories + usize::from(category);
                state = usize::from(self.machine.states[index]);
            }
            if self.machine.lookahead[state] != 0 {
                if self.machine.accepting[state] == 0 {
                    pending = Some(cursor);
                } else if let Some(pending) = pending {
                    boundary = pending;
                }
            } else if self.machine.accepting[state] != 0 {
                boundary = cursor;
            }
        }
        let boundary = if pending == Some(text.len()) {
            text.len()
        } else {
            boundary
        };
        (boundary, dictionary_chars, state == 0)
    }
}

pub(super) fn category(
    bmp_index: &[[u8; 2]],
    bmp: &[u8],
    supplementary: &[[u8; 4]],
    code: u32,
) -> u8 {
    if code <= 0xffff {
        let block = code as usize >> BMP_BLOCK_BITS;
        let offset = code as usize & ((1 << BMP_BLOCK_BITS) - 1);
        bmp[usize::from(u16::from_be_bytes(bmp_index[block])) + offset]
    } else {
        let index = supplementary.partition_point(|entry| u32::from_be_bytes(*entry) >> 8 <= code);
        supplementary[index - 1][3]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_rules_match_every_openjdk_table() {
        for (kind, thai, stem) in [
            (abi::CHARACTER, false, "break-iterator/character"),
            (abi::WORD, false, "word-break"),
            (abi::WORD, true, "word-break-th"),
            (abi::LINE, false, "break-iterator/line"),
            (abi::LINE, true, "break-iterator/line-th"),
            (abi::SENTENCE, false, "break-iterator/sentence"),
        ] {
            for (index, release) in [8, 11, 17, 21, 25].into_iter().enumerate() {
                if kind == abi::CHARACTER && release >= 21 {
                    continue;
                }
                let name = format!("{stem}-{release}.bin");
                let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("src/runtime_data")
                    .join(&name);
                let data = std::fs::read(source).unwrap();
                let rules = Rules::load(index, kind, thai);
                let machine = rules.machine;
                let lengths = data[12..40].as_chunks::<4>().0;
                let count = |i: usize| u32::from_be_bytes(lengths[i]) as usize;
                assert_eq!(
                    rules.checksum,
                    i64::from_be_bytes(data[40..48].try_into().unwrap())
                );
                assert_eq!(machine.categories, count(0) / count(2));
                assert!(
                    machine
                        .states
                        .iter()
                        .copied()
                        .map(u16::from)
                        .eq(data[48..48 + count(0) * 2]
                            .chunks_exact(2)
                            .map(|s| u16::from_be_bytes([s[0], s[1]])))
                );
                assert!(
                    machine
                        .reverse
                        .iter()
                        .copied()
                        .map(u16::from)
                        .eq(data[48 + count(0) * 2..48 + 2 * (count(0) + count(1))]
                            .chunks_exact(2)
                            .map(|s| u16::from_be_bytes([s[0], s[1]])))
                );
                let (accepting, rest) = data[48 + 2 * (count(0) + count(1))..].split_at(count(2));
                let (lookahead, rest) = rest.split_at(count(3));
                assert_eq!(machine.accepting, accepting);
                assert_eq!(machine.lookahead, lookahead);
                let (index, rest) = rest.split_at(1024);
                let (bmp, rest) = rest.split_at(count(4));
                let (ranges, dict) = rest.split_at(count(5) * 4);
                assert_eq!(machine.dictionary_categories, dict);
                let offsets = index.as_chunks::<2>().0;
                for code in 0..0x10000 {
                    assert_eq!(
                        rules.category(code),
                        category(offsets, bmp, &[], code),
                        "{name} U+{code:04X}"
                    );
                }
                // Walk the original ranges, including duplicate starts and the end sentinel.
                for pair in ranges.as_chunks::<4>().0.windows(2) {
                    let start = u32::from_be_bytes(pair[0]) >> 8;
                    let end = u32::from_be_bytes(pair[1]) >> 8;
                    for code in start..end {
                        assert_eq!(rules.category(code), pair[0][3], "{name} U+{code:04X}");
                    }
                }
            }
        }
    }
}
