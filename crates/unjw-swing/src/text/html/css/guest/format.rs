//! StyleSheet shares the native list counter and CSS tokenization logic.
use crate::text::html::{css::split, views::ListView};
pub const MARKER_LTR: i32 = 0;
pub const MARKER_RTL: i32 = 1;
pub const REMOVE_SELECTOR: i32 = 2;
pub const COLOR_TEXT: i32 = 3;
pub const IMAGE: i32 = 4;
pub fn format(source: &str, arg: &str, mode: i32, n: i32) -> String {
    match mode {
        MARKER_LTR | MARKER_RTL => {
            let marker = match source {
                "decimal" => n.to_string(),
                "lower-alpha" | "upper-alpha" | "lower-roman" | "upper-roman" => {
                    ListView::number(n.max(0) as usize, source)
                }
                _ => return String::new(),
            };
            if mode == MARKER_LTR {
                format!("{marker}.")
            } else {
                format!(".{marker}")
            }
        }
        REMOVE_SELECTOR => {
            let selector = arg.split_whitespace().collect::<Vec<_>>();
            let mut output = String::new();
            let mut stripped = String::new();
            let mut rest = source;
            while let Some((before, comment)) = rest.split_once("/*") {
                stripped.push_str(before);
                rest = comment.split_once("*/").map_or("", |p| p.1);
            }
            stripped.push_str(rest);
            for rule in split(&stripped, '}') {
                let Some((names, body)) = rule.split_once('{') else {
                    continue;
                };
                let names: Vec<_> = split(names, ',')
                    .into_iter()
                    .filter(|s| !s.is_empty() && !s.split_whitespace().eq(selector.iter().copied()))
                    .collect();
                if !names.is_empty() {
                    output.push_str(&names.join(","));
                    output.push('{');
                    output.push_str(body);
                    output.push('}');
                }
            }
            output
        }
        IMAGE => {
            let source = source.trim();
            let image = source
                .strip_prefix("url(")
                .and_then(|s| s.strip_suffix(')'))
                .unwrap_or(source);
            image.trim().trim_matches(['\'', '"']).to_owned()
        }
        COLOR_TEXT => format!("#{:06x}", n & 0xffffff),
        _ => String::new(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counters_and_groups() {
        assert_eq!(format("upper-alpha", "", MARKER_LTR, 27), "AA.");
        assert_eq!(format("lower-roman", "", MARKER_RTL, 19), ".xix");
        let updated = format(
            "p, div a { color:red } p {color:blue}",
            "p",
            REMOVE_SELECTOR,
            0,
        );
        let parsed = super::super::parse(&updated, "div a", super::super::RULE);
        assert_eq!(parsed["color"], "red");
        assert!(super::super::parse(&updated, "p", super::super::RULE).is_empty());
    }
}
