//! Archive imports for immutable date-time patterns and locale names.

use crate::runtime_cli::MutexExt;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};

use unjw::wasm::archive_runtime::zoned_date_time::pattern::{self, Pattern};
use wasmtime::{ExternRef, error::Context};

use super::*;
use crate::runtime_cli::archive::{date_format, locale};
use unjw::wasm::archive_runtime::{Import, MODULE};
use unjw::wasm::archive_runtime::chrono::Field;

use crate::runtime_cli::archive::Handle;
type TextEntries = Mutex<Vec<pattern::LookupEntry>>;

fn entries<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a TextEntries> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid date-time text lookup")
}
use crate::runtime_cli::archive::Object;

#[derive(Clone)]
enum Compiled {
    Preset(&'static pattern::Preset),
    Layout(Arc<pattern::Layout>),
    Other(Arc<Pattern>),
}

impl std::ops::Deref for Compiled {
    type Target = Pattern;

    fn deref(&self) -> &Pattern {
        match self {
            Self::Preset(preset) => preset.pattern(),
            Self::Layout(layout) => &layout.pattern,
            Self::Other(pattern) => pattern,
        }
    }
}

impl Compiled {
    // Only the pattern is shared. Locale and release stay on the Program.
    fn fixed(style: i32) -> Result<Self> {
        const COUNT: usize = abi::ISO_INSTANT as usize + 1;
        static FIXED: [OnceLock<Arc<Pattern>>; COUNT] = [const { OnceLock::new() }; COUNT];
        let slot = FIXED
            .get(style as usize)
            .context("invalid fixed date-time style")?;
        let pattern = slot.get_or_init(|| {
            let mut pattern = Pattern::default();
            match style {
                abi::ISO_INSTANT => {
                    pattern.case_insensitive(true);
                    pattern.append_instant(-2);
                }
                abi::ISO_WEEK_DATE => {
                    pattern.iso_week = true;
                    pattern.case_insensitive(true);
                    pattern
                        .append_pattern(&"YYYY-'W'ww-e[XXXXX]".encode_utf16().collect::<Vec<_>>())
                        .expect("ISO week date pattern");
                }
                abi::BASIC_ISO_DATE | abi::ISO_ORDINAL_DATE => {
                    let text = if style == abi::BASIC_ISO_DATE {
                        pattern.append_value(unjw::wasm::archive_runtime::chrono::Field::Year, Some(4))
                            .expect("fixed-width year");
                        "MMdd[XXXX]"
                    } else {
                        "uuuu-DDD[XXXXX]"
                    };
                    pattern
                        .append_pattern(&text.encode_utf16().collect::<Vec<_>>())
                        .expect("built-in date pattern");
                }
                _ => pattern.append_formatter(None, style, false),
            }
            Arc::new(pattern)
        });
        Ok(Self::Other(Arc::clone(pattern)))
    }

    fn fast_format(&self, value: abi::DateTime, available: i32) -> Option<Vec<u16>> {
        if available & pattern::CALENDAR != 0 {
            return None;
        }
        match self {
            Self::Preset(preset) => preset.format(value, available),
            Self::Layout(layout) => layout.format(value, available),
            Self::Other(_) => None,
        }
    }

    fn fast_parse(&self, value: &[u16], resolver: abi::Resolver) -> Option<pattern::Resolved> {
        match self {
            Self::Preset(preset) => preset.parse_local(value, resolver),
            Self::Layout(layout) => layout.parse_local(value, resolver),
            Self::Other(_) => None,
        }
    }
}

struct Program {
    localized: Option<usize>,
    pattern: Compiled,
    names: pattern::Names<'static>,
    release: i32,
}

impl Program {
    fn for_calendar(&self, fields: i32) -> std::borrow::Cow<'_, Pattern> {
        let calendar = fields & pattern::CALENDAR;
        if let Some(style) = self.localized
            && calendar != 0
        {
            if self.release >= 21 {
                if let Some(template) = date_format::Symbols::calendar_pattern(
                    self.release, self.names.locale_tag, calendar, style,
                ) {
                    let mut pattern = Pattern::localized(template);
                    pattern.decimal = self.pattern.decimal;
                    pattern.resolver_mask = self.pattern.resolver_mask;
                    return std::borrow::Cow::Owned(pattern);
                }
            } else if let Some(pattern) = self.pattern.localized_era(self.names.locale_tag) {
                return std::borrow::Cow::Owned(pattern);
            }
        }
        std::borrow::Cow::Borrowed(&self.pattern)
    }
}

fn localized(release: i32, location: &[String; 4], style: usize) -> Program {
    let symbols = date_format::symbols(release, location);
    Program {
        pattern: Compiled::Other(Arc::new(Pattern::localized(symbols.time_styles[style]))),
        localized: Some(style),
        names: symbols.time_names(),
        release,
    }
}

// Resume after each guest toString() call. Offsets are structural, so even
// literal text containing formatter syntax cannot be mistaken for a slot.
struct Description {
    text: String,
    slots: std::vec::IntoIter<(usize, usize)>,
    start: usize,
    result: Vec<u16>,
}

