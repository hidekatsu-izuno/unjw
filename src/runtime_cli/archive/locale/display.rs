//! Localized names and composition patterns for the selected Java release.

use std::sync::{LazyLock, OnceLock};

use wasmtime::Result;

use super::{
    Locale,
    names::{Kind, Names, canonical_language},
    packed::Index,
};

static BASE: LazyLock<Index<'static>> = LazyLock::new(|| {
    Index::new(include_bytes!(concat!(
        env!("UNJW_LOCALE_DIR"),
        "/locale-display.bin"
    )))
});
static QUALIFIERS: LazyLock<Index<'static>> = LazyLock::new(|| {
    Index::new(include_bytes!(concat!(
        env!("UNJW_LOCALE_DIR"),
        "/locale-qualifiers.bin"
    )))
});
static ZONES: LazyLock<Index<'static>> = LazyLock::new(|| {
    Index::new(include_bytes!(concat!(
        env!("UNJW_LOCALE_DIR"),
        "/locale-qualifiers-tz.bin"
    )))
});

#[derive(Default)]
struct Profile {
    text: OnceLock<String>,
    names: OnceLock<Names>,
}

enum Table {
    Calendar,
    Diagnostics,
}

impl Table {
    fn load(self, release: i32) -> Result<&'static Names> {
        static DIAGNOSTICS: [OnceLock<Profile>; 5] = [const { OnceLock::new() }; 5];
        static CALENDAR: [OnceLock<Profile>; 5] = [const { OnceLock::new() }; 5];
        let index = super::super::string_case::release_index(release)?;
        let (profiles, data) = match self {
            Self::Diagnostics => (
                &DIAGNOSTICS,
                include_bytes!(concat!(env!("UNJW_LOCALE_DIR"), "/util-descriptions.zip"))
                    .as_slice(),
            ),
            Self::Calendar => (
                &CALENDAR,
                include_bytes!(concat!(env!("UNJW_LOCALE_DIR"), "/calendar-names.zip")).as_slice(),
            ),
        };
        let profile = profiles[index].get_or_init(Profile::default);
        let text = profile.text.get_or_init(|| {
            super::super::release_data::read_release_entry(data, "", release, index)
        });
        Ok(profile.names.get_or_init(|| Names::new(text)))
    }
}

pub(in crate::runtime_cli::archive) fn description_data(
    release: i32,
    locale: [&str; 4],
    key: &str,
) -> Result<Option<&'static str>> {
    Ok(Table::Diagnostics
        .load(release)?
        .get(locale, Kind::Qualifier, key))
}

pub(in crate::runtime_cli::archive) fn calendar_names(
    release: i32,
    locale: [&str; 4],
    key: &str,
) -> Result<Option<&'static str>> {
    Ok(Table::Calendar
        .load(release)?
        .get(locale, Kind::Qualifier, key))
}

pub(super) fn name(
    component: Vec<u16>,
    display: Locale,
    country: bool,
    release: i32,
) -> Result<Vec<u16>> {
    if component.is_empty() {
        return Ok(component);
    }
    let raw = String::from_utf16_lossy(&component);
    let key = if country {
        raw.as_str()
    } else {
        canonical_language(&raw)
    };
    let version = super::super::string_case::release_index(release)?;
    let fields = display
        .fields()
        .map(|field| String::from_utf16_lossy(&field));
    let kind = if country {
        Kind::Country
    } else {
        Kind::Language
    };
    Ok(
        match BASE
            .view(fields.each_ref().map(String::as_str), version)
            .get(kind, key)
        {
            Some(value) => value.encode_utf16().collect(),
            None => component,
        },
    )
}

pub(super) fn qualified(
    source: Locale,
    display: Locale,
    part: i32,
    release: i32,
) -> Result<Vec<u16>> {
    use unjw::wasm::archive_runtime::locale_display as mode;
    let fields = display.fields().map(|s| String::from_utf16_lossy(&s));
    let locale = fields.each_ref().map(String::as_str);
    let version = super::super::string_case::release_index(release)?;
    let extras = QUALIFIERS.view(locale, version);
    let qualifier = |key: &str| extras.get(Kind::Qualifier, key);
    let script = || {
        let code = String::from_utf16_lossy(&source.script);
        extras
            .get(Kind::Script, &code)
            .map_or_else(|| source.script.clone(), |s| s.encode_utf16().collect())
    };
    if part == mode::SCRIPT {
        return Ok(script());
    }
    let join = qualifier("join")
        .unwrap_or(", ")
        .encode_utf16()
        .collect::<Vec<_>>();
    let variants = source
        .variant
        .split(|&unit| unit == super::UNDERSCORE)
        .filter(|v| !v.is_empty())
        .map(|v| {
            let key = format!("V:{}", String::from_utf16_lossy(v));
            qualifier(&key).map_or_else(|| v.to_vec(), |s| s.encode_utf16().collect())
        });
    if part == mode::VARIANT
        || (source.language.is_empty() && source.country.is_empty() && source.script.is_empty())
    {
        return Ok(variants.collect::<Vec<_>>().join(join.as_slice()));
    }
    let base = BASE.view(locale, version);
    let mut names = Vec::new();
    if !source.language.is_empty() {
        let code = String::from_utf16_lossy(&source.language);
        names.push(
            base.get(Kind::Language, canonical_language(&code))
                .map_or_else(|| source.language.clone(), |s| s.encode_utf16().collect()),
        );
    }
    if !source.script.is_empty() {
        names.push(script());
    }
    if !source.country.is_empty() {
        let code = String::from_utf16_lossy(&source.country);
        names.push(
            base.get(Kind::Country, &code)
                .map_or_else(|| source.country.clone(), |s| s.encode_utf16().collect()),
        );
    }
    names.extend(variants);
    if release >= 11 {
        let ext = source.extensions.as_deref();
        for attribute in super::unicode_names(ext, true) {
            names.push(attribute.encode_utf16().collect());
        }
        for key in super::unicode_names(ext, false) {
            let value = super::unicode_value(ext, key).unwrap_or_default();
            let types = if key == "tz" {
                ZONES.view(locale, version)
            } else {
                extras
            };
            let translated_type = |code: &str| types.get(Kind::Qualifier, code);
            if let Some(localized) = translated_type(&format!("{key}-{value}")) {
                names.push(localized.encode_utf16().collect());
                continue;
            }
            // Unknown types retain the literal extension value.
            let text = if let Some(pattern) = translated_type(&format!("{key}-zzzzzzz")) {
                pattern.replace("zzzzzzz", value)
            } else {
                qualifier("xx-zzzzzzz")
                    .unwrap_or("xx: zzzzzzz")
                    .replace("xx", key)
                    .replace("zzzzzzz", value)
            };
            names.push(text.encode_utf16().collect());
        }
    }
    let mut result = std::mem::take(&mut names[0]);
    if names.len() > 1 {
        result.extend(qualifier("open").unwrap_or(" (").encode_utf16());
        result.extend(names[1..].join(join.as_slice()));
        result.extend(qualifier("close").unwrap_or(")").encode_utf16());
    }
    Ok(result)
}
