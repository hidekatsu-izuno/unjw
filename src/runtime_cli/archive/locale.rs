use crate::runtime_cli::archive::object::RootedGcExt as _;
use unjw::wasm::archive_runtime::{self as abi, Import};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, Linker, Result, Rooted, Val, error::Context,
};

use super::{
    Runtime,
    http::{char_array, units},
    object::{Payload, PayloadAllocator, PayloadType},
};

mod builder;
mod bundle_access;
pub(super) mod currency;
mod display;
pub(super) use display::{calendar_names, description_data};
mod iso;
mod language_tag;
mod matching;
mod names;
pub(in crate::runtime_cli) mod packed;
mod range;
mod text_spi;
mod week;

type Characters = Vec<u16>;
type Array = Rooted<ArrayRef>;
use crate::runtime_cli::archive::Object;

const UNDERSCORE: u16 = b'_' as u16;

#[derive(Clone, Default, Eq, Hash, PartialEq)]
pub(in crate::runtime_cli) struct Locale {
    language: Characters,
    script: Characters,
    country: Characters,
    variant: Characters,
    extensions: Option<String>,
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    text_spi::link(linker, runtime)?;
    builder::link(linker, runtime)?;
    currency::link(linker)?;
    iso::link(linker)?;
    range::link(linker, runtime)?;
    matching::link(linker, runtime)?;
    week::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleInitialize.name(),
        move |mut caller: Caller<'_, T>,
              target: Object,
              string: Object,
              chars: Array,
              language: Option<Array>,
              country: Option<Array>,
              variant: Option<Array>,
              default: i32,
              release: i32|
              -> Result<()> {
            let runtime = runtime(caller.data_mut());
            let old_language_codes = old_language_codes(runtime, release);
            let locale = match default {
                1 => default_locale(runtime),
                2 => {
                    let [language, script, country, variant] = default_format_locale(runtime, true)
                        .map(|part| part.encode_utf16().collect());
                    Locale {
                        language,
                        script,
                        country,
                        variant,
                        extensions: None,
                    }
                }
                3 => {
                    let [language, script, country, variant] =
                        default_category_locale(runtime, Some("display"))
                            .map(|part| part.encode_utf16().collect());
                    Locale {
                        language,
                        script,
                        country,
                        variant,
                        extensions: None,
                    }
                }
                _ => Locale {
                    language: optional_chars(&mut caller, language)?,
                    country: optional_chars(&mut caller, country)?,
                    variant: optional_chars(&mut caller, variant)?,
                    ..Locale::default()
                },
            };
            let locale = locale.normalized(old_language_codes);
            write_locale(&mut caller, target, string, &chars, locale)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleParseLanguageTag.name(),
        move |mut caller: Caller<'_, T>,
              target: Object,
              string: Object,
              chars: Array,
              release: i32| {
            let tag = String::from_utf16_lossy(&units(&mut caller, &chars)?);
            let old = old_language_codes(runtime(caller.data_mut()), release);
            let locale = Locale::from_tag(&tag, old);
            write_locale(&mut caller, target, string, &chars, locale)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleCaseFold.name(),
        |mut caller: Caller<'_, T>, chars: Array| -> Result<(Array, i32)> {
            let input = units(&mut caller, &chars)?;
            match language_tag::case_fold(&input) {
                Ok(tag) => Ok((char_array(&mut caller, &chars, tag.encode_utf16())?, -1)),
                Err((index, message)) => {
                    Ok((char_array(&mut caller, &chars, message)?, index as i32))
                }
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleTimeZone.name(),
        |mut caller: Caller<'_, T>, locale: Object, chars: Array, release: i32| {
            let extensions = read_extensions(&mut caller, &locale)?;
            unicode_value(extensions.as_deref(), "tz")
                .and_then(|key| zone_id(key, release))
                .map(|id| char_array(&mut caller, &chars, id.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleExtensionValue.name(),
        lookup_extension::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleExtensionKeys.name(),
        |mut caller: Caller<'_, T>, locale: Object| -> Result<i32> {
            let extensions = read_extensions(&mut caller, &locale)?;
            // Older archives expect a bitmap starting at 'a'.
            Ok((extension_keys(extensions.as_deref()) >> 10) as i32)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleExtensionKeyMask.name(),
        |mut caller: Caller<'_, T>, locale: Object| -> Result<i64> {
            let extensions = read_extensions(&mut caller, &locale)?;
            Ok(extension_keys(extensions.as_deref()))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleUnicodeNames.name(),
        |mut caller: Caller<'_, T>,
         locale: Object,
         attributes: i32,
         chars: Array,
         array: Array,
         string: Object| {
            let extensions = read_extensions(&mut caller, &locale)?;
            let names = unicode_names(extensions.as_deref(), attributes != 0)
                .map(|name| name.encode_utf16().collect())
                .collect();
            super::command_line::strings(&mut caller, chars, array, string, names)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleText.name(),
        |mut caller: Caller<'_, T>, locale: Object, chars: Array| {
            let locale = read_locale(&mut caller, &locale)?;
            char_array(&mut caller, &chars, locale.legacy_text())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleLanguageTag.name(),
        |mut caller: Caller<'_, T>, locale: Object, chars: Array| {
            let locale = read_locale(&mut caller, &locale)?;
            char_array(
                &mut caller,
                &chars,
                language_tag::render(locale).encode_utf16(),
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleDisplayNamePart.name(),
        |mut caller: Caller<'_, T>,
         source: Object,
         display: Object,
         chars: Array,
         part: i32,
         release: i32| {
            let display_locale = read_locale(&mut caller, &display)?;
            let name = match part {
                abi::locale_display::LANGUAGE | abi::locale_display::COUNTRY => {
                    let country = part == abi::locale_display::COUNTRY;
                    let value = component(&mut caller, &source, if country { 2 } else { 0 })?;
                    display::name(value, display_locale, country, release)?
                }
                _ => display::qualified(read_locale(&mut caller, &source)?, display_locale, part, release)?,
            };
            char_array(&mut caller, &chars, name)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::LocaleHash.name(),
        |mut caller: Caller<'_, T>, locale: Object, release: i32| -> Result<i32> {
            let locale = read_locale(&mut caller, &locale)?;
            let extension_hash = locale
                .extensions
                .as_deref()
                .map_or(0, |value| value.encode_utf16().fold(0_i32, hash_unit));
            if release <= 21 {
                return Ok(locale.fields().into_iter().fold(0_i32, |hash, text| {
                    hash.wrapping_mul(31)
                        .wrapping_add(text.into_iter().fold(0_i32, hash_unit))
                }) ^ extension_hash);
            }
            let base = [locale.language, locale.script, locale.country]
                .into_iter()
                .flatten()
                .map(lowercase);
            Ok(base.chain(locale.variant).fold(0_i32, hash_unit) ^ extension_hash)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BundleAccessError.name(),
        |mut caller: Caller<'_, T>, candidate: Array, release: i32| -> Result<Option<Array>> {
            // Only the known internal class names can be concealed. Avoid
            // copying arbitrary long application names into a host string.
            if !(25..=80).contains(&candidate.len(&caller)?) {
                return Ok(None);
            }
            let Ok(name) = String::from_utf16(&units(&mut caller, &candidate)?) else {
                return Ok(None);
            };
            let Some(module) = bundle_access::concealed(&name, release) else {
                return Ok(None);
            };
            let message = format!("unnamed module can't load {name} in module {module}");
            char_array(&mut caller, &candidate, message.encode_utf16()).map(Some)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::BundleName.name(),
        |mut caller: Caller<'_, T>, base: Array, locale: Object| {
            let name = units(&mut caller, &base)?;
            let parts = read_locale(&mut caller, &locale)?;
            char_array(&mut caller, &base, parts.bundle_name(&name))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::AlternateBundleName.name(),
        |mut caller: Caller<'_, T>,
         base: Array,
         bundle: Array,
         locale: Object|
         -> Result<Option<Array>> {
            let language = read_locale(&mut caller, &locale)?.language;
            let Some(other) = alternate_language(&language) else {
                return Ok(None);
            };
            let base = units(&mut caller, &base)?;
            let mut name = units(&mut caller, &bundle)?;
            // A provider may have moved the bundle into a different package.
            // Change only the language part following the simple bundle name.
            let simple = base.rsplit(|c| *c == u16::from(b'.')).next().unwrap();
            if simple.is_empty() {
                return Ok(None);
            }
            let Some(start) = name
                .windows(simple.len())
                .rposition(|window| window == simple)
            else {
                return Ok(None);
            };
            let suffix = &mut name[start + simple.len()..];
            if suffix.first() != Some(&UNDERSCORE)
                || suffix.get(1..3) != Some(language.as_slice())
                || suffix.get(3).is_some_and(|c| *c != UNDERSCORE)
            {
                return Ok(None);
            }
            for (unit, byte) in suffix[1..3].iter_mut().zip(other.bytes()) {
                *unit = u16::from(byte);
            }
            char_array(&mut caller, &bundle, name).map(Some)
        },
    )?;
    for import in [Import::BundleCandidates8, Import::BundleCandidates] {
        linker.func_wrap(
            abi::MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>,
                  base: Array,
                  locale: Object,
                  string: Object,
                  array: Array| {
                let name = units(&mut caller, &base)?;
                let parts = read_locale(&mut caller, &locale)?;
                let string = allocator(&mut caller, &string)?;
                let extended = has_extension_slot(&mut caller, &locale)?;
                let locale = allocator(&mut caller, &locale)?;
                let mut values = Vec::new();
                // The least specific bundle is loaded first so children can retain their parent.
                for parts in parts
                    .candidates(import == Import::BundleCandidates8)
                    .into_iter()
                    .rev()
                {
                    let primary = parts.bundle_name(&name);
                    values.push(java_string(&mut caller, &string, &base, primary)?);
                    let alias = if let Some(alternate) = alternate_language(&parts.language) {
                        let mut alternate_parts = parts.clone();
                        alternate_parts.language = alternate.encode_utf16().collect();
                        java_string(
                            &mut caller,
                            &string,
                            &base,
                            alternate_parts.bundle_name(&name),
                        )?
                    } else {
                        Val::AnyRef(None)
                    };
                    values.push(alias);
                    let fields = field_values(&mut caller, &string, &base, parts, extended)?;
                    let instance = PayloadAllocator::allocate(&mut caller, &locale, &fields)?;
                    values.push(Val::AnyRef(Some(instance.to_anyref().into())));
                }
                let ty = array.ty(&caller)?;
                let array = ArrayRefPre::new(&mut caller, ty);
                ArrayRef::new_fixed(&mut caller, &array, &values)
            },
        )?;
    }
    Ok(())
}

fn hash_unit(hash: i32, unit: u16) -> i32 {
    hash.wrapping_mul(31).wrapping_add(i32::from(unit))
}

fn available_locales<T>(
    caller: Caller<'_, T>,
    locale: Object,
    string: Object,
    chars: Array,
    array: Array,
    release: i32,
    cldr_only: bool,
) -> Result<Array> {
    let rows = available_locales_data(release)?
        .lines()
        .filter(|row| !cldr_only || (text_spi::cldr_format(row) && *row != "no||NO|NY"))
        .map(|row| row.split('|'));
    locale_array(caller, locale, string, chars, array, rows)
}

pub(super) fn break_locales<T>(
    caller: Caller<'_, T>,
    locale: Object,
    string: Object,
    chars: Array,
    array: Array,
    release: i32,
) -> Result<Array> {
    let rows = break_locales_data(release)?
        .lines()
        .map(|row| row.split('\t'));
    locale_array(caller, locale, string, chars, array, rows)
}

pub(in crate::runtime_cli) fn locale_array<'a, T>(
    caller: Caller<'_, T>,
    locale: Object,
    string: Object,
    chars: Array,
    array: Array,
    rows: impl IntoIterator<Item = impl Iterator<Item = &'a str>>,
) -> Result<Array> {
    let locales = rows.into_iter().map(|row| {
        let components = row
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| wasmtime::format_err!("expected four locale fields"))?;
        Ok(Locale::from_components(components))
    });
    allocate_locales(caller, locale, string, chars, array, locales)
}

pub(in crate::runtime_cli) fn allocate_locales<T>(
    mut caller: Caller<'_, T>,
    locale: Object,
    string: Object,
    chars: Array,
    array: Array,
    locales: impl IntoIterator<Item = Result<Locale>>,
) -> Result<Array> {
    let extended = has_extension_slot(&mut caller, &locale)?;
    let locale = allocator(&mut caller, &locale)?;
    let string = allocator(&mut caller, &string)?;
    let mut values = Vec::new();
    for parts in locales {
        let fields = field_values(&mut caller, &string, &chars, parts?, extended)?;
        let instance = PayloadAllocator::allocate(&mut caller, &locale, &fields)?;
        values.push(Val::AnyRef(Some(instance.to_anyref().into())));
    }
    let ty = array.ty(&caller)?;
    let array = ArrayRefPre::new(&mut caller, ty);
    ArrayRef::new_fixed(&mut caller, &array, &values)
}

pub(in crate::runtime_cli) fn old_language_codes(runtime: &Runtime, release: i32) -> bool {
    release <= 11
        || runtime
            .properties
            .get("java.locale.useOldISOCodes")
            .is_some_and(|value| value.eq_ignore_ascii_case("true"))
}

fn default_locale(runtime: &Runtime) -> Locale {
    let property = |name: &str, fallback: &str| {
        runtime
            .properties
            .get(name)
            .map_or(fallback.encode_utf16().collect(), |value| {
                value.encode_utf16().collect()
            })
    };
    let legacy = runtime.properties.get("user.region");
    let (region, variant) = legacy.map_or(("", ""), |value| {
        value.split_once('_').unwrap_or((value.as_str(), ""))
    });
    Locale {
        language: property("user.language", "en"),
        script: property("user.script", ""),
        country: if legacy.is_some() {
            region.encode_utf16().collect()
        } else {
            property("user.country", "")
        },
        variant: if legacy.is_some() {
            variant.encode_utf16().collect()
        } else {
            property("user.variant", "")
        },
        extensions: None,
    }
}

pub(super) fn default_format_locale(runtime: &Runtime, category: bool) -> [String; 4] {
    default_category_locale(runtime, category.then_some("format"))
}

fn default_category_locale(runtime: &Runtime, category: Option<&str>) -> [String; 4] {
    let fields = default_locale(runtime).fields();
    std::array::from_fn(|index| {
        let properties = [
            "user.language",
            "user.script",
            "user.country",
            "user.variant",
        ];
        if let Some(category) = category
            && let Some(value) = runtime
                .properties
                .get(&format!("{}.{category}", properties[index]))
        {
            return value.clone();
        }
        String::from_utf16_lossy(&fields[index])
    })
}

fn allocator<T>(caller: &mut Caller<'_, T>, template: &Object) -> Result<PayloadAllocator> {
    let ty = template.ty(&*caller)?;
    Ok(PayloadAllocator::new(caller, ty))
}

pub(super) fn java_string<T>(
    caller: &mut Caller<'_, T>,
    string: &PayloadAllocator,
    chars: &Array,
    text: Characters,
) -> Result<Val> {
    let chars = super::http::string_storage(caller, chars, text)?;
    let payload = Val::AnyRef(Some(chars.to_anyref().into()));
    let string = PayloadAllocator::allocate(caller, string, &[payload])?;
    Ok(Val::AnyRef(Some(string.to_anyref().into())))
}

fn optional_chars<T>(caller: &mut Caller<'_, T>, array: Option<Array>) -> Result<Characters> {
    array
        .as_ref()
        .map(|array| units(caller, array))
        .transpose()
        .map(Option::unwrap_or_default)
}

fn read_locale<T>(caller: &mut Caller<'_, T>, locale: &Object) -> Result<Locale> {
    let mut parts = Locale {
        language: component(caller, locale, 0)?,
        script: component(caller, locale, 1)?,
        country: component(caller, locale, 2)?,
        variant: component(caller, locale, 3)?,
        extensions: None,
    };
    if has_extension_slot(caller, locale)? {
        parts.extensions = read_extensions(caller, locale)?;
    } else {
        parts.extensions = parts.compatibility_extensions();
    }
    Ok(parts)
}

fn lookup_extension<T>(
    mut caller: Caller<'_, T>,
    locale: Object,
    key: Array,
    unicode: i32,
) -> Result<(Option<Array>, i32)> {
    let raw = units(&mut caller, &key)?;
    let valid = if unicode != 0 {
        raw.len() == 2
            && raw
                .iter()
                .all(|&unit| u8::try_from(unit).is_ok_and(|b| b.is_ascii_alphanumeric()))
    } else {
        matches!(raw.as_slice(), [unit] if u8::try_from(*unit).is_ok_and(|b| b.is_ascii_alphanumeric()))
    };
    if !valid {
        let message = if unicode != 0 {
            "Ill-formed Unicode locale key: "
        } else {
            "Ill-formed extension key: "
        };
        return Ok((
            Some(char_array(
                &mut caller,
                &key,
                message.encode_utf16().chain(raw),
            )?),
            1,
        ));
    }
    let key_text = String::from_utf16_lossy(&raw);
    let extensions = read_extensions(&mut caller, &locale)?;
    let extensions = extensions.as_deref();
    let value = if unicode != 0 {
        unicode_value(extensions, &key_text)
    } else {
        extension_value(extensions, &key_text)
    };
    Ok((
        value
            .map(|value| char_array(&mut caller, &key, value.encode_utf16()))
            .transpose()?,
        0,
    ))
}

fn read_extensions<T>(caller: &mut Caller<'_, T>, locale: &Object) -> Result<Option<String>> {
    let field = locale.payload_field(&mut *caller, 4)?;
    if field.anyref().flatten().is_none() {
        return Ok(None);
    }
    Ok(Some(String::from_utf16_lossy(&read_string(caller, field)?)))
}

fn component<T>(caller: &mut Caller<'_, T>, locale: &Object, index: usize) -> Result<Characters> {
    let field = locale.payload_field(&mut *caller, index)?;
    read_string(caller, field)
}

pub(super) fn read_string<T>(caller: &mut Caller<'_, T>, field: Val) -> Result<Characters> {
    let string = field
        .anyref()
        .flatten()
        .context("missing locale component")?
        .rooted_struct(&mut *caller)?
        .context("locale component must be a String")?;
    let field = string.payload_field(&mut *caller, 0)?;
    let chars = field
        .anyref()
        .flatten()
        .context("missing locale text")?
        .rooted_array(&mut *caller)?
        .context("locale component must contain a char array")?;
    units(caller, &chars)
}

fn has_extension_slot<T>(caller: &mut Caller<'_, T>, locale: &Object) -> Result<bool> {
    Ok(locale.ty(&*caller)?.payload_field(4).is_some())
}

fn field_values<T>(
    caller: &mut Caller<'_, T>,
    string: &PayloadAllocator,
    chars: &Array,
    locale: Locale,
    extended: bool,
) -> Result<Vec<Val>> {
    let Locale {
        language,
        script,
        country,
        variant,
        extensions,
    } = locale;
    let mut fields = [language, script, country, variant]
        .into_iter()
        .map(|text| java_string(caller, string, chars, text))
        .collect::<Result<Vec<_>>>()?;
    if extended {
        let value = extensions.map_or(Ok(Val::AnyRef(None)), |extensions| {
            java_string(caller, string, chars, extensions.encode_utf16().collect())
        })?;
        fields.push(value);
    }
    Ok(fields)
}

fn write_locale<T>(
    caller: &mut Caller<'_, T>,
    target: Object,
    string: Object,
    chars: &Array,
    locale: Locale,
) -> Result<()> {
    let extended = has_extension_slot(caller, &target)?;
    let string = allocator(caller, &string)?;
    let fields = field_values(caller, &string, chars, locale, extended)?;
    for (index, value) in fields.into_iter().enumerate() {
        target.set_payload_field(&mut *caller, index, value)?;
    }
    Ok(())
}

pub(super) fn language<T>(caller: &mut Caller<'_, T>, locale: &Object) -> Result<String> {
    Ok(String::from_utf16_lossy(&component(caller, locale, 0)?))
}

// Preserve Unicode fw/rg extensions when a formatter uses localized weeks.
pub(super) fn pattern_names<T>(
    caller: &mut Caller<'_, T>,
    locale: &Object,
    release: i32,
    week_fields: bool,
) -> Result<unjw::wasm::archive_runtime::zoned_date_time::pattern::Names<'static>> {
    let locale = read_locale(caller, locale)?;
    let week = week_fields.then(|| week::first_week(&locale, release));
    let location = locale.fields().map(|part| String::from_utf16_lossy(&part));
    let mut names = super::date_format::symbols(release, &location).time_names();
    if let Some((first, min)) = week {
        names.week = unjw::wasm::archive_runtime::chrono::week::Rule::new(first, min)
            .expect("valid week profile");
    }
    Ok(names)
}

pub(super) fn decimal_symbols_locale<T>(
    caller: &mut Caller<'_, T>,
    object: &Object,
    release: i32,
) -> Result<([String; 4], Option<String>)> {
    let locale = read_locale(caller, object)?;
    let numbering = unicode_value(locale.extensions.as_deref(), "nu").map(str::to_owned);
    let region = region_override(&locale, release);
    let mut parts = locale.fields().map(|part| String::from_utf16_lossy(&part));
    if let Some(region) = region {
        parts[2] = region;
    }
    Ok((parts, numbering))
}

pub(super) fn decimal_locale<T>(
    caller: &mut Caller<'_, T>,
    locale: &Object,
) -> Result<[String; 4]> {
    let locale = read_locale(caller, locale)?;
    Ok(locale.fields().map(|part| String::from_utf16_lossy(&part)))
}

// The canonical representation sorts extensions and places private use last.
// A singleton inside private use is data, not another extension boundary.
fn extension_value<'a>(extensions: Option<&'a str>, key: &str) -> Option<&'a str> {
    let input = extensions?;
    let mut start = None;
    let mut offset = 0;
    for segment in input.split_inclusive('-') {
        let tag = segment.trim_end_matches('-');
        // Extension singletons have length one, Unicode keywords length two.
        if tag.len() == key.len() {
            if let Some(begin) = start {
                return Some(input[begin..offset].trim_end_matches('-'));
            }
            if tag == "x" {
                return key
                    .eq_ignore_ascii_case("x")
                    .then_some(&input[offset + segment.len()..]);
            }
            if tag.eq_ignore_ascii_case(key) {
                start = Some(offset + segment.len());
            }
        }
        offset += segment.len();
    }
    start.map(|begin| &input[begin..])
}

// Base-36 digit values keep singleton keys in ASCII order, including 'x'
// which appears last in a language tag regardless of sort order.
fn extension_keys(extensions: Option<&str>) -> i64 {
    let mut keys = 0;
    for tag in extensions.unwrap_or_default().split('-') {
        if let [key] = tag.as_bytes()
            && let Some(index) = char::from(*key).to_digit(36)
        {
            keys |= 1 << index;
            if *key == b'x' {
                break;
            }
        }
    }
    keys
}

fn unicode_names(extensions: Option<&str>, attributes: bool) -> impl Iterator<Item = &str> {
    let unicode = extension_value(extensions, "u").unwrap_or_default();
    let mut in_attributes = true;
    unicode.split('-').filter(move |tag| {
        let key = tag.len() == 2;
        in_attributes &= !key;
        if attributes {
            in_attributes && !tag.is_empty()
        } else {
            key
        }
    })
}

fn unicode_value<'a>(extensions: Option<&'a str>, expected: &str) -> Option<&'a str> {
    extension_value(extension_value(extensions, "u"), expected)
}

