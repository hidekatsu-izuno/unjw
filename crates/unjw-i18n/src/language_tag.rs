//! Conversions between Java Locale fields and BCP 47 language tags.

use std::collections::{BTreeMap, BTreeSet};

use super::Locale;

pub fn parse(input: &str) -> Locale {
    let (base, extensions) = parse_parts(input);
    finish(base, extensions)
}

pub fn parse_parts(input: &str) -> (Locale, BTreeMap<u8, String>) {
    let input = grandfathered(input);
    let mut subtags = input.split('-').peekable();
    let mut language = take(&mut subtags, is_language).unwrap_or_default();
    let has_language = !language.is_empty();
    if has_language {
        for index in 0..extlang_limit(language) {
            let Some(extlang) = take(&mut subtags, |text| text.len() == 3 && alphabetic(text))
            else {
                break;
            };
            if index == 0 {
                language = extlang;
            }
        }
    }
    if language.eq_ignore_ascii_case("und") {
        language = "";
    }
    let mut result = Locale {
        language: units(language),
        ..Locale::default()
    };
    let mut variants = Vec::new();
    let mut extensions = BTreeMap::new();
    let mut incomplete_extension = false;
    if has_language {
        result.script = units(take(&mut subtags, is_script).unwrap_or_default());
        result.country = units(take(&mut subtags, is_region).unwrap_or_default());
        while let Some(variant) = take(&mut subtags, is_variant) {
            variants.push(variant);
        }
        while let Some(singleton) = take(&mut subtags, is_extension) {
            let mut extension = Vec::new();
            while let Some(value) = take(&mut subtags, |text| valid(text, 2)) {
                extension.push(value.to_ascii_lowercase());
            }
            if extension.is_empty() {
                incomplete_extension = true;
                break;
            }
            let key = singleton.as_bytes()[0].to_ascii_lowercase();
            extensions.entry(key).or_insert_with(|| {
                if key == b'u' {
                    unicode_extension(&extension)
                } else {
                    extension.join("-")
                }
            });
        }
    }
    if !incomplete_extension && take(&mut subtags, |text| text.eq_ignore_ascii_case("x")).is_some()
    {
        let mut private = Vec::new();
        while let Some(value) = take(&mut subtags, |text| valid(text, 1)) {
            private.push(value);
        }
        if !private.is_empty() {
            extensions.insert(b'x', private.join("-"));
        }
    }
    result.variant = units(&variants.join("_"));
    (result, extensions)
}

// A builder can clear private use without losing the original variant.
// Only move x-lvariant into the variant when creating the Locale snapshot.
pub fn finish(mut result: Locale, mut extensions: BTreeMap<u8, String>) -> Locale {
    if let Some(value) = extensions.remove(&b'x') {
        let mut private: Vec<_> = value.split('-').collect();
        if let Some(start) = private
            .iter()
            .take(private.len().saturating_sub(1))
            .position(|part| part.eq_ignore_ascii_case("lvariant"))
        {
            if !result.variant.is_empty() {
                result.variant.push(super::UNDERSCORE);
            }
            result
                .variant
                .extend(private[start + 1..].join("_").encode_utf16());
            private.truncate(start);
        }
        if !private.is_empty() {
            extensions.insert(b'x', private.join("-").to_ascii_lowercase());
        }
    }
    if !extensions.is_empty() {
        let mut identifiers = Vec::new();
        let private = extensions.remove(&b'x');
        for (key, value) in extensions {
            identifiers.push(format!("{}-{value}", char::from(key)));
        }
        if let Some(private) = private {
            identifiers.push(format!("x-{private}"));
        }
        result.extensions = Some(identifiers.join("-"));
    }
    result
}

pub fn render(locale: Locale) -> String {
    let base = String::from_utf16_lossy(&locale.language);
    let script = String::from_utf16_lossy(&locale.script);
    let region = String::from_utf16_lossy(&locale.country);
    let variant = String::from_utf16_lossy(&locale.variant);
    let (language, variant) = match (base.as_str(), region.as_str(), variant.as_str()) {
        ("no", "NO", "NY") => ("nn", ""),
        ("iw", _, variant) => ("he", variant),
        ("in", _, variant) => ("id", variant),
        ("ji", _, variant) => ("yi", variant),
        (language, _, variant) => (language, variant),
    };
    let has_language = is_language(language);
    let mut parts = Vec::new();
    if has_language {
        parts.push(language);
    }
    if is_script(&script) {
        parts.push(&script);
    }
    if is_region(&region) {
        parts.push(&region);
    }

    let mut private_variant = Vec::new();
    for part in variant.split('_') {
        if !valid(part, 1) {
            break;
        }
        if is_variant(part) && private_variant.is_empty() {
            parts.push(part);
        } else {
            private_variant.push(part);
        }
    }
    let extensions = locale.extensions.as_deref().unwrap_or_default();
    let (regular, private) = if let Some(private) = extensions.strip_prefix("x-") {
        ("", Some(private))
    } else if let Some((regular, private)) = extensions.split_once("-x-") {
        (regular, Some(private))
    } else {
        (extensions, None)
    };
    if !regular.is_empty() {
        parts.push(regular);
    }
    if !has_language && (!parts.is_empty() || private_variant.is_empty() && private.is_none()) {
        parts.insert(0, "und");
    }
    if private.is_some() || !private_variant.is_empty() {
        parts.push("x");
        parts.extend(private);
        if !private_variant.is_empty() {
            parts.push("lvariant");
            parts.extend(private_variant);
        }
    }
    parts.join("-")
}

