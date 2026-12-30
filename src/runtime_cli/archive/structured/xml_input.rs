//! Bounded XML input and Java stream callbacks shared by SAX and StAX.

use std::io::{self, Read};

use encoding_rs::{DecoderResult, UTF_8, UTF_16BE, UTF_16LE};
use unjw::wasm::archive_runtime::declaration_label;
use unjw::wasm::archive_runtime::{charset_decoder::Utf32, sax as abi};
use wasmtime::{AsContextMut, EqRef, OwnedRooted, Result, RootScope, Rooted, StructRef, TypedFunc};

use super::{Encoding, GuestArray};
use crate::runtime_cli::{
    archive::{char_range, object::Payload},
    http_io::GuestBytes,
};

mod ebcdic;

use crate::runtime_cli::archive::GuestRef;
pub(super) type ReadGuest = TypedFunc<(GuestRef, GuestRef, i32), GuestRef>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Sax,
    Stax,
    Properties,
}

#[derive(Debug)]
pub(super) struct MalformedBytes;

impl std::fmt::Display for MalformedBytes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Invalid byte 1 of 1-byte UTF-8 sequence.")
    }
}

impl std::error::Error for MalformedBytes {}

pub(super) struct Input<F> {
    read_chunk: F,
    encoding: &'static str,
    decoder: Decoder,
    output: Vec<u8>,
    position: usize,
    eof: bool,
}

impl<F: FnMut() -> io::Result<Vec<u8>>> Input<F> {
    pub(super) fn new(
        mode: Mode,
        characters: bool,
        label: Option<&str>,
        mut read_chunk: F,
    ) -> io::Result<Self> {
        let mut raw = Vec::new();
        let mut eof = false;
        let mut read_more = |raw: &mut Vec<u8>| -> io::Result<bool> {
            if !eof {
                let chunk = read_chunk()?;
                eof = chunk.is_empty();
                raw.extend(chunk);
            }
            Ok(!eof)
        };
        if !characters && mode != Mode::Properties {
            let page = if let Some(label) = label {
                ebcdic::lookup(label)
            } else {
                while raw.len() < 4 && read_more(&mut raw)? {}
                if raw.starts_with(&[0x4c, 0x6f, 0xa7, 0x94]) {
                    let declared = encoded_declaration(&mut raw, &mut read_more, |[b]| {
                        Some(ebcdic::CP037[b as usize])
                    })?;
                    Some(match declared {
                        None => &ebcdic::CP037,
                        Some(name) => ebcdic::lookup(&name)
                            .ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported, name))?,
                    })
                } else {
                    None
                }
            };
            if let Some(page) = page {
                return Self::start(read_chunk, "CP037", Decoder::Ebcdic(page), raw, eof);
            }
        }
        let mut ucs4 = false;
        let encoding = match (characters, label) {
            (true, _) => Encoding::Utf16Le,
            (false, Some(label)) => match open_encoding(label)? {
                Encoding::Utf16 => {
                    while raw.len() < 2 && read_more(&mut raw)? {}
                    if raw.starts_with(b"\xff\xfe") {
                        Encoding::Utf16Le
                    } else {
                        Encoding::Utf16Be
                    }
                }
                encoding => encoding,
            },
            (false, None) => {
                let encoding = detect_encoding(&mut raw, &mut read_more)?;
                if let Encoding::Utf32(order) = encoding
                    && mode != Mode::Properties
                {
                    // Xerces infers UCS-4 only from the initial '<' pattern.
                    // A four-byte BOM does not select its Java UTF-32 decoder.
                    if order.start(&raw).1 != 0 {
                        // The BE prefix falls through to UTF-8. The LE prefix
                        // selects UTF-16LE and leaves a NUL in the prolog.
                        return Err(match order {
                            Utf32::Big => {
                                io::Error::new(io::ErrorKind::InvalidData, MalformedBytes)
                            }
                            _ => io::Error::new(
                                io::ErrorKind::InvalidData,
                                "Content is not allowed in prolog.",
                            ),
                        });
                    }
                    let declared = encoded_declaration(&mut raw, read_more, |word| {
                        u8::try_from(order.read(word)).ok()
                    })?;
                    match declared.filter(|name| !name.eq_ignore_ascii_case("ISO-10646-UCS-4")) {
                        None => {
                            ucs4 = true;
                            encoding
                        }
                        Some(name) if mode == Mode::Stax => {
                            return Err(io::Error::new(
                                io::ErrorKind::InvalidData,
                                format!("Invalid encoding name \"{name}\"."),
                            ));
                        }
                        Some(name) => {
                            let declared = open_encoding(&name)?;
                            let compatible = match declared {
                                Encoding::Utf32(Utf32::Auto) => order == Utf32::Big,
                                Encoding::Utf32(fixed) => fixed == order,
                                _ => false,
                            };
                            if !compatible {
                                return Err(io::Error::new(
                                    io::ErrorKind::InvalidData,
                                    "XML encoding conflicts with byte order",
                                ));
                            }
                            declared
                        }
                    }
                } else {
                    encoding
                }
            }
        };
        let name = if ucs4 {
            "ISO-10646-UCS-4"
        } else {
            encoding.name()
        };
        Self::start(read_chunk, name, Decoder::new(encoding, ucs4), raw, eof)
    }

    fn start(
        read_chunk: F,
        encoding: &'static str,
        decoder: Decoder,
        raw: Vec<u8>,
        eof: bool,
    ) -> io::Result<Self> {
        let mut input = Self {
            read_chunk,
            encoding,
            decoder,
            output: Vec::new(),
            position: 0,
            eof,
        };
        if !raw.is_empty() {
            input.decoder.decode(&raw, eof, &mut input.output)?;
        }
        Ok(input)
    }

    pub(super) fn encoding(&self) -> &'static str {
        self.encoding
    }

    fn next(&mut self) -> io::Result<()> {
        let raw = (self.read_chunk)()?;
        self.eof = raw.is_empty();
        self.position = 0;
        self.decoder.decode(&raw, self.eof, &mut self.output)
    }
}

