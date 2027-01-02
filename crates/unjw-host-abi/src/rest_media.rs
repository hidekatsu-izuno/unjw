//! Response media types shared by the WAR compiler and the HTTP runtime.
use std::cmp::Reverse;

struct Range<'a> {
    main: &'a str,
    sub: &'a str,
    quality: u16,
    parameters: Vec<&'a str>,
}

pub fn parts(value: &str, separator: char) -> impl Iterator<Item = &str> {
    let mut quoted = false;
    let mut escape = false;
    value
        .split(move |ch| {
            if escape {
                escape = false;
            } else if ch == '\\' && quoted {
                escape = true;
            } else if ch == '"' {
                quoted = !quoted;
            } else if !quoted && ch == separator {
                return true;
            }
            false
        })
        .map(str::trim)
}

fn token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'+-.^_`|~".contains(&b))
}

fn quality(value: &str) -> Option<u16> {
    let (whole, decimal) = value.split_once('.').unwrap_or((value, ""));
    if decimal.len() > 3 || !decimal.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut score = match whole {
        "0" => 0,
        "1" => 1000,
        _ => return None,
    };
    for (digit, scale) in decimal.bytes().zip([100, 10, 1]) {
        score += u16::from(digit - b'0') * scale;
    }
    (score <= 1000).then_some(score)
}

impl<'a> Range<'a> {
    fn parse(value: &'a str, server: bool) -> Option<Self> {
        if value.chars().any(|c| c.is_control() && c != '\t') {
            return None;
        }
        let mut fields = parts(value, ';');
        let (main, sub) = fields.next()?.split_once('/')?;
        if !(token(main) || main == "*" && sub == "*") || !(token(sub) || sub == "*") {
            return None;
        }
        let mut range = Self {
            main,
            sub,
            quality: 1000,
            parameters: Vec::new(),
        };
        for field in fields {
            let (name, value) = field.split_once('=')?;
            let name = name.trim();
            let value = value.trim();
            if !token(name) || value.is_empty() {
                return None;
            }
            if name.eq_ignore_ascii_case(if server { "qs" } else { "q" }) {
                range.quality = quality(value)?;
            } else if server {
                range.parameters.push(field);
            }
        }
        Some(range)
    }

    fn specificity(&self) -> u8 {
        u8::from(self.main != "*") + u8::from(self.sub != "*")
    }

    fn matches(&self, other: &Self) -> bool {
        let compatible = |a: &str, b: &str| a == "*" || b == "*" || a.eq_ignore_ascii_case(b);
        compatible(self.main, other.main) && compatible(self.sub, other.sub)
    }
}

/// The first line records the entity writer's fallback. No header or
/// annotation value can introduce an extra candidate via a newline.
pub fn encode(default: &str, offers: &[String]) -> Option<String> {
    let mut encoded = default.to_owned();
    for offer in offers {
        Range::parse(offer, true)?;
        encoded.push('\n');
        encoded.push_str(offer);
    }
    if offers.is_empty() {
        encoded.push_str("\n*/*");
    }
    Some(encoded)
}

pub fn equivalent_offers(left: &str, right: &str) -> bool {
    let key = |encoded: &str| {
        let mut media = encoded
            .lines()
            .skip(1)
            .map(|s| s.trim().to_ascii_lowercase())
            .collect::<Vec<_>>();
        media.sort_unstable();
        media.dedup();
        media
    };
    key(left) == key(right)
}

/// Resolve Accept in the caller's request, after Servlet filters have run.
/// Only validated type tokens and server-declared parameters reach the response.
pub fn select(accept: &str, encoded: &str) -> Option<String> {
    render(negotiate(&accepted(accept), encoded)?, encoded)
}

fn render(choice: Choice<'_>, encoded: &str) -> Option<String> {
    let mut media = format!("{}/{}", choice.main, choice.sub);
    let mut charset = false;
    for parameter in choice.parameters {
        charset |= parameter
            .split_once('=')?
            .0
            .trim()
            .eq_ignore_ascii_case("charset");
        media.push(';');
        media.push_str(parameter);
    }
    if !charset && encoded.starts_with("text/plain;charset=UTF-8\n") {
        media.push_str(";charset=UTF-8");
    }
    Some(media)
}