pub fn unicode_extension(parts: &[String]) -> String {
    let mut parts = parts.iter().map(String::as_str).peekable();
    let mut attributes = BTreeSet::new();
    while let Some(attribute) = take(&mut parts, |text| text.len() >= 3) {
        attributes.insert(attribute);
    }
    let mut keywords = BTreeMap::new();
    while let Some(key) = parts.next() {
        let mut types = Vec::new();
        while let Some(value) = take(&mut parts, |text| text.len() >= 3) {
            types.push(value);
        }
        keywords.entry(key).or_insert(types);
    }
    attributes
        .into_iter()
        .chain(
            keywords
                .into_iter()
                .flat_map(|(key, values)| std::iter::once(key).chain(values)),
        )
        .collect::<Vec<_>>()
        .join("-")
}

fn take<'a>(
    parts: &mut std::iter::Peekable<impl Iterator<Item = &'a str>>,
    predicate: impl FnOnce(&str) -> bool,
) -> Option<&'a str> {
    parts.next_if(|part| predicate(part))
}

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn alphabetic(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_alphabetic())
}

pub fn is_language(text: &str) -> bool {
    (2..=8).contains(&text.len()) && alphabetic(text)
}

// RFC 5646 allows up to three extlangs only after a 2-3 letter language.
fn extlang_limit(language: &str) -> usize {
    if language.len() <= 3 { 3 } else { 0 }
}

pub fn is_script(text: &str) -> bool {
    text.len() == 4 && alphabetic(text)
}

pub fn is_region(text: &str) -> bool {
    text.len() == 2 && alphabetic(text)
        || text.len() == 3 && text.bytes().all(|byte| byte.is_ascii_digit())
}

pub fn is_variant(text: &str) -> bool {
    valid(text, 5) || text.len() == 4 && text.as_bytes()[0].is_ascii_digit() && valid(text, 4)
}

fn is_extension(text: &str) -> bool {
    text.len() == 1 && valid(text, 1) && !text.eq_ignore_ascii_case("x")
}

