//! CSS declarations, descendant matching and Swing length units.
pub mod guest;
use super::{Attributes, HTMLDocument, Node, Tag};
mod shorthand;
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
pub(super) fn split(input: &str, separator: char) -> Vec<&str> {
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
            c if (c == separator || separator == ' ' && c.is_ascii_whitespace()) && depth == 0 => {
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
                "border" | "border-top" | "border-bottom" | "border-left" | "border-right"
            ) {
                shorthand::border(&mut out, &key, value);
                continue;
            }
            if key == "font" {
                shorthand::font(&mut out, value);
                continue;
            }
            if key == "background" {
                shorthand::background(&mut out, value);
                continue;
            }
            if matches!(
                key.as_str(),
                "padding" | "margin" | "border-width" | "border-style" | "border-color"
            ) {
                let items: Vec<_> = split(value, ' ')
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect();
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
const POINTS: [i32; 7] = [8, 10, 12, 14, 18, 24, 36];
impl Default for StyleSheet {
    fn default() -> Self {
        Self {
            rules: vec![],
            base: None,
            w3c_length_units: false,
            base_size: 4,
            points: POINTS,
        }
    }
}
pub struct StyleSheet {
    base_size: i32,
    points: [i32; 7],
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
    fn size_index(&self, value: &str) -> Option<i32> {
        let n = value.parse::<i32>().ok()?;
        Some(if value.starts_with(['+', '-']) {
            self.base_size.wrapping_add(n)
        } else {
            n
        })
    }
    pub fn set_base_font_size(&mut self, value: &str) -> bool {
        let Some(i) = self.size_index(value) else {
            return false;
        };
        self.base_size = i.clamp(0, 7);
        true
    }
    pub fn point_size(&self, value: &str) -> Option<i32> {
        Some(self.points[self.size_index(value)?.clamp(1, 7) as usize - 1])
    }
    pub fn index_of_size(points: f32) -> usize {
        POINTS
            .iter()
            .position(|&p| points <= p as f32)
            .map_or(7, |i| i + 1)
    }
    pub fn add_rule(&mut self, input: &str) {
        match input {
            "BASE_SIZE_DISABLE" => self.points = POINTS,
            "W3C_LENGTH_UNITS_ENABLE" => self.w3c_length_units = true,
            "W3C_LENGTH_UNITS_DISABLE" => self.w3c_length_units = false,
            _ if input.starts_with("BASE_SIZE ") => {
                if let Ok(base) = input[10..].parse::<i32>() {
                    self.points = POINTS.map(|n| (base.wrapping_mul(n) / POINTS[3]).max(4))
                }
            }
            _ => self.rules.extend(CSSParser::rules(input)),
        }
    }
    /// The embedding application resolves linked sheets in its own URL namespace.
    pub fn load_document(
        &mut self,
        doc: &HTMLDocument,
        mut load: impl FnMut(Option<&str>, &str) -> Option<String>,
    ) {
        self.base = doc.base.clone();
        for (i, node) in doc.nodes().iter().enumerate() {
            let Some((tag, attrs)) = node.element() else {
                continue;
            };
            if !matches!(tag.0.as_str(), "style" | "link") {
                continue;
            }
            if attrs
                .get("type")
                .is_some_and(|s| !s.eq_ignore_ascii_case("text/css"))
            {
                continue;
            }
            if attrs.get("media").is_some_and(|s| {
                !s.split(',').any(|part| {
                    matches!(
                        part.trim().to_ascii_lowercase().as_str(),
                        "all" | "screen" | ""
                    )
                })
            }) {
                continue;
            }
            if tag.0 == "link" {
                if attrs
                    .get("rel")
                    .is_some_and(|s| s.eq_ignore_ascii_case("stylesheet"))
                    && let Some(href) = attrs.get("href")
                    && let Some(css) = load(self.base.as_deref(), href)
                {
                    self.add_rule(&css)
                }
            } else if let Some(range) = doc.range(i) {
                let source = doc.nodes()[range]
                    .iter()
                    .filter_map(|node| match node {
                        Node::Text(s) | Node::Comment(s) => Some(s.as_str()),
                        _ => None,
                    })
                    .collect::<String>();
                self.add_rule(&source);
            }
        }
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
        let mut result = Attributes::new();
        for (i, &(parent, attributes)) in parents.iter().enumerate() {
            let mut inherited = self.cascade(parent, attributes, &parents[..i]);
            inherited.retain(|name, _| Self::inherited(name));
            result.extend(inherited);
        }
        result.extend(self.cascade(tag, attrs, &parents));
        Some(result)
    }
    fn inherited(key: &str) -> bool {
        matches!(
            key,
            "color"
                | "font"
                | "font-family"
                | "font-size"
                | "font-style"
                | "font-variant"
                | "font-weight"
                | "letter-spacing"
                | "line-height"
                | "list-style"
                | "list-style-image"
                | "list-style-position"
                | "list-style-type"
                | "text-align"
                | "text-decoration"
                | "text-indent"
                | "text-transform"
                | "word-spacing"
                | "white-space"
                | "border-spacing"
                | "caption-side"
        )
    }
    pub(crate) fn cascade(
        &self,
        tag: &Tag,
        attrs: &Attributes,
        parents: &[(&Tag, &Attributes)],
    ) -> Attributes {
        let mut found = vec![];
        for (selector, declaration) in &self.rules {
            let mut pieces = selector.split_whitespace().rev();
            if !pieces
                .next()
                .is_some_and(|p| matches_selector(p, tag, attrs))
            {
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
        result
    }
}
