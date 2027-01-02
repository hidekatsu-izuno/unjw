//! Numeric shaping operates in place on UTF-16 code units, preserving indices.
use super::*;
use unjw::wasm::archive_runtime::numeric::NAMES;
use unicode_bidi::{
    BidiClass::{AL, L, R},
    bidi_class,
};

// Decimal zero (one minus one for Ethiopic), script start and exclusive end.
const DIGITS: [(u16, u16, u16); 37] = [
    (0x30, 0, 0x300),
    (0x660, 0x600, 0x780),
    (0x6f0, 0x600, 0x780),
    (0x966, 0x900, 0x980),
    (0x9e6, 0x980, 0xa00),
    (0xa66, 0xa00, 0xa80),
    (0xae6, 0xa80, 0xb00),
    (0xb66, 0xb00, 0xb80),
    (0xbe6, 0xb80, 0xc00),
    (0xc66, 0xc00, 0xc80),
    (0xce6, 0xc80, 0xd00),
    (0xd66, 0xd00, 0xd80),
    (0xe50, 0xe00, 0xe80),
    (0xed0, 0xe80, 0xf00),
    (0xf20, 0xf00, 0x1000),
    (0x1040, 0x1000, 0x1080),
    (0x1368, 0x1200, 0x1380),
    (0x17e0, 0x1780, 0x1800),
    (0x1810, 0x1800, 0x1900),
    (0x7c0, 0x7c0, 0x800),
    (0x1090, 0x1000, 0x10a0),
    (0x1946, 0x1900, 0x1950),
    (0x19d0, 0x1980, 0x19e0),
    (0x1b50, 0x1b00, 0x1b80),
    (0x1bb0, 0x1b80, 0x1bc0),
    (0x1c40, 0x1c00, 0x1c50),
    (0x1c50, 0x1c50, 0x1c80),
    (0xa620, 0xa500, 0xa640),
    (0xa8d0, 0xa880, 0xa8e0),
    (0xa900, 0xa900, 0xa930),
    (0xaa50, 0xaa00, 0xaa60),
    (0x1a80, 0x1a20, 0x1ab0),
    (0x1a90, 0x1a20, 0x1ab0),
    (0xa9d0, 0xa980, 0xa9e0),
    (0xabf0, 0xabc0, 0xac00),
    (0xde6, 0xd80, 0xe00),
    (0xa9f0, 0xa9e0, 0xaa00),
];

// Enum shapers inspect small sets in ordinal order. Larger sets are ordered
// by digit base and searched by interval, which matters for overlapping scripts.
struct ContextRanges {
    ranges: Vec<usize>,
    cached: usize,
}

impl ContextRanges {
    fn new(mask: i64) -> Self {
        let mut ranges: Vec<_> = (0..DIGITS.len())
            .filter(|i| mask & (1i64 << i) != 0)
            .collect();
        if ranges.len() > 3 {
            ranges.sort_unstable_by_key(|&i| DIGITS[i].0);
        }
        Self { ranges, cached: 0 }
    }

    fn lookup(&mut self, ch: u16) -> usize {
        let interval = |index: usize| {
            // OpenJDK's enum GUJARATI has the same context as ORIYA.
            // The original integer API has distinct intervals.
            let (_, start, end) = DIGITS[if index == 6 { 7 } else { index }];
            start..end
        };
        if interval(self.cached).contains(&ch) {
            return self.cached;
        }
        if self.ranges.len() <= 3 {
            return self
                .ranges
                .iter()
                .copied()
                .find(|&i| interval(i).contains(&ch))
                .unwrap_or(0);
        }
        let (mut start, mut end) = (0, self.ranges.len());
        while start < end {
            let mid = (start + end - 1) / 2;
            let index = self.ranges[mid];
            let range = interval(index);
            if ch < range.start {
                end = mid;
            } else if ch >= range.end {
                start = mid + 1;
            } else {
                self.cached = index;
                return index;
            }
        }
        0
    }
}

pub fn link<T: 'static>(l: &mut Linker<T>) -> Result<()> {
    l.func_wrap(
        abi::MODULE,
        Import::NumericShape.name(),
        |mut c: Caller<'_, T>,
         text: GuestArray,
         start: i32,
         count: i32,
         mask: i64,
         initial: i32,
         contextual: i32,
         legacy: i32|
         -> Result<()> {
            let enabled = |i: usize| mask & (1i64 << i) != 0;
            let mut current = if (0..DIGITS.len() as i32).contains(&initial)
                && (contextual == 0 || enabled(initial as usize))
            {
                initial as usize
            } else {
                0
            };
            let mut ranges = (contextual != 0 && legacy == 0).then(|| ContextRanges::new(mask));
            let mut buf = [0u16; 1024];
            let mut pos = start as u32;
            let mut left = count.max(0) as usize;
            while left > 0 {
                let n = left.min(buf.len());
                text.copy_i16_range_to_slice(&mut c, pos, &mut buf[..n])?;
                for unit in &mut buf[..n] {
                    let ch = *unit;
                    if (48..58).contains(&ch) {
                        if current != 16 || ch != 48 {
                            *unit = DIGITS[current].0 + (ch - 48);
                        }
                    } else if contextual != 0
                        && char::from_u32(ch.into())
                            .is_some_and(|x| matches!(bidi_class(x), L | R | AL))
                    {
                        current = if let Some(ranges) = &mut ranges {
                            ranges.lookup(ch)
                        } else {
                            (1..19)
                                .rev()
                                .find(|&i| enabled(i) && (DIGITS[i].1..DIGITS[i].2).contains(&ch))
                                .unwrap_or(0)
                        };
                    }
                }
                text.copy_i16_range_from_slice(&mut c, pos, &buf[..n])?;
                pos += n as u32;
                left -= n;
            }
            Ok(())
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::NumericDescription.name(),
        |mut c: Caller<'_, T>,
         template: GuestArray,
         mask: i64,
         key: i32,
         contextual: i32,
         legacy: i32,
         hash: i32| {
            let mut out = format!(
                "java.awt.font.NumericShaper@{hash:x}[contextual:{}",
                contextual != 0
            );
            if contextual != 0 {
                out += ", context:";
                out += NAMES.get(key as usize).unwrap_or(&"EUROPEAN");
            }
            let ranges = NAMES
                .iter()
                .enumerate()
                .take(if legacy != 0 { 19 } else { NAMES.len() })
                .filter_map(|(i, &name)| (mask & (1i64 << i) != 0).then_some(name))
                .collect::<Vec<_>>()
                .join(", ");
            if legacy != 0 {
                out += &format!(", range(s): {ranges}]");
            } else {
                out += &format!(", range set: [{ranges}]]");
            }
            char_array(&mut c, &template, out.encode_utf16())
        },
    )?;
    Ok(())
}
