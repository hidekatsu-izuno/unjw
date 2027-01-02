use encoding_rs::java::{host, iso2022 as iso};
use crate::wasm::archive_runtime::double_byte;
use std::borrow::Cow;

use crate::wasm::archive_runtime::charset_decoder as abi;
use wasmtime::{Result, ensure, error::Context};

use super::Encoding;

pub enum Decoder {
    Utf8(Vec<u8>),
    Utf32 {
        kind: i32,
        order: Option<Order>,
        pending: Vec<u8>,
    },
    Utf16 {
        legacy: bool,
        order: Option<Order>,
        pending: Vec<u8>,
    },
    Ascii,
    Latin1,
    Single(&'static crate::wasm::archive_runtime::single_byte::Mapping),
    Double(double_byte::View<'static>, Vec<u8>),
    Other(encoding_rs::Decoder),
}

#[derive(Clone, Copy)]
pub enum Order {
    Iso2022(iso::Decoder),
    Iscii(encoding_rs::java::iscii::State),
    Big,
    Little,
}

impl Order {
    pub fn read(self, bytes: [u8; 2]) -> u16 {
        match self {
            Self::Iso2022(_) | Self::Iscii(_) => unreachable!(),
            Self::Big => u16::from_be_bytes(bytes),
            Self::Little => u16::from_le_bytes(bytes),
        }
    }
}

const REPLACEMENT: u16 = 0xfffd;

#[derive(Clone, Copy, Debug)]
pub struct Invalid {
    pub offset: usize,
    pub length: usize,
    pub unmappable: bool,
}

#[derive(Clone, Copy)]
struct Action<'a> {
    mode: i32,
    replacement: &'a [u16],
}

impl Action<'_> {
    const READER: Self = Self {
        mode: abi::REPLACE,
        replacement: &[REPLACEMENT],
    };

    fn handle(
        self,
        offset: usize,
        length: usize,
        unmappable: bool,
        out: &mut Vec<u16>,
    ) -> std::result::Result<(), Invalid> {
        if self.mode == abi::REPORT {
            return Err(Invalid {
                offset,
                length,
                unmappable,
            });
        }
        if self.mode == abi::REPLACE {
            out.extend_from_slice(self.replacement);
        }
        Ok(())
    }
}

pub fn kind(encoding: Encoding) -> Option<i32> {
    Some(match encoding {
        Encoding::Utf32(order) => order.kind(),
        Encoding::Utf8 => abi::UTF8,
        Encoding::Utf16 => abi::UTF16,
        Encoding::Utf16Be => abi::UTF16_BE,
        Encoding::Utf16Le => abi::UTF16_LE,
        Encoding::Ascii => abi::ASCII,
        Encoding::Latin1 => abi::LATIN1,
        Encoding::Double(codec) => codec.kind,
        Encoding::Single(codec) => codec.kind,
        Encoding::Other(encoding) if std::ptr::eq(encoding, encoding_rs::WINDOWS_1252) => {
            abi::WINDOWS_1252
        }
        Encoding::Other(codec) => {
            return encoding_rs::java::kind(codec);
        }
    })
}

pub fn initial_order(kind: Option<i32>) -> Option<Order> {
    match kind {
        Some(abi::UTF16_BE) => Some(Order::Big),
        Some(abi::UTF16_LE) => Some(Order::Little),
        _ => None,
    }
}

pub fn utf16_order(input: &[u8], kind: i32) -> (Order, usize) {
    match input {
        [0xfe, 0xff, ..] => (Order::Big, 2),
        [0xff, 0xfe, ..] => (Order::Little, 2),
        _ if kind == abi::UTF16_LE_BOM => (Order::Little, 0),
        _ => (Order::Big, 0),
    }
}

