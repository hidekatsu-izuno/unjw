//! Release-specific Unicode properties from OpenJDK's Character tables.

mod loop_table;
mod emoji;
pub mod block;
pub mod script;
pub use loop_table::compile as compile_loop_table;

#[derive(Clone, Copy)]
#[repr(i32)]
pub enum CharacterProperty {
    IsJavaIdentifierStart = 0,
    IsJavaIdentifierPart,
    IsDigit = 2,
    IsDefined,
    IsLetter,
    IsLetterOrDigit,
    IsAlphabetic,
    IsIdeographic,
    IsSpaceChar,
    IsWhitespace,
    IsIsoControl,
    IsIdentifierIgnorable,
    IsUnicodeIdentifierStart,
    IsUnicodeIdentifierPart,
    IsMirrored,
    Type,
    Directionality,
    NumericValue,
    DigitValue,
    UnicodeScript,
    UnicodeBlock,
    Emoji,
    EmojiPresentation,
    EmojiModifier,
    EmojiModifierBase,
    EmojiComponent,
    ExtendedPictographic,
}

// tools/regex-blocks.py and tools/RegexEmoji.java use 24-bit range
// starts followed by the corresponding one-byte property.
fn lookup_property(table: &[u8], point: u32) -> u8 {
    let records = table.as_chunks::<4>().0;
    let i = records.partition_point(|r| u32::from_be_bytes(*r) >> 8 <= point);
    records[i - 1][3]
}

/// Returns a bit mask for identifier start (1) and part (2).
pub fn identifier_flags(code_point: i32, release: i32) -> i32 {
    character_data(code_point, release).0 as i32 & 3
}

pub fn digit_value(code_point: i32, release: i32, radix: i32) -> Option<u32> {
    let property = CharacterProperty::DigitValue as i32;
    u32::try_from(character_property(code_point, release, property, radix)).ok()
}

/// Queries a property from the OpenJDK table. The radix applies to digit values.
pub fn character_property(code_point: i32, release: i32, property: i32, radix: i32) -> i32 {
    let (flags, numeric) = character_data(code_point, release);
    match property {
        0..=14 => ((flags >> property) & 1) as i32,
        p if (CharacterProperty::Emoji as i32..=CharacterProperty::ExtendedPictographic as i32).contains(&p) => {
            (emoji::flags(code_point, release) >> (p - CharacterProperty::Emoji as i32)) & 1
        }
        p if p == CharacterProperty::UnicodeBlock as i32 => block::of(code_point, release),
        p if p == CharacterProperty::UnicodeScript as i32 => script::of(code_point, release),
        p if p == CharacterProperty::Type as i32 => ((flags >> 15) & 31) as i32,
        p if p == CharacterProperty::Directionality as i32 => ((flags >> 20) & 31) as i32 - 1,
        p if p == CharacterProperty::NumericValue as i32 => numeric,
        p if p == CharacterProperty::DigitValue as i32 => {
            let digit = ((flags >> 25) & 63) as i32 - 1;
            if (2..=36).contains(&radix) && digit < radix {
                digit
            } else {
                -1
            }
        }
        _ => 0,
    }
}

include!(concat!(env!("OUT_DIR"), "/character_data.rs"));

fn character_data(code_point: i32, release: i32) -> (u32, i32) {
    let Some(root) = root(release) else {
        return (0, -1);
    };
    const BLOCK: usize = BLOCKS[0].len();
    const PAGE: usize = PAGES[0].len() * BLOCK;
    let code = code_point as usize;
    let Some(&page) = root.get(code / PAGE) else {
        return (0, -1);
    };
    let block = PAGES[page as usize][code % PAGE / BLOCK];
    let property = BLOCKS[block as usize][code % BLOCK];
    PROPERTIES[property as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_index_matches_all_openjdk_ranges() {
        for (release, bytes) in [
            (
                8,
                include_bytes!("../../../src/runtime_data/identifier-8.bin").as_slice(),
            ),
            (
                11,
                include_bytes!("../../../src/runtime_data/identifier-11.bin").as_slice(),
            ),
            (
                17,
                include_bytes!("../../../src/runtime_data/identifier-17.bin").as_slice(),
            ),
            (
                21,
                include_bytes!("../../../src/runtime_data/identifier-21.bin").as_slice(),
            ),
            (
                25,
                include_bytes!("../../../src/runtime_data/identifier-25.bin").as_slice(),
            ),
        ] {
            let mut ranges = bytes.chunks_exact(12).peekable();
            let mut expected = (0, -1);
            for point in 0..=0x10ffff {
                if let Some(row) =
                    ranges.next_if(|row| i32::from_le_bytes(row[..4].try_into().unwrap()) == point)
                {
                    expected = (
                        u32::from_le_bytes(row[4..8].try_into().unwrap()),
                        i32::from_le_bytes(row[8..].try_into().unwrap()),
                    );
                }
                assert_eq!(
                    character_data(point, release),
                    expected,
                    "Java {release} U+{point:04X}"
                );
            }
            assert!(ranges.next().is_none());
            for point in [i32::MIN, -1, 0x110000, i32::MAX] {
                assert_eq!(character_data(point, release), (0, -1));
            }
        }
        assert_eq!(character_data(65, 0), (0, -1));
    }
}