// DocumentBuilder records the encoding selected before processing the
// declaration. An ASCII-compatible declaration may switch the decoder
// later without changing Document.getInputEncoding().
pub(super) fn initial_encoding(bytes: &[u8], decoder: &'static str) -> &'static str {
    if bytes.starts_with(b"<?xml") || bytes.starts_with(b"\xef\xbb\xbf") {
        "UTF-8"
    } else {
        decoder
    }
}

// DOM and XSD share the Java decoder used by streaming XML parsers.
// Keep the original allocation for UTF-8 and
// preserve the XML declaration so diagnostic coordinates do not move.
pub(super) fn document_bytes(mut bytes: Vec<u8>) -> Option<(Vec<u8>, &'static str)> {
    let mut chunks = bytes.chunks(16384);
    let mut stream = Input::new(Mode::Sax, false, None, || {
        Ok(chunks.next().unwrap_or_default().to_vec())
    })
    .ok()?;
    let encoding = stream.encoding();
    if encoding == "UTF-8" {
        drop(stream);
        if bytes.starts_with(b"\xef\xbb\xbf") {
            bytes.drain(..3);
        }
        std::str::from_utf8(&bytes).ok()?;
        return Some((bytes, encoding));
    }
    let mut decoded = Vec::new();
    stream.read_to_end(&mut decoded).ok()?;
    Some((decoded, initial_encoding(&bytes, encoding)))
}

fn open_encoding(label: &str) -> io::Result<Encoding> {
    Encoding::open(label)
        .ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported, label.to_owned()))
}