pub fn decode_prefix(
    legacy: bool,
    kind: i32,
    input: &[u8],
    end: bool,
    order: &mut Option<Order>,
    out: &mut Vec<u16>,
) -> std::result::Result<usize, Invalid> {
    let mut pending = Vec::new();
    let report = Action {
        mode: abi::REPORT,
        replacement: &[],
    };
    match kind {
        abi::DOUBLE_BYTE.. => {
            return double_byte::codec(kind).unwrap().decoder().visit(
                input,
                end,
                |unit, offset, width, unmappable| {
                    if let Some(u) = unit {
                        push_scalar(out, u);
                        Ok(())
                    } else {
                        report.handle(offset, width, unmappable, out)
                    }
                },
            );
        }
        abi::UTF32..=abi::UTF32_LE | abi::UTF32_BE_BOM | abi::UTF32_LE_BOM => {
            utf32(kind, input, end, order, &mut pending, out, report)?
        }
        host::FIRST..=host::LAST => {
            return decode_host(kind, input, end, order, out, report, abi::REPORT);
        }
        iso::AUTO | iso::JP..=iso::LAST => {
            return iso2022(kind, input, end, order, out, report, abi::REPORT);
        }
        abi::ISCII => return iscii(input, end, order, out, report),
        abi::CESU8 => return cesu8(input, end, out, report),
        abi::UTF8 => utf8(input, end, &mut pending, out, report)?,
        abi::UTF16 | abi::UTF16_BE | abi::UTF16_LE | abi::UTF16_LE_BOM => {
            utf16(kind, legacy, input, end, order, &mut pending, out, report)?;
        }
        _ => decode_complete(legacy, kind, input, &[], abi::REPORT, abi::REPORT, out)?,
    }
    Ok(input.len() - pending.len())
}

#[inline]
fn push_scalar(out: &mut Vec<u16>, cp: u32) {
    if cp <= 0xffff {
        out.push(cp as u16)
    } else {
        out.extend_from_slice(char::from_u32(cp).unwrap().encode_utf16(&mut [0; 2]));
    }
}

pub fn reports_with_full_output(kind: Option<i32>, input: &[u8]) -> bool {
    match kind {
        Some(abi::UTF32..=abi::UTF32_LE | abi::UTF32_BE_BOM | abi::UTF32_LE_BOM) => {
            input.len() >= 4
        }
        Some(abi::GB18030) => {
            !input.is_empty()
                && matches!(
                    double_byte::codec(abi::GB18030)
                        .unwrap()
                        .decoder()
                        .next(input),
                    double_byte::Decoded::Malformed(_)
                )
        }
        Some(abi::IBM964 | abi::EUC_TW) => {
            !input.is_empty()
                && matches!(
                    double_byte::codec(kind.unwrap())
                        .unwrap()
                        .decoder()
                        .next(input),
                    double_byte::Decoded::Malformed(_) | double_byte::Decoded::Unmappable(_)
                )
        }
        Some(abi::IBM33722) if matches!(input.first(), Some(0xa0 | 0xff)) => true,
        Some(abi::hkscs::FIRST..=abi::jis0213::LAST) => input.len() >= 2,
        Some(abi::EUC_LINUX..) => input.len() >= if input.first() == Some(&0x8f) { 3 } else { 2 },
        Some(abi::UTF8) => {
            matches!(input, [0x80..=0xc1 | 0xf5..=0xff, ..])
                || matches!(
                    input,
                    [0xe0, 0x80..=0x9f, ..] | [0xf0, 0x80..=0x8f, ..] | [0xf4, 0x90..=0xbf, ..]
                )
        }
        Some(abi::UTF16 | abi::UTF16_BE | abi::UTF16_LE | abi::UTF16_LE_BOM) => input.len() >= 2,
        _ => false,
    }
}

