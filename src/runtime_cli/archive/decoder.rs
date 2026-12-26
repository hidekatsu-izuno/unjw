//! Incremental text decoding for Java readers and the tool launcher.

use crate::runtime_cli::MutexExt;
#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod bulk;
mod charset;
mod encoder;
mod input_reader;
mod step;

use std::{
    borrow::Cow,
    sync::{Arc, Mutex},
};

use unjw::wasm::archive_runtime::{
    self as abi, Import, charset_decoder, text_decoder::NEED_BYTES,
};
use wasmtime::{ArrayRef, Caller, ExternRef, Linker, Result, Rooted, ensure};

use crate::runtime_cli::http_io::GuestBytes;

use super::{
    Runtime,
    http::{char_array, char_array_from_slice, string, units},
    structured::Encoding,
};

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::Utf8DecoderNew.name(),
        |mut caller: Caller<'_, T>| {
            ExternRef::new(
                &mut caller,
                Arc::new(Mutex::new(Decoder::new(Encoding::Utf8))),
            )
        },
    )?;
    for (name, legacy) in Import::TextDecoderNew.utf16_bindings() {
        linker.func_wrap(
            abi::MODULE,
            name,
            move |mut caller: Caller<'_, T>, label: Option<Rooted<ArrayRef>>| {
                let encoding = match label {
                    Some(label) => {
                        Encoding::open(&string(&mut caller, &label)?).unwrap_or(Encoding::Utf8)
                    }
                    None => Encoding::Utf8,
                };
                ExternRef::new(
                    &mut caller,
                    Arc::new(Mutex::new(Decoder::with_policy(encoding, legacy))),
                )
            },
        )?;
    }
    linker.func_wrap(
        abi::MODULE,
        Import::Utf8DecoderPush.name(),
        |mut caller: Caller<'_, T>,
         state: Rooted<ExternRef>,
         array: Rooted<ArrayRef>,
         count: i32| {
            if count == -1 {
                return decoder(&caller, &state)?
                    .lock_unpoisoned()
                    .push(&[], true);
            }
            let source = GuestBytes::new(&caller, &array, 0, count)?;
            // Keep the decoder alive independently of the store while borrowing guest bytes.
            let state = Arc::clone(decoder(&caller, &state)?);
            source.with_range(&mut caller, 0, source.len(), |bytes| {
                state.lock_unpoisoned().push(bytes, false)
            })?
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::Utf8DecoderRead.name(),
        |caller: Caller<'_, T>, state: Rooted<ExternRef>| {
            let mut state = decoder(&caller, &state)?.lock_unpoisoned();
            Ok(match state.output.get(state.cursor).copied() {
                Some(unit) => {
                    state.cursor += 1;
                    i32::from(unit)
                }
                None if state.eof => -1,
                None => NEED_BYTES,
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextDecoderLine.name(),
        |mut caller: Caller<'_, T>, state: Rooted<ExternRef>, template: Rooted<ArrayRef>| {
            let state = Arc::clone(decoder(&caller, &state)?);
            let mut state = state.lock_unpoisoned();
            match state.line() {
                Line::Complete(units) => char_array_from_slice(&mut caller, &template, &units)
                    .map(|line| (0, Some(line))),
                Line::End => Ok((-1, None)),
                Line::NeedsInput => Ok((NEED_BYTES, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextDecoderDiscardLine.name(),
        |caller: Caller<'_, T>, state: Rooted<ExternRef>| -> Result<()> {
            decoder(&caller, &state)?
                .lock_unpoisoned()
                .partial_line
                .clear();
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CharsetKindFor.name(),
        |mut caller: Caller<'_, T>, label: Rooted<ArrayRef>, release: i32| -> Result<i32> {
            let name = string(&mut caller, &label)?;
            Ok(Encoding::open(&name)
                .map(|enc| enc.for_release(release))
                .and_then(charset::kind)
                .unwrap_or(-1))
        },
    )?;
    for (name, legacy) in Import::CharsetDecoderDecode.utf16_bindings() {
        linker.func_wrap(
            abi::MODULE,
            name,
            move |mut caller: Caller<'_, T>,
                  bytes: Rooted<ArrayRef>,
                  start: i32,
                  length: i32,
                  kind: i32,
                  template: Rooted<ArrayRef>,
                  malformed: i32,
                  unmappable: i32|
                  -> Result<(Option<Rooted<ArrayRef>>, i32, i32, i32)> {
                ensure!(
                    charset_decoder::valid_kind(kind),
                    "invalid charset decoder kind"
                );
                let replacement = if malformed == charset_decoder::REPLACE
                    || unmappable == charset_decoder::REPLACE
                {
                    units(&mut caller, &template)?
                } else {
                    Vec::new()
                };
                let (mut capacity, mut output, result) = bytes.with_i8_range(
                    &mut caller,
                    u32::try_from(start)?,
                    usize::try_from(length)?,
                    |input| {
                        let capacity =
                            (input.len() as f32 * charset_decoder::average(kind)) as usize;
                        let mut output = Vec::with_capacity(capacity);
                        let result = charset::decode_complete(
                            legacy,
                            kind,
                            input,
                            &replacement,
                            malformed,
                            unmappable,
                            &mut output,
                        );
                        (capacity, output, result)
                    },
                )?;
                match result {
                    Ok(()) => {
                        let written = i32::try_from(output.len())?;
                        while capacity < output.len() {
                            capacity = capacity * 2 + 1;
                        }
                        output.resize(capacity, 0);
                        let array = char_array(&mut caller, &template, output)?;
                        Ok((Some(array), length, 0, written))
                    }
                    Err(invalid) => {
                        let width = invalid.length as i32;
                        let status = if invalid.unmappable { -width } else { width };
                        Ok((None, invalid.offset as i32, status, 0))
                    }
                }
            },
        )?;
    }
    encoder::link(linker)?;
    step::link(linker)?;
    input_reader::link(linker, runtime)
}

pub(super) fn iso2022_kind(encoding: Encoding) -> Option<i32> {
    charset::kind(encoding).filter(|&kind| encoding_rs::java::iso2022::historical(kind).is_some())
}

pub(super) fn host_codec(encoding: Encoding) -> Option<&'static encoding_rs::java::host::Codec> {
    charset::kind(encoding).and_then(encoding_rs::java::host::codec)
}

pub(super) fn encode_replacing(encoding: Encoding, units: &[u16]) -> Option<Vec<u8>> {
    Some(encode_known(charset::kind(encoding)?, units))
}

pub(super) fn encode_known(kind: i32, units: &[u16]) -> Vec<u8> {
    use abi::charset_encoder as encoder;
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    if kind == charset_decoder::UTF8 && units.len() >= 4096
        && let Some(text) = bulk::encode(units)
    {
        return text;
    }
    let mut step = encoder::encode(
        units,
        usize::MAX,
        encoder::Options {
            kind,
            flags: encoder::END_OF_INPUT,
            malformed: charset_decoder::REPLACE,
            unmappable: charset_decoder::REPLACE,
            replacement: encoder::replacement(kind),
        },
    );
    debug_assert_eq!(step.consumed, units.len());
    if kind < encoding_rs::java::iso2022::KR && step.iso2022.0 != 0 {
        step.bytes
            .extend_from_slice(encoding_rs::java::iso2022::RESET);
    }
    if let Some(base) = step.pending_base {
        step.bytes.extend_from_slice(&base.to_be_bytes());
    }
    if encoding_rs::java::host::codec(kind).is_some() && step.bom_written {
        step.bytes.push(encoding_rs::java::host::SI);
    }
    step.bytes
}

pub(super) fn decode_replacing(
    encoding: Encoding,
    bytes: &[u8],
    legacy: bool,
    out: &mut Vec<u16>,
) -> Result<()> {
    if let Some(kind) = charset::kind(encoding) {
        decode_known(kind, bytes, legacy, out);
        Ok(())
    } else {
        charset::Decoder::new(encoding).decode(bytes, true, out)
    }
}

pub(super) fn decode_known(kind: i32, bytes: &[u8], legacy: bool, out: &mut Vec<u16>) {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    if kind == charset_decoder::UTF8 && bytes.len() >= 4096
        && bulk::decode(bytes, out)
    {
        return;
    }
    charset::decode_complete(
        legacy,
        kind,
        bytes,
        &[0xfffd],
        charset_decoder::REPLACE,
        charset_decoder::REPLACE,
        out,
    )
    .expect("replacement decoder cannot report errors");
}

fn decoder<'a, T>(
    caller: &'a Caller<'_, T>,
    state: &Rooted<ExternRef>,
) -> Result<&'a Arc<Mutex<Decoder>>> {
    crate::runtime_cli::archive::host_ref(caller, &state, "invalid text decoder")
}

struct Decoder {
    inner: charset::Decoder,
    output: Vec<u16>,
    cursor: usize,
    eof: bool,
    partial_line: Vec<u16>,
    skip_lf: bool,
}

enum Line<'a> {
    Complete(Cow<'a, [u16]>),
    End,
    NeedsInput,
}

impl Decoder {
    fn new(encoding: Encoding) -> Self {
        Self::with_policy(encoding, false)
    }
    fn with_policy(encoding: Encoding, legacy: bool) -> Self {
        Self {
            inner: charset::Decoder::with_policy(encoding, legacy),
            output: Vec::new(),
            cursor: 0,
            eof: false,
            partial_line: Vec::new(),
            skip_lf: false,
        }
    }

    fn push(&mut self, bytes: &[u8], eof: bool) -> Result<()> {
        ensure!(
            !self.eof && self.cursor == self.output.len(),
            "decoder must consume buffered text before refilling"
        );
        self.output.clear();
        self.inner.decode(bytes, eof, &mut self.output)?;
        self.cursor = 0;
        self.eof = eof;
        Ok(())
    }

    fn line(&mut self) -> Line<'_> {
        const CR: u16 = 13;
        const LF: u16 = 10;
        if self.skip_lf
            && let Some(&next) = self.output.get(self.cursor)
        {
            self.cursor += usize::from(next == LF);
            self.skip_lf = false;
        }
        let input = &self.output[self.cursor..];
        let line = if let Some(separator) = input.iter().position(|&unit| matches!(unit, CR | LF)) {
            self.skip_lf = input[separator] == CR;
            self.cursor += separator + 1;
            &input[..separator]
        } else {
            self.cursor = self.output.len();
            if !self.eof {
                self.partial_line.extend_from_slice(input);
                return Line::NeedsInput;
            }
            if self.partial_line.is_empty() && input.is_empty() {
                return Line::End;
            }
            input
        };
        if self.partial_line.is_empty() {
            Line::Complete(Cow::Borrowed(line))
        } else {
            self.partial_line.extend_from_slice(line);
            Line::Complete(Cow::Owned(std::mem::take(&mut self.partial_line)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn completed(decoder: &mut Decoder) -> String {
        let Line::Complete(units) = decoder.line() else {
            panic!("expected a decoded line");
        };
        String::from_utf16(&units).unwrap()
    }

    #[test]
    fn only_assembles_lines_spanning_multiple_buffers() {
        let mut decoder = Decoder::new(Encoding::Utf8);
        decoder.push(b"ab\r", false).unwrap();
        assert!(matches!(
            decoder.line(),
            Line::Complete(Cow::Borrowed([97, 98]))
        ));
        assert!(matches!(decoder.line(), Line::NeedsInput));
        decoder.push(b"", false).unwrap();
        assert!(matches!(decoder.line(), Line::NeedsInput));
        decoder.push(b"\n\nx", false).unwrap();
        assert!(matches!(decoder.line(), Line::Complete(Cow::Borrowed([]))));
        assert!(matches!(decoder.line(), Line::NeedsInput));
        decoder.push(b"y\nz", true).unwrap();
        assert!(
            matches!(decoder.line(), Line::Complete(Cow::Owned(ref line)) if line == &[120, 121])
        );
        assert!(matches!(
            decoder.line(),
            Line::Complete(Cow::Borrowed([122]))
        ));
        assert!(matches!(decoder.line(), Line::End));
    }

    #[test]
    fn reads_crlf_and_split_utf8_without_consuming_the_next_line() {
        let mut decoder = Decoder::new(Encoding::Utf8);
        decoder.push(b"first\r", false).unwrap();
        assert_eq!(completed(&mut decoder), "first");
        assert!(matches!(decoder.line(), Line::NeedsInput));
        decoder.push(b"\n\r\xf0\x9f", false).unwrap();
        assert_eq!(completed(&mut decoder), "");
        assert!(matches!(decoder.line(), Line::NeedsInput));
        decoder.push(b"\xa6\x80\xed\xa0", false).unwrap();
        assert!(matches!(decoder.line(), Line::NeedsInput));
        decoder.push(b"\x80", false).unwrap();
        assert!(matches!(decoder.line(), Line::NeedsInput));
        decoder.push(b"", true).unwrap();
        assert_eq!(completed(&mut decoder), "🦀\u{fffd}");
        assert!(matches!(decoder.line(), Line::End));
    }

    #[test]
    fn preserves_utf16_byte_order_and_discards_only_the_interrupted_line() {
        let mut decoder = Decoder::new(Encoding::Utf16);
        decoder.push(&[0xff], false).unwrap();
        assert!(matches!(decoder.line(), Line::NeedsInput));
        decoder.push(&[0xfe, b'x', 0], false).unwrap();
        assert!(matches!(decoder.line(), Line::NeedsInput));
        decoder.partial_line.clear();
        decoder.push(&[b'y', 0, 10, 0, b'z'], false).unwrap();
        assert_eq!(completed(&mut decoder), "y");
        assert!(matches!(decoder.line(), Line::NeedsInput));
        decoder.push(&[0], true).unwrap();
        assert_eq!(completed(&mut decoder), "z");
        assert!(matches!(decoder.line(), Line::End));
    }
}

// GB18030 allows two UTF-16 units in a decoder replacement.
fn replacement_units<'a, T>(
    caller: &mut Caller<'_, T>,
    value: &Rooted<ArrayRef>,
    units: &'a mut [u16; 2],
) -> Result<&'a [u16]> {
    let n = value.len(&*caller)? as usize;
    ensure!((1..=2).contains(&n), "invalid decoder replacement length");
    for (i, unit) in units[..n].iter_mut().enumerate() {
        *unit = value.get(&mut *caller, i as u32)?.unwrap_i32() as u16;
    }
    Ok(&units[..n])
}