pub(super) fn calendar_type<T>(caller: &mut Caller<'_, T>, locale: &Object) -> Result<Option<String>> {
    let extensions = read_extensions(caller, locale)?;
    Ok(unicode_value(extensions.as_deref(), "ca").map(str::to_owned))
}

fn zone_id(key: &str, release: i32) -> Option<&'static str> {
    use std::{collections::HashMap, sync::LazyLock};

    // Only changed IDs have separate entries, ordered by target release.
    static IDS: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
        include_str!("../../runtime_data/locale-zones.txt")
            .lines()
            .map(|row| row.split_once(' ').expect("invalid locale zone entry"))
            .collect()
    });
    let ids = *IDS.get(key)?;
    let id = if ids.contains('|') {
        let index = match release {
            11 => 0,
            17 => 1,
            21 => 2,
            25 => 3,
            _ => return None,
        };
        ids.split('|').nth(index)?
    } else {
        ids
    };
    (!id.is_empty()).then_some(id)
}

fn region_override(locale: &Locale, release: i32) -> Option<String> {
    if release < 10 {
        return None;
    }
    let code = unicode_value(locale.extensions.as_deref(), "rg")?.strip_suffix("zzzz")?;
    (code.len() == 2 && code.bytes().all(|unit| unit.is_ascii_alphabetic()))
        .then(|| code.to_ascii_uppercase())
}