pub fn decode_complete(
    legacy: bool,
    kind: i32,
    input: &[u8],
    replacement: &[u16],
    malformed: i32,
    unmappable: i32,
    out: &mut Vec<u16>,
) -> std::result::Result<(), Invalid> {
    let table = crate::wasm::archive_runtime::single_byte::codec(kind).map(|c| c.mapping());
    if kind == abi::LATIN1
        || (kind >= abi::DOUBLE_BYTE && !double_byte::non_ascii(kind) && input.is_ascii())
        || (table.is_some_and(|t| t.ascii) && input.is_ascii())
        || (matches!(kind, abi::ASCII | abi::WINDOWS_1252 | abi::UTF8) && input.is_ascii())
    {
        let start = out.len();
        out.resize(start + input.len(), 0);
        encoding_rs::mem::convert_latin1_to_utf16(input, &mut out[start..]);
        return Ok(());
    }
    let replace_malformed = Action {
        mode: malformed,
        replacement,
    };
    match kind {
        abi::UTF32..=abi::UTF32_LE | abi::UTF32_BE_BOM | abi::UTF32_LE_BOM => utf32(
            kind,
            input,
            true,
            &mut None,
            &mut Vec::new(),
            out,
            replace_malformed,
        )?,
        host::FIRST..=host::LAST => {
            decode_host(
                kind,
                input,
                true,
                &mut None,
                out,
                replace_malformed,
                unmappable,
            )?;
        }
        iso::AUTO | iso::JP..=iso::LAST => {
            iso2022(
                kind,
                input,
                true,
                &mut None,
                out,
                replace_malformed,
                unmappable,
            )?;
        }
        abi::ISCII => {
            iscii(
                input,
                true,
                &mut None,
                out,
                Action {
                    mode: unmappable,
                    replacement,
                },
            )?;
        }
        abi::CESU8 => {
            cesu8(input, true, out, replace_malformed)?;
        }
        abi::UTF8 => utf8(input, true, &mut Vec::new(), out, replace_malformed)?,
        abi::UTF16 | abi::UTF16_BE | abi::UTF16_LE | abi::UTF16_LE_BOM => {
            let mut order = initial_order(Some(kind));
            utf16(
                kind,
                legacy,
                input,
                true,
                &mut order,
                &mut Vec::new(),
                out,
                replace_malformed,
            )?;
        }
        abi::ASCII => {
            for (offset, &byte) in input.iter().enumerate() {
                if byte.is_ascii() {
                    out.push(u16::from(byte));
                } else {
                    replace_malformed.handle(offset, 1, false, out)?;
                }
            }
        }
        abi::DOUBLE_BYTE.. => {
            let replace_unmappable = Action {
                mode: unmappable,
                replacement,
            };
            double_byte::codec(kind).unwrap().decoder().visit(
                input,
                true,
                |unit, offset, width, is_unmappable| {
                    if let Some(u) = unit {
                        push_scalar(out, u);
                        Ok(())
                    } else if is_unmappable {
                        replace_unmappable.handle(offset, width, true, out)
                    } else {
                        replace_malformed.handle(offset, width, false, out)
                    }
                },
            )?;
        }
        abi::WINDOWS_1252 | abi::SINGLE_BYTE.. => {
            let replace_unmappable = Action {
                mode: unmappable,
                replacement,
            };
            let table = table.expect("validated single byte codec");
            for (offset, &byte) in input.iter().enumerate() {
                match table.decode(byte) {
                    Some(unit) => out.push(unit),
                    None => replace_unmappable.handle(offset, 1, true, out)?,
                }
            }
        }
        _ => unreachable!("validated charset decoder kind"),
    }
    Ok(())
}

impl Decoder {
    pub fn new(encoding: Encoding) -> Self {
        Self::with_policy(encoding, false)
    }
    pub fn with_policy(encoding: Encoding, legacy: bool) -> Self {
        match encoding {
            Encoding::Utf32(order) => Self::Utf32 {
                kind: order.kind(),
                order: None,
                pending: Vec::new(),
            },
            Encoding::Utf8 => Self::Utf8(Vec::new()),
            Encoding::Utf16 | Encoding::Utf16Be | Encoding::Utf16Le => Self::Utf16 {
                legacy,
                order: match encoding {
                    Encoding::Utf16 => None,
                    Encoding::Utf16Be => Some(Order::Big),
                    _ => Some(Order::Little),
                },
                pending: Vec::new(),
            },
            Encoding::Ascii => Self::Ascii,
            Encoding::Latin1 => Self::Latin1,
            Encoding::Double(codec) => Self::Double(codec.decoder(), Vec::new()),
            Encoding::Single(codec) => Self::Single(codec.mapping()),
            Encoding::Other(encoding) => Self::Other(encoding.new_decoder_without_bom_handling()),
        }
    }