fn weighted(item: &str, language: bool) -> Option<(&str, u16)> {
    let mut fields = parts(item, ';');
    let tag = fields.next()?;
    if tag != "*"
        && if language {
            !tag.split('-').all(|s| {
                !s.is_empty() && s.len() <= 8 && s.bytes().all(|b| b.is_ascii_alphanumeric())
            })
        } else {
            !token(tag)
        }
    {
        return None;
    }
    let q = fields.try_fold(1000, |_, field| {
        let (key, value) = field.split_once('=')?;
        if !key.trim().eq_ignore_ascii_case("q") {
            return None;
        }
        quality(value.trim())
    })?;
    Some((tag, q))
}

fn weight(values: &[(&str, u16)], value: &str, language: bool) -> u16 {
    values
        .iter()
        .filter(|(key, _)| {
            *key == "*"
                || value.eq_ignore_ascii_case(key)
                || (language
                    && value.as_bytes().get(key.len()) == Some(&b'-')
                    && value[..key.len()].eq_ignore_ascii_case(key))
        })
        .map(|(key, q)| (if *key == "*" { 0 } else { key.len() }, *q))
        .max()
        .map(|v| v.1)
        .unwrap_or_else(|| {
            if !language && value.eq_ignore_ascii_case("identity") {
                1000
            } else {
                0
            }
        })
}

/// Each triple is a Variant's media type, language and content coding.
/// Use the most specific client range before comparing combined qualities.
pub fn select_variant(
    media: Option<&str>,
    language: Option<&str>,
    encoding: Option<&str>,
    variants: &[Option<String>],
) -> Option<usize> {
    let ranges = accepted(media.unwrap_or("*/*"));
    let languages = parts(language.unwrap_or("*"), ',')
        .filter_map(|v| weighted(v, true))
        .collect::<Vec<_>>();
    let codings = parts(encoding.unwrap_or("*"), ',')
        .filter_map(|v| weighted(v, false))
        .collect::<Vec<_>>();
    variants
        .chunks_exact(3)
        .enumerate()
        .filter_map(|(i, values)| {
            let mut explicit = 0;
            let mut score = 1u64;
            if let Some(value) = &values[0] {
                let offer = Range::parse(value, true)?;
                let (_, q) = ranges
                    .iter()
                    .filter(|r| r.matches(&offer))
                    .map(|r| (r.specificity(), r.quality))
                    .max()?;
                score *= u64::from(q) * u64::from(offer.quality);
                explicit += offer.specificity();
            } else {
                score *= 1_000_000;
            }
            if let Some(lang) = &values[1] {
                let lang = lang.replace('_', "-");
                score *= u64::from(weight(&languages, &lang, true));
                explicit += 1;
            } else {
                score *= 1000;
            }
            let coding = values[2].as_deref().unwrap_or("identity");
            score *= u64::from(weight(&codings, coding, false));
            explicit += u8::from(values[2].is_some());
            (score > 0).then_some((score, explicit, Reverse(i)))
        })
        .max()
        .map(|(_, _, Reverse(index))| index)
}

/// Request filters see a preference-ordered list. Keep equally ranked entries
/// in wire order and keep media parameters (including q) for the header delegate.
pub fn preferences(header: &str, languages: bool) -> Vec<&str> {
    if header.trim().is_empty() {
        return vec![if languages { "*" } else { "*/*" }];
    }
    let mut values = Vec::new();
    for item in parts(header, ',') {
        let (value, q, specificity) = if languages {
            let Some((tag, q)) = weighted(item, true) else {
                continue;
            };
            (tag, q, u8::from(tag != "*"))
        } else {
            let Some(range) = Range::parse(item, false) else {
                continue;
            };
            (item, range.quality, range.specificity())
        };
        values.push((Reverse((q, specificity)), value));
    }
    values.sort_by_key(|entry| entry.0);
    values.into_iter().map(|(_, value)| value).collect()
}

fn accepted(accept: &str) -> Vec<Range<'_>> {
    let accept = if accept.trim().is_empty() {
        "*/*"
    } else {
        accept
    };
    parts(accept, ',')
        .filter_map(|v| Range::parse(v, false))
        .collect()
}

type Rank = (u16, u16, u8, u8, Reverse<usize>);

struct Choice<'a> {
    rank: Rank,
    main: &'a str,
    sub: &'a str,
    parameters: Vec<&'a str>,
}

