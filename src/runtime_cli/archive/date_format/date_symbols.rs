//! Copy the selected locale’s legacy date symbols into the guest object.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use unjw::wasm::archive_runtime::{Import, MODULE, zoned_date_time as abi};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, Linker, Result, Val, error::Context};

use super::{char_array, locale, symbols};
use crate::runtime_cli::archive::{
    http::{GuestArray, units},
    object::{Payload, PayloadAllocator},
};

use crate::runtime_cli::archive::Object;

pub(super) type Labels = Vec<Option<Vec<u16>>>;

pub(super) struct Custom {
    pub(super) labels: [Labels; 6],
    pub(super) zones: Vec<Vec<String>>,
}

fn strings<T>(c: &mut Caller<'_, T>, row: Val) -> Result<Labels> {
    let Some(row) = row.anyref().flatten() else {
        return Ok(vec![]);
    };
    let row = row
        .rooted_array(&mut *c)?
        .context("invalid date symbol array")?;
    let count = row.len(&*c)?;
    let mut labels = Vec::with_capacity(count as usize);
    for i in 0..count {
        let text = row.get(&mut *c, i)?;
        labels.push(if text.anyref().flatten().is_some() {
            Some(locale::read_string(c, text)?)
        } else {
            None
        });
    }
    Ok(labels)
}