fn detect_encoding(
    raw: &mut Vec<u8>,
    mut read_more: impl FnMut(&mut Vec<u8>) -> io::Result<bool>,
) -> io::Result<Encoding> {
    while raw.len() < 4 && read_more(raw)? {}
    if raw.starts_with(&[0, 0, 0xfe, 0xff]) || raw.starts_with(&[0, 0, 0, b'<']) {
        return Ok(Encoding::Utf32(Utf32::Big));
    }
    if raw.starts_with(&[0xff, 0xfe, 0, 0]) || raw.starts_with(&[b'<', 0, 0, 0]) {
        return Ok(Encoding::Utf32(Utf32::Little));
    }
    if raw.starts_with(b"\xfe\xff") || raw.starts_with(b"\0<\0?") {
        return Ok(Encoding::Utf16Be);
    }
    if raw.starts_with(b"\xff\xfe") || raw.starts_with(b"<\0?\0") {
        return Ok(Encoding::Utf16Le);
    }
    if raw.starts_with(b"\xef\xbb\xbf") {
        raw.drain(..3);
    }
    // A declaration has XML whitespace after "xml". A processing instruction can share the prefix.
    const PREFIX: &[u8] = b"<?xml";
    while PREFIX.starts_with(raw) && read_more(raw)? {}
    if raw.starts_with(PREFIX)
        && matches!(raw.get(PREFIX.len()), Some(b' ' | b'\t' | b'\r' | b'\n'))
    {
        let mut start = PREFIX.len();
        loop {
            if let Some(end) = raw[start..].windows(2).position(|pair| pair == b"?>") {
                return declaration_label(&raw[..start + end + 2])?
                    .as_deref()
                    .map_or(Ok(Encoding::Utf8), open_encoding);
            }
            start = raw.len() - 1;
            if !read_more(raw)? {
                break;
            }
        }
    }
    Ok(Encoding::Utf8)
}

// Inspect only the XML declaration. Leave all bytes available for fastxml
// so the declaration event and source positions are preserved.
fn encoded_declaration<const N: usize>(
    raw: &mut Vec<u8>,
    mut read_more: impl FnMut(&mut Vec<u8>) -> io::Result<bool>,
    decode: impl Fn([u8; N]) -> Option<u8>,
) -> io::Result<Option<String>> {
    let mut declaration = Vec::new();
    let mut offset = 0;
    const PREFIX: &[u8] = b"<?xml";
    loop {
        while raw.len() - offset < N {
            if !read_more(raw)? {
                return Ok(None);
            }
        }
        let word = raw[offset..offset + N].try_into().unwrap();
        offset += N;
        let Some(byte) = decode(word) else {
            return Ok(None);
        };
        let index = declaration.len();
        if index < PREFIX.len() && byte != PREFIX[index]
            || index == PREFIX.len() && !matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
        {
            return Ok(None);
        }
        declaration.push(byte);
        if declaration.ends_with(b"?>") {
            return declaration_label(&declaration);
        }
    }
}

enum Decoder {
    Utf32 {
        order: Utf32,
        started: bool,
        ucs4: bool,
        pending: Vec<u8>,
    },
    Ebcdic(ebcdic::Table),
    SingleByte(Encoding),
    Double(
        unjw::wasm::archive_runtime::double_byte::View<'static>,
        Vec<u8>,
    ),
    Multibyte(encoding_rs::Decoder),
}

impl Decoder {
    fn new(encoding: Encoding, ucs4: bool) -> Self {
        let codec = match encoding {
            Encoding::Ascii | Encoding::Latin1 | Encoding::Single(_) => {
                return Self::SingleByte(encoding);
            }
            Encoding::Utf32(order) => {
                return Self::Utf32 {
                    order,
                    started: false,
                    ucs4,
                    pending: Vec::new(),
                };
            }
            Encoding::Utf8 => UTF_8,
            Encoding::Utf16 | Encoding::Utf16Be => UTF_16BE,
            Encoding::Utf16Le => UTF_16LE,
            Encoding::Double(codec) => return Self::Double(codec.decoder(), Vec::new()),
            Encoding::Other(codec) => codec,
        };
        Self::Multibyte(codec.new_decoder_with_bom_removal())
    }

