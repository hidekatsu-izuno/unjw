//! Locale values, BCP 47 language tags, bundle candidates and pattern translation.
pub mod language_tag;

type Characters = Vec<u16>;
const UNDERSCORE: u16 = b'_' as u16;

#[derive(Clone, Default, Eq, Hash, PartialEq)]
pub struct Locale {
    pub language: Characters,
    pub script: Characters,
    pub country: Characters,
    pub variant: Characters,
    pub extensions: Option<String>,
}

impl Locale {
    pub fn fields(self) -> [Characters; 4] {
        [self.language, self.script, self.country, self.variant]
    }

    pub fn from_tag(tag: &str, old_codes: bool) -> Self {
        language_tag::parse(tag).normalized(old_codes)
    }

    pub fn from_components(parts: [&str; 4]) -> Self {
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

    pub fn normalized(mut self, old_language_codes: bool) -> Self {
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

    pub fn compatibility_extensions(&self) -> Option<String> {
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

    pub fn legacy_text(self) -> Characters {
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

    pub fn bundle_name(&self, base: &[u16]) -> Characters {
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

    pub fn candidates(mut self, legacy: bool) -> Vec<Self> {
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

    pub fn region_candidates(base: &Self, candidates: &mut Vec<Self>) {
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

pub fn lowercase(unit: u16) -> u16 {
    if (u16::from(b'A')..=u16::from(b'Z')).contains(&unit) {
        unit + 32
    } else {
        unit
    }
}

pub fn alternate_language(language: &[u16]) -> Option<&'static str> {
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

pub fn translate_pattern(pattern: &[u16], local: &[u16], apply: bool) -> std::result::Result<Vec<u16>, String> {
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
#[test]
fn pattern_quotes_preserve_literal_letters() {
    let units = |s: &str| s.encode_utf16().collect::<Vec<_>>();
    let local = units("GX");
    assert_eq!(translate_pattern(&units("X 'X'"), &local, true).unwrap(), units("y 'X'"));
    assert!(translate_pattern(&units("'"), &local, false).is_err());
}