impl Locale {
    fn fields(self) -> [Characters; 4] {
        [self.language, self.script, self.country, self.variant]
    }

    pub(in crate::runtime_cli) fn from_tag(tag: &str, old_codes: bool) -> Self {
        language_tag::parse(tag).normalized(old_codes)
    }

    pub(in crate::runtime_cli) fn from_components(parts: [&str; 4]) -> Self {
        let [language, script, country, variant] = parts.map(|part| part.encode_utf16().collect());
        let mut locale = Self {
            language,
            script,
            country,
            variant,
            extensions: None,
        };
        locale.extensions = locale.compatibility_extensions();
        locale
    }

    fn normalized(mut self, old_language_codes: bool) -> Self {
        self.language
            .iter_mut()
            .for_each(|unit| *unit = lowercase(*unit));
        if let Some(alternate) = alternate_language(&self.language)
            && matches!(alternate, "iw" | "in" | "ji") == old_language_codes
        {
            self.language = alternate.encode_utf16().collect();
        }
        self.country
            .iter_mut()
            .for_each(|unit| *unit = uppercase(*unit));
        if let Some((first, rest)) = self.script.split_first_mut() {
            *first = uppercase(*first);
            rest.iter_mut().for_each(|unit| *unit = lowercase(*unit));
        }
        if self.extensions.is_none() {
            self.extensions = self.compatibility_extensions();
        }
        self
    }

