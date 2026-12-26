//! OpenJDK mappings shared by unjw and users of the encoding_rs API.
//! The unversioned API targets JDK 25. unjw selects the application release.
pub mod cesu8;
pub mod charset_decoder;
pub mod charsets;
pub mod double_byte;
pub mod host;
pub mod iscii;
pub mod iso2022;
mod record;
pub mod single_byte;

use crate::{DecoderResult, EncoderResult, Encoding, variant::VariantEncoding};
use charset_decoder::*;
use double_byte::Decoded;

fn double_byte_records() -> &'static [record::Record] {
    use record::Record;
    include!(concat!(env!("OUT_DIR"), "/double_byte.rs"))
}

pub fn for_label(label: &[u8], release: u16) -> Option<&'static Encoding> {
    if !matches!(release, 8 | 11 | 17 | 21 | 25) {
        return None;
    }
    let label = std::str::from_utf8(label.trim_ascii()).ok()?;
    let registry = charsets::registry(release);
    let entry = &registry.entries[registry.index(label)?];
    match entry.name {
        "UTF-8" => Some(crate::UTF_8),
        _ => {
            let kind = registry.kind_for(entry.name)?;
            Some(entry.encoding.get_or_init(|| Encoding {
                name: entry.name,
                variant: VariantEncoding::Java(kind),
            }))
        }
    }
}

// Constants such as SHIFT_JIS must use the same mapping as label lookup.
// The private baseline decoder bypasses this redirection.
pub fn kind(enc: &Encoding) -> Option<i32> {
    match enc.variant {
        VariantEncoding::Java(kind) => Some(kind),
        _ => None,
    }
}

pub(crate) fn override_kind(enc: &'static Encoding) -> Option<i32> {
    match enc.variant {
        VariantEncoding::Java(_)
        | VariantEncoding::Utf8
        | VariantEncoding::Utf16Le
        | VariantEncoding::Utf16Be
        | VariantEncoding::Replacement
        | VariantEncoding::UserDefined => None,
        _ => match for_label(enc.name.as_bytes(), 25)?.variant {
            VariantEncoding::Java(k) => Some(k),
            _ => None,
        },
    }
}

pub(crate) fn single(k: i32) -> bool {
    matches!(k, ASCII | LATIN1) || single_byte::codec(k).is_some()
}

pub(crate) fn ascii(k: i32) -> bool {
    if k >= DOUBLE_BYTE {
        !double_byte::non_ascii(k)
    } else if let Some(c) = single_byte::codec(k) {
        c.mapping().ascii
    } else {
        matches!(k, ASCII | LATIN1 | CESU8)
    }
}