    fn decode(&mut self, raw: &[u8], eof: bool, output: &mut Vec<u8>) -> io::Result<()> {
        let malformed = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Malformed XML character encoding",
            )
        };
        match self {
            Self::Utf32 {
                order,
                started,
                ucs4,
                pending,
            } => {
                output.clear();
                pending.extend_from_slice(raw);
                let mut skip = 0;
                if !*started && pending.len() >= 4 {
                    (*order, skip) = order.start(pending);
                    *started = true;
                }
                let (words, tail) = pending[skip..].as_chunks::<4>();
                for &word in words {
                    let value = order.read(word);
                    // The JDK UCSReader writes one Java char per word. A named
                    // UTF-32 decoder instead emits both halves of a surrogate pair.
                    let value = if *ucs4 { value & 0xffff } else { value };
                    let scalar = char::from_u32(value).ok_or_else(malformed)?;
                    output.extend_from_slice(scalar.encode_utf8(&mut [0; 4]).as_bytes());
                }
                if eof && !tail.is_empty() {
                    return Err(malformed());
                }
                pending.drain(..pending.len() - tail.len());
            }
            Self::Double(table, pending) => {
                pending.extend_from_slice(raw);
                output.clear();
                let n = table.visit(pending, eof, |u, _, _, _| {
                    let ch = u.and_then(char::from_u32).ok_or_else(malformed)?;
                    output.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
                    Ok::<_, io::Error>(())
                })?;
                pending.drain(..n);
            }
            Self::Ebcdic(table) => {
                output.clear();
                output.reserve(raw.len());
                for &byte in raw {
                    let scalar = char::from(table[byte as usize]);
                    output.extend_from_slice(scalar.encode_utf8(&mut [0; 4]).as_bytes());
                }
            }
            Self::SingleByte(encoding) => {
                let text = encoding.decode_strict(raw).ok_or_else(malformed)?;
                output.clear();
                output.extend_from_slice(text.as_bytes());
            }
            Self::Multibyte(decoder) => {
                let capacity = decoder
                    .max_utf8_buffer_length_without_replacement(raw.len())
                    .ok_or_else(|| io::Error::other("XML input exceeds the decoder capacity"))?;
                output.resize(capacity, 0);
                let (result, _, written) =
                    decoder.decode_to_utf8_without_replacement(raw, output, eof);
                if result != DecoderResult::InputEmpty {
                    return Err(malformed());
                }
                output.truncate(written);
            }
        }
        Ok(())
    }
}

impl<F: FnMut() -> io::Result<Vec<u8>>> Read for Input<F> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        if output.is_empty() {
            return Ok(0);
        }
        while self.position == self.output.len() && !self.eof {
            self.next()?;
        }
        let available = &self.output[self.position..];
        let count = output.len().min(available.len());
        output[..count].copy_from_slice(&available[..count]);
        self.position += count;
        Ok(count)
    }
}

pub(super) fn read_guest(
    caller: &mut impl AsContextMut,
    context: Rooted<StructRef>,
    read: &ReadGuest,
    scratch: GuestArray,
    characters: bool,
) -> Result<(Option<OwnedRooted<EqRef>>, Vec<u8>)> {
    let mut scope = RootScope::new(caller);
    let capacity = i32::try_from(scratch.len(&scope)?)?;
    let count = loop {
        let exception = read.call(
            &mut scope,
            (Some(context.to_eqref()), Some(scratch.to_eqref()), capacity),
        )?;
        if let Some(error) = exception {
            return Ok((Some(error.to_owned_rooted(&mut scope)?), Vec::new()));
        }
        let count = context
            .payload_field(&mut scope, abi::READ_COUNT)?
            .unwrap_i32();
        if count != 0 {
            break count;
        }
    };
    wasmtime::ensure!(
        (-1..=capacity).contains(&count),
        "invalid XML input read count"
    );
    let bytes = if count == -1 {
        Vec::new()
    } else if characters {
        char_range(&mut scope, &scratch, 0, count)?
            .into_iter()
            .flat_map(u16::to_le_bytes)
            .collect()
    } else {
        let input = GuestBytes::new(&scope, &scratch, 0, count)?;
        let mut bytes = vec![0; count as usize];
        input.copy_to(&mut scope, 0, &mut bytes)?;
        bytes
    };
    Ok((None, bytes))
}
