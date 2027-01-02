//! JSON-P generator context and incremental UTF-16 output.

use unjw_host_wasmtime::MutexExt;
use std::sync::Mutex;

use unjw::wasm::archive_runtime::{self, Import, MODULE, document as doc, json_generator as abi};
use wasmtime::{Caller, ExternRef, Linker, Result, bail, error::Context};

use super::{GuestArray, Handle, Json, data, stored, string};
use unjw_host_wasmtime::char_array;

const BUFFER_SIZE: usize = 4096;
const TRUE_U16: [u16; 4] = [b't' as u16, b'r' as u16, b'u' as u16, b'e' as u16];
const FALSE_U16: [u16; 5] = [b'f' as u16, b'a' as u16, b'l' as u16, b's' as u16, b'e' as u16];
const NULL_U16: [u16; 4] = [b'n' as u16, b'u' as u16, b'l' as u16, b'l' as u16];

enum Scope {
    Array,
    Object { pending_key: bool },
}

struct Frame {
    scope: Scope,
    written: bool,
}

#[derive(Default)]
struct Generator {
    output: Vec<u16>,
    cursor: usize,
    stack: Vec<Frame>,
    root_written: bool,
    closed: bool,
    pretty: bool,
}

impl Generator {
    fn unread_len(&self) -> usize {
        self.output.len() - self.cursor
    }

    fn allows_value(&self, named: bool) -> bool {
        match self.stack.last().map(|frame| &frame.scope) {
            None => !self.root_written && !named,
            Some(Scope::Array) => !named,
            Some(Scope::Object { pending_key }) => named != *pending_key,
        }
    }

    fn named_prefix(&mut self, name: &[u16]) {
        self.separator();
        quote_into(name, &mut self.output);
        self.output.push(u16::from(b':'));
        if self.pretty {
            self.output.push(u16::from(b' '));
        }
    }

    fn separator(&mut self) {
        let frame = self.stack.last_mut().expect("nested JSON generator scope");
        if frame.written {
            self.output.push(u16::from(b','));
        }
        frame.written = true;
        self.line_break();
    }

    fn line_break(&mut self) {
        if self.pretty {
            indent(self.stack.len(), &mut self.output);
        }
    }

    fn begin_value(&mut self, name: Option<&[u16]>) {
        match self.stack.last_mut().map(|frame| &mut frame.scope) {
            None => self.root_written = true,
            Some(Scope::Array) => self.separator(),
            Some(Scope::Object { pending_key }) => {
                *pending_key = false;
                if let Some(name) = name {
                    self.named_prefix(name);
                }
            }
        }
    }

    fn step_control(&mut self, operation: i32, name: Option<&[u16]>) -> i32 {
        match operation {
            abi::CHECK_CLOSE | abi::CHECK_WRITER_CLOSE => {
                return if self.closed {
                    abi::CLOSED
                } else if operation == abi::CHECK_CLOSE
                    && (!self.root_written || !self.stack.is_empty())
                {
                    abi::INCOMPLETE
                } else {
                    abi::OK
                };
            }
            abi::DID_CLOSE => self.closed = true,
            _ if self.closed => return abi::INVALID,
            abi::KEY => match self.stack.last_mut().map(|frame| &mut frame.scope) {
                Some(Scope::Object { pending_key }) if !*pending_key => {
                    let Some(name) = name else {
                        return abi::INVALID;
                    };
                    *pending_key = true;
                    self.named_prefix(name);
                }
                _ => return abi::INVALID,
            },
            abi::END => match self.stack.last().map(|frame| &frame.scope) {
                Some(Scope::Array) => {
                    self.stack.pop();
                    self.line_break();
                    self.output.push(u16::from(b']'));
                }
                Some(Scope::Object { pending_key: false }) => {
                    self.stack.pop();
                    self.line_break();
                    self.output.push(u16::from(b'}'));
                }
                _ => return abi::INVALID,
            },
            _ if !self.allows_value(name.is_some()) => return abi::INVALID,
            abi::START_OBJECT | abi::START_ARRAY => {
                self.begin_value(name);
                let (scope, delimiter) = if operation == abi::START_OBJECT {
                    (Scope::Object { pending_key: false }, b'{')
                } else {
                    (Scope::Array, b'[')
                };
                self.stack.push(Frame {
                    scope,
                    written: false,
                });
                self.output.push(u16::from(delimiter));
            }
            _ => return abi::INVALID,
        }
        abi::OK
    }

