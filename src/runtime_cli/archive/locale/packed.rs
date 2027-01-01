//! Versioned display names. A locale's compressed rows are shared across releases.
//! Parent links are separate so even an empty locale can change parents.

use flate2::read::ZlibDecoder;
use std::{io::Read, sync::OnceLock};
use unjw::java::{JavaVersion, binary_archive::LocaleSelection, data_index::Directory};

use super::names::{self, Kind};
use crate::runtime_cli::locale_data;

const HEADER: &[u8] = b"JNAM\x01\x08\x0b\x11\x15\x19";
const VERSIONS: usize = JavaVersion::ALL.len();
const ABSENT: u16 = u16::MAX;
const NO_PARENT: u16 = ABSENT - 1;

struct Row {
    key: u16,
    mask: u8,
    end: u32,
}

struct Block {
    rows: Box<[Row]>,
    text: Box<str>,
}

impl Block {
    fn decode(bytes: &[u8]) -> Self {
        let mut raw = Vec::new();
        ZlibDecoder::new(bytes)
            .read_to_end(&mut raw)
            .expect("display name block");
        let word = |i: usize| u16::from_le_bytes([raw[i], raw[i + 1]]);
        let count = usize::from(word(0));
        let mut key = 0u16;
        let mut end = 0u32;
        let mut rows = Vec::with_capacity(count);
        for i in 0..count {
            key = key.checked_add(word(2 + 2 * i)).unwrap();
            let mask = raw[2 + 2 * count + i];
            end += u32::from(word(2 + 3 * count + 2 * i));
            rows.push(Row { key, mask, end });
        }
        let text = std::str::from_utf8(&raw[2 + 5 * count..]).expect("UTF-8 display names");
        assert_eq!(end as usize, text.len());
        Self {
            rows: rows.into_boxed_slice(),
            text: text.into(),
        }
    }

    fn get(&self, key: u16, version: usize) -> Option<&str> {
        let first = self.rows.partition_point(|row| row.key < key);
        let mut start = first.checked_sub(1).map_or(0, |i| self.rows[i].end);
        for row in &self.rows[first..] {
            if row.key != key {
                break;
            }
            if row.mask & (1 << version) != 0 {
                return Some(&self.text[start as usize..row.end as usize]);
            }
            start = row.end;
        }
        None
    }
}

pub(super) struct Index<'a> {
    tags: Directory<'a>,
    keys: Directory<'a>,
    parents: &'a [[u8; 2]],
    blocks: Directory<'a>,
    decoded: Box<[OnceLock<Box<Block>>]>,
}

impl<'a> Index<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        let data = Directory::new(bytes.strip_prefix(HEADER).expect("display name header"));
        let tags = Directory::new(data.get(0));
        let keys = Directory::new(data.get(1));
        let parents = data.get(2).as_chunks::<2>().0;
        let blocks = Directory::new(data.get(3));
        assert_eq!(parents.len(), tags.len() * VERSIONS);
        assert_eq!(blocks.len(), tags.len());
        let decoded = (0..tags.len()).map(|_| OnceLock::new()).collect();
        Self {
            tags,
            keys,
            parents,
            blocks,
            decoded,
        }
    }

    fn parent(&self, id: usize, version: usize) -> u16 {
        u16::from_le_bytes(self.parents[id * VERSIONS + version])
    }

    fn block(&self, id: usize) -> Option<&Block> {
        let bytes = self.blocks.get(id);
        if bytes.is_empty() {
            return None;
        }
        Some(self.decoded[id].get_or_init(|| Box::new(Block::decode(bytes))))
    }

    pub(super) fn view(&self, locale: [&str; 4], version: usize) -> View<'_> {
        let selection = locale_data::selection();
        let id = names::select(locale, |tag| {
            let id = self.tags.find(tag)?;
            (self.parent(id, version) != ABSENT && retained(tag, selection)).then_some(id)
        });
        View {
            index: self,
            version,
            id,
            selection,
        }
    }
}

fn retained(tag: &str, selection: Option<&LocaleSelection>) -> bool {
    selection.is_none_or(|set| locale_data::matches(tag, '|', set))
}

#[derive(Clone, Copy)]
pub(super) struct View<'a> {
    index: &'a Index<'a>,
    version: usize,
    id: Option<usize>,
    selection: Option<&'a LocaleSelection>,
}

impl<'a> View<'a> {
    pub(super) fn get(&self, kind: Kind, key: &str) -> Option<&'a str> {
        let mut id = self.id?;
        let prefix = match kind {
            Kind::Language => b'L',
            Kind::Country => b'C',
            Kind::Script => b'S',
            Kind::Qualifier => b'Q',
            _ => unreachable!("not a display name"),
        };
        let code = self.index.keys.find_by(|item| {
            item[0]
                .cmp(&prefix)
                .then_with(|| item[1..].cmp(key.as_bytes()))
        })? as u16;
        loop {
            if let Some(value) = self.index.block(id).and_then(|b| b.get(code, self.version)) {
                return Some(value);
            }
            let parent = self.index.parent(id, self.version);
            if parent >= NO_PARENT {
                return None;
            }
            id = parent as usize;
            if !retained(self.index.tags.text(id), self.selection) {
                return None;
            }
        }
    }
}

// Keep the shared key IDs, copy compressed blocks without inflating them,
// and remap the retained locale IDs in every release's parent graph.
#[cfg(feature = "compiler")]
pub(in crate::runtime_cli) fn selected(bytes: &[u8], set: &LocaleSelection) -> Vec<u8> {
    use unjw::java::data_index::directory;
    let index = Index::new(bytes);
    let mut ids = vec![NO_PARENT; index.tags.len()];
    let mut kept = Vec::new();
    for (id, mapped) in ids.iter_mut().enumerate() {
        if retained(index.tags.text(id), Some(set)) {
            *mapped = u16::try_from(kept.len()).unwrap();
            kept.push(id);
        }
    }
    let mut links = Vec::new();
    for &id in &kept {
        for version in 0..VERSIONS {
            let parent = index.parent(id, version);
            let mapped = ids.get(parent as usize).copied().unwrap_or(parent);
            links.extend(mapped.to_le_bytes());
        }
    }
    let mut out = HEADER.to_vec();
    out.extend(directory(
        [
            directory(kept.iter().map(|&i| index.tags.get(i))),
            directory((0..index.keys.len()).map(|i| index.keys.get(i))),
            links,
            directory(kept.iter().map(|&i| index.blocks.get(i))),
        ]
        .into_iter(),
    ));
    out
}

#[cfg(all(test, feature = "compiler"))]
pub(in crate::runtime_cli) fn tags(bytes: &[u8]) -> Directory<'_> {
    Index::new(bytes).tags
}

#[cfg(test)]
mod tests;