// Compare borrowed tokens so losing methods do not allocate response strings.
fn negotiate<'a>(ranges: &[Range<'a>], encoded: &'a str) -> Option<Choice<'a>> {
    let mut lines = encoded.lines();
    let fallback = lines.next()?;
    let default = Range::parse(fallback, true)?;
    let mut best: Option<Choice<'_>> = None;
    for offer in lines {
        let server = Range::parse(offer, true)?;
        // RFC 9110 sections 12.4.2 and 12.5.1. A general wildcard cannot
        // re-enable a more specific representation that the client excluded.
        if server.quality == 0 {
            continue;
        }
        // For a wildcard offer, two wildcard ranges can resolve only
        // to the default writer type. Concrete client ranges win directly.
        let target = if server.specificity() == 2 {
            &server
        } else {
            &default
        };
        let specificity = ranges
            .iter()
            .filter(|r| target.matches(r))
            .map(Range::specificity)
            .max()
            .unwrap_or(0);
        for (i, client) in ranges.iter().enumerate() {
            if client.quality == 0 || client.specificity() < specificity || !server.matches(client)
            {
                continue;
            }
            let rank = (
                client.quality,
                server.quality,
                client.specificity(),
                server.specificity(),
                Reverse(i),
            );
            if best.as_ref().is_some_and(|choice| choice.rank >= rank) {
                continue;
            }
            let main = if client.main != "*" {
                client.main
            } else if server.main != "*" {
                server.main
            } else {
                default.main
            };
            let sub = if client.sub != "*" {
                client.sub
            } else if server.sub != "*" {
                server.sub
            } else if server.main == "*" && main.eq_ignore_ascii_case(default.main) {
                default.sub
            } else {
                continue;
            };
            best = Some(Choice {
                rank,
                main,
                sub,
                parameters: server.parameters.clone(),
            });
        }
    }
    best
}

/// Each method has one line of request types followed by its encoded output
/// types. The compiler only emits validated, nonempty media type lines.
pub fn candidate(consumes: &[String], media: &str) -> String {
    let request = if consumes.is_empty() {
        "*/*".to_owned()
    } else {
        consumes.join(",")
    };
    format!("{request}\n{media}")
}

pub const UNSUPPORTED: i32 = -415;
pub const UNACCEPTABLE: i32 = -406;

/// Select a method before reading the request entity. Negative results
/// distinguish an unsupported request from an unacceptable response.
pub fn resource(content: &str, accept: &str, candidates: &str) -> i32 {
    choose(
        content,
        accept,
        candidates
            .split("\n\n")
            .map(|method| method.split_once('\n')),
    )
    .map_or_else(|status| status, |(index, _, _)| index as i32)
}

/// Standalone routes store their plans separately. Reuse the winning
/// negotiation so the Accept list is parsed only once for all overloads.
pub fn select_method<'a>(
    content: &str,
    accept: &'a str,
    candidates: impl Iterator<Item = (&'a str, &'a str)>,
) -> Result<(usize, String), i32> {
    let (index, choice, encoded) = choose(content, accept, candidates.map(Some))?;
    Ok((index, render(choice, encoded).ok_or(UNACCEPTABLE)?))
}

