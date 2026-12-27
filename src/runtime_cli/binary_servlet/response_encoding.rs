//! Response charset selection and encoding of character output.

use hyper::header::{self, HeaderValue};
use unjw::wasm::archive_runtime as abi;
use wasmtime::{Caller, Linker, Result};

use crate::runtime_cli::archive::{TextEncoding, http::charset_parameter};

use super::{Exchange, GuestArray, Host, active, parameters::guest_units, response_output::Mode};

// One short, validated value per Store. Only the parse result is reusable.
// Writer selection, locale and explicit encoding remain request-local.
#[derive(Clone)]
pub(super) struct MediaType {
    header: HeaderValue,
    charset: Option<Vec<u16>>,
    canonical_charset: bool,
}

impl MediaType {
    fn parse(text: &str) -> Option<Self> {
        let header = HeaderValue::from_str(text).ok()?;
        let label = charset_parameter(text);
        let canonical_charset = label.is_some_and(|label| {
            text.split_once(';').is_some_and(|(_, field)| {
                field.strip_prefix("charset=") == Some(label)
            })
        });
        Some(Self {
            header,
            charset: label.map(|label| label.encode_utf16().collect()),
            canonical_charset,
        })
    }

    fn cached(slot: &mut Option<Self>, text: &str) -> Option<Self> {
        if let Some(parsed) = slot
            && parsed.header.as_bytes() == text.as_bytes()
        {
            return Some(parsed.clone());
        }
        let parsed = Self::parse(text)?;
        *slot = Some(parsed.clone());
        Some(parsed)
    }
}

pub(super) struct ResponseEncoding {
    default: Option<Vec<u16>>,
    label: Option<Vec<u16>>,
    explicit: bool,
    writer: Option<TextEncoding>,
    wrote_text: bool,
    pending_high: Option<u16>,
}

pub(super) fn link(linker: &mut Linker<Host>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        abi::Import::ServletSetResponseText.name(),
        |mut caller: Caller<'_, Host>,
         token: i64,
         field: i32,
         value: Option<GuestArray>|
         -> Result<i32> {
            if field == abi::SERVLET_RESPONSE_MEDIA_TYPE
                && let Some(array) = value
            {
                let len = array.len(&caller)? as usize;
                if len <= 128 {
                    let mut ascii = [0u8; 128];
                    let is_ascii = array.with_i16_range(&mut caller, 0, len, |units| {
                        encoding_rs::mem::copy_basic_latin_to_ascii(units, &mut ascii) == len
                    })?;
                    if is_ascii {
                        let text = std::str::from_utf8(&ascii[..len]).expect("ASCII media type");
                        let host = caller.data_mut();
                        let Some(exchange) = host.exchange.as_mut().filter(|e| e.token == token) else {
                            return Ok(0);
                        };
                        if exchange.is_committed() || exchange.including() {
                            return Ok(1);
                        }
                        let Some(parsed) = MediaType::cached(&mut host.media_type, text) else {
                            return Ok(0);
                        };
                        exchange.apply_media_type(parsed);
                        return Ok(1);
                    }
                }
            }
            let value = guest_units(&mut caller, value)?;
            let Some(exchange) = active(&mut caller, token) else {
                return Ok(0);
            };
            match field {
                abi::SERVLET_RESPONSE_MEDIA_TYPE => {
                    let value = value.as_deref().map(String::from_utf16_lossy);
                    Ok(i32::from(exchange.set_content_type(value.as_deref())))
                }
                abi::SERVLET_RESPONSE_CHARSET => {
                    exchange.set_response_encoding(value);
                    Ok(1)
                }
                _ => Ok(0),
            }
        },
    )?;
    Ok(())
}

impl ResponseEncoding {
    pub(super) fn new(default: Option<Vec<u16>>) -> Self {
        Self {
            default,
            label: None,
            explicit: false,
            writer: None,
            wrote_text: false,
            pending_high: None,
        }
    }

    pub(super) fn units(&self) -> Vec<u16> {
        self.label
            .as_ref()
            .or(self.default.as_ref())
            .cloned()
            .unwrap_or_else(|| "ISO-8859-1".encode_utf16().collect())
    }

    pub(super) fn reset(&mut self) {
        self.label = None;
        self.explicit = false;
        self.writer = None;
        self.discard_buffer();
    }

    pub(super) fn discard_buffer(&mut self) {
        self.wrote_text = false;
        self.pending_high = None;
    }

    pub(super) fn writer(&self) -> Option<TextEncoding> {
        self.writer
    }

    pub(super) fn has_buffered_character(&self) -> bool {
        self.pending_high.is_some()
    }