pub fn valid(text: &str, minimum: usize) -> bool {
    (minimum..=8).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn grandfathered(input: &str) -> &str {
    legacy(input).map_or(input, |(_, replacement)| replacement)
}

fn legacy(input: &str) -> Option<(&'static str, &'static str)> {
    Some(match input.to_ascii_lowercase().as_str() {
        "art-lojban" => ("art-lojban", "jbo"),
        "cel-gaulish" => ("cel-gaulish", "xtg-x-cel-gaulish"),
        "en-gb-oed" => ("en-GB-oed", "en-GB-x-oed"),
        "i-ami" => ("i-ami", "ami"),
        "i-bnn" => ("i-bnn", "bnn"),
        "i-default" => ("i-default", "en-x-i-default"),
        "i-enochian" => ("i-enochian", "und-x-i-enochian"),
        "i-hak" => ("i-hak", "hak"),
        "i-klingon" => ("i-klingon", "tlh"),
        "i-lux" => ("i-lux", "lb"),
        "i-mingo" => ("i-mingo", "see-x-i-mingo"),
        "i-navajo" => ("i-navajo", "nv"),
        "i-pwn" => ("i-pwn", "pwn"),
        "i-tao" => ("i-tao", "tao"),
        "i-tay" => ("i-tay", "tay"),
        "i-tsu" => ("i-tsu", "tsu"),
        "no-bok" => ("no-bok", "nb"),
        "no-nyn" => ("no-nyn", "nn"),
        "sgn-be-fr" => ("sgn-BE-FR", "sfb"),
        "sgn-be-nl" => ("sgn-BE-NL", "vgt"),
        "sgn-ch-de" => ("sgn-CH-DE", "sgg"),
        "zh-guoyu" => ("zh-guoyu", "cmn"),
        "zh-hakka" => ("zh-hakka", "hak"),
        "zh-min" => ("zh-min", "nan-x-zh-min"),
        "zh-min-nan" => ("zh-min-nan", "nan"),
        "zh-xiang" => ("zh-xiang", "hsn"),
        _ => return None,
    })
}

/// Case folding preserves the original order, repeated extensions and variant
/// spelling. Constructing a Locale first would lose all three.
pub fn case_fold(units: &[u16]) -> Result<String, (usize, Vec<u16>)> {
    let input = String::from_utf16_lossy(units);
    let input = input.as_str();
    if let Some((canonical, _)) = legacy(input) {
        return Ok(canonical.to_owned());
    }
    let mut parts = input.split('-').peekable();
    let mut output = String::with_capacity(input.len());
    let mut preserve = false;
    if let Some(language) = take(&mut parts, is_language) {
        output.push_str(&language.to_ascii_lowercase());
        for _ in 0..extlang_limit(language) {
            let Some(tag) = take(&mut parts, |tag| tag.len() == 3 && alphabetic(tag)) else {
                break;
            };
            output.push('-');
            output.push_str(&tag.to_ascii_lowercase());
        }
        if let Some(script) = take(&mut parts, is_script) {
            output.push('-');
            output.push(script.as_bytes()[0].to_ascii_uppercase() as char);
            output.push_str(&script[1..].to_ascii_lowercase());
        }
        if let Some(region) = take(&mut parts, is_region) {
            output.push('-');
            output.push_str(&region.to_ascii_uppercase());
        }
        while let Some(variant) = take(&mut parts, is_variant) {
            output.push('-');
            output.push_str(variant);
        }
        while let Some(key) = take(&mut parts, is_extension) {
            if !parts.peek().is_some_and(|tag| valid(tag, 2)) {
                return Err((
                    output.len() + 1,
                    format!("Incomplete extension '{key}'")
                        .encode_utf16()
                        .collect(),
                ));
            }
            output.push('-');
            append_extension(&mut output, key, &mut preserve);
            while let Some(value) = take(&mut parts, |tag| valid(tag, 2)) {
                output.push('-');
                append_extension(&mut output, value, &mut preserve);
            }
        }
    }
    if let Some(key) = take(&mut parts, |tag| tag.eq_ignore_ascii_case("x")) {
        if !output.is_empty() {
            output.push('-');
        }
        if !parts.peek().is_some_and(|tag| valid(tag, 1)) {
            return Err((
                output.len(),
                "Incomplete privateuse".encode_utf16().collect(),
            ));
        }
        append_extension(&mut output, key, &mut preserve);
        while let Some(value) = take(&mut parts, |tag| valid(tag, 1)) {
            output.push('-');
            append_extension(&mut output, value, &mut preserve);
        }
    }
    if let Some(invalid) = parts.next() {
        // All preceding subtags are ASCII, so this is also a UTF-16 index.
        let index = output.len() + usize::from(!output.is_empty());
        let message = if invalid.is_empty() {
            "Empty subtag".encode_utf16().collect()
        } else {
            // Preserve the original Java characters, including unpaired surrogates.
            "Invalid subtag: "
                .encode_utf16()
                .chain(
                    units[index..]
                        .iter()
                        .copied()
                        .take_while(|&ch| ch != u16::from(b'-')),
                )
                .collect()
        };
        return Err((index, message));
    }
    Ok(output)
}

fn append_extension(output: &mut String, value: &str, preserve: &mut bool) {
    let start = output.len();
    output.push_str(value);
    if !*preserve {
        output[start..].make_ascii_lowercase();
        *preserve = value == "lvariant";
    }
}

#[cfg(test)]
mod tests {
    use super::case_fold;

    #[test]
    fn preserves_variants_legacy_names_and_extension_order() {
        for (input, expected) in [
            ("sgn-be-fr", "sgn-BE-FR"),
            ("zh-CMN-hant-cn-PosIX", "zh-cmn-Hant-CN-PosIX"),
            (
                "en-Z-TEST-A-ABC-x-lvariant-MixEd",
                "en-z-test-a-abc-x-lvariant-MixEd",
            ),
            ("X-PrivATE", "x-private"),
        ] {
            assert_eq!(
                case_fold(&input.encode_utf16().collect::<Vec<_>>()).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn reports_first_bad_subtag_without_replacing_java_code_units() {
        for (tag, index) in [
            ("", 0),
            ("en-", 3),
            ("de-u", 3),
            ("fr-CA-x-!", 6),
            ("en-US-?", 6),
        ] {
            let result = case_fold(&tag.encode_utf16().collect::<Vec<_>>());
            assert_eq!(result.unwrap_err().0, index);
        }
        let (index, message) = case_fold(&[101, 110, 45, 0xd800, 45, 120]).unwrap_err();
        assert_eq!(index, 3);
        assert_eq!(message.last(), Some(&0xd800));
    }
}
