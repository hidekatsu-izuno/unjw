//! Native support for Java printf-style formatting of guest values.

mod number;

use std::{collections::VecDeque, mem};

use unjw::wasm::archive_runtime::{Import, MODULE, formatter as abi};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, StructRef, error::Context};

use super::{
    Runtime,
    http::{GuestArray, char_array, units},
    date_format, locale, message_format,
    string_case::{self, CaseData},
};
use abi::pattern::{self, Failure, Flags, Part, Spec};

use crate::runtime_cli::archive::Handle;
type Error = (Option<GuestArray>, Option<GuestArray>, i32, i32);

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::TemplateFormatCheck.name(),
        |mut caller: Caller<'_, T>, format: GuestArray, count: i32| -> Result<Error> {
            let input = units(&mut caller, &format)?;
            match pattern::validate_template(&input, count as usize) {
                Ok(unused) => Ok((None, None, unused as i32, 0)),
                Err(error) => failure(&mut caller, &format, error),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FormatterStart.name(),
        move |mut caller: Caller<'_, T>,
              format: GuestArray,
              location: Option<Rooted<StructRef>>,
              release: i32,
              explicit_locale: i32|
              -> Result<(
            Option<Handle>,
            Option<GuestArray>,
            Option<GuestArray>,
            i32,
            i32,
        )> {
            let input = units(&mut caller, &format)?;
            let parts = match pattern::parse(&input, release) {
                Ok(parts) => parts,
                Err(error) => {
                    let (message, detail, number, status) = failure(&mut caller, &format, error)?;
                    return Ok((None, message, detail, number, status));
                }
            };
            let mut location = location
                .map(|value| locale::decimal_locale(&mut caller, &value))
                .transpose()?;
            if explicit_locale == 0 {
                location = Some(locale::default_format_locale(
                    runtime(caller.data_mut()),
                    true,
                ));
            }
            let symbols = location.as_ref().map_or(('0', '.', ',', 3), |location| {
                message_format::formatter_symbols(release, location)
            });
            let dates = parts.iter().any(|part| matches!(part, Part::Conversion(spec) if spec.date_time))
                .then(|| {
                    let root;
                    let locale = match &location {
                        Some(locale) => locale,
                        None => {
                            root = ["en".into(), String::new(), "US".into(), String::new()];
                            &root
                        }
                    };
                    Box::new(date_format::FormatterDate::new(runtime(caller.data_mut()), release, locale))
                });
            let mut language_locale = location;
            if release == 8 || language_locale.is_none() {
                language_locale = Some(locale::default_format_locale(
                    runtime(caller.data_mut()),
                    release != 8,
                ));
            }
            let [language, ..] = language_locale.unwrap();
            let state = State {
                fields: Default::default(),
                parts,
                pending: None,
                output: Vec::new(),
                ordinary: 0,
                previous: -1,
                style: Style {
                    dates,
                    symbols,
                    language,
                    casing: CaseData::load(release)?,
                    release,
                },
            };
            Ok((Some(ExternRef::new(&mut caller, state)?), None, None, 0, 0))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FormatterNext.name(),
        |mut caller: Caller<'_, T>, handle: Handle, length: i32| -> Result<(i32, i32)> {
            Ok(state(&mut caller, &handle)?.next(length))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FormatterCallback.name(),
        |mut caller: Caller<'_, T>, handle: Handle| -> Result<(i32, i32, i32)> {
            Ok(state(&mut caller, &handle)?
                .take_callback()
                .unwrap_or((-1, -1, -1)))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FormatterCaseLocale.name(),
        |mut caller: Caller<'_, T>, handle: Handle, locale: Rooted<StructRef>| -> Result<()> {
            if state(&mut caller, &handle)?
                .pending
                .as_ref()
                .is_some_and(|spec| spec.upper)
            {
                let [language, ..] = locale::decimal_locale(&mut caller, &locale)?;
                state(&mut caller, &handle)?.style.language = language;
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FormatterField.name(),
        |mut caller: Caller<'_, T>, handle: Handle, index: i32, value: i64| -> Result<()> {
            *state(&mut caller, &handle)?
                .fields
                .get_mut(index as usize)
                .context("invalid formatter date field")? = value;
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FormatterWrite.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         template: GuestArray,
         index: i32,
         kind: i32,
         bits: i64,
         value: Option<GuestArray>|
         -> Result<Error> {
            let text = value
                .as_ref()
                .map(|array| units(&mut caller, array))
                .transpose()?;
            let state = state(&mut caller, &handle)?;
            let spec = state
                .pending
                .take()
                .context("missing formatter specifier")?;
            let result = if index == abi::MISSING {
                Err(Failure::text(abi::Error::MissingArgument, spec.name()))
            } else {
                render(&spec, &state.style, kind, bits, text, &state.fields)
                    .and_then(|text| append(&mut state.output, text))
            };
            match result {
                Ok(()) => Ok((None, None, 0, 0)),
                Err(error) => failure(&mut caller, &template, error),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::FormatterFinish.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| -> Result<GuestArray> {
            let output = mem::take(&mut state(&mut caller, &handle)?.output);
            char_array(&mut caller, &template, output)
        },
    )?;
    Ok(())
}

fn state<'a, T>(caller: &'a mut Caller<'_, T>, handle: &Handle) -> Result<&'a mut State> {
    handle
        .data_mut(caller)?
        .and_then(|value| value.downcast_mut())
        .context("invalid formatter state")
}

fn failure<T>(caller: &mut Caller<'_, T>, template: &GuestArray, error: Failure) -> Result<Error> {
    let message = error
        .message()
        .map(|text| char_array(caller, template, text.encode_utf16()))
        .transpose()?;
    let detail = (!error.detail.is_empty())
        .then(|| char_array(caller, template, error.detail.encode_utf16()))
        .transpose()?;
    Ok((message, detail, error.number, error.code))
}

struct State {
    fields: abi::date::Fields,
    parts: VecDeque<Part>,
    pending: Option<Spec>,
    output: Vec<u16>,
    ordinary: i32,
    previous: i32,
    style: Style,
}

impl State {
    fn take_callback(&mut self) -> Option<(i32, i32, i32)> {
        let spec = self
            .pending
            .take_if(|spec| !spec.date_time && spec.conversion == b's')?;
        let flags = i32::from(spec.flags.contains(Flags::LEFT))
            | (i32::from(spec.upper) << 1)
            | (i32::from(spec.flags.contains(Flags::ALTERNATE)) << 2)
            | (i32::from(spec.flags.contains(Flags::PREVIOUS)) << 8);
        Some((
            flags,
            spec.width.map_or(-1, |width| width as i32),
            spec.precision.map_or(-1, |precision| precision as i32),
        ))
    }

    fn next(&mut self, length: i32) -> (i32, i32) {
        while let Some(part) = self.parts.pop_front() {
            let spec = match part {
                Part::Literal(text) => {
                    self.output.extend(text);
                    continue;
                }
                Part::Conversion(spec) => spec,
            };
            if !spec.date_time && matches!(spec.conversion, b'%' | b'n') {
                self.pending = Some(spec);
                return (abi::NO_ARGUMENT, abi::RAW);
            }
            let index = if spec.flags.contains(Flags::PREVIOUS) {
                self.previous
            } else if let Some(explicit) = spec.index {
                explicit - 1
            } else {
                let index = self.ordinary;
                self.ordinary += 1;
                index
            };
            let mode = match (spec.date_time, spec.conversion) {
                (false, b's') if !spec.flags.contains(Flags::ALTERNATE) => abi::TEXT,
                (true, conversion) => {
                    self.fields.fill(0);
                    abi::date::request(conversion, self.style.release)
                }
                (false, b'h') => abi::HASH,
                (false, b'd' | b'o' | b'x') => abi::INTEGER,
                _ => abi::RAW,
            };
            self.pending = Some(spec);
            self.previous = index;
            return if index < 0 || (length >= 0 && index >= length) {
                (abi::MISSING, mode)
            } else {
                (index, mode)
            };
        }
        (abi::END, abi::RAW)
    }
}

struct Style {
    dates: Option<Box<date_format::FormatterDate>>,
    symbols: (char, char, char, usize),
    language: String,
    casing: CaseData,
    release: i32,
}

fn render(
    spec: &Spec,
    style: &Style,
    kind: i32,
    bits: i64,
    text: Option<Vec<u16>>,
    fields: &abi::date::Fields,
) -> Result<Vec<u16>, Failure> {
    use abi::{BOOLEAN, BYTE, CHAR, DOUBLE, FLOAT, INT, LONG, NULL, SHORT};
    if !spec.date_time {
        if spec.conversion == b'n' {
            let separator = if cfg!(windows) { "\r\n" } else { "\n" };
            return Ok(separator.encode_utf16().collect());
        }
        if spec.conversion == b'%' {
            let text = vec![u16::from(b'%')];
            return if style.release == 8 {
                Ok(text)
            } else {
                justify(spec, text)
            };
        }
        if spec.conversion == b's' && spec.flags.contains(Flags::ALTERNATE) {
            return Err(Failure::mismatch(Flags::ALTERNATE, b's'));
        }
    }
    if kind == NULL && (spec.date_time || spec.conversion != b'b') {
        return general(spec, style, "null".encode_utf16().collect());
    }
    let incompatible =
        || Failure::number(abi::Error::IllegalConversion, i32::from(spec.conversion));
    if spec.date_time {
        let date = style.dates.as_ref().expect("date specifier in parsed format");
        let mut text = match kind {
            LONG => date.render(bits, spec.conversion),
            abi::CALENDAR | abi::TEMPORAL => date.render_fields(
                spec.conversion, kind == abi::CALENDAR, bits, text.as_deref(), fields,
            ).ok_or_else(incompatible)?,
            abi::LOCAL_TIME => date.render_time(bits, spec.conversion).ok_or_else(incompatible)?,
            _ => return Err(incompatible()),
        };
        if spec.conversion == b'p'
            && let Some(lower) = string_case::change(&text, &style.language, false, &style.casing)
        {
            text = lower;
        }
        return general(spec, style, text);
    }
    match spec.conversion {
        b's' => {
            let text = match text {
                Some(text) => text,
                None if spec.precision.is_some()
                    || spec.upper
                    || spec.width.is_some()
                    || style.release <= 17 =>
                {
                    return Err(Failure::status(abi::Error::NULL_POINTER));
                }
                None => "null".encode_utf16().collect(),
            };
            general(spec, style, text)
        }
        b'b' => {
            let value = kind != NULL && (kind != BOOLEAN || bits != 0);
            general(
                spec,
                style,
                if value { "true" } else { "false" }
                    .encode_utf16()
                    .collect(),
            )
        }
        b'h' => general(
            spec,
            style,
            format!("{:x}", bits as u32).encode_utf16().collect(),
        ),
        b'c' => {
            let text = match kind {
                CHAR => vec![bits as u16],
                BYTE | SHORT | INT if (0..=0x10ffff).contains(&bits) => {
                    if bits <= 0xffff {
                        vec![bits as u16]
                    } else {
                        let scalar = bits as u32 - 0x10000;
                        vec![
                            0xd800 | (scalar >> 10) as u16,
                            0xdc00 | (scalar & 0x3ff) as u16,
                        ]
                    }
                }
                BYTE | SHORT | INT => {
                    return Err(Failure::number(abi::Error::IllegalCodePoint, bits as i32));
                }
                _ => return Err(incompatible()),
            };
            general(spec, style, text)
        }
        b'd' | b'o' | b'x' if matches!(kind, BYTE | SHORT | INT | LONG | abi::BIG_INTEGER) => {
            number::integer(spec, style, kind, bits, text)
        }
        b'e' | b'f' | b'g' | b'a' if matches!(kind, FLOAT | DOUBLE) => {
            number::floating(spec, style, f64::from_bits(bits as u64))
        }
        _ => Err(incompatible()),
    }
}

fn general(spec: &Spec, style: &Style, mut text: Vec<u16>) -> Result<Vec<u16>, Failure> {
    if let Some(precision) = spec.precision {
        text.truncate(precision);
    }
    if spec.upper
        && let Some(upper) = string_case::change(&text, &style.language, true, &style.casing)
    {
        text = upper;
    }
    justify(spec, text)
}

fn justify(spec: &Spec, mut text: Vec<u16>) -> Result<Vec<u16>, Failure> {
    let padding = spec.width.unwrap_or(0).saturating_sub(text.len());
    if padding == 0 {
        return Ok(text);
    }
    let space = u16::from(b' ');
    if spec.flags.contains(Flags::LEFT) {
        reserve(&mut text, padding)?;
        text.resize(text.len() + padding, space);
        return Ok(text);
    }
    let mut padded = Vec::new();
    reserve(&mut padded, padding + text.len())?;
    padded.resize(padding, space);
    padded.extend(text);
    Ok(padded)
}

fn reserve<T>(output: &mut Vec<T>, extra: usize) -> Result<(), Failure> {
    // Host strings must fit both the Wasm array and the runtime's GC heap.
    if extra > (64 << 20) || output.len().saturating_add(extra) > (64 << 20) {
        return Err(Failure::status(abi::Error::OUT_OF_MEMORY));
    }
    output
        .try_reserve(extra)
        .map_err(|_| Failure::status(abi::Error::OUT_OF_MEMORY))
}

fn append(output: &mut Vec<u16>, text: Vec<u16>) -> Result<(), Failure> {
    reserve(output, text.len())?;
    output.extend(text);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_consumes_string_conversions_and_preserves_relative_flags() {
        let format: Vec<_> = "%s|%<#-8.2S|%d".encode_utf16().collect();
        let mut state = State {
            fields: Default::default(),
            parts: pattern::parse(&format, 25).unwrap_or_else(|_| panic!("format parses")),
            pending: None,
            output: Vec::new(),
            ordinary: 0,
            previous: -1,
            style: Style {
                dates: None,
                symbols: ('0', '.', ',', 3),
                language: "en".into(),
                casing: CaseData::load(25).unwrap(),
                release: 25,
            },
        };
        assert_eq!(state.next(2).0, 0);
        assert_eq!(state.take_callback(), Some((0, -1, -1)));
        assert_eq!(state.next(2).0, 0);
        assert_eq!(state.take_callback(), Some((263, 8, 2)));
        assert_eq!(state.next(2).0, 1);
        assert_eq!(state.take_callback(), None);
        assert_eq!(state.pending.unwrap().conversion, b'd');
    }
}