fn description<T>(
    mut caller: Caller<'_, T>,
    input: GuestArray,
    style: i32,
    handle: Option<Handle>,
    cursor: Option<Handle>,
) -> Result<(GuestArray, i32, Option<Handle>)> {
    let mut state = if let Some(ref cursor) = cursor {
        let mut state = crate::runtime_cli::archive::host_ref::<Mutex<Option<Description>>, _>(
            &caller,
            cursor,
            "invalid description cursor",
        )?
        .lock_unpoisoned()
        .take()
        .context("completed description")?;
        state.result.extend(units(&mut caller, &input)?);
        state
    } else {
        let layout = match handle {
            Some(h) => get(&caller, &h)?.pattern.clone(),
            None => Compiled::fixed(style)?,
        };
        let mut inserts = Vec::new();
        let text = layout.describe(&mut inserts);
        if inserts.is_empty() {
            return Ok((
                char_array(&mut caller, &input, text.encode_utf16())?,
                -1,
                None,
            ));
        }
        Description {
            text,
            slots: inserts.into_iter(),
            start: 0,
            result: Vec::new(),
        }
    };
    if let Some((end, slot)) = state.slots.next() {
        state
            .result
            .extend(state.text[state.start..end].encode_utf16());
        state.start = end;
        let cursor = match cursor {
            Some(cursor) => {
                *crate::runtime_cli::archive::host_ref::<Mutex<Option<Description>>, _>(
                    &caller,
                    &cursor,
                    "invalid description cursor",
                )?
                .lock_unpoisoned() = Some(state);
                cursor
            }
            None => ExternRef::new(&mut caller, Mutex::new(Some(state)))?,
        };
        Ok((input, slot as i32, Some(cursor)))
    } else {
        state
            .result
            .extend(state.text[state.start..].encode_utf16());
        Ok((
            char_array(&mut caller, &input, state.result.into_iter())?,
            -1,
            None,
        ))
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ZonedLocalized.name(),
        |mut caller: Caller<'_, T>, locale: Object, release: i32, style: i32| {
            let location = locale::decimal_symbols_locale(&mut caller, &locale, release)?.0;
            wasmtime::ensure!((0..24).contains(&style), "invalid localized style");
            ExternRef::new(&mut caller, localized(release, &location, style as usize))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedLocalizedPattern.name(),
        |mut caller: Caller<'_, T>,
         template: GuestArray,
         locale: Object,
         release: i32,
         style: i32| {
            let location = locale::decimal_symbols_locale(&mut caller, &locale, release)?.0;
            let pattern = date_format::symbols(release, &location)
                .localized_pattern(style)
                .context("invalid localized style")?;
            char_array(&mut caller, &template, pattern.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderNew.name(),
        |mut caller: Caller<'_, T>| ExternRef::new(&mut caller, Mutex::new(Pattern::default())),
    )?;
    linker.func_wrap(MODULE, Import::ZonedDescription.name(), description::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::ZonedResolverFields.name(),
        |mut caller: Caller<'_, T>,
         style: i32,
         handle: Option<Handle>,
         locale: Object,
         release: i32,
         mask: i64| {
            let (compiled, localized) = match handle {
                Some(h) => {
                    let p = get(&caller, &h)?;
                    (p.pattern.clone(), p.localized)
                }
                None => (Compiled::fixed(style)?, None),
            };
            let mut layout = (*compiled).clone();
            layout.resolver_mask = (mask != -1).then_some(mask);
            let mut names =
                locale::pattern_names(&mut caller, &locale, release, layout.has_week_fields())?;
            if layout.iso_week {
                names.week = unjw::wasm::archive_runtime::chrono::week::Rule::new(1, 4).unwrap();
            }
            ExternRef::new(
                &mut caller,
                Program {
                    pattern: Compiled::Other(Arc::new(layout)),
                    localized,
                    names,
                    release,
                },
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedParsePosition.name(),
        |mut caller: Caller<'_, T>,
         input: GuestArray,
         style: i32,
         handle: Option<Handle>,
         resolver: i32,
         zone: Option<GuestArray>,
         release: i32,
         locale: Object,
         start: i32,
         raw: i32,
         cursor: Option<Handle>,
         day: i64| {
            let units = units(&mut caller, &input)?;
            let zone = text(&mut caller, zone)?;
            let calendar = resolver & (pattern::CALENDAR | pattern::APPLICATION);
            let resolver =
                abi::Resolver::from_ordinal(resolver & !(pattern::CALENDAR | pattern::APPLICATION))
                    .context("invalid resolver style")?;
            let Some(tail) = units.get(start as usize..) else {
                return Ok((None, None, i32::MIN, -1));
            };
            let layout = match handle {
                Some(h) => get(&caller, &h)?.pattern.clone(),
                None => Compiled::fixed(style)?,
            };
            let mut names =
                locale::pattern_names(&mut caller, &locale, release, layout.has_week_fields())?;
            if layout.iso_week {
                names.week = unjw::wasm::archive_runtime::chrono::week::Rule::new(1, 4).unwrap();
            }
            let result = if layout.has_guest_dates() {
                let mut state = match cursor {
                    Some(cursor) => resume_date(&caller, &cursor, day)?,
                    None => pattern::ProviderParse::new(tail.to_vec(), zone, calendar, resolver),
                };
                match state.positioned(&layout, &names, release, raw != 0) {
                    Ok(None) => {
                        let slot = pattern::REQUEST_DATE - state.request();
                        let cursor = ExternRef::new(&mut caller, Mutex::new(Some(state)))?;
                        return Ok((Some(cursor), None, 0, slot));
                    }
                    done => done.map(Option::unwrap),
                }
            } else {
                layout.positional(
                    tail,
                    &names,
                    release,
                    calendar,
                    resolver,
                    zone.as_deref(),
                    raw != 0,
                )
            };
            match result {
                Ok((parsed, end)) => {
                    let zone = parsed
                        .zone_id()
                        .map(|id| char_array(&mut caller, &input, id.encode_utf16()))
                        .transpose()?;
                    Ok((
                        Some(ExternRef::new(&mut caller, parsed)?),
                        zone,
                        start + end as i32,
                        -1,
                    ))
                }
                Err(error) => Ok((None, None, !(start + error.index as i32), -1)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderDirective.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         operation: i32,
         field: i32,
         a: i32,
         b: i32,
         value: i64,
         first: Option<GuestArray>,
         second: Option<GuestArray>,
         template: GuestArray| {
            let first = text(&mut caller, first)?.unwrap_or_default();
            let second = text(&mut caller, second)?.unwrap_or_default();
            let result = builder(&caller, &handle)?
                .lock_unpoisoned()
                .directive(operation, field, a, b, value, first, second);
            match result {
                Ok(pattern::DirectiveStatus::Appended) => Ok((None, 0)),
                Ok(pattern::DirectiveStatus::ReducedRangeOverflow) => Ok((None, 1)),
                Err(message) => Ok((Some(char_array(&mut caller, &template, message.encode_utf16())?), 0)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedSkeleton.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, locale: Object, release: i32| {
            let name = String::from_utf16_lossy(&units(&mut caller, &input)?);
            let names = locale::pattern_names(&mut caller, &locale, release, false)?;
            let (value, error) = match pattern::localized_skeleton(&name, names.locale_tag) {
                Ok(value) => (value, 0),
                Err(error) if pattern::validate_skeleton(&name).is_err() => (error, 1),
                Err(error) => (error, 2),
            };
            Ok((
                char_array(&mut caller, &input, value.encode_utf16())?,
                error,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderOptional.name(),
        |caller: Caller<'_, T>, handle: Handle, start: i32| -> Result<i32> {
            let mut pattern = builder(&caller, &handle)?.lock_unpoisoned();
            if start != 0 {
                pattern.optional_start();
                Ok(1)
            } else {
                Ok(i32::from(pattern.optional_end()))
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderCase.name(),
        |caller: Caller<'_, T>, handle: Handle, insensitive: i32| -> Result<()> {
            builder(&caller, &handle)?
                .lock_unpoisoned()
                .case_insensitive(insensitive != 0);
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderAppend.name(),
        |mut caller: Caller<'_, T>, handle: Handle, text: GuestArray, pattern: i32| {
            let input = units(&mut caller, &text)?;
            let result = {
                let mut builder = builder(&caller, &handle)?.lock_unpoisoned();
                if pattern != 0 {
                    builder.append_for(&input, pattern)
                } else {
                    builder.append_literal(input);
                    Ok(())
                }
            };
            match result {
                Ok(()) => Ok(None),
                Err(message) => Ok(Some(char_array(
                    &mut caller,
                    &text,
                    message.encode_utf16(),
                )?)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderCompose.name(),
        |caller: Caller<'_, T>, handle: Handle, child: Option<Handle>, style: i32, grouped: i32| -> Result<()> {
            let child = child
                .as_ref()
                .map(|handle| get(&caller, handle))
                .transpose()?;
            builder(&caller, &handle)?
                .lock_unpoisoned()
                .append_formatter(child.map(|child| &*child.pattern), style, grouped != 0);
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedLookupNew.name(),
        |mut caller: Caller<'_, T>| ExternRef::new(&mut caller, TextEntries::default()),
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedLookupPut.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         missing: i32,
         key: i64,
         text: Option<GuestArray>|
         -> Result<()> {
            let key = (missing == 0).then_some(key);
            let label = text.map(|v| units(&mut caller, &v)).transpose()?;
            entries(&caller, &handle)?
                .lock_unpoisoned()
                .push((key, label));
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderLookup.name(),
        |caller: Caller<'_, T>, handle: Handle, field: i32, lookup: Handle| -> Result<i32> {
            let values = std::mem::take(&mut *entries(&caller, &lookup)?.lock_unpoisoned());
            let mut builder = builder(&caller, &handle)?.lock_unpoisoned();
            let selector = selector(&builder, field)?;
            let success = builder.append_lookup(selector, values);
            Ok(i32::from(success))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderNumber.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         field: i32,
         operation: i32,
         min: i32,
         max: i32,
         release: i32,
         template: GuestArray| {
            let result = {
                let mut builder = builder(&caller, &handle)?.lock_unpoisoned();
                let field = selector(&builder, field)?;
                match operation {
                    0 => builder.append_value(field, None),
                    1 => builder.append_value(field, Some(min)),
                    abi::QUARTER_TEXT => builder.append_quarter_text(min),
                    4 => match field {
                        pattern::Selector::Standard(field) => builder.append_text(field, min),
                        _ => builder.append_value(field, None),
                    },
                    2 | 3 => match field {
                        pattern::Selector::Standard(field) => {
                            builder.append_fraction(field, min, max, operation == 3, release)
                        }
                        _ => wasmtime::bail!("missing custom field range"),
                    },
                    op if op >= abi::SIGNED_VALUE => {
                        builder.append_signed(field, min, max, op - abi::SIGNED_VALUE)
                    }
                    _ => unreachable!("invalid date-time formatter numeric operation"),
                }
            };
            match result {
                Ok(()) => Ok(None),
                Err(message) => Ok(Some(char_array(
                    &mut caller,
                    &template,
                    message.encode_utf16(),
                )?)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderCustomFraction.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         min: i32,
         max: i32,
         point: i32,
         low: i64,
         high: i64,
         template: GuestArray| {
            let result = {
                let mut builder = builder(&caller, &handle)?.lock_unpoisoned();
                let selector = builder.next_custom();
                builder.append_fraction_range(selector, min, max, point != 0, (low, high))
            };
            match result {
                Ok(()) => Ok(None),
                Err(message) => Ok(Some(char_array(
                    &mut caller,
                    &template,
                    message.encode_utf16(),
                )?)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderInstant.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         explicit: i32,
         precision: i32,
         template: GuestArray|
         -> Result<Option<GuestArray>> {
            if explicit != 0 && !(-1..=9).contains(&precision) {
                let error = format!(
                    "The fractional digits must be from -1 to 9 inclusive but was {precision}"
                );
                return Ok(Some(char_array(
                    &mut caller,
                    &template,
                    error.encode_utf16(),
                )?));
            }
            builder(&caller, &handle)?
                .lock_unpoisoned()
                .append_instant(if explicit == 0 { -2 } else { precision });
            Ok(None)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedParsedInfo.name(),
        |caller: Caller<'_, T>, handle: Handle, query: i32| -> Result<i32> {
            let result = parsed(&caller, &handle)?;
            Ok(match query {
                0 => result.excess_days,
                2 => result.parsed_chronology.unwrap_or(-1),
                _ => i32::from(result.leap_second),
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderOffset.name(),
        |caller: Caller<'_, T>, handle: Handle| -> Result<()> {
            builder(&caller, &handle)?
                .lock_unpoisoned()
                .append_offset_id();
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderFinish.name(),
        |mut caller: Caller<'_, T>, handle: Handle, locale: Object, release: i32| {
            let mut pattern = {
                let mut active = builder(&caller, &handle)?.lock_unpoisoned();
                active.close_optionals();
                active.clone()
            };
            let names =
                locale::pattern_names(&mut caller, &locale, release, pattern.has_week_fields())?;
            if pattern.has_styles() {
                let location=locale::decimal_symbols_locale(&mut caller, &locale, release)?.0;
                pattern.bind_styles(date_format::symbols(release,&location).time_styles.as_slice(),names.locale_tag);
            }
            ExternRef::new(
                &mut caller,
                Program {
                    localized: None,
                    pattern: Compiled::Other(Arc::new(pattern)),
                    names,
                    release,
                },
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedPatternPreset.name(),
        |mut caller: Caller<'_, T>, id: i32, locale: Object, release: i32| {
            let compiled = if id < 0 {
                let style = !id;
                Compiled::fixed(style)?
            } else {
                Compiled::Preset(pattern::Preset::get(id).context("invalid date-time preset")?)
            };
            let locale = locale::decimal_symbols_locale(&mut caller, &locale, release)?.0;
            let names = date_format::symbols(release, &locale).time_names();
            ExternRef::new(
                &mut caller,
                Program {
                    localized: None,
                    pattern: compiled,
                    names,
                    release,
                },
            )
        },
    )?;
    // Keys are the complete instruction stream. Locale data and guest
    // handles stay in the individual formatter, never in this bounded cache.
    let layouts = Mutex::new(HashMap::<[i64; 3], Arc<pattern::Layout>>::new());
    linker.func_wrap(
        MODULE,
        Import::ZonedPatternLayout.name(),
        move |mut caller: Caller<'_, T>, a: i64, b: i64, c: i64, locale: Object, release: i32| {
            let key = [a, b, c];
            let layout = {
                let mut cache = layouts.lock_unpoisoned();
                if let Some(layout) = cache.get(&key) {
                    layout.clone()
                } else {
                    let layout =
                        Arc::new(pattern::Layout::decode(key).context("invalid date-time layout")?);
                    if cache.len() < 64 {
                        cache.insert(key, layout.clone());
                    }
                    layout
                }
            };
            let locale = locale::decimal_symbols_locale(&mut caller, &locale, release)?.0;
            let names = date_format::symbols(release, &locale).time_names();
            ExternRef::new(
                &mut caller,
                Program {
                    localized: None,
                    pattern: Compiled::Layout(layout),
                    names,
                    release,
                },
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedPatternCompile.name(),
        |mut caller: Caller<'_, T>, template: GuestArray, locale: Object, release: i32| {
            let input = units(&mut caller, &template)?;
            match Pattern::compile_for(&input, release) {
                Ok(pattern) => {
                    let names = locale::pattern_names(
                        &mut caller,
                        &locale,
                        release,
                        pattern.has_week_fields(),
                    )?;
                    Ok((
                        Some(ExternRef::new(
                            &mut caller,
                            Program {
                                localized: None,
                                pattern: Compiled::Other(Arc::new(pattern)),
                                names,
                                release,
                            },
                        )?),
                        None,
                    ))
                }
                Err(message) => Ok((
                    None,
                    Some(char_array(&mut caller, &template, message.encode_utf16())?),
                )),
            }
        },
    )?;
    linker.func_wrap(MODULE, Import::ZonedResumeParse.name(), resume_parse::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::ZonedPatternDecimal.name(),
        |mut caller: Caller<'_, T>,
         handle: Option<Handle>,
         style: i32,
         locale: Object,
         release: i32,
         zero: i32,
         positive: i32,
         negative: i32,
         point: i32|
         -> Result<Handle> {
            let (pattern, localized) = if let Some(handle) = handle {
                let previous = get(&caller, &handle)?;
                (previous.pattern.clone(), previous.localized)
            } else {
                (Compiled::fixed(style)?, None)
            };
            let mut names =
                locale::pattern_names(&mut caller, &locale, release, pattern.has_week_fields())?;
            if pattern.iso_week {
                names.week = unjw::wasm::archive_runtime::chrono::week::Rule::new(1, 4).unwrap();
            }
            // The preset and layout fast paths only understand ASCII.
            let mut pattern = (*pattern).clone();
            pattern.decimal = Some([zero, positive, negative, point].map(|v| v as u16));
            ExternRef::new(
                &mut caller,
                Program {
                    localized,
                    pattern: Compiled::Other(Arc::new(pattern)),
                    names,
                    release,
                },
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedPatternLocale.name(),
        |mut caller: Caller<'_, T>,
         handle: Option<Handle>,
         locale: Object|
         -> Result<Option<Handle>> {
            // ISO constants have no compiled pattern and keep their fixed syntax.
            let Some(handle) = handle else {
                return Ok(None);
            };
            let previous = get(&caller, &handle)?;
            let release = previous.release;
            let program = if let Some(style) = previous.localized {
                let decimal = previous.pattern.decimal;
                let resolver_mask=previous.pattern.resolver_mask;
                let location = locale::decimal_symbols_locale(&mut caller, &locale, release)?.0;
                let mut program = localized(release, &location, style);
                if let Compiled::Other(pattern) = &mut program.pattern {
                    Arc::make_mut(pattern).decimal = decimal;
                    Arc::make_mut(pattern).resolver_mask = resolver_mask;
                }
                program
            } else {
                let mut pattern = previous.pattern.clone();
                let mut names = locale::pattern_names(
                    &mut caller,
                    &locale,
                    release,
                    pattern.has_week_fields(),
                )?;
                if pattern.has_styles() && let Compiled::Other(layout)=&mut pattern {
                    let location=locale::decimal_symbols_locale(&mut caller, &locale, release)?.0;
                    Arc::make_mut(layout).bind_styles(date_format::symbols(release,&location).time_styles.as_slice(),names.locale_tag);
                }
                if pattern.iso_week {
                    names.week =
                        unjw::wasm::archive_runtime::chrono::week::Rule::new(1, 4).unwrap();
                }
                Program {
                    localized: None,
                    pattern,
                    names,
                    release,
                }
            };
            Ok(Some(ExternRef::new(&mut caller, program)?))
        },
    )?;
    // Existing archives omit the optional source parse result.
    linker.func_wrap(MODULE, Import::ZonedPatternFormatFrom.name(), render::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::ZonedStartFieldsFrom.name(),
        start_fields::<T>,
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedBuilderEdit.name(),
        |mut caller: Caller<'_, T>, template: GuestArray, state: Handle| {
            let state = crate::runtime_cli::archive::host_ref::<FieldRender, _>(
                &caller, &state, "invalid field render cursor",
            )?;
            let (rewind, units) = state.cursor.lock_unpoisoned().builder_edit();
            let chars = if units.is_empty() {
                None
            } else {
                Some(char_array(&mut caller, &template, units)?)
            };
            Ok((chars, rewind as i32))
        },
    )?;
    linker.func_wrap(MODULE, Import::ZonedStepFields.name(), step_fields::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::ZonedCustomValue.name(),
        |caller: Caller<'_, T>, handle: Handle, slot: i32| -> Result<(i64, i32)> {
            Ok(parsed(&caller, &handle)?
                .custom_value(slot as usize)
                .map_or((0, -1), |(n, start)| (n, start as i32)))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedTemporalAttach.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         day: i64,
         time: i64,
         region: Option<GuestArray>,
         release: i32|
         -> Result<Option<Handle>> {
            let region = text(&mut caller, region)?;
            parsed(&caller, &handle)?
                .with_resolved_fields(day, time, region.as_deref(), release)
                .map(|result| ExternRef::new(&mut caller, result))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedParsedFields.name(),
        |mut caller: Caller<'_, T>, template: GuestArray, handle: Handle| {
            let fields = parsed(&caller, &handle)?.diagnostic_fields();
            char_array(&mut caller, &template, fields.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedRemainingFields.name(),
        |mut caller: Caller<'_, T>, handle: Handle, values: GuestArray| -> Result<()> {
            const END: usize = Field::NAMES.len() * 2;
            let mut raw = [0i64; END + 10];
            let parsed = parsed(&caller, &handle)?;
            for &(field, value) in parsed.remaining_fields() {
                let index = field as usize * 2;
                // 0 absent, 1 literal, 2 requires the provider's reduced-year base.
                raw[index] = if parsed.reduced_year(field) { 2 } else { 1 };
                raw[index + 1] = value;
            }
            if let Some(weeks) = parsed.provider_weeks() {
                for (pair, (n, reduced)) in raw[END..].chunks_exact_mut(2).zip(weeks) {
                    if let Some(n) = n {
                        pair[0] = if reduced { 2 } else { 1 };
                        pair[1] = n;
                    }
                }
            }
            let len = if values.len(&caller)? as usize >= raw.len() {
                raw.len()
            } else {
                END
            };
            values.copy_i64_range_from_slice(&mut caller, 0, &raw[..len])?;
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedResolveChanges.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         values: GuestArray,
         mode: i32,
         release: i32|
         -> Result<Option<Handle>> {
            const END: usize = Field::NAMES.len() * 2;
            let mut raw = [0i64; END + 10];
            let len = if values.len(&caller)? as usize >= raw.len() {
                raw.len()
            } else {
                END
            };
            let raw = &mut raw[..len];
            values.copy_i64_range_to_slice(&mut caller, 0, raw)?;
            let mode = abi::Resolver::from_ordinal(mode).context("invalid resolver style")?;
            parsed(&caller, &handle)?
                .resolve_changes(raw, release, mode)
                .ok()
                .map(|v| ExternRef::new(&mut caller, v))
                .transpose()
        },
    )?;
    linker.func_wrap(MODULE, Import::ZonedPatternParse.name(), parse::<T>)?;
    linker.func_wrap(MODULE, Import::ZonedTemporalParse.name(), temporal::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::ZonedTemporalParts.name(),
        |caller: Caller<'_, T>, value: Handle| Ok(parsed(&caller, &value)?.render_parts()),
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZonedTemporalFieldValue.name(),
        |caller: Caller<'_, T>, value: Handle, field: i32, release: i32| {
            let value = parsed_field(&caller, &value, field, release)?;
            Ok((value.unwrap_or_default(), i32::from(value.is_some())))
        },
    )?;
    Ok(())
}

fn selector(pattern: &Pattern, index: i32) -> Result<pattern::Selector> {
    if index == -1 {
        return Ok(pattern.next_custom());
    }
    Ok(Field::at(index)
        .context("invalid ChronoField index")?
        .into())
}

fn parsed<'a, T>(caller: &'a Caller<'_, T>, value: &Handle) -> Result<&'a pattern::Resolved> {
    crate::runtime_cli::archive::host_ref::<pattern::Resolved, _>(caller, &value, "invalid date-time parse result")
}

fn parsed_field<T>(
    caller: &Caller<'_, T>,
    value: &Handle,
    field: i32,
    release: i32,
) -> Result<Option<i64>> {
    let value = parsed(caller, value)?;
    if field == pattern::ISO_WEEK_KEY {
        return Ok(value.parsed_iso_week().map(|(_, week)| week));
    }
    if field == pattern::ISO_WEEK_YEAR_KEY {
        return Ok(value.parsed_iso_week().map(|(year, _)| year));
    }
    if field == pattern::QUARTER_KEY {
        return Ok(value.parsed_quarter());
    }
    if field < 0 {
        return Ok(value.week_value(field));
    }
    let field = Field::at(field).context("invalid ChronoField index")?;
    Ok(value.get(field, release))
}

fn builder<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a Mutex<Pattern>> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid date-time formatter builder")
}

fn get<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a Program> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid date-time formatter pattern")
}

fn text<T>(caller: &mut Caller<'_, T>, array: Option<GuestArray>) -> Result<Option<String>> {
    array
        .map(|value| units(caller, &value).map(|units| String::from_utf16_lossy(&units)))
        .transpose()
}

fn start_fields<T>(
    mut caller: Caller<'_, T>,
    seconds: i64,
    nanos: i32,
    offset: i32,
    region: Option<GuestArray>,
    available: i32,
    source: Option<Handle>,
) -> Result<Handle> {
    // Only the callback path needs a snapshot across guest calls.
    let parsed = source.as_ref().map(|s| parsed(&caller, s)).transpose()?;
    let state = FieldRender {
        error: parsed.and_then(|v| v.override_error(available)),
        remaining: parsed.map_or_else(pattern::Remaining::default, |v| v.render_fields().clone()),
        value: abi::DateTime {
            seconds,
            nanos,
            offset,
        },
        region: text(&mut caller, region)?,
        available,
        cursor: Mutex::default(),
    };
    Ok(ExternRef::new(&mut caller, state)?)
}

struct FieldRender {
    error: Option<String>,
    remaining: pattern::Remaining,
    value: abi::DateTime,
    region: Option<String>,
    available: i32,
    cursor: Mutex<pattern::RenderCursor>,
}

// First call has no reply (-1). Later calls supply a missing (0) or
// present (1) field. Keep all long values available, including MIN_VALUE.
fn step_fields<T>(
    mut caller: Caller<'_, T>,
    output: GuestArray,
    program: Handle,
    state: Handle,
    present: i32,
    number: i64,
) -> Result<(Option<GuestArray>, Option<GuestArray>, i32, i32)> {
    let state = crate::runtime_cli::archive::host_ref::<FieldRender, _>(&caller, &state, "invalid field render cursor")?;
    let program = get(&caller, &program)?;
    let step = if let Some(message) = &state.error {
        pattern::RenderStep::Error(message.clone(), false)
    } else {
        program.for_calendar(state.available).advance(
            &mut state.cursor.lock_unpoisoned(),
            state.value,
            state.available | (present.max(0) & pattern::TEXT_REPLY),
            &state.remaining,
            state.region.as_deref(),
            &program.names,
            program.release,
            (present >= 0).then_some((present != 0).then_some(number)),
        )
    };
    use pattern::RenderStep;
    let (units, status) = match step {
        RenderStep::Field(slot, optional) => {
            return Ok((None, None, slot as i32, if optional { 5 } else { 4 }));
        }
        RenderStep::BaseDate(slot) => return Ok((None, None, slot as i32, pattern::RENDER_DATE)),
        RenderStep::CalendarField {
            field,
            optional,
            reduced,
            text,
        } => {
            // Non-negative slots index the formatter's application fields.
            return Ok((
                None,
                None,
                !(field as i32),
                4 + i32::from(optional) + 2 * i32::from(reduced) + 8 * i32::from(text),
            ));
        }
        RenderStep::Quarter(optional) => {
            return Ok((None, None, pattern::QUARTER_KEY, 16 + i32::from(optional)));
        }
        RenderStep::Week(field, optional, reduced) => {
            return Ok((
                None,
                None,
                field as i32,
                16 + i32::from(optional) + 2 * i32::from(reduced),
            ));
        }
        RenderStep::CalendarLabels => return Ok((None, None, 0, 8)),
        RenderStep::Done(text) => (text, 0),
        RenderStep::Error(message, missing) => {
            // Only failures need the Java field's potentially observable toString().
            if let Some((before, after)) = message.split_once("TemporalField") {
                return Ok((
                    Some(char_array(&mut caller, &output, before.encode_utf16())?),
                    Some(char_array(&mut caller, &output, after.encode_utf16())?),
                    0,
                    pattern::FIELD_NAME_FAILURE,
                ));
            }
            render_error(message, missing)
        }
    };
    Ok((
        Some(char_array(&mut caller, &output, units)?),
        None,
        0,
        status,
    ))
}

fn render_error(message: String, missing: bool) -> (Vec<u16>, i32) {
    let status = match message.as_str() {
        pattern::ZONE_QUERY_ERROR | pattern::CHRONO_QUERY_ERROR => pattern::QUERY_FAILURE,
        pattern::OFFSET_OVERFLOW => pattern::FORMAT_OVERFLOW,
        _ if missing => 2,
        _ => 1,
    };
    (message.encode_utf16().collect(), status)
}

fn render<T>(
    mut caller: Caller<'_, T>,
    output: GuestArray,
    style: i32,
    program: Option<Handle>,
    seconds: i64,
    nanos: i32,
    offset: i32,
    region: Option<GuestArray>,
    available: i32,
    source: Option<Handle>,
) -> Result<(GuestArray, i32)> {
    let value = abi::DateTime {
        seconds,
        nanos,
        offset,
    };
    let region = text(&mut caller, region)?;
    let parsed = source.as_ref().map(|s| parsed(&caller, s)).transpose()?;
    let empty = pattern::Remaining::default();
    let remaining = parsed.map_or(&empty, pattern::Resolved::render_fields);
    let result = if let Some(message) = parsed.and_then(|v| v.override_error(available)) {
        Err((message, false))
    } else if let Some(program) = program {
        let program = get(&caller, &program)?;
        if remaining.is_empty()
            && let Some(text) = program.pattern.fast_format(value, available)
        {
            Ok(text)
        } else {
            program.for_calendar(available).format_fields(
                value,
                available,
                remaining,
                region.as_deref(),
                &program.names,
                program.release,
            )
        }
    } else if style == abi::ISO_WEEK_DATE
        && available & pattern::APPLICATION != 0
        && parsed.is_some()
    {
        Err(("Unsupported field: WeekBasedYear".into(), true))
    } else if let Some(label) = parsed.and_then(|p| p.missing_date_field(style)) {
        Err((format!("Unsupported field: {label}"), true))
    } else {
        value
            .format_temporal(style, region.as_deref(), available)
            .map(|text| text.encode_utf16().collect())
    };
    let (text, status) = match result {
        Ok(text) => (text, 0),
        Err((text, unsupported)) => render_error(text, unsupported),
    };
    Ok((char_array(&mut caller, &output, text)?, status))
}

fn resume_date<T>(
    caller: &Caller<'_, T>,
    cursor: &Handle,
    day: i64,
) -> Result<pattern::ProviderParse> {
    let mut state = crate::runtime_cli::archive::host_ref::<
        Mutex<Option<pattern::ProviderParse>>,
        _,
    >(caller, cursor, "invalid reduced date cursor")?
    .lock_unpoisoned()
    .take()
    .context("completed reduced date cursor")?;
    state.supply_day(day);
    Ok(state)
}

fn parse<T>(
    mut caller: Caller<'_, T>,
    input: GuestArray,
    style: i32,
    program: Option<Handle>,
    resolver: i32,
    zone: Option<GuestArray>,
    release: i32,
    cursor: Option<Handle>,
    day: i64,
) -> Result<(
    i64,
    i32,
    i32,
    i32,
    Option<GuestArray>,
    Option<GuestArray>,
    Option<GuestArray>,
    Option<Handle>,
)> {
    let value = units(&mut caller, &input)?;
    let calendar = resolver & pattern::CALENDAR;
    let resolver = abi::Resolver::from_ordinal(resolver & !pattern::CALENDAR)
        .context("invalid ResolverStyle ordinal")?;
    let zone = text(&mut caller, zone)?;
    let result = if let Some(program) = program {
        let program = get(&caller, &program)?;
        if program.pattern.has_guest_dates() {
            let mut state = match cursor {
                Some(cursor) => resume_date(&caller, &cursor, day)?,
                None => pattern::ProviderParse::new(value.clone(), zone, calendar, resolver),
            };
            let step = state.zoned(&program.for_calendar(calendar), &program.names, release);
            match step {
                Ok(None) => {
                    let slot = pattern::REQUEST_DATE - state.request();
                    let cursor = ExternRef::new(&mut caller, Mutex::new(Some(state)))?;
                    return Ok((0, 0, 0, slot, None, None, None, Some(cursor)));
                }
                done => done.map(Option::unwrap),
            }
        } else {
            program.for_calendar(calendar).parse(
                &value,
                &program.names,
                zone.as_deref(),
                release,
                resolver,
                calendar,
            )
        }
    } else {
        abi::parse_with_resolver(&value, style, release, resolver, calendar)
    };
    let (seconds, nanos, offset, index, region, message, cause) =
        super::parsed(&mut caller, &input, &value, result)?;
    Ok((seconds, nanos, offset, index, region, message, cause, None))
}

type TemporalResult = (
    Option<Handle>,
    Option<GuestArray>,
    i32,
    Option<GuestArray>,
    Option<GuestArray>,
);

fn temporal<T>(
    mut caller: Caller<'_, T>,
    input: GuestArray,
    style: i32,
    program: Option<Handle>,
    resolver: i32,
    zone: Option<GuestArray>,
    release: i32,
) -> Result<TemporalResult> {
    let value = units(&mut caller, &input)?;
    let calendar = resolver & (pattern::CALENDAR | pattern::APPLICATION);
    let resolver =
        abi::Resolver::from_ordinal(resolver & !(pattern::CALENDAR | pattern::APPLICATION))
            .context("invalid ResolverStyle ordinal")?;
    let zone = text(&mut caller, zone)?;
    let result = if let Some(program) = program {
        let program = get(&caller, &program)?;
        if calendar == pattern::APPLICATION || program.pattern.has_guest_dates() {
            let mut state = pattern::ProviderParse::new(value, zone, calendar, resolver);
            let result = state.advance(
                &program.for_calendar(calendar),
                &program.names,
                release,
                None,
            );
            return match result {
                Ok(None) => {
                    let request = state.request();
                    let handle = ExternRef::new(&mut caller, Mutex::new(Some(state)))?;
                    Ok((Some(handle), None, request, None, None))
                }
                done => finish_parse(caller, input, state.text(), done.map(Option::unwrap)),
            };
        }
        if calendar == 0
            && zone.is_none()
            && let Some(local) = program.pattern.fast_parse(&value, resolver)
        {
            Ok(local)
        } else {
            program.for_calendar(calendar).parse_temporal(
                &value,
                &program.names,
                zone.as_deref(),
                false,
                release,
                resolver,
                calendar,
            )
        }
    } else {
        abi::parse_temporal(&value, style, release, zone.as_deref(), resolver, calendar)
    };
    finish_parse(caller, input, &value, result)
}

// The same handle carries the cursor and UTF-16 input across callbacks.
// Take the state out before touching the guest and release it on completion.
fn resume_parse<T>(
    caller: Caller<'_, T>,
    input: GuestArray,
    format: Handle,
    handle: Handle,
    labels: i32,
    day: i64,
) -> Result<TemporalResult> {
    let slot = crate::runtime_cli::archive::host_ref::<Mutex<Option<pattern::ProviderParse>>, _>(
        &caller,
        &handle,
        "invalid date-time parse cursor",
    )?;
    let mut state = slot
        .lock_unpoisoned()
        .take()
        .context("completed date-time parse cursor")?;
    let program = get(&caller, &format)?;
    let supplied_labels = (state.request() == pattern::REQUEST_LABELS).then_some(labels);
    state.supply_day(day);
    let layout = program.for_calendar(state.calendar());
    match state.advance(&layout, &program.names, program.release, supplied_labels) {
        Ok(None) => {
            let request = state.request();
            *slot.lock_unpoisoned() = Some(state);
            Ok((Some(handle), None, request, None, None))
        }
        done => finish_parse(caller, input, state.text(), done.map(Option::unwrap)),
    }
}

fn finish_parse<T>(
    mut caller: Caller<'_, T>,
    input: GuestArray,
    value: &[u16],
    result: std::result::Result<pattern::Resolved, abi::ParseError>,
) -> Result<TemporalResult> {
    Ok(match result {
        Ok(value) => {
            let zone = value
                .zone_id()
                .map(|name| char_array(&mut caller, &input, name.encode_utf16()))
                .transpose()?;
            let status = if value.provider_weeks().is_some() {
                pattern::PROVIDER_WEEKS
            } else {
                -1
            };
            let result = ExternRef::new(&mut caller, value)?;
            (Some(result), zone, status, None, None)
        }
        Err(error) => {
            let message = char_array(&mut caller, &input, error.message(value))?;
            let cause = error
                .cause
                .map(|cause| char_array(&mut caller, &input, cause.encode_utf16()))
                .transpose()?;
            let status = if error.arithmetic {
                pattern::ARITHMETIC_ERROR
            } else {
                error.index as i32
            };
            (None, None, status, Some(message), cause)
        }
    })
}