    pub fn decode(&mut self, input: &[u8], end: bool, out: &mut Vec<u16>) -> Result<()> {
        match self {
            Self::Utf32 {
                kind,
                order,
                pending,
            } => utf32(*kind, input, end, order, pending, out, Action::READER)
                .expect("replacement decoder"),
            Self::Utf8(pending) => utf8(input, end, pending, out, Action::READER)
                .expect("replacement decoder cannot report errors"),
            Self::Utf16 {
                legacy,
                order,
                pending,
            } => utf16(
                abi::UTF16,
                *legacy,
                input,
                end,
                order,
                pending,
                out,
                Action::READER,
            )
            .expect("replacement decoder cannot report errors"),
            Self::Ascii => out.extend(input.iter().map(|&byte| {
                if byte.is_ascii() {
                    u16::from(byte)
                } else {
                    REPLACEMENT
                }
            })),
            Self::Single(table) => out.extend(
                input
                    .iter()
                    .map(|&byte| table.decode(byte).unwrap_or(REPLACEMENT)),
            ),
            Self::Latin1 => out.extend(input.iter().copied().map(u16::from)),
            Self::Double(table, pending) => {
                pending.extend_from_slice(input);
                let n = table
                    .visit(pending, end, |unit, _, _, _| {
                        push_scalar(out, unit.unwrap_or(REPLACEMENT.into()));
                        Ok::<_, std::convert::Infallible>(())
                    })
                    .unwrap();
                pending.drain(..n);
            }
            Self::Other(decoder) => {
                let capacity = decoder
                    .max_utf16_buffer_length(input.len())
                    .context("input is too large to decode")?;
                let start = out.len();
                out.resize(start + capacity, 0);
                let (result, consumed, written, _) =
                    decoder.decode_to_utf16(input, &mut out[start..], end);
                ensure!(
                    result == encoding_rs::CoderResult::InputEmpty && consumed == input.len(),
                    "input buffer exceeded its decoded length"
                );
                out.truncate(start + written);
            }
        }
        Ok(())
    }
}

fn with_pending<'a>(pending: &mut Vec<u8>, input: &'a [u8]) -> Cow<'a, [u8]> {
    if pending.is_empty() {
        Cow::Borrowed(input)
    } else {
        let mut joined = std::mem::take(pending);
        joined.extend_from_slice(input);
        Cow::Owned(joined)
    }
}

fn iso2022(
    kind: i32,
    input: &[u8],
    end: bool,
    order: &mut Option<Order>,
    out: &mut Vec<u16>,
    action: Action<'_>,
    unmappable: i32,
) -> std::result::Result<usize, Invalid> {
    use iso::Item;
    let mut state = match *order {
        Some(Order::Iso2022(s)) => s,
        _ => iso::Decoder::default(),
    };
    let mut pos = 0;
    while pos < input.len() {
        let data = &input[pos..];
        let width = match state.next(kind, data) {
            Item::Shift(next, width) => {
                state = next;
                *order = Some(Order::Iso2022(state));
                width
            }
            Item::Unit(u, width) => {
                out.push(u);
                width
            }
            Item::Incomplete if !end => break,
            Item::Incomplete => {
                action.handle(pos, data.len(), false, out)?;
                data.len()
            }
            Item::Malformed(n) => {
                action.handle(pos, n, false, out)?;
                n
            }
            Item::Unmappable(n) => {
                Action {
                    mode: unmappable,
                    ..action
                }
                .handle(pos, n, true, out)?;
                n
            }
        };
        pos += width;
    }
    Ok(pos)
}

fn iscii(
    input: &[u8],
    end: bool,
    order: &mut Option<Order>,
    out: &mut Vec<u16>,
    action: Action<'_>,
) -> std::result::Result<usize, Invalid> {
    let mut state = match *order {
        Some(Order::Iscii(s)) => s,
        _ => Default::default(),
    };
    for (i, &byte) in input.iter().enumerate() {
        if let Some((next, unit)) = state.step(byte) {
            state = next;
            out.extend(unit);
        } else {
            *order = Some(Order::Iscii(state));
            action.handle(i, 1, true, out)?;
        }
    }
    if end {
        out.extend(state.deferred());
        *order = None;
    } else {
        *order = Some(Order::Iscii(state));
    }
    Ok(input.len())
}