fn translate(pattern: &[u16], local: &[u16], apply: bool) -> std::result::Result<Vec<u16>, String> {
    let canonical: Vec<_> = "GyMdkHmsSEDFwWahKzZYuXL".encode_utf16().collect();
    let (from, to) = if apply {
        (local, canonical.as_slice())
    } else {
        (canonical.as_slice(), local)
    };
    let mut quoted = false;
    let mut result = Vec::with_capacity(pattern.len());
    for &unit in pattern {
        if unit == 39 {
            quoted = !quoted;
        }
        if !quoted && matches!(unit,65..=90|97..=122) {
            let Some(index) = from.iter().position(|&u| u == unit) else {
                return Err(format!(
                    "Illegal pattern character '{}'",
                    char::from(unit as u8)
                ));
            };
            result.push(to.get(index).copied().unwrap_or(unit));
        } else {
            result.push(unit);
        }
    }
    if quoted {
        return Err("Unfinished quote".into());
    }
    Ok(result)
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    use super::Handle;
    linker.func_wrap(
        MODULE,
        Import::DateTranslate.name(),
        |mut caller: Caller<'_, T>,
         pattern: GuestArray,
         local: GuestArray,
         apply: i32|
         -> Result<(GuestArray, i32)> {
            let (result, status) = match translate(
                &units(&mut caller, &pattern)?,
                &units(&mut caller, &local)?,
                apply != 0,
            ) {
                Ok(out) => (out, 0),
                Err(msg) => (msg.encode_utf16().collect(), 1),
            };
            Ok((char_array(&mut caller, &pattern, result)?, status))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DateSymbolsApply.name(),
        |mut caller: Caller<'_, T>, handle: Handle, symbols: Object| -> Result<Handle> {
            let mut program = super::program(&caller, &handle)?.clone();
            let mut custom = Custom {
                labels: Default::default(),
                zones: vec![],
            };
            for (i, names) in custom.labels.iter_mut().enumerate() {
                let row = symbols.payload_field(&mut caller, i)?;
                *names = strings(&mut caller, row)?;
            }
            let table = symbols.payload_field(&mut caller, 7)?;
            if let Some(table) = table.anyref().flatten() {
                let rows = table
                    .rooted_array(&mut caller)?
                    .context("invalid zone rows")?;
                for i in 0..rows.len(&caller)? {
                    let row = rows.get(&mut caller, i)?;
                    custom.zones.push(
                        strings(&mut caller, row)?
                            .into_iter()
                            .map(|s| String::from_utf16_lossy(s.as_deref().unwrap_or_default()))
                            .collect(),
                    );
                }
            }
            program.context.custom = Some(std::sync::Arc::new(custom));
            wasmtime::ExternRef::new(&mut caller, program)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DateZones.name(),
        |mut caller: Caller<'_, T>,
         location: Object,
         string: Object,
         chars: GuestArray,
         row: GuestArray,
         table: GuestArray,
         release: i32|
         -> Result<GuestArray> {
            let locale = locale::decimal_locale(&mut caller, &location)?;
            let string_ty = string.ty(&caller)?;
            let row_ty = row.ty(&caller)?;
            let table_ty = table.ty(&caller)?;
            let row = ArrayRefPre::new(&mut caller, row_ty);
            let table = ArrayRefPre::new(&mut caller, table_ty);
            let string = PayloadAllocator::new(&mut caller, string_ty);
            let mut rows = vec![];
            for id in super::legacy_time_zone::available_ids(
                release,
                unjw::wasm::archive_runtime::legacy_time_zone::ALL_IDS,
                0,
            ) {
                let name = String::from_utf16_lossy(&id);
                let mut cells = vec![locale::java_string(&mut caller, &string, &chars, id)?];
                for style in [1, 0, 3, 2] {
                    let label = zone_name(release, &locale, &name, style, true)?;
                    let label = if label.is_empty() { &name } else { &label };
                    cells.push(locale::java_string(
                        &mut caller,
                        &string,
                        &chars,
                        label.encode_utf16().collect(),
                    )?);
                }
                let row = ArrayRef::new_fixed(&mut caller, &row, &cells)?;
                rows.push(Val::AnyRef(Some(row.to_anyref().into())));
            }
            ArrayRef::new_fixed(&mut caller, &table, &rows)
        },
    )?;
    for (import, legacy) in [
        (Import::ZoneDisplayName, false),
        (Import::LegacyZoneDisplayName, true),
    ] {
        linker.func_wrap(
            MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>,
                  location: Object,
                  chars: GuestArray,
                  release: i32,
                  style: i32| {
                let id = String::from_utf16_lossy(&units(&mut caller, &chars)?);
                let locale = locale::decimal_locale(&mut caller, &location)?;
                let name = zone_name(release, &locale, &id, style as usize, legacy)?;
                char_array(&mut caller, &chars, name.encode_utf16())
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::TimeDisplayName.name(),
        |mut caller: Caller<'_, T>,
         location: Object,
         chars: GuestArray,
         release: i32,
         kind: i32,
         style: i32,
         value: i32| {
            let locale = locale::decimal_symbols_locale(&mut caller, &location, release)?.0;
            if kind == abi::TEXT_CHRONO_FIELD {
                let name = field_name(release, &locale, value)?;
                return char_array(&mut caller, &chars, name.encode_utf16());
            }
            let data = symbols(release, &locale);
            let text = display_name(data, kind, style, value);
            char_array(&mut caller, &chars, text.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DateSymbolsLoad.name(),
        |mut caller: Caller<'_, T>,
         target: Object,
         location: Object,
         string: Object,
         chars: GuestArray,
         template: GuestArray,
         release: i32| {
            let locale = locale::decimal_locale(&mut caller, &location)?;
            let symbols = symbols(release, &locale);
            let array_type = template.ty(&caller)?;
            let string_type = string.ty(&caller)?;
            let array = ArrayRefPre::new(&mut caller, array_type);
            let string = PayloadAllocator::new(&mut caller, string_type);
            for (index, names) in [
                &symbols.months,
                &symbols.short_months,
                &symbols.weekdays,
                &symbols.short_weekdays,
                &symbols.am_pm,
                &symbols.eras,
            ]
            .into_iter()
            .enumerate()
            {
                let mut values = Vec::with_capacity(names.len());
                for name in names {
                    let characters = char_array(&mut caller, &chars, name.encode_utf16())?;
                    let text = PayloadAllocator::allocate(
                        &mut caller,
                        &string,
                        &[Val::AnyRef(Some(characters.to_anyref().into()))],
                    )?;
                    values.push(Val::AnyRef(Some(text.to_anyref().into())));
                }
                let names = ArrayRef::new_fixed(&mut caller, &array, &values)?;
                target.set_payload_field(
                    &mut caller,
                    index,
                    Val::AnyRef(Some(names.to_anyref().into())),
                )?;
            }
            Ok(())
        },
    )?;
    Ok(())
}

// The first 18 entries are BCE, CE and ISO for each TextStyle. The remaining
// two groups contain narrow months and Monday-first weekdays.
fn display_name(
    data: &'static super::Symbols,
    kind: i32,
    style: i32,
    value: i32,
) -> std::borrow::Cow<'static, str> {
    use std::borrow::Cow;
    let fallback = || Cow::Owned(value.to_string());
    if !(0..6).contains(&style) {
        return fallback();
    }
    let calendar = match kind {
        abi::TEXT_JAPANESE_CALENDAR => Some(0),
        abi::TEXT_MINGUO_CALENDAR => Some(1),
        abi::TEXT_THAI_CALENDAR => Some(2),
        abi::TEXT_HIJRAH_CALENDAR => Some(3),
        _ => None,
    };
    if let Some(index) = calendar {
        return Cow::Borrowed(data.calendar_eras.chronology(index));
    }
    let style = style as usize;
    // The calendar table has six TextStyles for each era, in values()
    // order. JapaneseEra starts at -1 and HijrahEra starts at 1.
    let era = match (kind, value) {
        (abi::TEXT_JAPANESE, -1..=3) => Some(value + 1),
        (abi::TEXT_MINGUO, 0..=1) => Some(5 + value),
        (abi::TEXT_THAI, 0..=1) => Some(7 + value),
        (abi::TEXT_HIJRAH, 1) => Some(9),
        _ => None,
    };
    if let Some(index) = era {
        return Cow::Borrowed(data.calendar_eras.era(index as usize * 6 + style));
    }
    let text = &data.time_text.era_and_calendar;
    let names = data.time_names();
    let standalone = style % 2 == 1;
    let width = [4, 3, 5][style / 2];
    let name = match (kind, value) {
        (abi::TEXT_ERA, 0..=1) => text[3 * style + value as usize],
        (abi::TEXT_ISO, _) => text[3 * style + 2],
        (abi::TEXT_MONTH, 1..=12) => names.months(standalone, width)[value as usize - 1],
        (abi::TEXT_DAY, 1..=7) => names.weekdays(standalone, width)[value as usize % 7 + 1],
        _ => return fallback(),
    };
    Cow::Borrowed(name)
}

// ZoneId has no instant, so its display text is the generic zone name.
// ZoneId has six TextStyle columns. TimeZone has short and long names for both standard and daylight time.
pub(super) fn zone_name(
    release: i32,
    locale: &[String; 4],
    id: &str,
    style: usize,
    legacy: bool,
) -> Result<String> {
    use unjw::wasm::archive_runtime::zoned_date_time::pattern::zone_names;
    if (legacy && (id.starts_with("GMT+") || id.starts_with("GMT-")))
        || (!legacy && (id.starts_with(['+', '-']) || id == "Z"))
    {
        return Ok(id.to_owned());
    }
    super::super::string_case::release_index(release)?;
    let [language, script, country, _] = locale.each_ref().map(String::as_str);
    // TimeZone and DateTimeFormatter share TimeZoneNameUtility on JDK 25.
    // Prefer the full locale's regional names, including localized GMT
    // offsets. The legacy table additionally covers non-region aliases.
    if legacy && release >= 25 {
        let tag = symbols(release, locale).tag;
        // TimeZone.SHORT is 0, whereas zone strings store the long name first.
        if let Some(label) = zone_names::display(release, 'F', tag, id, style ^ 1) {
            return Ok(label);
        }
    }
    // JDK-8250815: Troll uses GMT in winter and UTC+02 in summer.
    if legacy && style == 2 && language == "en" && id == "Antarctica/Troll" {
        return Ok("CEST".to_owned());
    }
    let regional = format!("{language}-{country}");
    let scripted = format!("{language}-{script}");
    let fallback = if language.is_empty() { "und" } else { "en" };
    let kind = if legacy { 'T' } else { 'Z' };
    let text = [scripted.as_str(), regional.as_str(), language, fallback]
        .into_iter()
        .find_map(|tag| zone_names::display(release, kind, tag, id, style));
    Ok(text.unwrap_or_else(|| if legacy { String::new() } else { id.to_owned() }))
}

// The table groups locale tags that share the same ChronoField labels.
// An empty column denotes the enum's standard toString spelling.
fn field_name(release: i32, locale: &[String; 4], index: i32) -> Result<&'static str> {
    use unjw::wasm::archive_runtime::chrono::Field;
    use std::{collections::HashMap, sync::OnceLock};
    type Table = HashMap<&'static str, &'static str>;
    static TABLES: [OnceLock<Table>; 5] = [const { OnceLock::new() }; 5];
    let slot = super::super::string_case::release_index(release)?;
    let table = TABLES[slot].get_or_init(|| {
        static TEXT: OnceLock<String> = OnceLock::new();
        let text = TEXT.get_or_init(|| {
            super::super::release_data::read_runtime_table("chrono-field-names.tsv")
        });
        let mut table = Table::new();
        let version = release.to_string();
        for row in text.lines() {
            let (profile, row) = row.split_once('\t').unwrap();
            if profile != version {
                continue;
            }
            let (tags, names) = row.split_once('\t').unwrap();
            table.extend(tags.split(',').map(|tag| (tag, names)));
        }
        table
    });
    let [language, script, country, _] = locale.each_ref().map(String::as_str);
    let language = match language {
        "iw" => "he",
        "in" => "id",
        "ji" => "yi",
        "" => "und",
        other => other,
    };
    let full = [language, script, country]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let scripted = format!("{language}-{script}");
    let region = format!("{language}-{country}");
    // The last column is the localized ISO week label.
    let fallback = if index as usize == Field::NAMES.len() {
        "WeekOfWeekBasedYear"
    } else {
        Field::at(index)
            .ok_or_else(|| wasmtime::Error::msg("invalid ChronoField"))?
            .label()
    };
    Ok([
        full.as_str(),
        scripted.as_str(),
        region.as_str(),
        language,
        "en",
        "und",
    ]
    .into_iter()
    .find_map(|tag| table.get(tag))
    .and_then(|row| row.split('\t').nth(index as usize))
    .filter(|value| !value.is_empty())
    .unwrap_or(fallback))
}
