//! Preferred Servlet request locales, ordered by HTTP Accept-Language quality.

use hyper::header;
use wasmtime::{Caller, Result, Rooted, StructRef};

use crate::runtime_cli::archive::locale::{Locale, allocate_locales, old_language_codes};

use super::{GuestArray, Host, active};

// Tomcat reads this flag when its Request class is initialized. Capture it
// once for the deployment, before application code can mutate properties.
pub(super) fn standard_parser(environment: &[(String, String)]) -> bool {
    const PROPERTY: &str = "org.apache.tomcat.util.http.parser.StandardAcceptLanguageParser";
    environment
        .iter()
        .rev()
        .find(|(name, _)| {
            name.strip_prefix(unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX) == Some(PROPERTY)
        })
        .is_some_and(|(_, value)| value.eq_ignore_ascii_case("true"))
}

pub(super) fn limited_locales(
    mut caller: Caller<'_, Host>,
    token: i64,
    release: i32,
    layout: Rooted<StructRef>,
    text: Rooted<StructRef>,
    chars: GuestArray,
    array: GuestArray,
) -> Result<(GuestArray, Option<GuestArray>)> {
    let limit = caller.data().max_accept_languages;
    let mut values = collect(&mut caller, token, release, limit);
    let error = if limit >= 0 && values.len() > limit as usize {
        values.truncate(limit as usize);
        let message = format!(
            "More than the maximum allowed number of locales, [{limit}], were detected. Use the maxLocaleCount attribute of the connector to resolve this if the application should accept more locales."
        );
        Some(super::char_array(
            &mut caller,
            &chars,
            message.encode_utf16(),
        )?)
    } else {
        None
    };
    let array = allocate_locales(
        caller,
        layout,
        text,
        chars,
        array,
        values.into_iter().map(Ok),
    )?;
    Ok((array, error))
}

fn collect(caller: &mut Caller<'_, Host>, token: i64, release: i32, limit: i32) -> Vec<Locale> {
    let standard = caller.data().standard_accept_language;
    let old_codes = old_language_codes(&caller.data().archive, release);
    let mut preferences: Vec<_> = active(caller, token)
        .into_iter()
        .flat_map(|exchange| exchange.request_headers.get_all(header::ACCEPT_LANGUAGE))
        .flat_map(|value| value.as_bytes().split(|&byte| byte == b','))
        .filter_map(|member| std::str::from_utf8(member).ok())
        .flat_map(preferences)
        // Tomcat reads one extra positive-weight entry before sorting.
        .take(usize::try_from(limit).map_or(usize::MAX, |n| n + 1))
        .map(|(quality, tag)| {
            let locale = if standard {
                Locale::from_tag(tag, old_codes)
            } else {
                let parts = locale_parts(tag, old_codes);
                Locale::from_components(parts.each_ref().map(String::as_str))
            };
            (quality, locale)
        })
        .collect();
    preferences.sort_by_key(|(quality, _)| std::cmp::Reverse(*quality));
    preferences.into_iter().map(|(_, locale)| locale).collect()
}

fn preferences(mut member: &str) -> impl Iterator<Item = (u16, &str)> {
    // Tomcat reads another token after whitespace when a comma is missing.
    // A weight consumes the rest of the member, even if it is malformed.
    std::iter::from_fn(move || {
        member = member.trim_start_matches([' ', '\t']);
        let end = member.bytes().take_while(|&byte| is_token(byte)).count();
        if end == 0 {
            return None;
        }
        let (tag, remainder) = member.split_at(end);
        member = remainder.trim_start_matches([' ', '\t']);
        let weight = if let Some(parameter) = member.strip_prefix(';') {
            member = "";
            quality(parameter.trim_matches([' ', '\t']))?
        } else {
            1000
        };
        (weight != 0).then_some((weight, tag))
    })
}

fn is_token(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte)
}

fn quality(parameter: &str) -> Option<u16> {
    if parameter.is_empty() {
        return Some(1000);
    }
    let value = parameter
        .strip_prefix('q')?
        .trim_start_matches([' ', '\t'])
        .strip_prefix('=')?
        .trim_start_matches([' ', '\t']);
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    let whole = match whole {
        "0" => 0,
        "1" => 1000,
        _ => return None,
    };
    if !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let fraction = fraction
        .bytes()
        .take(3)
        .zip([100, 10, 1])
        .fold(0_u16, |weight, (digit, place)| {
            weight + u16::from(digit - b'0') * place
        });
    let weight = whole + fraction;
    (weight <= 1000).then_some(weight)
}

fn locale_parts(tag: &str, old_codes: bool) -> [String; 4] {
    let mut subtags = tag.split('-');
    let Some(language) = subtags
        .next()
        .filter(|part| (2..=8).contains(&part.len()) && ascii_letters(part))
    else {
        return Default::default();
    };
    let mut language = language.to_ascii_lowercase();
    language = match (language.as_str(), old_codes) {
        ("he", true) => "iw".into(),
        ("id", true) => "in".into(),
        ("yi", true) => "ji".into(),
        ("iw", false) => "he".into(),
        ("in", false) => "id".into(),
        ("ji", false) => "yi".into(),
        _ => language,
    };
    let mut country = String::new();
    let mut variant = String::new();
    let mut first_script = true;
    for subtag in subtags {
        let length = subtag.len();
        if country.is_empty()
            && (length == 2 && ascii_letters(subtag)
                || length == 3 && subtag.bytes().all(|byte| byte.is_ascii_digit()))
        {
            country = subtag.to_ascii_uppercase();
            continue;
        }
        let legacy_script =
            first_script && country.is_empty() && length == 4 && ascii_letters(subtag);
        let variant_tag = ((5..=8).contains(&length)
            || length == 4 && subtag.as_bytes()[0].is_ascii_digit())
            && subtag.bytes().all(|byte| byte.is_ascii_alphanumeric());
        if !legacy_script && !variant_tag {
            break;
        }
        if variant.len() + length < 64 {
            if !variant.is_empty() {
                variant.push('_');
            }
            if legacy_script {
                variant.push_str(&subtag.to_ascii_uppercase());
            } else {
                variant.push_str(subtag);
            }
        }
        if legacy_script {
            first_script = false;
        }
    }
    // The default Tomcat parser maps the script to the legacy variant, if present.
    [language, String::new(), country, variant]
}

fn ascii_letters(subtag: &str) -> bool {
    subtag.bytes().all(|byte| byte.is_ascii_alphabetic())
}