    pub(super) fn ascii_identity(&self, text: &[u16]) -> bool {
        self.pending_high.is_none()
            && matches!(
                self.writer.unwrap_or(TextEncoding::Latin1),
                TextEncoding::Utf8 | TextEncoding::Ascii | TextEncoding::Latin1
            )
            && encoding_rs::mem::is_basic_latin(text)
    }

    pub(super) fn encode(&mut self, units: &[u16]) -> Vec<u8> {
        let Some((&last, rest)) = units.split_last() else {
            return Vec::new();
        };
        let previous = self.pending_high.take();
        let encoding = self.writer.unwrap_or(TextEncoding::Latin1);
        // Fast path for UTF-8, US-ASCII, and ISO-8859-1: avoid intermediate
        // String allocation by narrowing ASCII chunks directly into the output
        // byte buffer and encoding any non-ASCII code points directly.
        if previous.is_none()
            && matches!(
                encoding,
                TextEncoding::Utf8 | TextEncoding::Ascii | TextEncoding::Latin1
            )
        {
            let units = if (0xd800..=0xdbff).contains(&last) {
                self.pending_high = Some(last);
                rest
            } else {
                units
            };
            let mut out = vec![0; units.len()];
            let off = encoding_rs::mem::copy_basic_latin_to_ascii(units, &mut out);
            out.truncate(off);
            if off == units.len() {
                return out;
            }
            match encoding {
                TextEncoding::Utf8 => {
                    let mut buf = [0u8; 4];
                    for decoded in char::decode_utf16(units[off..].iter().copied()) {
                        let ch = decoded.unwrap_or('?');
                        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                    }
                    return out;
                }
                TextEncoding::Ascii | TextEncoding::Latin1 => {
                    let max = if matches!(encoding, TextEncoding::Latin1) {
                        255
                    } else {
                        127
                    };
                    for decoded in char::decode_utf16(units[off..].iter().copied()) {
                        let ch = decoded.unwrap_or('?');
                        out.push(if u32::from(ch) <= max { ch as u8 } else { b'?' });
                    }
                    return out;
                }
                _ => unreachable!(),
            }
        }
        let units = if (0xd800..=0xdbff).contains(&last) {
            self.pending_high = Some(last);
            rest
        } else {
            units
        };
        let replacement = match encoding {
            TextEncoding::Utf16
            | TextEncoding::Utf16Be
            | TextEncoding::Utf16Le
            | TextEncoding::Utf32(_) => char::REPLACEMENT_CHARACTER,
            _ => '?',
        };
        let text: String = char::decode_utf16(previous.into_iter().chain(units.iter().copied()))
            .map(|unit| unit.unwrap_or(replacement))
            .collect();
        match encoding {
            TextEncoding::Utf32(order) => text.chars().flat_map(|ch| order.encode(ch)).collect(),
            TextEncoding::Utf8 => text.into_bytes(),
            encoding @ (TextEncoding::Ascii | TextEncoding::Latin1) => {
                let max = if matches!(encoding, TextEncoding::Latin1) {
                    255
                } else {
                    127
                };
                text.chars()
                    .map(|ch| if u32::from(ch) <= max { ch as u8 } else { b'?' })
                    .collect()
            }
            encoding @ (TextEncoding::Utf16 | TextEncoding::Utf16Be | TextEncoding::Utf16Le) => {
                let mut bytes = Vec::new();
                if matches!(encoding, TextEncoding::Utf16) && !self.wrote_text && !text.is_empty() {
                    bytes.extend_from_slice(&[0xfe, 0xff]);
                }
                self.wrote_text |= !text.is_empty();
                for unit in text.encode_utf16() {
                    let pair = if matches!(encoding, TextEncoding::Utf16Le) {
                        unit.to_le_bytes()
                    } else {
                        unit.to_be_bytes()
                    };
                    bytes.extend_from_slice(&pair);
                }
                bytes
            }
            TextEncoding::Double(codec) => codec.encoder().encode_text(&text, false).unwrap(),
            TextEncoding::Single(codec) => text
                .chars()
                .map(|ch| codec.mapping().encode(ch).unwrap_or(b'?'))
                .collect(),
            TextEncoding::Other(codec) => {
                let (bytes, _, unmappable) = codec.encode(&text);
                if !unmappable {
                    return bytes.into_owned();
                }
                let text: String = text
                    .chars()
                    .map(|ch| {
                        let mut storage = [0; 4];
                        if codec.encode(ch.encode_utf8(&mut storage)).2 {
                            '?'
                        } else {
                            ch
                        }
                    })
                    .collect();
                codec.encode(&text).0.into_owned()
            }
        }
    }
}