    fn compatibility_extensions(&self) -> Option<String> {
        if !self.script.is_empty() {
            return None;
        }
        let matches = |language: &str, country: &str| {
            self.language.iter().copied().eq(language.encode_utf16())
                && self.country.iter().copied().eq(country.encode_utf16())
                && self.variant == self.country
        };
        if matches("ja", "JP") {
            Some("u-ca-japanese".into())
        } else if matches("th", "TH") {
            Some("u-nu-thai".into())
        } else {
            None
        }
    }

    fn legacy_text(self) -> Characters {
        let has_language = !self.language.is_empty();
        let has_country = !self.country.is_empty();
        let mut result = self.language;
        let has_script = !self.script.is_empty();
        let has_extensions = self.extensions.is_some();
        if has_country || has_language && (!self.variant.is_empty() || has_script || has_extensions)
        {
            result.push(UNDERSCORE);
            result.extend(self.country);
        }
        if has_language || has_country {
            if !self.variant.is_empty() {
                result.push(UNDERSCORE);
                result.extend(self.variant);
            }
            if has_script || has_extensions {
                result.extend([UNDERSCORE, b'#' as u16]);
                result.extend(self.script);
                if let Some(extensions) = self.extensions {
                    if has_script {
                        result.push(UNDERSCORE);
                    }
                    result.extend(extensions.encode_utf16());
                }
            }
        }
        result
    }

