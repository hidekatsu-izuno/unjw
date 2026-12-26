//! Incremental encoding of Java UTF-16 code units within a byte-buffer window.

use super::charset_decoder::{
    ASCII, CESU8, IGNORE, ISCII, LATIN1, UTF8, UTF16, UTF16_BE, UTF16_LE, UTF16_LE_BOM, UTF32,
    UTF32_BE, UTF32_BE_BOM, UTF32_LE, UTF32_LE_BOM, WINDOWS_1252,
};
use encoding_rs::java::{host, iso2022 as iso};

pub const UNDERFLOW: i32 = 0;
pub const OVERFLOW: i32 = 1;
pub const MALFORMED: i32 = 2;
pub const UNMAPPABLE: i32 = 3;

pub const RESET: i32 = 0;
pub const CODING: i32 = 1;
pub const END: i32 = 2;
pub const FLUSHED: i32 = 3;

pub const END_OF_INPUT: i32 = 1;
pub const BOM_WRITTEN: i32 = 2;
// Kind-specific flag. Stateful encoders use these bits for their pending data.
pub const SINGLE_BYTE_ARRAY: i32 = 4;

pub fn widths(kind: i32) -> (f32, f32) {
    match kind {
        super::double_byte::hkscs::FIRST..=super::double_byte::jis0213::LAST => (2.0, 2.0),
        super::double_byte::IBM33722 | super::double_byte::IBM964 => (3.0, 4.0),
        super::double_byte::GB18030 | super::double_byte::EUC_TW => (4.0, 4.0),
        super::double_byte::EUC_JP.. => (3.0, 3.0),
        super::double_byte::BASE.. => (2.0, 2.0),
        iso::JP..=iso::LAST => (4.0, if iso::extended(kind) { 9.0 } else { 8.0 }),
        host::MIXED..=host::LAST => (4.0, 5.0),
        ISCII | host::FIRST..=221 => (2.0, 2.0),
        UTF8 | CESU8 => (1.1, 3.0),
        UTF32 | UTF32_BE | UTF32_LE => (4.0, 4.0),
        UTF16 | UTF16_LE_BOM => (2.0, 4.0),
        UTF32_BE_BOM | UTF32_LE_BOM => (4.0, 8.0),
        UTF16_BE | UTF16_LE => (2.0, 2.0),
        _ => (1.0, 1.0),
    }
}

pub fn replacement(kind: i32) -> &'static [u8] {
    match kind {
        iso::JP..=iso::LAST => iso::replacement(kind),
        host::FIRST..=host::LAST => host::replacement(kind),
        UTF16 | UTF16_BE => &[0xff, 0xfd],
        UTF16_LE | UTF16_LE_BOM => &[0xfd, 0xff],
        UTF32 | UTF32_BE | UTF32_BE_BOM => &[0, 0, 0xff, 0xfd],
        UTF32_LE | UTF32_LE_BOM => &[0xfd, 0xff, 0, 0],
        _ => super::double_byte::replacement(kind),
    }
}

pub struct Options<'a> {
    pub kind: i32,
    pub flags: i32,
    pub malformed: i32,
    pub unmappable: i32,
    pub replacement: &'a [u8],
}

pub struct Step {
    pub consumed: usize,
    pub bytes: Vec<u8>,
    pub status: i32,
    pub error_len: usize,
    pub bom_written: bool,
    // Encoded fallback for a possible JIS X 0213 composite across windows.
    pub pending_base: Option<u16>,
    pub iso2022: iso::Encoder,
}

