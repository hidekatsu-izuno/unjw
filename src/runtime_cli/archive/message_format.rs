//! Host-side parsing and formatting for Java MessageFormat.

use crate::runtime_cli::archive::object::RootedGcExt as _;
pub(super) mod attributes;
mod choice;
mod decimal_format;
mod decimal_symbols;
mod list;
mod number;
mod pattern;
mod temporal;

use unjw::wasm::archive_runtime::{Import, MODULE, message_format as abi};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, ExternRef, Linker, Result, Val,
    error::Context,
};

use super::{
    Runtime,
    date_format::MessageDate,
    http::{GuestArray, char_array, units},
    locale,
    object::PayloadAllocator,
};
use number::{Number, Style, Symbols};
use pattern::{Format, Part, Program};

use crate::runtime_cli::archive::Handle;
use crate::runtime_cli::archive::Object;

pub(super) fn formatter_symbols(release: i32, locale: &[String; 4]) -> (char, char, char, usize) {
    number::symbols(release, locale).formatter()
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::MessageTemporal.name(),
        temporal::render::<T>,
    )?;
    linker.func_wrap(MODULE, Import::MessageList.name(), list::pattern::<T>)?;
    list::link(linker)?;
    attributes::link(linker)?;
    choice::link(linker)?;
    decimal_symbols::link(linker)?;
    decimal_format::link(linker)?;
    linker.func_wrap(
        MODULE,
        Import::MessageCompile.name(),
        move |caller: Caller<'_, T>, chars, release, locale| {
            compile(caller, chars, release, locale, None, runtime)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MessageCompile8.name(),
        move |caller: Caller<'_, T>, chars, locale, previous| {
            compile(caller, chars, 8, locale, previous, runtime)
        },
    )?;
    // MessageFormat keeps the literal text without argument placeholders.
    // The hash uses just that text. Equality also compares insertion points
    // and argument numbers, then the guest compares the mutable subformats.
    linker.func_wrap(
        MODULE,
        Import::MessageLiteralHash.name(),
        |caller: Caller<'_, T>, handle: Handle| -> Result<_> {
            let mut hash = 0i32;
            for part in &program(&caller, &handle)?.parts {
                if let Part::Literal(units) = part {
                    for &unit in units {
                        hash = hash.wrapping_mul(31).wrapping_add(i32::from(unit));
                    }
                }
            }
            Ok(hash)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MessageShapeEqual.name(),
        |caller: Caller<'_, T>, a: Handle, b: Handle| -> Result<_> {
            let a = &program(&caller, &a)?.parts;
            let b = &program(&caller, &b)?.parts;
            Ok(i32::from(a.len() == b.len() && a.iter().zip(b).all(|(x, y)| match (x,y) {
                (Part::Literal(x), Part::Literal(y)) => x == y,
                (Part::Argument {index: x,..}, Part::Argument {index: y,..}) => x == y,
                _ => false,
            })))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MessageCounts.name(),
        |caller: Caller<'_, T>, handle: Handle| -> Result<_> {
            let program = program(&caller, &handle)?;
            Ok((
                program.parts.len() as i32,
                program.occurrences as i32,
                program.argument_count as i32,
                program.element_limit as i32,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MessageSlot.name(),
        |caller: Caller<'_, T>, handle: Handle, step: i32| -> Result<_> {
            Ok(match program(&caller, &handle)?.parts.get(step as usize) {
                Some(Part::Argument { index, .. }) => *index as i32,
                _ => abi::LITERAL,
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MessageDateState.name(),
        |mut caller: Caller<'_, T>, handle: Handle, step: i32, template: GuestArray| -> Result<_> {
            let Some(Part::Argument {
                format: Format::Date(date),
                ..
            }) = program(&caller, &handle)?.parts.get(step as usize)
            else {
                wasmtime::bail!("invalid message date position");
            };
            let (program, rules) = date.snapshot();
            let id = char_array(&mut caller, &template, rules.id().iter().copied())?;
            let state = std::sync::Arc::new(std::sync::Mutex::new(rules));
            Ok((
                ExternRef::new(&mut caller, program)?,
                id,
                ExternRef::new(&mut caller, state)?,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MessageDefault.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         step: i32,
         template: GuestArray,
         locale: Option<Object>,
         release: i32|
         -> Result<(i32, Option<Handle>, Option<GuestArray>)> {
            let location = locale
                .as_ref()
                .map(|loc| locale::decimal_locale(&mut caller, loc))
                .transpose()?;
            match program(&caller, &handle)?.parts.get(step as usize) {
                Some(Part::Argument {
                    format: Format::Number(style),
                    ..
                }) => {
                    let decimal =
                        number::symbols(release, &location.context("missing number locale")?)
                            .decimal(style)
                            .clone();
                    let kind = match style {
                        Style::Integer => 1,
                        Style::Compact(_) => 2,
                        _ => 0,
                    };
                    Ok((kind, Some(ExternRef::new(&mut caller, decimal)?), None))
                }
                Some(Part::Argument {
                    format: Format::Date(date),
                    ..
                }) => {
                    let raw = date.raw.clone();
                    Ok((0, None, Some(char_array(&mut caller, &template, raw)?)))
                }
                Some(Part::Argument {
                    format: Format::Choice(choice),
                    ..
                }) => {
                    let value = choice.clone();
                    Ok((3, Some(ExternRef::new(&mut caller, value)?), None))
                }
                Some(Part::Argument {
                    format: format @ (Format::List(_) | Format::Temporal(_)),
                    ..
                }) => {
                    let tag = if matches!(format, Format::List(_)) {
                        4
                    } else {
                        5
                    };
                    let adapter = Program::adapter(format);
                    Ok((tag, Some(ExternRef::new(&mut caller, adapter)?), None))
                }
                _ => Ok((0, None, None)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MessageStep.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         template: GuestArray,
         index: i32|
         -> Result<(i32, i32, Option<GuestArray>)> {
            let program = program(&caller, &handle)?;
            match program.parts.get(index as usize) {
                Some(Part::Argument { index, format }) => Ok((*index as i32, format.tag(), None)),
                Some(Part::Literal(text)) => {
                    let text = text.clone();
                    Ok((
                        abi::LITERAL,
                        0,
                        Some(char_array(&mut caller, &template, text)?),
                    ))
                }
                None => Ok((abi::END, 0, None)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MessagePatternSlots.name(),
        move |mut caller: Caller<'_, T>,
              handle: Handle,
              template: GuestArray,
              table: Option<GuestArray>,
              locale: Option<Object>,
              release: i32| {
            let mut overrides = Vec::new();
            if let Some(table) = table {
                let location = locale
                    .as_ref()
                    .map(|loc| locale::decimal_locale(&mut caller, loc))
                    .transpose()?;
                let count = table.len(&caller)? / 2;
                for i in 0..count {
                    let entry = table.get(&mut caller, i)?;
                    let value = if let Some(format) = entry.anyref().flatten() {
                        let object = format
                            .rooted_struct(&mut caller)?
                            .context("invalid format object")?;
                        Some(slot_pattern(
                            &mut caller,
                            &object,
                            location.as_ref(),
                            release,
                            runtime,
                        )?)
                    } else if table
                        .get(&mut caller, i + count)?
                        .anyref()
                        .flatten()
                        .is_some()
                    {
                        Some(Vec::new())
                    } else {
                        None
                    };
                    overrides.push(value);
                }
            }
            let text = program(&caller, &handle)?.pattern(&overrides);
            char_array(&mut caller, &template, text)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MessageRender.name(),
        move |caller: Caller<'_, T>, handle, template, index, integral, bits, locale, release| {
            render(
                caller, handle, template, index, integral, bits, locale, release, runtime, None,
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::MessageRenderAttributed.name(),
        move |caller: Caller<'_, T>,
              handle,
              template,
              index,
              integral,
              bits,
              locale,
              release,
              runs,
              offset| {
            render(
                caller,
                handle,
                template,
                index,
                integral,
                bits,
                locale,
                release,
                runtime,
                Some((runs, offset)),
            )
        },
    )?;
    linker.func_wrap(MODULE, Import::MessageParseRange.name(), parse::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::MessageParse.name(),
        |caller: Caller<'_, T>,
         handle,
         source,
         start,
         string,
         chars,
         long,
         double,
         date,
         array,
         locale,
         release| {
            parse(
                caller, handle, source, start, string, chars, long, double, date, array, locale,
                release, None, None, 0,
            )
            .map(|(result, end, error, _)| (result, end, error))
        },
    )?;
    Ok(())
}

fn compile<T>(
    mut caller: Caller<'_, T>,
    chars: GuestArray,
    release: i32,
    locale: Option<Object>,
    previous: Option<Handle>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<(Option<Handle>, Option<GuestArray>, i32)> {
    let input = units(&mut caller, &chars)?;
    let location = locale
        .as_ref()
        .map(|loc| locale::decimal_locale(&mut caller, loc))
        .transpose()?;
    let ctx = pattern::Context {
        release,
        runtime: runtime(caller.data_mut()),
        location: location.as_ref(),
    };
    match Program::compile(&input, &ctx) {
        Ok(mut compiled) => {
            // Java 8 setFormat indexes the backing array directly. Its
            // capacity starts at ten and survives shorter patterns.
            if release == 8 {
                let mut capacity = match previous {
                    Some(ref handle) => program(&caller, handle)?.element_limit,
                    None => 10,
                };
                while capacity < compiled.occurrences {
                    capacity *= 2;
                }
                compiled.element_limit = capacity;
            }
            if location.is_none()
                && compiled.parts.iter().any(|part| {
                    matches!(
                        part,
                        Part::Argument {
                            format: Format::Number(_),
                            ..
                        }
                    )
                })
            {
                return Ok((None, None, abi::NULL_LOCALE));
            }
            Ok((Some(ExternRef::new(&mut caller, compiled)?), None, 0))
        }
        Err(error) => Ok((
            None,
            Some(char_array(&mut caller, &chars, error.message)?),
            error.status,
        )),
    }
}

fn slot_pattern<T>(
    caller: &mut Caller<'_, T>,
    object: &Object,
    location: Option<&[String; 4]>,
    release: i32,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<Vec<u16>> {
    use super::object::{Payload, PayloadType};
    // Custom Format subclasses need not have the built-in pattern handle.
    if object.ty(&*caller)?.payload_field(1).is_none() {
        return Ok(Vec::new());
    }
    let Val::ExternRef(Some(reference)) = object.payload_field(&mut *caller, 1)? else {
        return Ok(Vec::new());
    };
    let first = object.payload_field(&mut *caller, 0)?;
    let reference = reference.to_unrooted(&*caller)?;
    let Some(data) = reference.data(&*caller)? else {
        return Ok(Vec::new());
    };
    if let Some(adapter) = data.downcast_ref::<Program>() {
        let mut result = Vec::new();
        if let [Part::Argument { format, .. }] = adapter.parts.as_slice() {
            format.write_pattern(&mut result);
        }
        return Ok(result);
    }
    if let Some(choice) = data.downcast_ref::<pattern::Choice>() {
        return Ok(",choice,"
            .encode_utf16()
            .chain(choice.pattern.iter().copied())
            .collect());
    }
    if let Some(decimal) = data.downcast_ref::<number::Decimal>() {
        let symbols = location.map(|loc| number::symbols(release, loc));
        return Ok(decimal
            .message_pattern(symbols.as_ref(), first.i32() == Some(1))
            .encode_utf16()
            .collect());
    }
    if data.is::<super::date_format::Program>() {
        let field = object.payload_field(&mut *caller, 2)?;
        let pattern = locale::read_string(caller, field)?;
        if let Some(location) = location {
            return Ok(MessageDate::new(
                runtime(caller.data_mut()),
                release,
                location,
                Some(false),
                &pattern,
            )
            .map_err(wasmtime::Error::msg)?
            .pattern);
        }
        return Ok(",date,".encode_utf16().chain(pattern).collect());
    }
    Ok(Vec::new())
}

fn program<'a, T>(caller: &'a Caller<'_, T>, handle: &'a Handle) -> Result<&'a Program> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid message format program")
}

fn date_text<T>(
    caller: &Caller<'_, T>,
    date: &MessageDate,
    bits: i64,
    attributes: Option<(Handle, i32)>,
) -> Result<Vec<u16>> {
    if let Some((handle, offset)) = attributes {
        let mut runs = attributes::runs(caller, &handle)?;
        Ok(date.attributed(bits, |field, start, end| {
            runs.add(
                abi::DATE_BASE + field as usize,
                offset + start,
                offset + end,
                0,
            )
        }))
    } else {
        Ok(date.render(bits))
    }
}

fn render<T>(
    mut caller: Caller<'_, T>,
    handle: Handle,
    template: GuestArray,
    index: i32,
    integral: i32,
    bits: i64,
    locale: Option<Object>,
    release: i32,
    runtime: fn(&mut T) -> &mut Runtime,
    attributes: Option<(Handle, i32)>,
) -> Result<Option<GuestArray>> {
    let location = locale
        .as_ref()
        .map(|locale| locale::decimal_locale(&mut caller, locale))
        .transpose()?;
    let plain = Part::Argument {
        index: 0,
        format: Format::Plain,
    };
    let part = if index == -1 {
        &plain
    } else {
        program(&caller, &handle)?
            .parts
            .get(index as usize)
            .context("invalid message format position")?
    };
    let number = if integral != 0 {
        Number::Int(bits)
    } else {
        Number::Float(f64::from_bits(bits as u64))
    };
    let text = match part {
        Part::Argument {
            format: Format::Choice(choice),
            ..
        } => {
            let Some(choice) = choice.message(number.as_float()) else {
                return Ok(None);
            };
            choice
        }
        Part::Argument {
            format: Format::Date(date),
            ..
        } => date_text(&caller, date, bits, attributes)?,
        Part::Argument {
            format: Format::Plain,
            ..
        } if integral == abi::DATE => {
            let Some(location) = location else {
                return Ok(None);
            };
            let date = MessageDate::new(runtime(caller.data_mut()), release, &location, None, &[])
                .map_err(wasmtime::Error::msg)?;
            date_text(&caller, &date, bits, attributes)?
        }
        Part::Argument { format, .. } => {
            let Some(location) = location else {
                return Ok(None);
            };
            let style = match format {
                Format::Number(style) => style,
                _ => &Style::Number,
            };
            let symbols = number::symbols(release, &location);
            let text = if let Some((handle, offset)) = attributes {
                let mut pos = number::Position::all();
                let text = symbols
                    .decimal(style)
                    .format_positioned(&symbols, number, &mut pos)
                    .context("invalid message number")?;
                let mut runs = attributes::runs(&caller, &handle)?;
                for (field, start, end) in pos.spans(&text) {
                    runs.add(field, offset + start, offset + end, 0);
                }
                text
            } else {
                symbols.format(style, number)
            };
            text.encode_utf16().collect()
        }
        Part::Literal(_) => unreachable!("literal message format position"),
    };
    char_array(&mut caller, &template, text).map(Some)
}

enum Parsed {
    List(Vec<Vec<u16>>),
    Text(Vec<u16>),
    Number(Number),
    Date(i64),
    Temporal(Box<unjw::wasm::archive_runtime::zoned_date_time::pattern::Resolved>),
}

fn parse<T>(
    mut caller: Caller<'_, T>,
    handle: Handle,
    source: Option<GuestArray>,
    start: i32,
    string_template: Object,
    chars_template: GuestArray,
    long_template: Object,
    double_template: Object,
    date_template: Object,
    array_template: GuestArray,
    locale: Option<Object>,
    release: i32,
    table: Option<GuestArray>,
    previous: Option<GuestArray>,
    first: i32,
) -> Result<(Option<GuestArray>, i32, i32, i32)> {
    // Parse a contiguous run on the host, yielding to Java for live Format objects.
    let mut next = -1;
    let mut cleared = Vec::new();
    if let Some(table) = table {
        let count = table.len(&caller)? / 2;
        for i in first as u32..count {
            if table.get(&mut caller, i)?.anyref().flatten().is_some() {
                next = i as i32;
                break;
            }
            cleared.push(
                table
                    .get(&mut caller, i + count)?
                    .anyref()
                    .flatten()
                    .is_some(),
            );
        }
    }
    let location = locale
        .as_ref()
        .map(|locale| locale::decimal_locale(&mut caller, locale))
        .transpose()?;
    let symbols = location
        .as_ref()
        .map(|location| number::symbols(release, location));
    let (results, end) = if let Some(source) = source {
        let source = units(&mut caller, &source)?;
        let program = program(&caller, &handle)?;
        match parse_parts(
            program,
            &source,
            start,
            symbols.as_ref(),
            first as usize..if next < 0 {
                program.parts.len()
            } else {
                next as usize
            },
            &cleared,
        ) {
            Ok(output) => output,
            Err(offset) => return Ok((None, start, offset, -1)),
        }
    } else {
        (Vec::new(), start)
    };
    let string = allocator(&mut caller, &string_template)?;
    let long = allocator(&mut caller, &long_template)?;
    let double = allocator(&mut caller, &double_template)?;
    let mut values = Vec::with_capacity(results.len());
    for (i, parsed) in results.into_iter().enumerate() {
        if parsed.is_none() && previous.is_some() {
            continue;
        }
        let value = match parsed {
            Some(Parsed::Temporal(value)) => temporal::allocate(
                &mut caller,
                &array_template,
                &string,
                &chars_template,
                *value,
            )?,
            Some(Parsed::List(items)) => {
                let list = layout(&mut caller, &array_template, 3)?;
                let mut entries = Vec::with_capacity(items.len());
                for item in items {
                    entries.push(locale::java_string(
                        &mut caller,
                        &string,
                        &chars_template,
                        item,
                    )?);
                }
                let ty = array_template.ty(&caller)?;
                let array = ArrayRefPre::new(&mut caller, ty);
                let array = ArrayRef::new_fixed(&mut caller, &array, &entries)?;
                let object = PayloadAllocator::allocate(
                    &mut caller,
                    &list,
                    &[Val::I32(0), Val::AnyRef(Some(array.to_anyref().into()))],
                )?;
                Val::AnyRef(Some(object.to_anyref().into()))
            }
            Some(Parsed::Date(value)) => {
                let date = allocator(&mut caller, &date_template)?;
                let object = PayloadAllocator::allocate(&mut caller, &date, &[Val::I64(value)])?;
                Val::AnyRef(Some(object.to_anyref().into()))
            }
            Some(Parsed::Text(text)) => {
                locale::java_string(&mut caller, &string, &chars_template, text)?
            }
            Some(Parsed::Number(number)) => {
                let (allocator, value) = match number {
                    Number::Int(value) => (&long, Val::I64(value)),
                    Number::Float(value) => (&double, Val::F64(value.to_bits())),
                };
                let object = PayloadAllocator::allocate(&mut caller, allocator, &[value])?;
                Val::AnyRef(Some(object.to_anyref().into()))
            }
            None => Val::AnyRef(None),
        };
        if let Some(array) = &previous {
            array.set(&mut caller, i as u32, value)?;
        } else {
            values.push(value);
        }
    }
    if previous.is_some() {
        return Ok((previous, end, -1, next));
    }
    let ty = array_template.ty(&caller)?;
    let allocator = ArrayRefPre::new(&mut caller, ty);
    let array = ArrayRef::new_fixed(&mut caller, &allocator, &values)?;
    Ok((Some(array), end, -1, next))
}

fn layout<T>(
    caller: &mut Caller<'_, T>,
    templates: &GuestArray,
    index: u32,
) -> Result<PayloadAllocator> {
    let template = templates
        .get(&mut *caller, index)?
        .unwrap_anyref()
        .context("missing message result template")?
        .rooted_struct(&mut *caller)?
        .context("invalid message result template")?;
    allocator(caller, &template)
}

fn allocator<T>(caller: &mut Caller<'_, T>, object: &Object) -> Result<PayloadAllocator> {
    let ty = object.ty(&*caller)?;
    Ok(PayloadAllocator::new(caller, ty))
}

fn parse_parts(
    program: &Program,
    source: &[u16],
    start: i32,
    symbols: Option<&Symbols>,
    range: std::ops::Range<usize>,
    cleared: &[bool],
) -> std::result::Result<(Vec<Option<Parsed>>, i32), i32> {
    let mut cursor = usize::try_from(start).map_err(|_| start)?;
    let mut results = std::iter::repeat_with(|| None)
        .take(program.argument_count)
        .collect::<Vec<_>>();
    for (offset, position) in range.enumerate() {
        let plain;
        let part = match &program.parts[position] {
            Part::Argument { index, .. } if cleared.get(offset) == Some(&true) => {
                plain = Part::Argument {
                    index: *index,
                    format: Format::Plain,
                };
                &plain
            }
            part => part,
        };
        let tail = source.get(cursor..).ok_or(cursor as i32)?;
        match part {
            Part::Literal(text) if tail.starts_with(text) => cursor += text.len(),
            Part::Literal(_) => return Err(cursor as i32),
            Part::Argument {
                index,
                format: Format::Plain,
            } => {
                let length = if let Some(Part::Literal(separator)) = program.parts.get(position + 1)
                {
                    tail.windows(separator.len())
                        .position(|candidate| candidate == separator)
                        .ok_or(cursor as i32)?
                } else {
                    tail.len()
                };
                let text = &tail[..length];
                if text
                    .iter()
                    .copied()
                    .ne(format!("{{{index}}}").encode_utf16())
                {
                    results[*index] = Some(Parsed::Text(text.to_vec()));
                }
                cursor += length;
            }
            Part::Argument {
                index,
                format: Format::Date(date),
            } => {
                let (value, length) = date.parse(tail).ok_or(cursor as i32)?;
                results[*index] = Some(Parsed::Date(value));
                cursor += length;
            }
            Part::Argument {
                index,
                format: Format::Temporal(format),
            } => {
                let (value, length) = format
                    .parse(tail)
                    .filter(|(_, n)| *n != 0)
                    .ok_or(cursor as i32)?;
                results[*index] = value.map(|value| Parsed::Temporal(Box::new(value)));
                cursor += length;
            }
            Part::Argument {
                index,
                format: Format::List(list),
            } => {
                let (items, length) = list.parse(tail);
                if length == 0 {
                    return Err(cursor as i32);
                }
                results[*index] = Some(Parsed::List(items));
                cursor += length;
            }
            Part::Argument { index, format } => {
                let parsed = match format {
                    Format::Number(style) => symbols.and_then(|symbols| symbols.parse(style, tail)),
                    Format::Choice(choice) => choice
                        .parse(tail)
                        .map(|(value, length)| (Number::Float(value), length)),
                    Format::List(_) | Format::Temporal(_) | Format::Plain | Format::Date(_) => {
                        unreachable!()
                    }
                };
                let (number, length) = parsed.ok_or(cursor as i32)?;
                results[*index] = Some(Parsed::Number(number));
                cursor += length;
            }
        }
    }
    Ok((results, cursor as i32))
}