    fn bundle_name(&self, base: &[u16]) -> Characters {
        let mut name = base.to_vec();
        if self.language.is_empty()
            && self.country.is_empty()
            && self.variant.is_empty()
            && self.script.is_empty()
        {
            return name;
        }
        name.push(UNDERSCORE);
        name.extend(&self.language);
        if !self.script.is_empty() {
            name.push(UNDERSCORE);
            name.extend(&self.script);
        }
        if !self.country.is_empty() || !self.variant.is_empty() {
            name.push(UNDERSCORE);
            name.extend(&self.country);
        }
        if !self.variant.is_empty() {
            name.push(UNDERSCORE);
            name.extend(&self.variant);
        }
        name
    }

    fn candidates(mut self, legacy: bool) -> Vec<Self> {
        self.extensions = None;
        let mut language = String::from_utf16_lossy(&self.language);
        let country = String::from_utf16_lossy(&self.country);
        let variant = String::from_utf16_lossy(&self.variant);
        let nynorsk = language == "nn" || language == "no" && country == "NO" && variant == "NY";
        let bokmal = !nynorsk && matches!(language.as_str(), "nb" | "no");
        if nynorsk && language == "no" {
            self.language = "nn".encode_utf16().collect();
            self.variant.clear();
            language = "nn".into();
        } else if bokmal {
            self.language = "nb".encode_utf16().collect();
        }
        if language == "zh" && self.script.is_empty() {
            let script = match country.as_str() {
                "CN" | "SG" => "Hans",
                "HK" | "MO" | "TW" => "Hant",
                _ => "",
            };
            self.script = script.encode_utf16().collect();
        }
        let mut candidates = Vec::new();
        if !self.script.is_empty() {
            // Java 8 infers the region before generating script-specific candidates.
            let inferred = if language == "zh" && self.country.is_empty() {
                match String::from_utf16_lossy(&self.script).as_str() {
                    "Hans" => "CN",
                    "Hant" => "TW",
                    _ => "",
                }
            } else {
                ""
            };
            if legacy {
                self.country.extend(inferred.encode_utf16());
            }
            Self::region_candidates(&self, &mut candidates);
            self.script.clear();
            if !legacy {
                self.country.extend(inferred.encode_utf16());
            }
        }
        Self::region_candidates(&self, &mut candidates);
        if bokmal {
            let preferred = if language == "no" { "no" } else { "nb" };
            let alternate = if preferred == "no" { "nb" } else { "no" };
            candidates = candidates
                .into_iter()
                .flat_map(|mut part| {
                    part.language = preferred.encode_utf16().collect();
                    let mut other = part.clone();
                    other.language = alternate.encode_utf16().collect();
                    [part, other]
                })
                .collect();
        } else if nynorsk {
            for (country, variant) in [("NO", "NY"), ("NO", ""), ("", "")] {
                candidates.push(Self {
                    language: "no".encode_utf16().collect(),
                    country: country.encode_utf16().collect(),
                    variant: variant.encode_utf16().collect(),
                    ..Self::default()
                });
            }
        }
        candidates.push(Self::default());
        candidates
    }

