//! Resolve Swing selector strings against the same CSS parser as HTML views.
use super::{CSS, CSSParser, StyleSheet, matches_selector};
use crate::text::html::{Attributes, Tag};
pub mod format;
mod presentation;
pub const HTML_NUMBER: i32 = 9;
pub const VIEW_LENGTH: i32 = 10;
pub const PRESENTATION: i32 = 4;
pub const DECLARATION: i32 = 0;
pub const RULE: i32 = 1;
pub const PROPERTY: i32 = 2;
pub const HTML_PROPERTY: i32 = 3;
pub const COLOR: i32 = 0;
pub const BASE: i32 = 1;
pub const SIZE: i32 = 2;
pub const INDEX: i32 = 3;
pub const WEIGHT: i32 = 4;
pub const FONT_SIZE: i32 = 5;
pub const VALID_COLOR: i32 = 6;
pub const BOX_LENGTH: i32 = 7;
pub const BORDER_LENGTH: i32 = 8;

fn parse_part(text: &str) -> (Tag, Attributes) {
    let mut attrs = Attributes::new();
    let cut = text.find(['#', '.']).unwrap_or(text.len());
    let mut rest = &text[cut..];
    while !rest.is_empty() {
        let kind = if rest.starts_with('#') { "id" } else { "class" };
        rest = &rest[1..];
        let cut = rest.find(['#', '.']).unwrap_or(rest.len());
        let attr = attrs.entry(kind.into()).or_default();
        if !attr.is_empty() {
            attr.push(' ');
        }
        attr.push_str(&rest[..cut]);
        rest = &rest[cut..];
    }
    (Tag(text[..cut].to_owned()), attrs)
}
fn selector_matches(selector: &str, path: &[(Tag, Attributes)]) -> bool {
    let mut required = selector.split_whitespace().rev();
    let mut path = path.iter().rev();
    let Some((tag, attrs)) = path.next() else {
        return false;
    };
    if !required
        .next()
        .is_some_and(|part| matches_selector(part, tag, attrs))
    {
        return false;
    }
    required.all(|part| path.any(|(tag, attrs)| matches_selector(part, tag, attrs)))
}
pub fn parse(source: &str, arg: &str, mode: i32) -> Attributes {
    match mode {
        PRESENTATION => presentation::translate(source, arg),
        DECLARATION => CSSParser::declaration(source),
        RULE => {
            let path: Vec<_> = arg.split_whitespace().map(parse_part).collect();
            let mut rules: Vec<_> = CSSParser::rules(source)
                .into_iter()
                .filter(|(s, _)| selector_matches(s, &path))
                .collect();
            rules.sort_by_key(|(s, _)| StyleSheet::specificity(s));
            let mut out = Attributes::new();
            for (_, attrs) in rules {
                out.extend(attrs);
            }
            out
        }
        PROPERTY | HTML_PROPERTY => CSSParser::declaration(&format!("{source}: {arg}")),
        _ => Attributes::new(),
    }
}
fn color(text: &str) -> Option<i32> {
    // The HTML palette differs slightly from the generic CSS names.
    match text.to_ascii_lowercase().as_str() {
        "" => return Some(0xff000000u32 as i32),
        "orange" => return Some(0xffff8000u32 as i32),
        "cyan" | "magenta" | "grey" | "transparent" => return None,
        _ => {}
    }
    if let Some(values) = text.strip_prefix("rgba(") {
        let mut parts = values.trim_end_matches(')').split(',');
        let mut code = 0u32;
        for _ in 0..3 {
            let v = parts.next()?.trim();
            let channel = if let Some(p) = v.strip_suffix('%') {
                p.parse::<f32>().ok()? * 255. / 100.
            } else {
                v.parse::<f32>().ok()?
            };
            code = code * 256 + channel.clamp(0., 255.).round() as u32;
        }
        let alpha = parts.next()?.trim().parse::<f32>().ok()?;
        if !(0.0..=1.0).contains(&alpha) {
            return None;
        }
        return Some((code | (((alpha * 255.).round() as u32) << 24)) as i32);
    }
    if text.trim() != text {
        return None;
    }
    if let Some(code) = CSS::color(text) {
        return Some(code as i32);
    }
    // HTML accepts a bare hexadecimal number, and reads at most six
    // characters after '#'. Invalid UTF-8 slice boundaries are rejected.
    let digits = if let Some(hex) = text.strip_prefix('#') {
        hex.get(..hex.len().min(6))?
    } else {
        text
    };
    let value = i32::from_str_radix(digits, 16).ok()?;
    Some(value | 0xff000000u32 as i32)
}
pub fn number(text: &str, mode: i32, base: i32, points: f32) -> i32 {
    let mut sheet = StyleSheet::default();
    sheet.base_size = base;
    match mode {
        HTML_NUMBER => text.parse::<i32>().unwrap_or(base),
        VIEW_LENGTH => CSS::length(text, base as f32, points, false).map_or(-1, |n| n as i32),
        BOX_LENGTH | BORDER_LENGTH => {
            let value = match (mode, text) {
                (BORDER_LENGTH, "thin") => 1.,
                (BORDER_LENGTH, "medium") => 2.,
                (BORDER_LENGTH, "thick") => 4.,
                _ => CSS::length(text, 0., 0., mode == BORDER_LENGTH).unwrap_or(0.),
            };
            value.to_bits() as i32
        }
        COLOR => color(text).unwrap_or_default(),
        VALID_COLOR => i32::from(color(text).is_some()),
        BASE => {
            if sheet.set_base_font_size(text) {
                sheet.base_size
            } else {
                i32::MIN
            }
        }
        SIZE => sheet.point_size(text).unwrap_or(i32::MIN),
        INDEX => StyleSheet::index_of_size(points) as i32,
        WEIGHT => i32::from(
            text == "bold" || text == "bolder" || text.parse::<i32>().is_ok_and(|v| v >= 600),
        ),
        FONT_SIZE => match text {
            "1" | "2" | "3" | "4" | "5" | "6" | "7" => sheet.point_size(text).unwrap_or(12),
            "xx-small" => 8,
            "x-small" => 10,
            "small" => 12,
            "medium" => 14,
            "large" => 18,
            "x-large" => 24,
            "xx-large" => 36,
            _ => CSS::length(text, 12., 12., false).unwrap_or(12.).round() as i32,
        },
        _ => 0,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn box_lengths_and_palette() {
        let length = |value, mode| f32::from_bits(number(value, mode, 4, 0.) as u32);
        assert_eq!(length("2px", BOX_LENGTH), 2.6);
        assert_eq!(length("2px", BORDER_LENGTH), 2.);
        assert_eq!(length("medium", BORDER_LENGTH), 2.);
        assert_eq!(length("10%", BOX_LENGTH), 0.);
        assert_eq!(color("orange"), Some(0xffff8000u32 as i32));
        assert_eq!(color("#123"), Some(0xff112233u32 as i32));
        assert_eq!(color("rgba(0,0,0,0)"), Some(0));
        assert_eq!(color("rgba(255,0,0,0.5)"), Some(0x80ff0000u32 as i32));
        assert_eq!(color("not-a-color"), None);
    }
    #[test]
    fn specificity_and_descendants() {
        let map = parse(
            "div p {color:blue} .note {color:red} p {color:black} div p {font-style:italic}",
            "div span p.note",
            RULE,
        );
        assert_eq!(map["color"], "red");
        assert_eq!(map["font-style"], "italic");
        assert!(parse("div p {color:blue}", "div p span", RULE).is_empty());
    }
}