enum Map {
    Single(&'static single_byte::Mapping),
    Double(double_byte::View<'static>),
    Host(&'static host::Codec, bool, bool),
    Iso2022(i32, iso2022::Decoder, iso2022::Encoder),
    Iscii(iscii::State),
    Cesu8,
    Ascii,
    Latin,
    Utf32(Utf32),
    Utf16(i32),
}

impl Map {
    fn new(k: i32, encoding: bool) -> Self {
        match k {
            host::FIRST..=host::LAST => {
                Self::Host(host::codec(k).unwrap(), false, k < host::IBM300)
            }
            iso2022::AUTO | iso2022::JP..=iso2022::LAST => {
                Self::Iso2022(k, Default::default(), Default::default())
            }
            ISCII => Self::Iscii(iscii::State::default()),
            CESU8 => Self::Cesu8,
            ASCII => Self::Ascii,
            LATIN1 => Self::Latin,
            UTF16 | UTF16_BE | UTF16_LE | UTF16_LE_BOM => Self::Utf16(k),
            UTF32..=UTF32_LE | UTF32_BE_BOM | UTF32_LE_BOM => {
                Self::Utf32(Utf32::from_kind(k).unwrap())
            }
            DOUBLE_BYTE.. => {
                let codec = double_byte::codec(k).unwrap();
                Self::Double(if encoding {
                    codec.encoder()
                } else {
                    codec.decoder()
                })
            }
            _ => Self::Single(single_byte::codec(k).unwrap().mapping()),
        }
    }
}

pub(crate) struct JavaDecoder {
    map: Map,
    pending: [u8; 6],
    len: usize,
    start: bool,
}

impl JavaDecoder {
    pub fn new(k: i32) -> Self {
        Self {
            map: Map::new(k, false),
            pending: [0; 6],
            len: 0,
            start: true,
        }
    }
    pub fn max_utf16_buffer_length(&self, n: usize) -> Option<usize> {
        n.checked_add(self.len)?.checked_add(usize::from(
            matches!(self.map, Map::Iscii(s) if s.deferred().is_some()),
        ))
    }
    pub fn max_utf8_buffer_length(&self, n: usize) -> Option<usize> {
        self.max_utf16_buffer_length(n)?.checked_mul(3)
    }
    pub fn max_utf8_buffer_length_without_replacement(&self, n: usize) -> Option<usize> {
        self.max_utf8_buffer_length(n)
    }
    fn raw(
        &mut self,
        src: &[u8],
        last: bool,
        replacement_limit: Option<usize>,
        mut emit: impl FnMut(char, Option<char>, usize) -> Option<usize>,
    ) -> (DecoderResult, usize, usize) {
        let (mut read, mut written) = (0, 0);
        if let Map::Iscii(state) = &mut self.map {
            for &b in src {
                let Some((next, unit)) = state.step(b) else {
                    if !replacement_limit.is_some_and(|limit| written <= limit) {
                        return (DecoderResult::OutputFull, read, written);
                    }
                    return (DecoderResult::Malformed(1, 0), read + 1, written);
                };
                if let Some(unit) = unit {
                    let Some(n) = emit(char::from_u32(unit.into()).unwrap(), None, written) else {
                        return (DecoderResult::OutputFull, read, written);
                    };
                    written += n;
                }
                read += 1;
                *state = next;
            }
            if last && let Some(unit) = state.deferred() {
                let Some(n) = emit(char::from_u32(unit.into()).unwrap(), None, written) else {
                    return (DecoderResult::OutputFull, read, written);
                };
                *state = iscii::State::default();
                written += n;
            }
            return (DecoderResult::InputEmpty, read, written);
        }
        while read < src.len() || self.len > 0 {
            let mut bytes = self.pending;
            let n = (src.len() - read).min(self.pending.len() - self.len);
            bytes[self.len..self.len + n].copy_from_slice(&src[read..read + n]);
            let data = &bytes[..self.len + n];
            let byte = data[0];
            let mut skip = false;
            let mut pair_width = 4;
            let unit = match &mut self.map {
                Map::Iso2022(k, state, _) => {
                    use iso2022::Item;
                    // Detection observes the entire offered window. The normal
                    // six-byte lookahead only suffices once a codec is selected.
                    let joined;
                    let window =
                        if *k == iso2022::AUTO && state.0 == 0 && (byte == 27 || byte >= 128) {
                            if self.len == 0 {
                                &src[read..]
                            } else {
                                joined = [&self.pending[..self.len], &src[read..]].concat();
                                &joined[..]
                            }
                        } else {
                            data
                        };
                    match state.next(*k, window) {
                        Item::Shift(next, n) => {
                            *state = next;
                            skip = true;
                            Decoded::Unit(0, n)
                        }
                        Item::Unit(u, n) => Decoded::Unit(u, n),
                        Item::Malformed(n) => Decoded::Malformed(n),
                        Item::Unmappable(n) => Decoded::Unmappable(n),
                        Item::Incomplete => Decoded::Incomplete,
                    }
                }
                Map::Cesu8 => match cesu8::next(data) {
                    Decoded::Unit(high @ 0xd800..=0xdbff, 3) => match cesu8::next(&data[3..]) {
                        Decoded::Unit(low @ 0xdc00..=0xdfff, 3) => {
                            pair_width = 6;
                            Decoded::Supplementary(
                                0x10000 + ((high as u32 - 0xd800) << 10) + (low as u32 - 0xdc00),
                            )
                        }
                        Decoded::Incomplete if !last => Decoded::Incomplete,
                        _ => Decoded::Malformed(3),
                    },
                    other => other,
                },
                Map::Host(codec, state, legacy) => match codec.next(data, state, *legacy) {
                    host::HostUnit::Shift => {
                        skip = true;
                        Decoded::Unit(0, 1)
                    }
                    host::HostUnit::Unit(c, n) => Decoded::Unit(c, n),
                    host::HostUnit::Incomplete => Decoded::Incomplete,
                    host::HostUnit::Malformed(n) => Decoded::Malformed(n),
                    host::HostUnit::Unmappable(n) => Decoded::Unmappable(n),
                },
                Map::Single(m) => m
                    .decode(byte)
                    .map_or(Decoded::Unmappable(1), |u| Decoded::Unit(u, 1)),
                Map::Double(m) => {
                    let unit = m.next(data);
                    if matches!(unit, Decoded::Supplementary(_)) && !m.four_byte_supplementary() {
                        pair_width = 2;
                    }
                    unit
                }
                Map::Ascii if byte > 127 => Decoded::Malformed(1),
                Map::Ascii | Map::Latin => Decoded::Unit(byte.into(), 1),
                Map::Utf32(order) if data.len() >= 4 => {
                    if self.start {
                        let (chosen, bom) = order.start(data);
                        *order = chosen;
                        skip = bom != 0;
                    }
                    Decoded::Supplementary(order.read(bytes[..4].try_into().unwrap()))
                }
                Map::Utf16(kind) if data.len() >= 2 => {
                    if matches!(*kind, UTF16 | UTF16_LE_BOM) {
                        skip = matches!(&data[..2], [254, 255] | [255, 254]);
                        *kind = if data[..2] == [255, 254] || (!skip && *kind == UTF16_LE_BOM) {
                            UTF16_LE
                        } else {
                            UTF16_BE
                        };
                    }
                    let word = |i: usize| {
                        if matches!(*kind, UTF16_LE | UTF16_LE_BOM) {
                            u16::from_le_bytes([bytes[i], bytes[i + 1]])
                        } else {
                            u16::from_be_bytes([bytes[i], bytes[i + 1]])
                        }
                    };
                    let u = word(0);
                    if (0xd800..=0xdbff).contains(&u) {
                        if data.len() < 4 {
                            Decoded::Incomplete
                        } else if let Some(Ok(c)) = char::decode_utf16([u, word(2)]).next() {
                            Decoded::Supplementary(c as u32)
                        } else {
                            Decoded::Malformed(4)
                        }
                    } else {
                        Decoded::Unit(u, 2)
                    }
                }
                _ => Decoded::Incomplete,
            };
            let mut second = None;
            let (ch, width) = match unit {
                Decoded::Composite([a, b]) => {
                    second = char::from_u32(b.into());
                    (char::from_u32(a.into()), 2)
                }
                Decoded::Unit(u, n) => (char::from_u32(u.into()), n),
                Decoded::Supplementary(cp) => (char::from_u32(cp), pair_width),
                Decoded::Reserved => (None, 4),
                Decoded::Malformed(n) | Decoded::Unmappable(n) => (None, n),
                Decoded::Incomplete if !last => {
                    self.pending = bytes;
                    self.len = data.len();
                    return (DecoderResult::InputEmpty, read + n, written);
                }
                Decoded::Incomplete => (None, data.len()),
            };
            // encoding_rs writes U+FFFD directly after a malformed result.
            // Do not consume a bad sequence until that write will fit.
            if ch.is_none() && !replacement_limit.is_some_and(|limit| written <= limit) {
                return (DecoderResult::OutputFull, read, written);
            }
            if !skip && let Some(c) = ch {
                let Some(size) = emit(c, second, written) else {
                    return (DecoderResult::OutputFull, read, written);
                };
                written += size;
            }
            self.start = false;
            read += width.saturating_sub(self.len);
            self.len = self.len.saturating_sub(width);
            if self.len != 0 {
                self.pending.copy_within(width..width + self.len, 0);
            }
            if ch.is_none() {
                return (
                    DecoderResult::Malformed(width as u8, self.len as u8),
                    read,
                    written,
                );
            }
        }
        (DecoderResult::InputEmpty, read, written)
    }
    pub fn decode_to_utf8_raw(
        &mut self,
        src: &[u8],
        dst: &mut [u8],
        last: bool,
    ) -> (DecoderResult, usize, usize) {
        self.raw(src, last, dst.len().checked_sub(3), |ch, second, i| {
            let size = ch.len_utf8() + second.map_or(0, char::len_utf8);
            let bytes = dst.get_mut(i..i + size)?;
            ch.encode_utf8(bytes);
            if let Some(c) = second {
                c.encode_utf8(&mut bytes[ch.len_utf8()..]);
            }
            Some(size)
        })
    }
    pub fn decode_to_utf16_raw(
        &mut self,
        src: &[u8],
        dst: &mut [u16],
        last: bool,
    ) -> (DecoderResult, usize, usize) {
        self.raw(src, last, dst.len().checked_sub(1), |ch, second, i| {
            let size = ch.len_utf16() + second.map_or(0, char::len_utf16);
            let units = dst.get_mut(i..i + size)?;
            ch.encode_utf16(units);
            if let Some(c) = second {
                c.encode_utf16(&mut units[ch.len_utf16()..]);
            }
            Some(size)
        })
    }
}

pub(crate) struct JavaEncoder(Map, &'static [u8], Option<u16>);
impl JavaEncoder {
    pub fn new(k: i32) -> Self {
        Self(Map::new(k, true), bom(k), None)
    }
    pub fn max_buffer_length_from_utf16_without_replacement(&self, n: usize) -> Option<usize> {
        if matches!(self.0, Map::Iso2022(..)) {
            return n.checked_mul(7)?.checked_add(3);
        }
        n.checked_mul(4)?.checked_add(
            self.1.len()
                + if self.2.is_some() {
                    2
                } else {
                    usize::from(self.has_pending_state())
                },
        )
    }
    pub fn max_buffer_length_from_utf8_without_replacement(&self, n: usize) -> Option<usize> {
        self.max_buffer_length_from_utf16_without_replacement(n)
    }
    fn write(&self, ch: char, out: &mut [u8; 6]) -> Option<usize> {
        if matches!(self.0, Map::Cesu8) {
            return Some(cesu8::write(ch, out));
        }
        let out: &mut [u8; 4] = (&mut out[..4]).try_into().unwrap();
        match &self.0 {
            Map::Host(codec, _, _) => {
                let value = codec.encode(ch)?;
                if value < 256 {
                    out[0] = value as u8;
                    Some(1)
                } else {
                    out[..2].copy_from_slice(&value.to_be_bytes());
                    Some(2)
                }
            }
            Map::Iscii(_) => iscii::write(ch, out),
            Map::Cesu8 | Map::Iso2022(..) => unreachable!(),
            Map::Single(m) => {
                out[0] = m.encode(ch)?;
                Some(1)
            }
            Map::Double(m) => m.write(ch, out),
            Map::Ascii | Map::Latin => {
                if matches!(self.0, Map::Ascii) && !ch.is_ascii() {
                    return None;
                }
                out[0] = u8::try_from(ch as u32).ok()?;
                Some(1)
            }
            Map::Utf32(order) => {
                *out = order.encode(ch);
                Some(4)
            }
            Map::Utf16(kind) => {
                for (bytes, u) in out.chunks_exact_mut(2).zip(ch.encode_utf16(&mut [0; 2])) {
                    let word = if matches!(*kind, UTF16_LE | UTF16_LE_BOM) {
                        u.to_le_bytes()
                    } else {
                        u.to_be_bytes()
                    };
                    bytes.copy_from_slice(&word);
                }
                Some(2 * ch.len_utf16())
            }
        }
    }
    fn raw(
        &mut self,
        src: impl Iterator<Item = (char, usize)>,
        dst: &mut [u8],
        mut replace: Option<&mut bool>,
        last: bool,
    ) -> (EncoderResult, usize, usize) {
        let (mut read, mut written) = (0, 0);
        if let Map::Iso2022(k, _, state) = &mut self.0 {
            let mut emit = |bytes: &[u8]| {
                let Some(target) = dst.get_mut(written..written + bytes.len()) else {
                    return false;
                };
                target.copy_from_slice(bytes);
                written += bytes.len();
                true
            };
            for (ch, size) in src {
                let code = iso2022::mapped(*k, ch);
                if code.is_none() && replace.is_none() {
                    return (EncoderResult::Unmappable(ch), read + size, written);
                }
                if !state.write(*k, code, iso2022::replacement(*k), &mut emit) {
                    return (EncoderResult::OutputFull, read, written);
                }
                if code.is_none()
                    && let Some(flag) = replace.as_deref_mut()
                {
                    *flag = true;
                }
                read += size;
            }
            if last && !state.finish(*k, &mut emit) {
                return (EncoderResult::OutputFull, read, written);
            }
            return (EncoderResult::InputEmpty, read, written);
        }
        for (ch, size) in src {
            if !self.1.is_empty() {
                let Some(target) = dst.get_mut(..self.1.len()) else {
                    return (EncoderResult::OutputFull, 0, 0);
                };
                target.copy_from_slice(self.1);
                written = self.1.len();
                self.1 = &[];
            }
            if let Map::Double(map) = &self.0
                && map.is_0213()
            {
                if let Some(base) = self.2 {
                    let joined = u16::try_from(ch as u32)
                        .ok()
                        .and_then(|next| map.combine(base, next));
                    let Some(out) = dst.get_mut(written..written + 2) else {
                        return (EncoderResult::OutputFull, read, written);
                    };
                    out.copy_from_slice(&joined.unwrap_or(base).to_be_bytes());
                    self.2 = None;
                    written += 2;
                    if joined.is_some() {
                        read += size;
                        continue;
                    }
                }
                if let Some(base) = map.pending_base(ch) {
                    self.2 = Some(base);
                    read += size;
                    continue;
                }
            }
            let mut buf = [0; 6];
            let width = self.write(ch, &mut buf);
            let bytes = match width {
                Some(n) => &buf[..n],
                None if replace.is_some() => match &self.0 {
                    Map::Double(m) => m.replacement(),
                    Map::Host(c, _, _) => host::replacement(c.kind),
                    _ => b"?",
                },
                None => return (EncoderResult::Unmappable(ch), read + size, written),
            };
            if let Map::Host(codec, shifted, _) = &mut self.0
                && codec.kind >= host::MIXED
                && *shifted != (bytes.len() == 2)
            {
                let Some(slot) = dst.get_mut(written) else {
                    return (EncoderResult::OutputFull, read, written);
                };
                *shifted = !*shifted;
                *slot = if *shifted { host::SO } else { host::SI };
                written += 1;
            }
            let Some(output) = dst.get_mut(written..written + bytes.len()) else {
                return (EncoderResult::OutputFull, read, written);
            };
            if width.is_none()
                && let Some(flag) = replace.as_deref_mut()
            {
                *flag = true;
            }
            output.copy_from_slice(bytes);
            written += bytes.len();
            read += size;
        }
        if last && let Some(base) = self.2 {
            let Some(out) = dst.get_mut(written..written + 2) else {
                return (EncoderResult::OutputFull, read, written);
            };
            out.copy_from_slice(&base.to_be_bytes());
            written += 2;
            self.2 = None;
        }
        if last
            && let Map::Host(_, shifted, _) = &mut self.0
            && *shifted
        {
            let Some(slot) = dst.get_mut(written) else {
                return (EncoderResult::OutputFull, read, written);
            };
            *slot = host::SI;
            written += 1;
            *shifted = false;
        }
        (EncoderResult::InputEmpty, read, written)
    }

    pub fn has_pending_state(&self) -> bool {
        self.2.is_some()
            || matches!(self.0, Map::Host(_, true, _))
            || matches!(self.0,Map::Iso2022(_,_,state) if state.0!=0)
    }
    pub fn replace(
        &mut self,
        src: impl Iterator<Item = (char, usize)>,
        dst: &mut [u8],
        last: bool,
    ) -> (crate::CoderResult, usize, usize, bool) {
        let mut errors = false;
        let (status, read, written) = self.raw(src, dst, Some(&mut errors), last);
        let result = match status {
            EncoderResult::InputEmpty => crate::CoderResult::InputEmpty,
            EncoderResult::OutputFull => crate::CoderResult::OutputFull,
            EncoderResult::Unmappable(_) => unreachable!(),
        };
        (result, read, written, errors)
    }

    pub fn encode_from_utf8_raw(
        &mut self,
        src: &str,
        dst: &mut [u8],
        last: bool,
    ) -> (EncoderResult, usize, usize) {
        self.raw(src.chars().map(|c| (c, c.len_utf8())), dst, None, last)
    }
    pub fn encode_from_utf16_raw(
        &mut self,
        src: &[u16],
        dst: &mut [u8],
        last: bool,
    ) -> (EncoderResult, usize, usize) {
        self.raw(utf16_chars(src), dst, None, last)
    }
}

pub(crate) fn utf16_chars(src: &[u16]) -> impl Iterator<Item = (char, usize)> + '_ {
    char::decode_utf16(src.iter().copied()).map(|r| {
        let c = r.unwrap_or(char::REPLACEMENT_CHARACTER);
        (c, c.len_utf16())
    })
}