impl Exchange {
    pub(super) fn select_writer(&mut self) -> i32 {
        match self.output {
            Mode::Stream => return 0,
            Mode::Writer => {
                return if self.encoding.writer.is_some() {
                    1
                } else {
                    abi::SERVLET_WRITER_UNSUPPORTED_ENCODING
                };
            }
            Mode::Unselected => {}
        }

        if !self.is_committed() && self.encoding.label.is_none() {
            self.encoding.label = Some(self.encoding.units());
            self.update_content_type();
        }
        self.output = Mode::Writer;
        self.encoding.writer = match self.encoding.label.as_deref() {
            Some(label) => TextEncoding::open_utf16(label),
            None => Some(TextEncoding::Latin1),
        };
        if self.encoding.writer.is_some() {
            1
        } else {
            abi::SERVLET_WRITER_UNSUPPORTED_ENCODING
        }
    }

    pub(super) fn set_response_encoding(&mut self, encoding: Option<Vec<u16>>) {
        if !self.is_committed() && !self.including() && self.output != Mode::Writer {
            self.encoding.explicit = encoding.is_some();
            self.encoding.label = encoding;
            self.update_content_type();
        }
    }

    pub(super) fn set_locale_encoding(&mut self, encoding: Option<Vec<u16>>, clear: bool) {
        if self.output != Mode::Writer && !self.encoding.explicit && (clear || encoding.is_some()) {
            self.encoding.label = encoding;
            self.update_content_type();
        }
    }

    pub(super) fn set_content_type(&mut self, content_type: Option<&str>) -> bool {
        if self.is_committed() || self.including() {
            return true;
        }
        let Some(content_type) = content_type else {
            self.encoding.label = None;
            self.encoding.explicit = false;
            self.headers.remove(header::CONTENT_TYPE);
            return true;
        };
        let Some(parsed) = MediaType::parse(content_type) else {
            return false;
        };
        self.apply_media_type(parsed);
        true
    }

    fn apply_media_type(&mut self, parsed: MediaType) {
        let canonical = match parsed.charset {
            None => self.encoding.label.is_none(),
            Some(label) if self.output != Mode::Writer => {
                self.encoding.label = Some(label);
                self.encoding.explicit = true;
                parsed.canonical_charset
            }
            Some(_) => false,
        };
        self.headers.insert(header::CONTENT_TYPE, parsed.header);
        if !canonical {
            self.update_content_type();
        }
    }

    fn update_content_type(&mut self) {
        let Some(header) = self.headers.get(header::CONTENT_TYPE) else {
            return;
        };
        let Ok(content_type) = header.to_str() else {
            return;
        };
        let mut value = if charset_parameter(content_type).is_some() {
            without_charset(content_type)
        } else {
            content_type.to_owned()
        };
        if let Some(label) = self.encoding.label.as_deref()
            && let Ok(label) = String::from_utf16(label)
        {
            value.push_str(";charset=");
            value.push_str(&label);
        }
        if let Ok(value) = HeaderValue::from_str(&value) {
            self.headers.insert(header::CONTENT_TYPE, value);
        }
    }
}

fn without_charset(content_type: &str) -> String {
    let (mut quoted, mut escaped) = (false, false);
    let mut fields = content_type.split(|ch| {
        if escaped {
            escaped = false;
        } else if ch == '"' {
            quoted = !quoted;
        } else if quoted && ch == '\\' {
            escaped = true;
        } else if !quoted && ch == ';' {
            return true;
        }
        false
    });
    let mut value = fields.next().unwrap_or_default().to_owned();
    for field in fields {
        if !field
            .split_once('=')
            .is_some_and(|(key, _)| key.trim().eq_ignore_ascii_case("charset"))
        {
            value.push(';');
            value.push_str(field);
        }
    }
    value
}

#[test]
fn media_type_cache_preserves_spelling_and_rejects_invalid_values() {
    let mut slot = None;
    for text in ["text/plain;charset=utf-8", "text/plain;charset=UTF-8"] {
        for _ in 0..2 {
            let parsed = MediaType::cached(&mut slot, text).unwrap();
            assert_eq!(parsed.header.as_bytes(), text.as_bytes());
            assert!(parsed.canonical_charset);
            assert_eq!(String::from_utf16(&parsed.charset.unwrap()).unwrap(), text.split_once('=').unwrap().1);
        }
        assert!(MediaType::cached(&mut slot, "text/plain\r\n").is_none());
    }
    let quoted = MediaType::cached(&mut slot, "text/plain; charset=\"UTF-8\"").unwrap();
    assert!(!quoted.canonical_charset);
    assert!(MediaType::cached(&mut slot, "text/plain").unwrap().charset.is_none());
}