    fn step_value_with(
        &mut self,
        name: Option<&[u16]>,
        write: impl FnOnce(&mut Vec<u16>),
    ) -> i32 {
        if self.closed || !self.allows_value(name.is_some()) {
            return abi::INVALID;
        }
        self.begin_value(name);
        write(&mut self.output);
        abi::OK
    }
}

fn indent(depth: usize, output: &mut Vec<u16>) {
    output.push(u16::from(b'\n'));
    output.resize(output.len() + depth * 4, u16::from(b' '));
}

fn push_i64_u16(value: i64, output: &mut Vec<u16>) {
    let mut buf = [0u16; 20];
    let mut pos = buf.len();
    let negative = value < 0;
    let mut n = value.unsigned_abs();
    loop {
        pos -= 1;
        buf[pos] = u16::from(b'0' + (n % 10) as u8);
        n /= 10;
        if n == 0 {
            break;
        }
    }
    if negative {
        pos -= 1;
        buf[pos] = u16::from(b'-');
    }
    output.extend_from_slice(&buf[pos..]);
}

fn format_value(value: &Json, depth: usize, target: &mut Vec<u16>) -> Result<()> {
    match value.kind() {
        doc::OBJECT => {
            target.push(u16::from(b'{'));
            for (index, (key, value)) in value.object_members().into_iter().enumerate() {
                if index != 0 {
                    target.push(u16::from(b','));
                }
                indent(depth + 1, target);
                quote_str_into(&key, target);
                target.extend_from_slice(&[u16::from(b':'), u16::from(b' ')]);
                format_value(&value, depth + 1, target)?;
            }
            indent(depth, target);
            target.push(u16::from(b'}'));
        }
        doc::ARRAY => {
            target.push(u16::from(b'['));
            for index in 0..value.size() {
                if index != 0 {
                    target.push(u16::from(b','));
                }
                indent(depth + 1, target);
                let value = value
                    .item(index)
                    .context("missing generated JSON array element")?;
                format_value(&value, depth + 1, target)?;
            }
            indent(depth, target);
            target.push(u16::from(b']'));
        }
        _ => target.extend(sonic_rs::to_string(value)?.encode_utf16()),
    }
    Ok(())
}

fn quote_str_into(text: &str, target: &mut Vec<u16>) {
    target.push(u16::from(b'"'));
    for unit in text.encode_utf16() {
        push_quoted_unit(unit, target);
    }
    target.push(u16::from(b'"'));
}

#[inline]
fn needs_json_escape(unit: u16) -> bool {
    unit < 0x20 || unit == u16::from(b'"') || unit == u16::from(b'\\')
}

#[inline]
fn push_quoted_unit(unit: u16, target: &mut Vec<u16>) {
    let escape = match unit {
        0x08 => b'b',
        0x09 => b't',
        0x0a => b'n',
        0x0c => b'f',
        0x0d => b'r',
        0x22 => b'"',
        0x5c => b'\\',
        0..=0x1f => {
            const DIGITS: &[u8; 16] = b"0123456789abcdef";
            target.extend_from_slice(&[
                u16::from(b'\\'),
                u16::from(b'u'),
                u16::from(b'0'),
                u16::from(b'0'),
                u16::from(DIGITS[(unit >> 4) as usize]),
                u16::from(DIGITS[(unit & 15) as usize]),
            ]);
            return;
        }
        _ => {
            target.push(unit);
            return;
        }
    };
    target.extend_from_slice(&[u16::from(b'\\'), u16::from(escape)]);
}