    fn region_candidates(base: &Self, candidates: &mut Vec<Self>) {
        let mut candidate = base.clone();
        while !candidate.variant.is_empty() {
            candidates.push(candidate.clone());
            let prefix = candidate
                .variant
                .iter()
                .rposition(|&unit| unit == UNDERSCORE)
                .unwrap_or(0);
            candidate.variant.truncate(prefix);
        }
        if !candidate.country.is_empty() {
            candidates.push(candidate.clone());
            candidate.country.clear();
        }
        if !candidate.language.is_empty() || !candidate.script.is_empty() {
            candidates.push(candidate);
        }
    }
}

fn uppercase(unit: u16) -> u16 {
    if (u16::from(b'a')..=u16::from(b'z')).contains(&unit) {
        unit - 32
    } else {
        unit
    }
}

fn lowercase(unit: u16) -> u16 {
    if (u16::from(b'A')..=u16::from(b'Z')).contains(&unit) {
        unit + 32
    } else {
        unit
    }
}

fn alternate_language(language: &[u16]) -> Option<&'static str> {
    match language {
        [105, 119] => Some("he"),
        [104, 101] => Some("iw"),
        [106, 105] => Some("yi"),
        [121, 105] => Some("ji"),
        [105, 110] => Some("id"),
        [105, 100] => Some("in"),
        _ => None,
    }
}

