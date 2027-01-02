//! Java charset names, encoding and decoding.
pub mod charset;
use crate::wasm::archive_runtime::{self as abi, charset_decoder::Utf32};
use std::borrow::Cow;
#[derive(Clone, Copy)]
pub enum Encoding {
    Utf8,
    Utf16,
    Utf16Be,
    Utf16Le,
    Utf32(Utf32),
    Ascii,
    Latin1,
    Single(&'static abi::single_byte::Codec),
    Double(&'static abi::double_byte::Codec),
    Other(&'static encoding_rs::Encoding),
}

impl Encoding {
    pub fn for_release(self, release: i32) -> Self {
        if let Self::Other(codec) = self
            && release == 8
            && let Some(selected) = encoding_rs::java::for_label(codec.name().as_bytes(), 8)
        {
            return Self::Other(selected);
        }
        if let Self::Double(codec) = self
            && matches!(release, 8 | 11 | 17 | 21)
            && let Some(selected) = abi::charsets::registry(release as u16).double_byte(codec.name)
        {
            return Self::Double(selected);
        }
        if let Self::Single(codec) = self
            && matches!(release, 8 | 11 | 17 | 21)
            && let Some(selected) = abi::charsets::registry(release as u16).single_byte(codec.name)
        {
            return Self::Single(selected);
        }
        self
    }

    pub fn open_utf16(label: &[u16]) -> Option<Self> {
        // Charset names only allow ASCII. Keep short labels on the stack
        // and leave validation and alias resolution to the normal lookup.
        let mut ascii = [0; 64];
        if let Some(buffer) = ascii.get_mut(..label.len()) {
            if encoding_rs::mem::copy_basic_latin_to_ascii(label, buffer) != label.len() {
                return None;
            }
            return Self::open(std::str::from_utf8(buffer).ok()?);
        }
        Self::open(&String::from_utf16(label).ok()?)
    }

    pub fn open(label: &str) -> Option<Self> {
        if label.eq_ignore_ascii_case("UTF-8") {
            return Some(Self::Utf8);
        }
        if label.eq_ignore_ascii_case("ISO-8859-1") {
            return Some(Self::Latin1);
        }
        let (first, suffix) = label.as_bytes().split_first()?;
        if !first.is_ascii_alphanumeric()
            || !suffix.iter().all(|&unit| {
                unit.is_ascii_alphanumeric() || matches!(unit, b'-' | b'+' | b'.' | b':' | b'_')
            })
        {
            return None;
        }
        Some(match label.to_ascii_lowercase().as_str() {
            "utf8" | "unicode-1-1-utf-8" => Self::Utf8,
            "utf-32" | "utf32" | "utf_32" => Self::Utf32(Utf32::Auto),
            "utf-32be" | "utf_32be" | "x-utf-32be" => Self::Utf32(Utf32::Big),
            "utf-32le" | "utf_32le" | "x-utf-32le" => Self::Utf32(Utf32::Little),
            "utf-16" | "utf16" | "unicode" => Self::Utf16,
            "utf-16be" | "utf_16be" | "unicodebigunmarked" => Self::Utf16Be,
            "utf-16le" | "utf_16le" | "unicodelittleunmarked" => Self::Utf16Le,
            "us-ascii" | "ascii" | "iso646-us" | "ansi_x3.4-1968" => Self::Ascii,
            "iso8859_1" | "iso8859-1" | "latin1" | "l1" => Self::Latin1,
            label => match abi::charsets::registry(25).single_byte(label) {
                Some(codec) => Self::Single(codec),
                None => {
                    if let Some(codec) = abi::charsets::registry(25).double_byte(label) {
                        Self::Double(codec)
                    } else {
                        Self::Other(encoding_rs::Encoding::for_label_no_replacement(
                            label.as_bytes(),
                        )?)
                    }
                }
            },
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf32(Utf32::Auto) => "UTF-32",
            Self::Utf32(Utf32::Big) => "UTF-32BE",
            Self::Utf32(Utf32::Little) => "UTF-32LE",
            Self::Utf16 => "UTF-16",
            Self::Utf16Be => "UTF-16BE",
            Self::Utf16Le => "UTF-16LE",
            Self::Ascii => "US-ASCII",
            Self::Latin1 => "ISO-8859-1",
            Self::Double(codec) => codec.name,
            Self::Single(codec) => codec.name,
            Self::Other(encoding) if encoding == encoding_rs::GB18030 => "GB18030",
            Self::Other(encoding) if encoding == encoding_rs::MACINTOSH => "x-MacRoman",
            Self::Other(encoding) if encoding == encoding_rs::X_MAC_CYRILLIC => "x-MacCyrillic",
            Self::Other(encoding) if encoding == encoding_rs::WINDOWS_874 => "x-windows-874",
            Self::Other(encoding) => encoding.name(),
        }
    }

    pub fn can_encode(self, ch: char) -> bool {
        match self {
            Self::Ascii => ch.is_ascii(),
            Self::Latin1 => ch as u32 <= 0xff,
            Self::Double(codec) => codec.encoder().write(ch, &mut [0; 4]).is_some(),
            Self::Single(codec) => codec.mapping().encode(ch).is_some(),
            Self::Other(encoding) if !ch.is_ascii() => {
                let mut storage = [0; 4];
                !encoding.encode(ch.encode_utf8(&mut storage)).2
            }
            _ => true,
        }
    }

    pub fn encode_strict(self, text: &str) -> Option<Cow<'_, [u8]>> {
        match self {
            Self::Utf8 => Some(Cow::Borrowed(text.as_bytes())),
            Self::Ascii | Self::Latin1 if text.is_ascii() => Some(Cow::Borrowed(text.as_bytes())),
            Self::Ascii => None,
            Self::Double(codec) => codec.encoder().encode_text(text, true).map(Cow::Owned),
            Self::Single(codec) => {
                let table = codec.mapping();
                text.chars()
                    .map(|ch| table.encode(ch))
                    .collect::<Option<Vec<_>>>()
                    .map(Cow::Owned)
            }
            Self::Latin1 => text
                .chars()
                .map(|ch| u8::try_from(ch).ok())
                .collect::<Option<Vec<_>>>()
                .map(Cow::Owned),
            Self::Other(encoding) => {
                let (bytes, _, errors) = encoding.encode(text);
                (!errors).then_some(bytes)
            }
            Self::Utf16 | Self::Utf16Be | Self::Utf16Le | Self::Utf32(_) => {
                Some(Cow::Owned(self.encode(text)))
            }
        }
    }

    pub fn encode(self, text: &str) -> Vec<u8> {
        match self {
            Self::Utf32(order) => text.chars().flat_map(|ch| order.encode(ch)).collect(),
            Self::Utf8 => text.as_bytes().to_vec(),
            Self::Utf16 | Self::Utf16Be | Self::Utf16Le => {
                let mut output = Vec::new();
                if matches!(self, Self::Utf16) {
                    output.extend_from_slice(&[0xfe, 0xff]);
                }
                for unit in text.encode_utf16() {
                    let bytes = if matches!(self, Self::Utf16Le) {
                        unit.to_le_bytes()
                    } else {
                        unit.to_be_bytes()
                    };
                    output.extend_from_slice(&bytes);
                }
                output
            }
            Self::Ascii | Self::Latin1 => text
                .chars()
                .map(|ch| if self.can_encode(ch) { ch as u8 } else { b'?' })
                .collect(),
            Self::Double(codec) => codec.encoder().encode_text(text, false).unwrap(),
            Self::Single(codec) => {
                let table = codec.mapping();
                text.chars()
                    .map(|ch| table.encode(ch).unwrap_or(b'?'))
                    .collect()
            }
            Self::Other(encoding) => encoding.encode(text).0.into_owned(),
        }
    }

    pub fn decode(self, input: &[u8]) -> Cow<'_, str> {
        match self {
            Self::Utf8 | Self::Utf16 | Self::Utf16Be | Self::Utf16Le | Self::Utf32(_) => {
                if matches!(self, Self::Utf8)
                    && let Ok(text) = std::str::from_utf8(input)
                {
                    return Cow::Borrowed(text);
                }
                // Java consumes malformed surrogate sequences as a single replacement.
                let mut units = Vec::with_capacity(input.len());
                charset::decode_complete(
                    false,
                    charset::kind(self).unwrap(),
                    input,
                    &[0xfffd],
                    abi::charset_decoder::REPLACE,
                    abi::charset_decoder::REPLACE,
                    &mut units,
                )
                .expect("Unicode replacement decoder");
                Cow::Owned(String::from_utf16_lossy(&units))
            }
            Self::Ascii => Cow::Owned(
                input
                    .iter()
                    .map(|&byte| {
                        if byte.is_ascii() {
                            char::from(byte)
                        } else {
                            char::REPLACEMENT_CHARACTER
                        }
                    })
                    .collect(),
            ),
            Self::Latin1 => Cow::Owned(input.iter().map(|&byte| char::from(byte)).collect()),
            Self::Double(codec) => Cow::Owned(codec.decoder().decode_text(input, false).unwrap()),
            Self::Single(codec) => {
                let table = codec.mapping();
                Cow::Owned(
                    input
                        .iter()
                        .map(|&byte| {
                            table
                                .decode(byte)
                                .and_then(|c| char::from_u32(c as u32))
                                .unwrap_or(char::REPLACEMENT_CHARACTER)
                        })
                        .collect(),
                )
            }
            Self::Other(encoding) => encoding.decode_without_bom_handling(input).0,
        }
    }

    pub fn decode_strict(self, input: &[u8]) -> Option<Cow<'_, str>> {
        if matches!(self, Self::Latin1) {
            return Some(self.decode(input));
        }
        if matches!(self, Self::Ascii) {
            return std::str::from_utf8(input)
                .ok()
                .filter(|text| text.is_ascii())
                .map(Cow::Borrowed);
        }
        let (codec, input) = match self {
            Self::Double(codec) => return codec.decoder().decode_text(input, true).map(Cow::Owned),
            Self::Single(codec) => {
                let table = codec.mapping();
                return input
                    .iter()
                    .map(|&byte| table.decode(byte).and_then(|c| char::from_u32(c as u32)))
                    .collect::<Option<String>>()
                    .map(Cow::Owned);
            }
            Self::Utf32(order) => {
                let (order, skip) = order.start(input);
                let (words, tail) = input[skip..].as_chunks::<4>();
                if !tail.is_empty() {
                    return None;
                }
                return words
                    .iter()
                    .map(|&word| char::from_u32(order.read(word)))
                    .collect::<Option<String>>()
                    .map(Cow::Owned);
            }
            Self::Utf16 if input.starts_with(&[0xff, 0xfe]) => (encoding_rs::UTF_16LE, &input[2..]),
            Self::Utf16 if input.starts_with(&[0xfe, 0xff]) => (encoding_rs::UTF_16BE, &input[2..]),
            Self::Utf16 | Self::Utf16Be => (encoding_rs::UTF_16BE, input),
            Self::Utf16Le => (encoding_rs::UTF_16LE, input),
            Self::Utf8 => (encoding_rs::UTF_8, input),
            Self::Other(codec) => (codec, input),
            Self::Latin1 | Self::Ascii => unreachable!(),
        };
        codec.decode_without_bom_handling_and_without_replacement(input)
    }
}
