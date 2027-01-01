use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
};

use anyhow::{Context, Result};
use wasm_encoder::DataSection;

/// String units in a passive segment. Offsets count bytes and lengths count Java chars.
pub(super) struct TextData {
    pub segment: u32,
    pub offset: i32,
    pub length: i32,
}

#[derive(Default)]
pub(super) struct PassiveData {
    segments: Vec<Vec<u8>>,
    text: Option<u32>,
    latin: Option<u32>,
    immutable: HashMap<u64, u32>,
}

impl PassiveData {
    pub fn len(&self) -> u32 {
        self.segments.len() as u32
    }

    fn push(&mut self, bytes: Vec<u8>) -> u32 {
        let index = self.len();
        self.segments.push(bytes);
        index
    }

    // The segment is immutable. Every array.new_data still creates a
    // distinct Java array. No consumer emits data.drop for these segments.
    pub fn append(&mut self, bytes: Vec<u8>) -> u32 {
        // Split artifacts own their data independently.
        if crate::wasm::split::enabled() {
            return self.push(bytes);
        }
        let mut hasher = DefaultHasher::new();
        bytes.hash(&mut hasher);
        let key = hasher.finish();
        if let Some(&id) = self.immutable.get(&key)
            && self.segments[id as usize] == bytes
        {
            return id;
        }
        let id = self.push(bytes);
        self.immutable.insert(key, id);
        id
    }

    pub fn append_utf16(&mut self, units: &[u16]) -> Result<TextData> {
        self.append_text(units, false)
    }

    // Separate segment pools also keep each literal dispatch batch uniform.
    pub fn append_text(&mut self, units: &[u16], latin: bool) -> Result<TextData> {
        const TEXT_SEGMENT_BYTES: usize = 8 * 1024 * 1024;
        let length = i32::try_from(units.len()).context("oversized UTF-16 data")?;
        let byte_count = if latin {
            units.len()
        } else {
            std::mem::size_of_val(units)
        };
        let current = if latin { self.latin } else { self.text };
        let reusable = current.filter(|&index| {
            let segment = &self.segments[index as usize];
            !crate::wasm::split::enabled()
                && byte_count <= TEXT_SEGMENT_BYTES.saturating_sub(segment.len())
        });
        let segment = reusable.unwrap_or_else(|| {
            // Text grows in place. Never put this segment in the immutable
            // index, even for an initially empty string.
            let index = self.push(Vec::new());
            if latin {
                self.latin = Some(index);
            } else {
                self.text = Some(index);
            }
            index
        });
        let bytes = &mut self.segments[segment as usize];
        let offset = i32::try_from(bytes.len()).context("oversized UTF-16 segment offset")?;
        if latin {
            debug_assert!(units.iter().all(|&unit| unit <= 255));
            bytes.extend(units.iter().map(|&unit| unit as u8));
        } else {
            bytes.extend(units.iter().copied().flat_map(u16::to_le_bytes));
        }
        Ok(TextData {
            segment,
            offset,
            length,
        })
    }

    pub fn finish(self) -> DataSection {
        let mut data = DataSection::new();
        for bytes in self.segments {
            data.passive(bytes);
        }
        data
    }
}

#[cfg(test)]
mod tests {
    use wasm_encoder::Module;
    use wasmparser::{Parser, Payload};

    use super::*;

    #[test]
    fn immutable_segments_share_bytes_but_never_alias_growing_text() {
        let mut data = PassiveData::default();
        let empty = data.append(Vec::new());
        let text = data.append_utf16(&[]).unwrap().segment;
        assert_ne!(text, empty);
        let id = data.append(vec![1, 2]);
        assert_eq!(id, data.append(vec![1, 2]));
        assert_ne!(id, data.append(vec![2, 1]));
        data.append_utf16(&[0x0201, 0x0403]).unwrap();
        assert_eq!(data.segments[id as usize], [1, 2]);
        assert!(data.segments[empty as usize].is_empty());
    }

    #[test]
    fn compact_strings_keep_widths_separate_and_preserve_code_units() {
        let mut data = PassiveData::default();
        let narrow = data.append_text(&[0, 0x80, 0xff], true).unwrap();
        let wide = data.append_utf16(&[0x100, 0xd800]).unwrap();
        let next = data.append_text(&[0xe9], true).unwrap();
        assert_ne!(narrow.segment, wide.segment);
        assert_eq!(next.segment, narrow.segment);
        assert_eq!((next.offset, next.length), (3, 1));
        assert_eq!(data.segments[narrow.segment as usize], [0, 128, 255, 233]);
        assert_eq!(data.segments[wide.segment as usize], [0, 1, 0, 216]);
    }

    #[test]
    fn utf16_slices_use_byte_offsets_and_keep_other_segment_indices() {
        let mut data = PassiveData::default();
        let first = data.append_utf16(&[0x00e9, 0xd800]).unwrap();
        let binary = data.append(vec![0x55]);
        let second = data.append_utf16(&[0x203b]).unwrap();
        let empty = data.append_utf16(&[]).unwrap();
        assert_eq!((first.segment, first.offset, first.length), (0, 0, 2));
        assert_eq!(binary, 1);
        assert_eq!((second.segment, second.offset, second.length), (0, 4, 1));
        assert_eq!((empty.segment, empty.offset, empty.length), (0, 6, 0));

        let mut module = Module::new();
        module.section(&data.finish());
        let bytes = module.finish();
        let segments = Parser::new(0)
            .parse_all(&bytes)
            .find_map(|section| match section.unwrap() {
                Payload::DataSection(segments) => Some(segments),
                _ => None,
            })
            .unwrap()
            .into_iter()
            .map(|segment| segment.unwrap().data)
            .collect::<Vec<_>>();
        assert_eq!(segments, [b"\xe9\x00\x00\xd8\x3b\x20".as_slice(), b"\x55"]);
    }
}