#[cfg(test)]
mod extension_tests {
    use super::{Locale, extension_keys, extension_value, unicode_names, unicode_value};

    #[test]
    fn canonical_names_and_types_stop_at_private_use() {
        let locale = Locale::from_tag(
            "de-z-foo-u-Zulu-alpha-ALPHA-kn-ca-islamic-civil-x-a-u-ca-gregory",
            false,
        );
        let text = locale.extensions.as_deref();
        assert_eq!(extension_keys(text), (1 << 30) | (1 << 33) | (1 << 35));
        assert_eq!(extension_value(text, "X"), Some("a-u-ca-gregory"));
        assert_eq!(extension_value(text, "a"), None);
        assert_eq!(
            unicode_names(text, true).collect::<Vec<_>>(),
            ["alpha", "zulu"]
        );
        assert_eq!(unicode_names(text, false).collect::<Vec<_>>(), ["ca", "kn"]);
        assert_eq!(unicode_value(text, "CA"), Some("islamic-civil"));
        assert_eq!(unicode_value(text, "kn"), Some(""));
        assert_eq!(unicode_value(text, "nu"), None);
    }

    #[test]
    fn private_use_alone_does_not_create_unicode_keys() {
        for text in [None, Some("x-u-ca-japanese")] {
            assert_eq!(unicode_names(text, false).count(), 0);
            assert_eq!(unicode_names(text, true).count(), 0);
            assert_eq!(unicode_value(text, "ca"), None);
        }
    }
}

