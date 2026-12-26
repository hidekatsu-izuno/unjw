//! Buffered byte decoding for InputStreamReader. Java invokes the underlying stream.

use crate::runtime_cli::MutexExt;
use std::sync::{Arc, Mutex};

use unjw::wasm::archive_runtime::{
    Import, MODULE, charset_decoder as action, input_stream_reader as abi,
};
use wasmtime::{Caller, ExternRef, Linker, Result, StorageType, ensure, error::Context};

use crate::runtime_cli::http_io::GuestBytes;

use super::{Encoding, charset};
use crate::runtime_cli::archive::{
    Runtime,
    http::{GuestArray, char_array, string},
};

use crate::runtime_cli::archive::Handle;

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    for (name, release) in Import::InputReaderOpen.named_decode_bindings() {
        let legacy = release <= 11;
        linker.func_wrap(
            MODULE,
            name,
            move |mut caller: Caller<'_, T>,
                  label: Option<GuestArray>,
                  template: GuestArray|
                  -> Result<(Option<Handle>, Option<GuestArray>)> {
                let encoding = match label {
                    Some(label) => Encoding::open(&string(&mut caller, &label)?),
                    None => Some(runtime(caller.data_mut()).default_charset()),
                };
                let Some(encoding) = encoding else {
                    return Ok((None, None));
                };
                let encoding = encoding.for_release(i32::from(release));
                let name = char_array(
                    &mut caller,
                    &template,
                    historical_name(encoding).encode_utf16(),
                )?;
                let state = Arc::new(Mutex::new(Reader::new(encoding, legacy)));
                Ok((Some(ExternRef::new(&mut caller, state)?), Some(name)))
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::InputReaderPrepare.name(),
        |mut caller: Caller<'_, T>, handle: Handle, buffer: GuestArray| -> Result<i32> {
            let state = reader(&caller, &handle)?;
            let mut state = state.lock_unpoisoned();
            let remaining = state.input_position;
            state.input.drain(..remaining);
            state.input_position = 0;
            let count = i32::try_from(state.input.len())?;
            GuestBytes::new(&caller, &buffer, 0, count)?.copy_from(&mut caller, 0, &state.input)?;
            Ok(count)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InputReaderFeed.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         buffer: GuestArray,
         length: i32|
         -> Result<()> {
            let state = reader(&caller, &handle)?;
            let mut state = state.lock_unpoisoned();
            if length < 0 {
                state.eof = true;
                return Ok(());
            }
            let count = i32::try_from(state.input.len())? + length;
            let bytes = GuestBytes::new(&caller, &buffer, 0, count)?;
            bytes.with_range(&mut caller, 0, bytes.len(), |input| {
                state.input.clear();
                state.input.extend_from_slice(input);
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InputReaderRead.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         output: GuestArray,
         offset: i32,
         count: i32,
         malformed: i32,
         unmappable: i32,
         replacement: Option<GuestArray>,
         revision: i32|
         -> Result<(i32, i32)> {
            let mut units = [0; 2];
            let value = if let Some(value) = replacement {
                super::replacement_units(&mut caller, &value, &mut units)?
            } else {
                &[0xfffd]
            };
            read_into(
                caller,
                handle,
                output,
                offset,
                count,
                Options {
                    malformed,
                    unmappable,
                    replacement: value,
                    revision,
                },
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InputReaderBuffered.name(),
        |caller: Caller<'_, T>, handle: Handle| -> Result<i32> {
            let state = reader(&caller, &handle)?;
            let state = state.lock_unpoisoned();
            Ok(i32::from(
                state.input_position < state.input.len()
                    || state.output_position < state.output.len(),
            ))
        },
    )?;
    Ok(())
}

fn read_into<T>(
    mut caller: Caller<'_, T>,
    handle: Handle,
    output: GuestArray,
    offset: i32,
    count: i32,
    options: Options<'_>,
) -> Result<(i32, i32)> {
    let state = reader(&caller, &handle)?;
    let offset = u32::try_from(offset)?;
    let count = u32::try_from(count)?;
    let length = output.len(&caller)?;
    ensure!(
        offset <= length && count <= length - offset,
        "invalid reader character range"
    );
    ensure!(
        matches!(output.ty(&caller)?.element_type(), StorageType::I16),
        "expected reader character array"
    );
    let answer = state.lock_unpoisoned().read(count, options, |index, units| {
        output.copy_i16_range_from_slice(&mut caller, offset + index, units)
    })?;
    Ok(answer)
}

fn reader<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Arc<Mutex<Reader>>> {
    crate::runtime_cli::archive::host_ref_opt(caller, &handle)?
        .cloned()
        .context("invalid input stream reader")
}

fn historical_name(encoding: Encoding) -> &'static str {
    if let Encoding::Double(codec) = encoding {
        return codec.historical;
    }
    if let Encoding::Single(codec) = encoding {
        return codec.historical;
    }
    if let Some(codec) = charset::kind(encoding).and_then(encoding_rs::java::host::codec) {
        return codec.historical;
    }
    if let Some(name) = charset::kind(encoding).and_then(encoding_rs::java::iso2022::historical) {
        return name;
    }
    match encoding.name() {
        "UTF-8" => "UTF8",
        "UTF-16BE" => "UnicodeBigUnmarked",
        "x-ISCII91" => "ISCII91",
        "CESU-8" => "CESU8",
        "x-UTF-16LE-BOM" => "UnicodeLittle",
        "UTF-16LE" => "UnicodeLittleUnmarked",
        "US-ASCII" => "ASCII",
        "ISO-8859-1" => "ISO8859_1",
        "windows-1252" => "Cp1252",
        "Shift_JIS" => "SJIS",
        "ISO-2022-JP" => "ISO2022JP",
        name => name,
    }
}

struct Options<'a> {
    malformed: i32,
    unmappable: i32,
    replacement: &'a [u16],
    revision: i32,
}

struct Reader {
    legacy: bool,
    encoding: Encoding,
    kind: Option<i32>,
    other: Option<charset::Decoder>,
    order: Option<charset::Order>,
    input: Vec<u8>,
    input_position: usize,
    output: Vec<u16>,
    output_position: usize,
    fault: Option<charset::Invalid>,
    eof: bool,
    flushed_other: bool,
    revision: i32,
    bad_end: bool,
}

impl Reader {
    fn new(encoding: Encoding, legacy: bool) -> Self {
        let kind = charset::kind(encoding);
        Self {
            legacy,
            encoding,
            kind,
            other: kind.is_none().then(|| charset::Decoder::new(encoding)),
            order: charset::initial_order(kind),
            input: Vec::new(),
            input_position: 0,
            output: Vec::new(),
            output_position: 0,
            fault: None,
            eof: false,
            flushed_other: false,
            revision: 0,
            bad_end: false,
        }
    }

    fn read(
        &mut self,
        count: u32,
        options: Options<'_>,
        mut write: impl FnMut(u32, &[u16]) -> Result<()>,
    ) -> Result<(i32, i32)> {
        if self.revision != options.revision {
            self.reset(options.revision);
        }
        if self.bad_end {
            return Ok((0, abi::DECODER_ENDED));
        }
        let mut written = 0;
        loop {
            let remaining = &self.output[self.output_position..];
            let copy = usize::min((count - written) as usize, remaining.len());
            let splits_pair = remaining
                .get(copy)
                .is_some_and(|unit| (0xdc00..=0xdfff).contains(unit))
                && copy > 0
                && (0xd800..=0xdbff).contains(&remaining[copy - 1]);
            let length = copy - usize::from(splits_pair);
            if length != 0 {
                write(written, &remaining[..length])?;
                written += length as u32;
            }
            self.output_position += length;
            if self.output_position < self.output.len() {
                return Ok((written as i32, 0));
            }
            if let Some(fault) = self.fault {
                let mode = if fault.unmappable {
                    options.unmappable
                } else {
                    options.malformed
                };
                let input = &self.input[self.input_position..];
                if written == count && !charset::reports_with_full_output(self.kind, input) {
                    return Ok((written as i32, 0));
                }
                if mode == action::REPORT {
                    self.bad_end = self.eof;
                    let width = fault.length as i32;
                    return Ok((
                        written as i32,
                        if fault.unmappable { -width } else { width },
                    ));
                }
                if mode == action::REPLACE {
                    if count - written < options.replacement.len() as u32 {
                        return Ok((written as i32, 0));
                    }
                    write(written, options.replacement)?;
                    written += options.replacement.len() as u32;
                }
                self.input_position += fault.length;
                self.fault = None;
            }
            if self.input_position < self.input.len()
                || self.eof && self.kind == Some(action::ISCII) && self.order.is_some()
                || self.eof && self.other.is_some() && !self.flushed_other
            {
                self.decode_prefix()?;
                if !self.output.is_empty() || self.fault.is_some() {
                    continue;
                }
            }
            if self.eof {
                self.eof = false;
                // A later read can see bytes appended to the same stream.
                // Its BOM still applies until an explicit decoder reset.
                if !matches!(self.kind, Some(action::UTF16 | action::UTF16_LE_BOM)) {
                    self.order = charset::initial_order(self.kind);
                }
                if self.other.is_some() {
                    self.other = Some(charset::Decoder::new(self.encoding));
                }
                self.flushed_other = false;
                return Ok((written as i32, abi::END));
            }
            return Ok((
                written as i32,
                if written == count { 0 } else { abi::NEED_INPUT },
            ));
        }
    }

    fn decode_prefix(&mut self) -> Result<()> {
        self.output.clear();
        self.output_position = 0;
        let input = &self.input[self.input_position..];
        if let Some(kind) = self.kind {
            match charset::decode_prefix(
                self.legacy,
                kind,
                input,
                self.eof,
                &mut self.order,
                &mut self.output,
            ) {
                Ok(consumed) => self.input_position += consumed,
                Err(fault) => {
                    self.input_position += fault.offset;
                    self.fault = Some(fault);
                }
            }
        } else if let Some(other) = &mut self.other {
            other.decode(input, self.eof, &mut self.output)?;
            self.input_position = self.input.len();
            self.flushed_other = self.eof;
        }
        Ok(())
    }

    fn reset(&mut self, revision: i32) {
        self.revision = revision;
        self.bad_end = false;
        self.eof = false;
        self.fault = None;
        if matches!(
            self.kind,
            Some(action::UTF32..=action::UTF32_LE | action::UTF32_BE_BOM | action::UTF32_LE_BOM)
        ) {
            // Two adjacent surrogate code units can come from one or two
            // UTF-32 words. Rewind by inspecting the actual input words.
            let mut unread = self.output.len() - self.output_position;
            while unread != 0 {
                let end = self.input_position;
                self.input_position -= 4;
                let word = self.input[self.input_position..end].try_into().unwrap();
                let (_, width) = charset::utf32_units(self.order.unwrap(), word)
                    .expect("previously decoded UTF-32 word");
                unread -= width;
            }
            self.output.clear();
            self.output_position = 0;
        } else if matches!(self.kind, Some(action::UTF16 | action::UTF16_LE_BOM)) {
            // A reset must inspect any unread UTF-16 bytes for a new byte-order mark.
            self.input_position -= (self.output.len() - self.output_position) * 2;
            self.output.clear();
            self.output_position = 0;
        }
        if self.kind != Some(action::ISCII) {
            self.order = charset::initial_order(self.kind);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_contiguous_runs_without_splitting_pairs_or_overwriting_past_errors() -> Result<()> {
        let mut reader = Reader::new(Encoding::Utf8, false);
        reader.input.extend_from_slice("ab🦀c".as_bytes());
        reader.input.extend_from_slice(b"\xffde");
        let options = || Options {
            malformed: action::REPORT,
            unmappable: action::REPORT,
            replacement: &[0xfffd],
            revision: 0,
        };
        let mut writes = Vec::new();
        let mut write = |index, units: &[u16]| {
            writes.push((index, String::from_utf16(units).unwrap()));
            Ok(())
        };
        assert_eq!(reader.read(3, options(), &mut write)?, (2, 0));
        assert_eq!(reader.read(8, options(), &mut write)?, (3, 1));
        let replace = Options {
            malformed: action::REPLACE,
            ..options()
        };
        assert_eq!(reader.read(3, replace, &mut write)?, (3, 0));
        assert_eq!(
            writes,
            [
                (0, "ab".into()),
                (0, "🦀c".into()),
                (0, "�".into()),
                (1, "de".into())
            ]
        );
        Ok(())
    }
}