fn decode_host(
    kind: i32,
    input: &[u8],
    end: bool,
    order: &mut Option<Order>,
    out: &mut Vec<u16>,
    action: Action<'_>,
    unmappable: i32,
) -> std::result::Result<usize, Invalid> {
    use host::HostUnit;
    let codec = host::codec(kind).unwrap();
    let mut pos = 0;
    let mut shifted = order.is_some();
    while pos < input.len() {
        let bytes = &input[pos..];
        let (width, unassigned) = match codec.next(bytes, &mut shifted, kind < host::IBM300) {
            HostUnit::Shift => {
                *order = shifted.then_some(Order::Big);
                pos += 1;
                continue;
            }
            HostUnit::Unit(u, n) => {
                out.push(u);
                pos += n;
                continue;
            }
            HostUnit::Incomplete if !end => break,
            HostUnit::Incomplete => (bytes.len(), false),
            HostUnit::Malformed(n) => (n, false),
            HostUnit::Unmappable(n) => (n, true),
        };
        let mode = if unassigned { unmappable } else { action.mode };
        Action { mode, ..action }.handle(pos, width, unassigned, out)?;
        pos += width;
    }
    Ok(pos)
}

fn cesu8(
    input: &[u8],
    end: bool,
    out: &mut Vec<u16>,
    action: Action<'_>,
) -> std::result::Result<usize, Invalid> {
    use double_byte::Decoded;
    let mut pos = 0;
    while pos < input.len() {
        let bytes = &input[pos..];
        let width = match encoding_rs::java::cesu8::next(bytes) {
            Decoded::Unit(u, n) => {
                out.push(u);
                pos += n;
                continue;
            }
            Decoded::Incomplete if !end => break,
            Decoded::Incomplete => bytes.len(),
            Decoded::Malformed(n) => n,
            _ => unreachable!(),
        };
        action.handle(pos, width, false, out)?;
        pos += width;
    }
    Ok(pos)
}

// Only inspect lead bytes after UTF-8 validation. Each three-byte scalar
// then fits in a single non-surrogate UTF-16 unit. Keep short and mixed
// prefixes on the general path.
fn append_valid_utf8(mut text: &str, out: &mut Vec<u16>) {
    let bytes = text.as_bytes();
    if bytes.len() >= 96 && bytes[0] & 0xf0 == 0xe0 && bytes[3] & 0xf0 == 0xe0 {
        let triples = bytes.as_chunks::<3>().0;
        let count = triples
            .iter()
            .position(|t| t[0] & 0xf0 != 0xe0)
            .unwrap_or(triples.len());
        if count >= 32 {
            text = &text[count * 3..];
            out.reserve(count + text.len());
            out.extend(triples[..count].iter().map(|&[a, b, c]| {
                ((a as u16 & 15) << 12) | ((b as u16 & 63) << 6) | (c as u16 & 63)
            }));
        }
    }
    if !text.is_empty() {
        let start = out.len();
        out.resize(start + text.len(), 0);
        let written = encoding_rs::mem::convert_str_to_utf16(text, &mut out[start..]);
        out.truncate(start + written);
    }
}

fn utf8(
    input: &[u8],
    end: bool,
    pending: &mut Vec<u8>,
    out: &mut Vec<u16>,
    action: Action<'_>,
) -> std::result::Result<(), Invalid> {
    let complete = with_pending(pending, input);
    let mut bytes = complete.as_ref();
    while !bytes.is_empty() {
        match std::str::from_utf8(bytes) {
            Ok(text) => {
                append_valid_utf8(text, out);
                break;
            }
            Err(error) => {
                let (valid, invalid) = bytes.split_at(error.valid_up_to());
                out.extend(
                    std::str::from_utf8(valid)
                        .expect("validated UTF-8 prefix")
                        .encode_utf16(),
                );
                let count = abi::utf8_error_len(invalid, error.error_len(), end);
                if let Some(count) = count.or_else(|| end.then_some(invalid.len())) {
                    action.handle(complete.len() - invalid.len(), count, false, out)?;
                    bytes = &invalid[count..];
                } else {
                    pending.extend_from_slice(invalid);
                    break;
                }
            }
        }
    }
    Ok(())
}