pub fn encode(input: &[u16], capacity: usize, options: Options<'_>) -> Step {
    let estimate = match options.kind {
        super::double_byte::GB18030 | super::double_byte::EUC_TW | super::double_byte::IBM964 => {
            input.len().saturating_mul(4)
        }
        super::double_byte::EUC_JP.. => input.len().saturating_mul(3),
        super::double_byte::BASE.. => input.len().saturating_mul(2),
        UTF16 | UTF16_BE | UTF16_LE | UTF16_LE_BOM => {
            input.len().saturating_mul(2).saturating_add(2)
        }
        UTF32 | UTF32_BE | UTF32_LE => input.len().saturating_mul(4),
        UTF32_BE_BOM | UTF32_LE_BOM => input.len().saturating_mul(4).saturating_add(4),
        host::FIRST..=host::LAST => input.len().saturating_mul(3),
        iso::JP..=iso::LAST => input.len().saturating_mul(4),
        ISCII => input.len().saturating_mul(2),
        CESU8 => input.len().saturating_mul(3),
        ASCII | LATIN1 | WINDOWS_1252 | super::single_byte::BASE.. => input.len(),
        _ => input.len().saturating_mul(3),
    };
    let mut step = Step {
        consumed: 0,
        bytes: Vec::with_capacity(capacity.min(estimate)),
        status: UNDERFLOW,
        error_len: 0,
        bom_written: options.flags & BOM_WRITTEN != 0
            && options.kind < super::double_byte::jis0213::FIRST,
        iso2022: iso::Encoder::default(),
        pending_base: (super::double_byte::jis0213::FIRST..=super::double_byte::jis0213::LAST)
            .contains(&options.kind)
            .then_some((options.flags >> 1) as u16)
            .filter(|&v| v != 0),
    };
    if (iso::JP..=iso::LAST).contains(&options.kind) {
        step.bom_written = false;
        step.iso2022 = iso::Encoder((options.flags >> 1) as u8);
        let mut emit = |bytes: &[u8]| {
            if capacity - step.bytes.len() < bytes.len() {
                return false;
            }
            step.bytes.extend_from_slice(bytes);
            true
        };
        while step.consumed < input.len() {
            let Some((scalar, width)) =
                read_scalar(&input[step.consumed..], options.flags & END_OF_INPUT != 0)
            else {
                break;
            };
            let code = scalar.and_then(|ch| iso::mapped(options.kind, ch));
            if code.is_none() {
                let (action, status) = if scalar.is_some() {
                    (options.unmappable, UNMAPPABLE)
                } else {
                    (options.malformed, MALFORMED)
                };
                if action == IGNORE {
                    step.consumed += width;
                    continue;
                }
                if action != super::charset_decoder::REPLACE {
                    step.status = status;
                    step.error_len = width;
                    break;
                }
            }
            let ok = step.iso2022.write(options.kind, code, options.replacement, &mut emit);
            if !ok {
                step.status = OVERFLOW;
                break;
            }
            step.consumed += width;
        }
        return step;
    }
    let bom = super::charset_decoder::bom(options.kind);
    if !bom.is_empty() && !step.bom_written && !input.is_empty() {
        if capacity < bom.len() {
            step.status = OVERFLOW;
            return step;
        }
        step.bytes.extend_from_slice(bom);
        step.bom_written = true;
    }
    // Only bypass the scalar loop for a complete, representable window.
    // Invalid surrogates and partial writes need Java's error and position rules.
    let available = capacity - step.bytes.len();
    if available >= input.len() && step.pending_base.is_none() {
        use encoding_rs::mem;
        match options.kind {
            kind if (matches!(
                kind,
                UTF8 | CESU8 | ASCII | WINDOWS_1252 | super::double_byte::BASE..
            ) || super::single_byte::codec(kind).is_some_and(|c| c.mapping().ascii))
                && !super::double_byte::non_ascii(kind)
                && mem::is_basic_latin(input) =>
            {
                step.bytes.extend(input.iter().map(|&u| u as u8));
            }
            LATIN1 if mem::is_utf16_latin1(input) => {
                step.bytes.extend(input.iter().map(|&u| u as u8));
            }
            UTF8 if available / 3 >= input.len()
                && mem::utf16_valid_up_to(input) == input.len() =>
            {
                step.bytes.resize(input.len() * 3, 0);
                let written = mem::convert_utf16_to_utf8(input, &mut step.bytes);
                step.bytes.truncate(written);
            }
            UTF16 | UTF16_BE | UTF16_LE | UTF16_LE_BOM
                if available / 2 >= input.len() && mem::utf16_valid_up_to(input) == input.len() =>
            {
                if matches!(options.kind, UTF16_LE | UTF16_LE_BOM) {
                    step.bytes
                        .extend(input.iter().flat_map(|u| u.to_le_bytes()));
                } else {
                    step.bytes
                        .extend(input.iter().flat_map(|u| u.to_be_bytes()));
                }
            }
            _ => return encode_remaining(input, capacity, options, step),
        }
        step.consumed = input.len();
        return step;
    }
    encode_remaining(input, capacity, options, step)
}