fn quote_into(input: &[u16], target: &mut Vec<u16>) {
    target.reserve(input.len() + 2);
    target.push(u16::from(b'"'));
    let mut start = 0usize;
    for (i, &unit) in input.iter().enumerate() {
        if needs_json_escape(unit) {
            if start < i {
                target.extend_from_slice(&input[start..i]);
            }
            push_quoted_unit(unit, target);
            start = i + 1;
        }
    }
    if start < input.len() {
        target.extend_from_slice(&input[start..]);
    }
    target.push(u16::from(b'"'));
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::JsonQuote.name(),
        |mut caller: Caller<'_, T>, text: GuestArray| -> Result<GuestArray> {
            let len = text.len(&caller)? as usize;
            let output = text.with_i16_range(&mut caller, 0, len, |input| {
                let mut output = Vec::with_capacity(input.len() + 2);
                quote_into(input, &mut output);
                output
            })?;
            char_array(&mut caller, &text, output)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JsonGeneratorNew.name(),
        |mut caller: Caller<'_, T>| ExternRef::new(&mut caller, Mutex::new(Generator::default())),
    )?;
    linker.func_wrap(
        MODULE,
        Import::JsonGeneratorPretty.name(),
        |mut caller: Caller<'_, T>| {
            ExternRef::new(
                &mut caller,
                Mutex::new(Generator {
                    pretty: true,
                    ..Generator::default()
                }),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JsonGeneratorStep.name(),
        |mut caller: Caller<'_, T>,
         state: Handle,
         operation: i32,
         name: Option<GuestArray>,
         kind: i32,
         bits: i64,
         text: Option<GuestArray>,
         value: Option<Handle>|
         -> Result<i32> {
            // Read optional key name into a small stack buffer when short, avoiding heap allocation.
            let mut name_stack = [0u16; 128];
            let mut name_vec = Vec::new();
            let name_slice: Option<&[u16]> = if let Some(ref arr) = name {
                let len = arr.len(&caller)? as usize;
                if len <= name_stack.len() {
                    arr.copy_i16_range_to_slice(&mut caller, 0, &mut name_stack[..len])?;
                    Some(&name_stack[..len])
                } else {
                    name_vec.resize(len, 0);
                    arr.copy_i16_range_to_slice(&mut caller, 0, &mut name_vec)?;
                    Some(&name_vec[..])
                }
            } else {
                None
            };

            if operation != abi::VALUE {
                return Ok(data::<Mutex<Generator>, _>(&caller, &state)?
                    .lock_unpoisoned()
                    .step_control(operation, name_slice));
            }

            match kind {
                doc::JSON_INTEGER => Ok(data::<Mutex<Generator>, _>(&caller, &state)?
                    .lock_unpoisoned()
                    .step_value_with(name_slice, |out| push_i64_u16(bits, out))),
                doc::JSON_BOOLEAN => Ok(data::<Mutex<Generator>, _>(&caller, &state)?
                    .lock_unpoisoned()
                    .step_value_with(name_slice, |out| {
                        out.extend_from_slice(if bits != 0 { &TRUE_U16 } else { &FALSE_U16 });
                    })),
                doc::JSON_NULL => Ok(data::<Mutex<Generator>, _>(&caller, &state)?
                    .lock_unpoisoned()
                    .step_value_with(name_slice, |out| out.extend_from_slice(&NULL_U16))),
                doc::JSON_DOUBLE | doc::JSON_LEGACY_DOUBLE => {
                    if !f64::from_bits(bits as u64).is_finite() {
                        let generator = data::<Mutex<Generator>, _>(&caller, &state)?
                            .lock_unpoisoned();
                        return Ok(if generator.closed || !generator.allows_value(name_slice.is_some()) {
                            abi::INVALID
                        } else {
                            abi::BAD_NUMBER
                        });
                    }
                    let rendered = if kind == doc::JSON_LEGACY_DOUBLE {
                        archive_runtime::legacy_floating_text(bits, true)
                    } else {
                        archive_runtime::floating_text(bits, true)
                    };
                    Ok(data::<Mutex<Generator>, _>(&caller, &state)?
                        .lock_unpoisoned()
                        .step_value_with(name_slice, |out| {
                            out.extend(rendered.bytes().map(u16::from));
                        }))
                }
                doc::JSON_STRING => {
                    let arr = text.context("missing JSON generator string")?;
                    let len = arr.len(&caller)? as usize;
                    let mut val_stack = [0u16; 256];
                    let mut val_vec = Vec::new();
                    let val_slice: &[u16] = if len <= val_stack.len() {
                        arr.copy_i16_range_to_slice(&mut caller, 0, &mut val_stack[..len])?;
                        &val_stack[..len]
                    } else {
                        val_vec.resize(len, 0);
                        arr.copy_i16_range_to_slice(&mut caller, 0, &mut val_vec)?;
                        &val_vec[..]
                    };
                    Ok(data::<Mutex<Generator>, _>(&caller, &state)?
                        .lock_unpoisoned()
                        .step_value_with(name_slice, |out| quote_into(val_slice, out)))
                }
                doc::JSON_ARBITRARY_PRECISION => {
                    let arr = text.context("missing JSON generator number")?;
                    let len = arr.len(&caller)? as usize;
                    let mut val_stack = [0u16; 128];
                    let mut val_vec = Vec::new();
                    let val_slice: &[u16] = if len <= val_stack.len() {
                        arr.copy_i16_range_to_slice(&mut caller, 0, &mut val_stack[..len])?;
                        &val_stack[..len]
                    } else {
                        val_vec.resize(len, 0);
                        arr.copy_i16_range_to_slice(&mut caller, 0, &mut val_vec)?;
                        &val_vec[..]
                    };
                    Ok(data::<Mutex<Generator>, _>(&caller, &state)?
                        .lock_unpoisoned()
                        .step_value_with(name_slice, |out| out.extend_from_slice(val_slice)))
                }
                doc::JSON_REFERENCE => {
                    let indent = {
                        let generator = data::<Mutex<Generator>, _>(&caller, &state)?
                            .lock_unpoisoned();
                        generator.pretty.then_some(generator.stack.len())
                    };
                    let json = if let Some(value) = value {
                        stored(&caller, &value)?.clone()
                    } else {
                        let text = string(&mut caller, &text.context("missing JSON value text")?)?;
                        Json::Parsed(sonic_rs::from_str(&text)?)
                    };
                    let mut rendered = Vec::new();
                    if let Some(depth) = indent {
                        format_value(&json, depth, &mut rendered)?;
                    } else {
                        rendered.extend(sonic_rs::to_string(&json)?.encode_utf16());
                    }
                    Ok(data::<Mutex<Generator>, _>(&caller, &state)?
                        .lock_unpoisoned()
                        .step_value_with(name_slice, |out| out.extend_from_slice(&rendered)))
                }
                _ => bail!("invalid JSON generator value kind"),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JsonGeneratorDrain.name(),
        |mut caller: Caller<'_, T>,
         state: Handle,
         consumed: i32,
         flush: i32,
         template: GuestArray| {
            let consumed =
                usize::try_from(consumed).context("invalid JSON generator output count")?;
            let units = {
                let mut generator = data::<Mutex<Generator>, _>(&caller, &state)?
                    .lock_unpoisoned();
                if consumed > generator.unread_len() {
                    bail!("invalid JSON generator output count");
                }
                generator.cursor += consumed;
                if generator.cursor == generator.output.len() {
                    generator.output.clear();
                    generator.cursor = 0;
                    if generator.output.capacity() > 2 * BUFFER_SIZE {
                        generator.output.shrink_to(BUFFER_SIZE);
                    }
                } else if generator.cursor >= BUFFER_SIZE
                    && generator.cursor >= generator.unread_len()
                {
                    // Move at most as many units as we consumed. Draining the
                    // entire tail for every chunk is quadratic for large values.
                    let cursor = generator.cursor;
                    generator.output.drain(..cursor);
                    generator.cursor = 0;
                }
                let amount = generator.unread_len().min(BUFFER_SIZE);
                if amount == 0 || (amount < BUFFER_SIZE && flush == 0) {
                    return Ok(None);
                }
                generator.output[generator.cursor..generator.cursor + amount].to_vec()
            };
            char_array(&mut caller, &template, units).map(Some)
        },
    )?;
    Ok(())
}