pub(in crate::runtime_cli) fn available_locales_data(release: i32) -> Result<&'static str> {
    if let Some(rows) = super::super::locale_data::inventory(release, false) {
        return Ok(rows);
    }
    const DATA: [&str; 5] = [
        include_str!(concat!(env!("UNJW_LOCALE_DIR"), "/available-locales-8.txt")),
        include_str!(concat!(env!("UNJW_LOCALE_DIR"), "/available-locales-11.txt")),
        include_str!(concat!(env!("UNJW_LOCALE_DIR"), "/available-locales-17.txt")),
        include_str!(concat!(env!("UNJW_LOCALE_DIR"), "/available-locales-21.txt")),
        include_str!(concat!(env!("UNJW_LOCALE_DIR"), "/available-locales-25.txt")),
    ];
    Ok(DATA[super::string_case::release_index(release)?])
}

pub(in crate::runtime_cli) fn break_locales_data(release: i32) -> Result<&'static str> {
    if let Some(rows) = super::super::locale_data::inventory(release, true) {
        return Ok(rows);
    }
    const DATA: [&str; 5] = [
        include_str!(concat!(env!("UNJW_LOCALE_DIR"), "/break-iterator/locales-8.tsv")),
        include_str!(concat!(env!("UNJW_LOCALE_DIR"), "/break-iterator/locales-11.tsv")),
        include_str!(concat!(env!("UNJW_LOCALE_DIR"), "/break-iterator/locales-17.tsv")),
        include_str!(concat!(env!("UNJW_LOCALE_DIR"), "/break-iterator/locales-21.tsv")),
        include_str!(concat!(env!("UNJW_LOCALE_DIR"), "/break-iterator/locales-25.tsv")),
    ];
    Ok(DATA[super::string_case::release_index(release)?])
}