fn choose<'a>(
    content: &str,
    accept: &'a str,
    candidates: impl Iterator<Item = Option<(&'a str, &'a str)>>,
) -> Result<(usize, Choice<'a>, &'a str), i32> {
    let actual =
        Range::parse(content.split(';').next().unwrap_or("").trim(), false).ok_or(UNSUPPORTED)?;
    let ranges = accepted(accept);
    let mut failure = UNSUPPORTED;
    let mut best = None;
    for (index, method) in candidates.enumerate() {
        let Some((inputs, outputs)) = method else {
            continue;
        };
        let Some(specificity) = inputs
            .split(',')
            .filter_map(|input| Range::parse(input, true))
            .filter(|input| input.matches(&actual))
            .map(|input| input.specificity())
            .max()
        else {
            continue;
        };
        failure = UNACCEPTABLE;
        if let Some(choice) = negotiate(&ranges, outputs) {
            let score = (specificity, choice.rank);
            if best.as_ref().is_none_or(|(old, _)| score > *old) {
                best = Some((score, (index, choice, outputs)));
            }
        }
    }
    best.map(|(_, selected)| selected).ok_or(failure)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_honor_specific_exclusions_and_language_fallback() {
        let offers = [
            Some("text/plain".into()),
            Some("ja_JP".into()),
            None,
            Some("application/json".into()),
            Some("fr".into()),
            Some("gzip".into()),
        ];
        assert_eq!(
            select_variant(None, Some("ja,fr;q=0.5"), None, &offers),
            Some(0)
        );
        assert_eq!(
            select_variant(Some("*/*,text/plain;q=0"), None, None, &offers),
            Some(1)
        );
        assert_eq!(
            select_variant(Some("text/plain"), None, Some("gzip,identity;q=0"), &offers),
            None
        );
    }

    #[test]
    fn request_preferences_preserve_quoted_values_and_ties() {
        let media = r#"text/*;q=0.8, text/csv;note="a,b";q=0.8, application/json"#;
        assert_eq!(
            preferences(media, false),
            [
                "application/json",
                r#"text/csv;note="a,b";q=0.8"#,
                "text/*;q=0.8"
            ]
        );
        assert_eq!(
            preferences("en;q=0.2, ja, fr;q=1.0, *;q=0.1", true),
            ["ja", "fr", "en", "*"]
        );
        assert_eq!(preferences("", false), ["*/*"]);
        assert_eq!(preferences("", true), ["*"]);
    }

    #[test]
    fn representations_share_selection_and_keep_original_index() {
        let candidates = [
            ("text/*", "application/octet-stream\ntext/plain"),
            ("text/plain", "application/octet-stream\napplication/json"),
            (
                "text/plain",
                "application/octet-stream\ntext/plain;charset=ISO-8859-1",
            ),
        ];
        let input = "text/plain;charset=UTF-8";
        let select =
            |content: &str, accept: &str| select_method(content, accept, candidates.into_iter());
        assert_eq!(
            select(input, "application/json"),
            Ok((1, "application/json".into()))
        );
        assert_eq!(
            select(input, "application/json;q=0, */*"),
            Ok((2, "text/plain;charset=ISO-8859-1".into()))
        );
        assert_eq!(select(input, "image/png"), Err(UNACCEPTABLE));
        assert_eq!(select("image/png", "*/*"), Err(UNSUPPORTED));
        assert!(equivalent_offers(
            "application/octet-stream\ntext/plain\napplication/json",
            "application/json\nAPPLICATION/JSON\ntext/plain"
        ));
    }

    #[test]
    fn rest_media_resource_selection() {
        let text = encode("text/plain;charset=UTF-8", &["text/plain".into()]).unwrap();
        let json = encode("application/json", &["application/json".into()]).unwrap();
        let options = [
            candidate(&["text/*".into()], &text),
            candidate(&["text/plain".into()], &text),
            candidate(&["text/plain".into()], &json),
        ]
        .join("\n\n");
        assert_eq!(resource("text/html", "*/*", &options), 0);
        assert_eq!(
            resource("TEXT/PLAIN; charset=UTF-8", "text/plain", &options),
            1
        );
        assert_eq!(resource("text/plain", "application/json", &options), 2);
        assert_eq!(
            resource("text/html", "application/json", &options),
            UNACCEPTABLE
        );
        assert_eq!(resource("image/jpeg", "image/png", &options), UNSUPPORTED);
    }

    #[test]
    fn rest_media_parameters_and_quoted_delimiters() {
        let encoded = encode(
            "text/plain;charset=UTF-8",
            &[
                "text/plain; charset=ISO-8859-1;qs=0.5".into(),
                "application/json;profile=\"a,b;c\"".into(),
            ],
        )
        .unwrap();
        assert_eq!(
            select("*/*", &encoded).as_deref(),
            Some("application/json;profile=\"a,b;c\";charset=UTF-8")
        );
        assert_eq!(
            select(
                "text/plain;note=\"x,y\";q=0.8,application/json;q=0.1",
                &encoded
            )
            .as_deref(),
            Some("text/plain;charset=ISO-8859-1")
        );
        assert_eq!(select("image/*", &encoded), None);
    }

    #[test]
    fn exclusions_override_wildcards() {
        for offers in [vec![], vec!["text/plain".into()]] {
            let encoded = encode("text/plain;charset=UTF-8", &offers).unwrap();
            assert_eq!(select("text/plain;q=0, */*", &encoded), None);
            assert_eq!(select("text/*;q=0, */*", &encoded), None);
            assert!(select("text/plain, text/*;q=0", &encoded).is_some());
        }
        let disabled = encode("text/plain", &["text/plain;qs=0".into()]).unwrap();
        assert_eq!(select("*/*", &disabled), None);
    }

    #[test]
    fn rest_media_wildcards_and_invalid_candidates() {
        let encoded = encode("text/plain;charset=UTF-8", &["text/*".into()]).unwrap();
        assert_eq!(select("", &encoded), None);
        assert_eq!(
            select("text/csv", &encoded).as_deref(),
            Some("text/csv;charset=UTF-8")
        );
        assert_eq!(select("text/csv;q=1.001", &encoded), None);
        assert_eq!(select("text/invalid header", &encoded), None);
        assert_eq!(
            encode("text/plain", &["text/plain\r\nInjected: bad".into()]),
            None
        );
    }
}
