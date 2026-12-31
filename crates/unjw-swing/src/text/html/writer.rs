use super::HTMLWriter;
use crate::text::{
    BadLocation,
    style::{AttributeSet, SimpleAttributeSet, StyleConstants::*, Value},
    styled::DefaultStyledDocument,
};
use std::{collections::BTreeMap, fmt::Write, ops::Range};

pub struct MinimalHTMLWriter;
impl MinimalHTMLWriter {
    fn style(a: &SimpleAttributeSet) -> String {
        let mut out = String::new();
        if let Some(Value::Color(c)) = a.get_attribute(&Foreground) {
            write!(out, "color: #{:06x};", c & 0xffffff).unwrap()
        }
        if let Some(Value::Text(name)) = a.get_attribute(&FontFamily) {
            let name = name
                .replace('\\', "\\\\")
                .replace('\'', "\\'")
                .replace('<', "\\3c ");
            write!(out, "font-family: '{name}';").unwrap()
        }
        if let Some(Value::Int(n)) = a.get_attribute(&FontSize) {
            write!(out, "font-size: {n}pt;").unwrap()
        }
        if let Some(Value::Int(n)) = a.get_attribute(&Alignment) {
            let align = match n {
                1 => "center",
                2 => "right",
                3 => "justify",
                _ => "left",
            };
            write!(out, "text-align: {align};").unwrap()
        }
        for (key, prop) in [
            (LeftIndent, "margin-left"),
            (RightIndent, "margin-right"),
            (SpaceAbove, "margin-top"),
            (SpaceBelow, "margin-bottom"),
            (FirstLineIndent, "text-indent"),
        ] {
            if let Some(Value::Float(n)) = a.get_attribute(&key) {
                write!(out, "{prop}: {n}pt;").unwrap()
            }
        }
        out
    }
    pub fn write(doc: &DefaultStyledDocument, range: Range<usize>) -> Result<String, BadLocation> {
        if range.start > range.end || range.end > doc.length() {
            return Err(BadLocation(range.end));
        }
        let mut out = String::from("<html>\n<head>\n<style>\n<!--\n");
        let mut names = BTreeMap::new();
        for name in doc.styles.style_names() {
            let Some(style) = doc.styles.style(name) else {
                continue;
            };
            let mut class: String = name
                .chars()
                .map(|c| if c.is_ascii_alphabetic() { c } else { 'a' })
                .collect();
            while class.is_empty() || names.values().any(|v| v == &class) {
                class.push('x')
            }
            let props = Self::style(&style.copy_attributes());
            writeln!(out, "p.{class} {{ {props} }}").unwrap();
            names.insert(name, class);
        }
        out.push_str("-->\n</style>\n</head>\n<body>\n");
        for para in doc.paragraphs() {
            let start = para.range.start.max(range.start);
            let end = para.range.end.min(range.end);
            if start >= end {
                continue;
            }
            let name = doc.logical_style(start).and_then(|s| s.name());
            if let Some(class) = name.as_deref().and_then(|n| names.get(n)) {
                write!(out, "<p class=\"{class}\">").unwrap()
            } else {
                out.push_str("<p>")
            }
            let mut at = start;
            while at < end {
                let run = doc.character_element(at);
                let limit = run.range.end.min(end);
                let a = &run.attributes;
                if !a.is_defined(&Icon) && !a.is_defined(&Component) {
                    let mut text = doc.get_text(at..limit)?;
                    if text.last() == Some(&10) {
                        text.pop();
                    }
                    if !text.is_empty() {
                        let css = Self::style(a);
                        if !css.is_empty() {
                            write!(
                                out,
                                "<span style=\"{}\">",
                                HTMLWriter::escape(&css).replace('"', "&quot;")
                            )
                            .unwrap()
                        }
                        let tags = [
                            (a.flag(Underline), "u"),
                            (a.flag(Italic), "i"),
                            (a.flag(Bold), "b"),
                        ];
                        for (flag, tag) in tags {
                            if flag {
                                write!(out, "<{tag}>").unwrap()
                            }
                        }
                        out.push_str(&HTMLWriter::escape(&String::from_utf16_lossy(&text)));
                        for (flag, tag) in tags.into_iter().rev() {
                            if flag {
                                write!(out, "</{tag}>").unwrap()
                            }
                        }
                        if !css.is_empty() {
                            out.push_str("</span>")
                        }
                    }
                }
                at = limit
            }
            out.push_str("</p>\n")
        }
        out.push_str("</body>\n</html>\n");
        Ok(out)
    }
}