fn utf16(
    kind: i32,
    legacy: bool,
    input: &[u8],
    end: bool,
    order: &mut Option<Order>,
    pending: &mut Vec<u8>,
    out: &mut Vec<u16>,
    action: Action<'_>,
) -> std::result::Result<(), Invalid> {
    let complete = with_pending(pending, input);
    let mut bytes = complete.as_ref();
    if order.is_none() {
        if bytes.len() < 2 && !end {
            pending.extend_from_slice(bytes);
            return Ok(());
        }
        let (initial, skip) = utf16_order(bytes, kind);
        *order = Some(initial);
        bytes = &bytes[skip..];
    }
    let order = order.expect("UTF-16 byte order");
    while let [first, second, rest @ ..] = bytes {
        let unit = order.read([*first, *second]);
        if (0xd800..=0xdbff).contains(&unit) {
            let [third, fourth, tail @ ..] = rest else {
                break;
            };
            let low = order.read([*third, *fourth]);
            if (0xdc00..=0xdfff).contains(&low) {
                out.extend([unit, low]);
            } else {
                action.handle(complete.len() - bytes.len(), 4, false, out)?;
            }
            bytes = tail;
        } else {
            if (0xdc00..=0xdfff).contains(&unit) || (legacy && unit == 0xfffe) {
                action.handle(complete.len() - bytes.len(), 2, false, out)?;
            } else {
                out.push(unit);
            }
            bytes = rest;
        }
    }
    if end {
        if !bytes.is_empty() {
            action.handle(complete.len() - bytes.len(), bytes.len(), false, out)?;
        }
    } else {
        pending.extend_from_slice(bytes);
    }
    Ok(())
}

pub fn utf32_start(kind: i32, input: &[u8], order: &mut Option<Order>) -> usize {
    if order.is_some() || input.len() < 4 {
        return 0;
    }
    let (initial, skip) = abi::Utf32::from_kind(kind)
        .expect("UTF-32 kind")
        .start(input);
    *order = Some(if initial == abi::Utf32::Little {
        Order::Little
    } else {
        Order::Big
    });
    skip
}

// OpenJDK accepts a BMP surrogate value as a single Java char here.
pub fn utf32_units(order: Order, word: [u8; 4]) -> Option<([u16; 2], usize)> {
    let value = match order {
        Order::Iso2022(_) | Order::Iscii(_) => unreachable!(),
        Order::Big => u32::from_be_bytes(word),
        Order::Little => u32::from_le_bytes(word),
    };
    if value <= 0xffff {
        return Some(([value as u16, 0], 1));
    }
    let mut pair = [0; 2];
    char::from_u32(value)?.encode_utf16(&mut pair);
    Some((pair, 2))
}

fn utf32(
    kind: i32,
    input: &[u8],
    end: bool,
    order: &mut Option<Order>,
    pending: &mut Vec<u8>,
    out: &mut Vec<u16>,
    action: Action<'_>,
) -> std::result::Result<(), Invalid> {
    let complete = with_pending(pending, input);
    let skip = utf32_start(kind, &complete, order);
    let (words, tail) = complete[skip..].as_chunks::<4>();
    for (index, &word) in words.iter().enumerate() {
        if let Some((units, n)) = utf32_units(order.expect("UTF-32 byte order"), word) {
            out.extend_from_slice(&units[..n]);
        } else {
            action.handle(skip + index * 4, 4, false, out)?;
        }
    }
    if end && !tail.is_empty() {
        action.handle(complete.len() - tail.len(), tail.len(), false, out)?;
    } else {
        pending.extend_from_slice(tail);
    }
    Ok(())
}
