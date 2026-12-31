//! RTF control words, nested groups and 8-bit character sets.
use super::{BadLocation, style::*, styled::DefaultStyledDocument};
use std::{fmt::Write, ops::Range, sync::LazyLock};
fn charset(data: &str) -> [u16; 256] {
    let values: Vec<u16> = data
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with(|c: char| c.is_ascii_digit()))
        .flat_map(str::split_whitespace)
        .map(|s| s.parse().unwrap())
        .collect();
    values.try_into().expect("RTF charset length")
}
static ANSI: LazyLock<[u16; 256]> =
    LazyLock::new(|| charset(include_str!("../../resources/charsets/ansi.txt")));
static MAC: LazyLock<[u16; 256]> =
    LazyLock::new(|| charset(include_str!("../../resources/charsets/mac.txt")));
static PC: LazyLock<[u16; 256]> =
    LazyLock::new(|| charset(include_str!("../../resources/charsets/cpg437.txt")));
static PCA: LazyLock<[u16; 256]> =
    LazyLock::new(|| charset(include_str!("../../resources/charsets/cpg850.txt")));
static NEXT: LazyLock<[u16; 256]> =
    LazyLock::new(|| charset(include_str!("../../resources/charsets/NeXT.txt")));
#[derive(Debug, PartialEq)]
pub enum Token<'a> {
    Begin,
    End,
    Byte(u8),
    Keyword(&'a str, Option<i32>),
    Binary(&'a [u8]),
}
pub struct RTFParser<'a> {
    input: &'a [u8],
    cursor: usize,
}
impl<'a> RTFParser<'a> {
    pub fn new(input: &'a [u8]) -> Self {
        Self { input, cursor: 0 }
    }
    fn take(&mut self) -> Option<u8> {
        let byte = *self.input.get(self.cursor)?;
        self.cursor += 1;
        Some(byte)
    }
    fn peek(&self) -> Option<u8> {
        self.input.get(self.cursor).copied()
    }
}
impl<'a> Iterator for RTFParser<'a> {
    type Item = Token<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let byte = self.take()?;
            match byte {
                b'\r' | b'\n' => continue,
                b'{' => return Some(Token::Begin),
                b'}' => return Some(Token::End),
                b'\\' => {
                    let start = self.cursor;
                    let ch = self.take()?;
                    match ch {
                        b'\'' => {
                            let high = (self.take()? as char).to_digit(16);
                            let low = (self.take()? as char).to_digit(16);
                            if let (Some(h), Some(l)) = (high, low) {
                                return Some(Token::Byte((h * 16 + l) as u8));
                            }
                            continue;
                        }
                        b'{' | b'}' | b'\\' => return Some(Token::Byte(ch)),
                        _ => (),
                    }
                    if !ch.is_ascii_alphabetic() {
                        return Some(Token::Keyword(
                            std::str::from_utf8(&self.input[start..self.cursor]).unwrap_or(""),
                            None,
                        ));
                    }
                    while self.peek().is_some_and(|b| b.is_ascii_alphabetic()) {
                        self.cursor += 1
                    }
                    let key = std::str::from_utf8(&self.input[start..self.cursor]).ok()?;
                    let number = self.cursor;
                    if self.peek() == Some(b'-') {
                        self.cursor += 1
                    }
                    while self.peek().is_some_and(|b| b.is_ascii_digit()) {
                        self.cursor += 1
                    }
                    let value = std::str::from_utf8(&self.input[number..self.cursor])
                        .ok()?
                        .parse::<i32>()
                        .ok();
                    if self.peek() == Some(b' ') {
                        self.cursor += 1
                    }
                    if key == "bin" {
                        let first = self.cursor;
                        self.cursor = self
                            .input
                            .len()
                            .min(first.saturating_add(value.unwrap_or(0).max(0) as usize));
                        return Some(Token::Binary(&self.input[first..self.cursor]));
                    }
                    return Some(Token::Keyword(key, value));
                }
                _ => return Some(Token::Byte(byte)),
            }
        }
    }
}
#[derive(Clone)]
struct State {
    fonts: bool,
    colors: bool,
    attrs: SimpleAttributeSet,
    paragraph: SimpleAttributeSet,
    ignore: bool,
    unicode_fallback: usize,
    table: &'static [u16; 256],
}
impl Default for State {
    fn default() -> Self {
        Self {
            fonts: false,
            colors: false,
            attrs: Default::default(),
            paragraph: Default::default(),
            ignore: false,
            unicode_fallback: 1,
            table: &ANSI,
        }
    }
}
pub struct RTFReader;
impl RTFReader {
    pub fn read(
        doc: &mut DefaultStyledDocument,
        pos: usize,
        input: &[u8],
    ) -> Result<(), BadLocation> {
        use StyleConstants::*;
        if pos > doc.length() {
            return Err(BadLocation(pos));
        }
        let mut state = State::default();
        let mut fonts = std::collections::BTreeMap::<i32, String>::new();
        let mut colors = Vec::new();
        let mut rgb = [0u8; 3];
        let mut font_id = 0;
        let mut name = Vec::new();
        let mut stack = Vec::new();
        let mut text = vec![];
        let mut skip = 0;
        let mut offset = pos;
        let flush = |doc: &mut DefaultStyledDocument,
                     offset: &mut usize,
                     text: &mut Vec<u16>,
                     s: &State|
         -> Result<(), BadLocation> {
            if !text.is_empty() {
                doc.insert_string(*offset, text, &s.attrs)?;
                if s.paragraph.attribute_count() != 0 {
                    doc.set_paragraph_attributes(*offset..*offset + text.len(), &s.paragraph, false)
                }
                *offset += text.len();
                text.clear()
            }
            Ok(())
        };
        for token in RTFParser::new(input) {
            if !matches!(token, Token::Byte(_)) {
                flush(doc, &mut offset, &mut text, &state)?
            }
            match token {
                Token::Begin => {
                    stack.push(state.clone());
                    skip = 0
                }
                Token::End => {
                    state = stack.pop().unwrap_or_default();
                    skip = 0
                }
                _ if state.ignore => (),
                Token::Binary(_) => (),
                _ if skip > 0 => skip -= 1,
                _ if state.fonts => match token {
                    Token::Keyword("f", Some(id)) => {
                        font_id = id;
                        name.clear()
                    }
                    Token::Keyword("u", Some(unit)) => {
                        name.push(unit as u16);
                        skip = state.unicode_fallback
                    }
                    Token::Keyword("*", _) => state.ignore = true,
                    Token::Byte(b';') => {
                        fonts.insert(font_id, String::from_utf16_lossy(&name).trim().into());
                        name.clear()
                    }
                    Token::Byte(b) => name.push(state.table[b as usize]),
                    _ => (),
                },
                _ if state.colors => match token {
                    Token::Keyword(k, Some(n)) => {
                        let channel = match k {
                            "red" => 0,
                            "green" => 1,
                            "blue" => 2,
                            _ => continue,
                        };
                        rgb[channel] = n.clamp(0, 255) as u8;
                    }
                    Token::Byte(b';') => {
                        colors.push(u32::from_be_bytes([255, rgb[0], rgb[1], rgb[2]]));
                        rgb = [0; 3]
                    }
                    _ => (),
                },
                Token::Byte(b) => {
                    let u = state.table[b as usize];
                    if u != 0 {
                        text.push(u)
                    }
                }
                Token::Keyword(k, v) => {
                    let n = v.unwrap_or(1);
                    match k {
                        "fonttbl" => state.fonts = true,
                        "colortbl" => state.colors = true,
                        "f" => {
                            if let Some(font) = fonts.get(&n) {
                                state
                                    .attrs
                                    .add_attribute(FontFamily, Value::Text(font.clone()))
                            }
                        }
                        "cf" | "cb" | "highlight" => {
                            let key = if k == "cf" { Foreground } else { Background };
                            if k == "highlight" && n == 0 {
                                state.attrs.remove_attribute(&key)
                            } else if let Some(&rgb) = colors.get(n as usize) {
                                state.attrs.add_attribute(key, Value::Color(rgb))
                            }
                        }
                        "*" | "stylesheet" | "info" | "annotation" | "object" | "pict"
                        | "field" | "filetbl" | "footnote" | "header" | "footer" | "revtbl"
                        | "listtable" | "generator" => state.ignore = true,
                        "ansi" => state.table = &ANSI,
                        "mac" => state.table = &MAC,
                        "pc" => state.table = &PC,
                        "pca" => state.table = &PCA,
                        "next" => state.table = &NEXT,
                        "plain" => state.attrs = Default::default(),
                        "pard" => state.paragraph = Default::default(),
                        "uc" => state.unicode_fallback = n.max(0) as usize,
                        "u" => {
                            text.push(n as u16);
                            skip = state.unicode_fallback
                        }
                        "tab" => text.push(9),
                        "par" | "line" | "\r" | "\n" => text.push(10),
                        "~" => text.push(160),
                        "_" => text.push(0x2011),
                        "-" => text.push(0xad),
                        "endash" => text.push(0x2013),
                        "emdash" => text.push(0x2014),
                        "bullet" => text.push(0x2022),
                        "lquote" => text.push(0x2018),
                        "rquote" => text.push(0x2019),
                        "ldblquote" => text.push(0x201c),
                        "rdblquote" => text.push(0x201d),
                        "fs" => state.attrs.add_attribute(FontSize, Value::Int(n / 2)),
                        "b" | "i" | "ul" | "ulnone" | "strike" | "super" | "sub" => {
                            let key = match k {
                                "b" => Bold,
                                "i" => Italic,
                                "strike" => StrikeThrough,
                                "super" => Superscript,
                                "sub" => Subscript,
                                _ => Underline,
                            };
                            state
                                .attrs
                                .add_attribute(key, Value::Bool(k != "ulnone" && n != 0))
                        }
                        "nosupersub" => {
                            state.attrs.remove_attribute(&Superscript);
                            state.attrs.remove_attribute(&Subscript)
                        }
                        "ql" | "qc" | "qr" | "qj" => state.paragraph.add_attribute(
                            Alignment,
                            Value::Int(match k {
                                "qc" => 1,
                                "qr" => 2,
                                "qj" => 3,
                                _ => 0,
                            }),
                        ),
                        "li" | "ri" | "fi" | "sa" | "sb" => {
                            let key = match k {
                                "li" => LeftIndent,
                                "ri" => RightIndent,
                                "fi" => FirstLineIndent,
                                "sa" => SpaceAbove,
                                _ => SpaceBelow,
                            };
                            state
                                .paragraph
                                .add_attribute(key, Value::Float(n as f32 / 20.))
                        }
                        _ => (),
                    }
                }
            }
        }
        flush(doc, &mut offset, &mut text, &state)
    }
}
pub struct RTFGenerator;
impl RTFGenerator {
    pub fn write(doc: &DefaultStyledDocument, range: Range<usize>) -> Result<Vec<u8>, BadLocation> {
        use StyleConstants::*;
        if range.end > doc.length() || range.start > range.end {
            return Err(BadLocation(range.start));
        }
        let mut output = String::from("{\\rtf1\\ansi\\uc1\n");
        let mut fonts = Vec::new();
        let mut colors = Vec::new();
        for run in doc.runs() {
            if run.range.end <= range.start || run.range.start >= range.end {
                continue;
            }
            let family = run.attributes.font_family();
            if !fonts.contains(&family) {
                fonts.push(family)
            }
            for key in [Foreground, Background] {
                if let Some(Value::Color(rgb)) = run.attributes.get_attribute(&key) {
                    if !colors.contains(&rgb) {
                        colors.push(rgb)
                    }
                }
            }
        }
        output.push_str("{\\fonttbl");
        for (i, name) in fonts.iter().enumerate() {
            write!(output, "{{\\f{i}\\fnil ").unwrap();
            for unit in name.encode_utf16() {
                match unit {
                    59 | 92 | 123 | 125 => write!(output, "\\u{}?", unit as i16).unwrap(),
                    32..=126 => output.push(unit as u8 as char),
                    _ => write!(output, "\\u{}?", unit as i16).unwrap(),
                }
            }
            output.push_str(";}");
        }
        output.push_str("}\n{\\colortbl;");
        for color in &colors {
            let [_, r, g, b] = color.to_be_bytes();
            write!(output, "\\red{r}\\green{g}\\blue{b};").unwrap();
        }
        output.push_str("}\n");
        for run in doc.runs() {
            let start = range.start.max(run.range.start);
            let end = range.end.min(run.range.end);
            if start >= end {
                continue;
            }
            let p = &doc.paragraph_element(start).attributes;
            output.push('{');
            output.push_str(match p.integer(Alignment) {
                1 => "\\qc",
                2 => "\\qr",
                3 => "\\qj",
                _ => "\\ql",
            });
            for (key, k) in [
                (LeftIndent, "li"),
                (RightIndent, "ri"),
                (FirstLineIndent, "fi"),
                (SpaceAbove, "sa"),
                (SpaceBelow, "sb"),
            ] {
                let value = (p.spacing(key) * 20.).round() as i32;
                if value != 0 {
                    write!(output, "\\{k}{value}").unwrap()
                }
            }
            let a = &run.attributes;
            let family = a.font_family();
            if let Some(i) = fonts.iter().position(|s| s == &family) {
                write!(output, "\\f{i}").unwrap()
            }
            for (key, word) in [(Foreground, "cf"), (Background, "highlight")] {
                if let Some(Value::Color(rgb)) = a.get_attribute(&key) {
                    if let Some(i) = colors.iter().position(|c| *c == rgb) {
                        write!(output, "\\{word}{}", i + 1).unwrap()
                    }
                }
            }
            for (key, k) in [
                (Bold, "b"),
                (Italic, "i"),
                (Underline, "ul"),
                (StrikeThrough, "strike"),
                (Subscript, "sub"),
                (Superscript, "super"),
            ] {
                if a.flag(key) {
                    output.push('\\');
                    output.push_str(k)
                }
            }
            write!(output, "\\fs{} ", i64::from(a.integer(FontSize)) * 2).unwrap();
            for unit in doc.get_text(start..end)? {
                match unit {
                    9 => output.push_str("\\tab "),
                    10 => output.push_str("\\par\n"),
                    92 | 123 | 125 => {
                        output.push('\\');
                        output.push(unit as u8 as char)
                    }
                    32..=126 => output.push(unit as u8 as char),
                    _ => write!(output, "\\u{}?", unit as i16).unwrap(),
                }
            }
            output.push('}')
        }
        output.push('}');
        Ok(output.into_bytes())
    }
}
pub struct RTFEditorKit;
impl RTFEditorKit {
    pub const CONTENT_TYPE: &'static str = "text/rtf";
    pub fn read(input: &[u8]) -> Result<DefaultStyledDocument, BadLocation> {
        let mut doc = DefaultStyledDocument::default();
        RTFReader::read(&mut doc, 0, input)?;
        Ok(doc)
    }
    pub fn write(doc: &DefaultStyledDocument) -> Result<Vec<u8>, BadLocation> {
        RTFGenerator::write(doc, 0..doc.length())
    }
}