fn encode_remaining(input: &[u16], capacity: usize, options: Options<'_>, mut step: Step) -> Step {
    if options.kind == super::double_byte::GB18030 {
        for pair in input.chunks_exact(2).take(capacity / 4) {
            let high = pair[0].wrapping_sub(0xd800);
            let low = pair[1].wrapping_sub(0xdc00);
            if high | low >= 1024 {
                break;
            }
            let p = 189000 + high as u32 * 1024 + low as u32;
            step.bytes
                .extend_from_slice(&super::double_byte::pointer_bytes(p));
            step.consumed += 2;
        }
        if step.consumed == input.len() {
            return step;
        }
    }
    let double = super::double_byte::codec(options.kind).map(|c| c.encoder());
    let mapping = super::single_byte::codec(options.kind).map(|c| c.mapping());
    let mut storage = [0_u8; 6];
    let single_byte_array =
        (options.kind == LATIN1 || mapping.is_some()) && options.flags & SINGLE_BYTE_ARRAY != 0;
    while step.consumed < input.len() {
        // SingleByte and ISO_8859_1 array loops only examine as many units as will fit.
        if single_byte_array && step.bytes.len() == capacity {
            step.status = OVERFLOW;
            break;
        }
        let remaining = &input[step.consumed..];
        if let Some(map) = double
            && map.is_0213()
        {
            if let Some(base) = step.pending_base {
                if capacity - step.bytes.len() < 2 {
                    step.status = OVERFLOW;
                    break;
                }
                let joined = map.combine(base, remaining[0]);
                step.bytes
                    .extend_from_slice(&joined.unwrap_or(base).to_be_bytes());
                step.pending_base = None;
                if joined.is_some() {
                    step.consumed += 1;
                    continue;
                }
            }
            if let Some(base) =
                char::from_u32(remaining[0].into()).and_then(|ch| map.pending_base(ch))
            {
                step.pending_base = Some(base);
                step.consumed += 1;
                continue;
            }
        }
        let Some((scalar, width)) = read_scalar(remaining, options.flags & END_OF_INPUT != 0)
        else {
            break;
        };
        let encoded = scalar
            .and_then(|scalar| encode_scalar(options.kind, mapping, double, scalar, &mut storage));
        let encoded = match encoded {
            Some(size) => &storage[..size],
            None => {
                let (action, result) = if scalar.is_some() {
                    (options.unmappable, UNMAPPABLE)
                } else {
                    (options.malformed, MALFORMED)
                };
                match action {
                    IGNORE => &[],
                    super::charset_decoder::REPLACE => options.replacement,
                    _ => {
                        step.status = result;
                        step.error_len = width;
                        break;
                    }
                }
            }
        };
        // Replacement bytes need the same shift as ordinary encoded data.
        if (host::MIXED..=host::LAST).contains(&options.kind)
            && !encoded.is_empty()
            && step.bom_written != (encoded.len() == 2)
        {
            if capacity == step.bytes.len() {
                step.status = OVERFLOW;
                break;
            }
            step.bom_written = encoded.len() == 2;
            step.bytes.push(if step.bom_written { host::SO } else { host::SI });
        }
        if encoded.len() > capacity - step.bytes.len() {
            step.status = OVERFLOW;
            break;
        }
        step.bytes.extend_from_slice(encoded);
        step.consumed += width;
    }
    step
}

pub fn can_encode(kind: i32, input: &[u16]) -> bool {
    let double = super::double_byte::codec(kind).map(|c| c.encoder());
    let mapping = super::single_byte::codec(kind).map(|c| c.mapping());
    let mut remaining = input;
    let mut output = [0; 6];
    while !remaining.is_empty() {
        let Some((Some(scalar), width)) = read_scalar(remaining, true) else {
            return false;
        };
        if let Some(map) = double
            && map.is_0213()
            && let Some(next) = remaining.get(width)
            && let Some(base) = map.pending_base(scalar)
            && map.combine(base, *next).is_some()
        {
            remaining = &remaining[width + 1..];
            continue;
        }
        if encode_scalar(kind, mapping, double, scalar, &mut output).is_none() {
            return false;
        }
        remaining = &remaining[width..];
    }
    true
}

