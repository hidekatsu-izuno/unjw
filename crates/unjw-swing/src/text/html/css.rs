//! CSS declarations, descendant matching and Swing length units.
use super::{Attributes, HTMLDocument, Node, Tag};
pub struct CSS;
impl CSS {
    pub fn length(value: &str, reference: f32, em: f32, w3c: bool) -> Option<f32> {
        let value = value.trim().to_ascii_lowercase();
        let index = value
            .find(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | '+' | '-'))
            .unwrap_or(value.len());
        let n = value[..index].parse::<f32>().ok()?;
        let scale = match &value[index..] {
            "" => 1.,
            "%" => reference / 100.,
            "em" => em,
            "ex" => em / 2.,
            "px" => {
                if w3c {
                    1.
                } else {
                    1.3
                }
            }
            "pt" => {
                if w3c {
                    96. / 72.
                } else {
                    1.
                }
            }
            "in" => {
                if w3c {
                    96.
                } else {
                    72.
                }
            }
            "pc" => {
                if w3c {
                    16.
                } else {
                    12.
                }
            }
            "cm" => {
                if w3c {
                    96. / 2.54
                } else {
                    28.3464
                }
            }
            "mm" => {
                if w3c {
                    96. / 25.4
                } else {
                    2.83464
                }
            }
            _ => return None,
        };
        Some(n * scale)
    }
    pub fn color(value: &str) -> Option<u32> {
        let value = value.trim().to_ascii_lowercase();
        let rgb = match value.as_str() {
            "black" => 0,
            "white" => 0xffffff,
            "red" => 0xff0000,
            "green" => 0x008000,
            "blue" => 0x0000ff,
            "yellow" => 0xffff00,
            "orange" => 0xffa500,
            "aqua" | "cyan" => 0xffff,
            "fuchsia" | "magenta" => 0xff00ff,
            "lime" => 0x00ff00,
            "silver" => 0xc0c0c0,
            "gray" | "grey" => 0x808080,
            "teal" => 0x008080,
            "navy" => 0x000080,
            "olive" => 0x808000,
            "maroon" => 0x800000,
            "purple" => 0x800080,
            "transparent" => return Some(0),
            s if s.starts_with("rgb(") && s.ends_with(')') => {
                let mut parts = s[4..s.len() - 1].split(',');
                let mut code = 0;
                for _ in 0..3 {
                    let part = parts.next()?.trim();
                    let n = if let Some(p) = part.strip_suffix('%') {
                        p.parse::<f32>().ok()? * 255. / 100.
                    } else {
                        part.parse::<f32>().ok()?
                    };
                    code = code * 256 + n.clamp(0., 255.) as u32;
                }
                code
            }
            s => {
                let hex = s.strip_prefix('#').unwrap_or(s);
                match hex.len() {
                    3 => hex
                        .chars()
                        .try_fold(0u32, |acc, c| Some(acc * 256 + c.to_digit(16)? * 17))?,
                    6 => u32::from_str_radix(hex, 16).ok()?,
                    _ => return None,
                }
            }
        };
        Some(rgb | 0xff000000)
    }
}
pub struct CSSParser;
fn split(input: &str, separator: char) -> Vec<&str> {
    let mut start = 0;
    let mut quote = None;
    let mut escaped = false;
    let mut depth = 0;
    let mut out = vec![];
    for (i, ch) in input.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if let Some(q) = quote {
            if ch == q {
                quote = None
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '(' | '[' => depth += 1,
            ')' | ']' if depth > 0 => depth -= 1,
            c if c == separator && depth == 0 => {
                out.push(input[start..i].trim());
                start = i + c.len_utf8()
            }
            _ => (),
        }
    }
    out.push(input[start..].trim());
    out
}
impl CSSParser {
    pub fn declaration(input: &str) -> Attributes {
        let mut out = Attributes::new();
        for pair in split(input, ';') {
            let Some((k, v)) = pair.split_once(':') else {
                continue;
            };
            let key = k.trim().to_ascii_lowercase();
            let value = v.trim();
            if key.is_empty() || value.is_empty() {
                continue;
            }
            if matches!(
                key.as_str(),
                "padding" | "margin" | "border-width" | "border-style" | "border-color"
            ) {
                let items: Vec<_> = value.split_whitespace().collect();
                let indices = match items.len() {
                    1 => [0, 0, 0, 0],
                    2 => [0, 1, 0, 1],
                    3 => [0, 1, 2, 1],
                    4 => [0, 1, 2, 3],
                    _ => continue,
                };
                for (side, i) in ["top", "right", "bottom", "left"].into_iter().zip(indices) {
                    let name = if let Some(s) = key.strip_prefix("border-") {
                        format!("border-{side}-{s}")
                    } else {
                        format!("{key}-{side}")
                    };
                    out.insert(name, items[i].to_owned());
                }
            } else {
                out.insert(key, value.into());
            }
        }
        out
    }
    pub fn rules(input: &str) -> Vec<(String, Attributes)> {
        let mut clean = String::new();
        let mut rest = input;
        while let Some((prefix, comment)) = rest.split_once("/*") {
            clean.push_str(prefix);
            rest = comment.split_once("*/").map_or("", |p| p.1);
        }
        clean.push_str(rest);
        let mut out = vec![];
        for rule in split(&clean, '}') {
            let Some((selectors, body)) = rule.split_once('{') else {
                continue;
            };
            let attrs = Self::declaration(body);
            for selector in split(selectors, ',') {
                if !selector.is_empty() {
                    out.push((
                        selector.split_whitespace().collect::<Vec<_>>().join(" "),
                        attrs.clone(),
                    ))
                }
            }
        }
        out
    }
}
#[derive(Default)]
pub struct StyleSheet {
    rules: Vec<(String, Attributes)>,
    pub base: Option<String>,
    pub w3c_length_units: bool,
}
fn matches_selector(selector: &str, tag: &Tag, attrs: &Attributes) -> bool {
    let p = selector.find(['.', '#']).unwrap_or(selector.len());
    if p > 0 && &selector[..p] != "*" && !tag.0.eq_ignore_ascii_case(&selector[..p]) {
        return false;
    }
    let mut rest = &selector[p..];
    while !rest.is_empty() {
        let part = &rest[1..];
        let end = part.find(['.', '#']).unwrap_or(part.len());
        let name = &part[..end];
        let found = if rest.starts_with('#') {
            attrs.get("id").is_some_and(|id| id == name)
        } else {
            attrs
                .get("class")
                .is_some_and(|s| s.split_whitespace().any(|v| v == name))
        };
        if !found {
            return false;
        }
        rest = &part[end..]
    }
    true
}
impl StyleSheet {
    pub fn basic() -> Self {
        let mut sheet = Self::default();
        sheet.add_rule(include_str!("../../../resources/default.css"));
        sheet
    }
    pub fn specificity(selector: &str) -> usize {
        selector.split_whitespace().count()
            + 100 * selector.matches('.').count()
            + 10000 * selector.matches('#').count()
    }
    pub fn add_rule(&mut self, input: &str) {
        self.rules.extend(CSSParser::rules(input))
    }
    pub fn remove_style(&mut self, name: &str) {
        self.rules.retain(|(s, _)| s != name)
    }
    pub fn for_element(&self, doc: &HTMLDocument, index: usize) -> Option<Attributes> {
        let (tag, attrs) = doc.nodes().get(index)?.element()?;
        let mut parents = vec![];
        for node in &doc.nodes()[..index] {
            match node {
                Node::Start(t, a) => parents.push((t, a)),
                Node::End(_) => {
                    parents.pop();
                }
                _ => (),
            }
        }
        let mut found = vec![];
        for (selector, declaration) in &self.rules {
            let mut pieces = selector.split_whitespace().rev();
            if !matches_selector(pieces.next()?, tag, attrs) {
                continue;
            }
            let mut remaining = parents.iter().rev();
            if pieces.all(|s| remaining.any(|(t, a)| matches_selector(s, t, a))) {
                found.push((Self::specificity(selector), declaration))
            }
        }
        found.sort_by_key(|x| x.0);
        let mut result = Attributes::new();
        for (_, values) in found {
            result.extend(values.clone())
        }
        if let Some(inline) = attrs.get("style") {
            result.extend(CSSParser::declaration(inline))
        }
        Some(result)
    }
}