// In incremental mode, a trailing high surrogate stays in the source buffer.
fn read_scalar(input: &[u16], end: bool) -> Option<(Option<char>, usize)> {
    match input[0] {
        high @ 0xd800..=0xdbff => match input.get(1).copied() {
            Some(low @ 0xdc00..=0xdfff) => {
                let scalar = 0x10000 + ((u32::from(high) - 0xd800) << 10) + u32::from(low) - 0xdc00;
                Some((char::from_u32(scalar), 2))
            }
            None if !end => None,
            _ => Some((None, 1)),
        },
        0xdc00..=0xdfff => Some((None, 1)),
        unit => Some((char::from_u32(u32::from(unit)), 1)),
    }
}

fn encode_scalar(
    kind: i32,
    mapping: Option<&super::single_byte::Mapping>,
    double: Option<super::double_byte::View<'_>>,
    scalar: char,
    output: &mut [u8; 6],
) -> Option<usize> {
    if kind == CESU8 {
        return Some(encoding_rs::java::cesu8::write(scalar, output));
    }
    let output: &mut [u8; 4] = (&mut output[..4]).try_into().unwrap();
    let value = u32::from(scalar);
    match kind {
        host::FIRST..=host::LAST => {
            let value = host::codec(kind)?.encode(scalar)?;
            if value < 256 {
                output[0] = value as u8;
                return Some(1);
            }
            output[..2].copy_from_slice(&value.to_be_bytes());
            return Some(2);
        }
        iso::JP..=iso::LAST => return iso::mapped(kind, scalar).map(|_| 1),
        ISCII => return encoding_rs::java::iscii::write(scalar, output),
        UTF8 => return Some(scalar.encode_utf8(output).len()),
        UTF32 | UTF32_BE | UTF32_LE | UTF32_BE_BOM | UTF32_LE_BOM => {
            *output = if matches!(kind, UTF32_LE | UTF32_LE_BOM) {
                value.to_le_bytes()
            } else {
                value.to_be_bytes()
            };
            return Some(4);
        }
        UTF16 | UTF16_BE | UTF16_LE | UTF16_LE_BOM => {
            let mut units = [0_u16; 2];
            let encoded = scalar.encode_utf16(&mut units);
            for (slot, unit) in encoded.iter().enumerate() {
                let bytes = if matches!(kind, UTF16_LE | UTF16_LE_BOM) {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                };
                output[slot * 2..slot * 2 + 2].copy_from_slice(&bytes);
            }
            return Some(encoded.len() * 2);
        }
        ASCII if value < 0x80 => output[0] = value as u8,
        LATIN1 if value <= 0xff => output[0] = value as u8,
        super::double_byte::BASE.. => return double?.write(scalar, output),
        _ => output[0] = mapping?.encode(scalar)?,
    }
    Some(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wasm::archive_runtime::charset_decoder::{REPLACE, REPORT};

    #[test]
    fn leaves_incomplete_and_overflowing_surrogates_unconsumed() {
        let options = |flags| Options {
            kind: UTF8,
            flags,
            malformed: REPORT,
            unmappable: REPORT,
            replacement: b"?",
        };
        let incomplete = encode(&[0xd834], 4, options(0));
        assert_eq!((incomplete.consumed, incomplete.status), (0, UNDERFLOW));
        let malformed = encode(&[0xd834], 4, options(END_OF_INPUT));
        assert_eq!(
            (malformed.consumed, malformed.status, malformed.error_len),
            (0, MALFORMED, 1)
        );
        let overflow = encode(&[0xd834, 0xdd1e], 3, options(0));
        assert_eq!((overflow.consumed, overflow.status), (0, OVERFLOW));
        let complete = encode(&[0xd834, 0xdd1e], 4, options(0));
        assert_eq!(complete.bytes, b"\xf0\x9d\x84\x9e");
        assert_eq!((complete.consumed, complete.status), (2, UNDERFLOW));
    }

    #[test]
    fn honors_output_boundaries_for_bom_and_replacement() {
        let mut options = Options {
            kind: UTF16,
            flags: END_OF_INPUT,
            malformed: REPLACE,
            unmappable: REPORT,
            replacement: b"\xff\xfd",
        };
        let bom = encode(&[0xdc00], 2, Options { ..options });
        assert_eq!(bom.bytes, b"\xfe\xff");
        assert_eq!(
            (bom.consumed, bom.status, bom.bom_written),
            (0, OVERFLOW, true)
        );
        options.flags |= BOM_WRITTEN;
        let replacement = encode(&[0xdc00], 2, options);
        assert_eq!(replacement.bytes, b"\xff\xfd");
        assert_eq!((replacement.consumed, replacement.status), (1, UNDERFLOW));
    }
}
