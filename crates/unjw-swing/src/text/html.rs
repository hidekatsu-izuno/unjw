mod accessible;
pub use accessible::*;
mod writer;
pub use writer::MinimalHTMLWriter;
pub mod css;
pub mod forms;
pub mod structure;
pub mod insert;
pub mod edit;
pub mod flow;
pub mod parser;
pub mod views;
use parser::HTML32;
use std::{collections::BTreeMap, ops::Range};
pub type Attributes = BTreeMap<String, String>;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag(pub String);
impl Tag {
    pub fn is_block(&self) -> bool {
        matches!(
            self.0.as_str(),
            "blockquote"
                | "body"
                | "dd"
                | "dir"
                | "div"
                | "dl"
                | "dt"
                | "h1"
                | "h2"
                | "h3"
                | "h4"
                | "h5"
                | "h6"
                | "head"
                | "li"
                | "menu"
                | "noframes"
                | "ol"
                | "p"
                | "pre"
                | "table"
                | "td"
                | "th"
                | "title"
                | "tr"
                | "ul"
        )
    }
    pub fn breaks_flow(&self) -> bool {
        match self.0.as_str() {
            "table" | "tr" => false,
            "br" | "center" | "form" | "hr" | "html" | "isindex" => true,
            _ => self.is_block(),
        }
    }
    pub fn preformatted(&self) -> bool {
        matches!(self.0.as_str(), "pre" | "textarea")
    }
    pub fn empty(&self) -> bool {
        HTML32.elements.get(&self.0).is_some_and(|e| e.empty())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Start(Tag, Attributes),
    Simple(Tag, Attributes),
    End(Tag),
    Text(String),
    Comment(String),
}
impl Node {
    pub fn element(&self) -> Option<(&Tag, &Attributes)> {
        match self {
            Self::Start(t, a) | Self::Simple(t, a) => Some((t, a)),
            _ => None,
        }
    }
}
pub trait ParserCallback {
    fn handle(&mut self, node: Node, utf16_offset: usize);
}
impl ParserCallback for Vec<Node> {
    fn handle(&mut self, node: Node, _: usize) {
        self.push(node)
    }
}
pub struct ParserDelegator;
fn attributes(mut input: &str) -> Attributes {
    let mut result = Attributes::new();
    loop {
        input = input.trim_start();
        if input.is_empty() {
            break;
        }
        let n = input
            .find(|c: char| c.is_whitespace() || c == '=')
            .unwrap_or(input.len());
        if n == 0 {
            input = &input[1..];
            continue;
        }
        let key = input[..n].to_ascii_lowercase();
        input = input[n..].trim_start();
        let value = if let Some(v) = input.strip_prefix('=') {
            input = v.trim_start();
            if let Some(q @ ('\'' | '"')) = input.chars().next() {
                let tail = &input[1..];
                let (value, next) = tail.split_once(q).unwrap_or((tail, ""));
                input = next;
                value
            } else {
                let n = input.find(char::is_whitespace).unwrap_or(input.len());
                let value = &input[..n];
                input = &input[n..];
                value
            }
        } else {
            "#DEFAULT"
        };
        result.insert(key, HTML32.decode(value));
    }
    result
}
impl ParserDelegator {
    pub fn parse(source: &str, callback: &mut dyn ParserCallback) {
        let _ = parser::DocumentParser::parse(source, callback, true);
    }
    fn tokenize(source: &str, callback: &mut dyn ParserCallback) {
        let mut rest = source;
        let mut pos = 0;
        let mut stack: Vec<Tag> = vec![];
        let mut raw = None::<String>;
        while !rest.is_empty() {
            let mut consumed = 0;
            if let Some(tag) = raw.take() {
                let end = rest
                    .to_ascii_lowercase()
                    .find(&format!("</{tag}"))
                    .unwrap_or(rest.len());
                if end > 0 {
                    let value = if tag == "textarea" {
                        HTML32.decode(&rest[..end])
                    } else {
                        rest[..end].to_string()
                    };
                    callback.handle(Node::Text(value), pos);
                    pos += rest[..end].encode_utf16().count();
                    rest = &rest[end..];
                    continue;
                }
            }
            if let Some(comment) = rest.strip_prefix("<!--") {
                let (body, tail) = comment.split_once("-->").unwrap_or((comment, ""));
                consumed = rest.len() - tail.len();
                callback.handle(Node::Comment(body.into()), pos)
            } else if rest.starts_with('<')
                && rest
                    .as_bytes()
                    .get(1)
                    .is_some_and(|b| b.is_ascii_alphabetic() || matches!(b, b'/' | b'!' | b'?'))
            {
                let mut quote = None;
                for (i, c) in rest.char_indices() {
                    if let Some(q) = quote {
                        if c == q {
                            quote = None
                        }
                    } else if matches!(c, '\'' | '"') {
                        quote = Some(c)
                    } else if c == '>' {
                        consumed = i + 1;
                        break;
                    }
                }
                if consumed > 0 {
                    let token = rest[1..consumed - 1].trim();
                    if let Some(end) = token.strip_prefix('/') {
                        let name = end.split_whitespace().next().unwrap_or_default();
                        if let Some(index) =
                            stack.iter().rposition(|t| t.0.eq_ignore_ascii_case(name))
                        {
                            for t in stack.drain(index..).rev() {
                                callback.handle(Node::End(t), pos)
                            }
                        }
                    } else if !token.starts_with(['!', '?']) {
                        let inner = token.strip_suffix('/').unwrap_or(token);
                        let name_end = inner.find(char::is_whitespace).unwrap_or(inner.len());
                        let tag = Tag(inner[..name_end].to_ascii_lowercase());
                        let attrs = attributes(&inner[name_end..]);
                        if stack.last().is_some_and(|t| match t.0.as_str() {
                            "p" => tag.is_block(),
                            "li" => tag.0 == "li",
                            "option" => tag.0 == "option",
                            "dt" | "dd" => matches!(tag.0.as_str(), "dt" | "dd"),
                            "th" | "td" => matches!(tag.0.as_str(), "th" | "td" | "tr"),
                            _ => false,
                        }) {
                            callback.handle(Node::End(stack.pop().unwrap()), pos)
                        }
                        if tag.empty() || token.ends_with('/') {
                            callback.handle(Node::Simple(tag, attrs), pos)
                        } else {
                            if matches!(tag.0.as_str(), "script" | "style" | "textarea") {
                                raw = Some(tag.0.clone())
                            }
                            stack.push(tag.clone());
                            callback.handle(Node::Start(tag, attrs), pos)
                        }
                    }
                }
            }
            if consumed == 0 {
                consumed = rest
                    .char_indices()
                    .skip(1)
                    .find(|p| p.1 == '<')
                    .map_or(rest.len(), |p| p.0);
                callback.handle(Node::Text(HTML32.decode(&rest[..consumed])), pos)
            }
            pos += rest[..consumed].encode_utf16().count();
            rest = &rest[consumed..];
        }
        for t in stack.into_iter().rev() {
            callback.handle(Node::End(t), pos)
        }
    }
}
#[derive(Clone, Copy)]
pub enum Insertion {
    Inner,
    Outer,
    AfterStart,
    BeforeEnd,
    BeforeStart,
    AfterEnd,
}
mod base;
mod history;
pub use history::HtmlChange;
pub struct HTMLDocument {
    history: super::UndoManager<history::HtmlEdit>,
    pub changes: crate::EventListenerList<HtmlChange>,
    nodes: Vec<Node>,
    pub base: Option<String>,
    document_url: Option<String>,
    pub preserves_unknown_tags: bool,
    pub token_threshold: usize,
}
impl Default for HTMLDocument {
    fn default() -> Self {
        Self {
            nodes: vec![],
            history: Default::default(),
            changes: Default::default(),
            base: None,
            document_url: None,
            preserves_unknown_tags: true,
            token_threshold: i32::MAX as usize,
        }
    }
}
impl HTMLDocument {
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
    pub fn elements(&self, tag: &str) -> impl Iterator<Item = (usize, &Attributes)> {
        let name = tag.to_ascii_lowercase();
        self.nodes.iter().enumerate().filter_map(move |(i, node)| {
            let (t, a) = node.element()?;
            (t.0 == name).then_some((i, a))
        })
    }
    pub fn element(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|node| {
            node.element()
                .is_some_and(|(_, a)| a.get("id").is_some_and(|s| s == id))
        })
    }
    pub fn range(&self, index: usize) -> Option<Range<usize>> {
        match self.nodes.get(index)? {
            Node::Simple(..) => Some(index..index + 1),
            Node::Start(..) => {
                let mut depth = 1;
                for (i, node) in self.nodes.iter().enumerate().skip(index + 1) {
                    match node {
                        Node::Start(..) => depth += 1,
                        Node::End(_) => depth -= 1,
                        _ => continue,
                    }
                    if depth == 0 {
                        return Some(index..i + 1);
                    }
                }
                None
            }
            _ => None,
        }
    }
    pub fn insert_html(&mut self, index: usize, where_: Insertion, html: &str) -> bool {
        let Some(r) = self.range(index) else {
            return false;
        };
        let range = match where_ {
            Insertion::Outer => r,
            Insertion::BeforeStart => r.start..r.start,
            Insertion::AfterEnd => r.end..r.end,
            _ if r.len() == 1 => return false,
            Insertion::Inner => r.start + 1..r.end - 1,
            Insertion::AfterStart => r.start + 1..r.start + 1,
            Insertion::BeforeEnd => r.end - 1..r.end - 1,
        };
        let mut nodes = vec![];
        ParserDelegator::parse(html, &mut nodes);
        self.splice(range, nodes);
        true
    }
}
pub struct HTMLWriter;
impl HTMLWriter {
    fn escape(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }
    pub fn write(doc: &HTMLDocument) -> String {
        let mut out = String::new();
        let mut raw = false;
        for node in &doc.nodes {
            match node {
                Node::Comment(s) => {
                    out.push_str("<!--");
                    out.push_str(s);
                    out.push_str("-->")
                }
                Node::Text(s) if raw => out.push_str(s),
                Node::Text(s) => out.push_str(&Self::escape(s)),
                Node::Start(t, a) | Node::Simple(t, a) => {
                    raw = matches!(t.0.as_str(), "script" | "style");
                    out.push('<');
                    out.push_str(&t.0);
                    for (name, value) in a {
                        out.push(' ');
                        out.push_str(name);
                        if value != "#DEFAULT" {
                            out.push_str("=\"");
                            out.push_str(&Self::escape(value).replace('"', "&quot;"));
                            out.push('"')
                        }
                    }
                    out.push('>')
                }
                Node::End(t) => {
                    raw = false;
                    out.push_str("</");
                    out.push_str(&t.0);
                    out.push('>')
                }
            }
        }
        out
    }
}
pub struct HTMLEditorKit;
impl HTMLEditorKit {
    pub fn read(html: &str) -> HTMLDocument {
        let mut doc = HTMLDocument::default();
        ParserDelegator::parse(html, &mut doc.nodes);
        doc.refresh_base();
        doc
    }
}

pub struct HTML;
impl HTML {
    pub const NULL_ATTRIBUTE_VALUE: &'static str = "#DEFAULT";
    pub fn tags() -> impl Iterator<Item = Tag> {
        include_str!("../../resources/html-tags.txt")
            .lines()
            .map(|name| Tag(name.into()))
    }
    pub fn attribute_keys() -> impl Iterator<Item = &'static str> {
        include_str!("../../resources/html-attributes.txt").lines()
    }
    pub fn tag(name: &str) -> Option<Tag> {
        Self::tags().find(|t| t.0 == name)
    }
    pub fn attribute_key(name: &str) -> Option<&'static str> {
        Self::attribute_keys().find(|&k| k == name)
    }
    pub fn integer_attribute_value(attributes: &Attributes, name: &str, default: i32) -> i32 {
        attributes
            .get(name)
            .and_then(|s| s.parse().ok())
            .unwrap_or(default)
    }
}
pub struct MuxingAttributeSet<'a>(pub Vec<&'a Attributes>);
impl MuxingAttributeSet<'_> {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.iter().find_map(|a| a.get(name).map(String::as_str))
    }
    pub fn count(&self) -> usize {
        self.0.iter().map(|a| a.len()).sum()
    }
    pub fn copy_attributes(&self) -> Attributes {
        let mut result = Attributes::new();
        for attrs in self.0.iter().rev() {
            result.extend((*attrs).clone())
        }
        result
    }
}

impl HTMLDocument {
    /// Offsets are measured in the editor's collapsed UTF-16 text. Keep the
    /// surrounding markup (including comments and hidden head content) intact.
    pub(super) fn replace_visible_text(
        &mut self,
        offsets: &[usize],
        text: &[u16],
        range: Range<usize>,
        replacement: &[u16],
    ) {
        self.replace_nodes(offsets, text, range, |result, pre| {
            push_text(result, replacement, pre)
        })
    }
    pub(super) fn replace_fragment(
        &mut self,
        offsets: &[usize],
        text: &[u16],
        range: Range<usize>,
        source: &str,
    ) {
        let mut doc = HTMLEditorKit::read(source);
        let body = doc.elements("body").next().map(|(i, _)| i);
        if let Some(i) = body {
            let end = doc
                .nodes
                .iter()
                .rposition(|n| matches!(n,Node::End(t) if t.0=="body"))
                .unwrap_or(doc.nodes.len());
            doc.nodes = doc.nodes.drain(i + 1..end.max(i + 1)).collect();
        }
        self.replace_nodes(offsets, text, range, |result, _| result.extend(doc.nodes))
    }
    fn replace_nodes(
        &mut self,
        offsets: &[usize],
        text: &[u16],
        range: Range<usize>,
        replacement: impl FnOnce(&mut Vec<Node>, bool),
    ) {
        let mut insert = Some(replacement);
        let mut result = Vec::with_capacity(self.nodes.len());
        let mut skip = None;
        let mut pre = 0usize;
        let mut nodes = self.nodes.iter().cloned().enumerate().peekable();
        let mut end_of_body = None;
        while let Some((i, node)) = nodes.next() {
            if skip == Some(i) {
                continue;
            }
            let start = offsets[i].min(text.len());
            let end = offsets
                .get(i + 1)
                .copied()
                .unwrap_or(text.len())
                .min(text.len());
            let selected = range.start < end && range.end > start;
            let at_cursor = range.start >= start
                && (range.start < end || range.start == text.len() && end == text.len());
            match &node {
                Node::Start(tag, _) if tag.preformatted() => pre += 1,
                Node::End(tag) if tag.preformatted() => pre = pre.saturating_sub(1),
                Node::End(tag) if tag.0 == "body" => end_of_body = Some(result.len()),
                Node::End(tag)
                    if selected
                        && tag.0 == "p"
                        && end > start
                        && matches!(nodes.peek(),Some((_,Node::Start(next,_))) if next==tag) =>
                {
                    if let Some(units) = insert.take() {
                        units(&mut result, false)
                    }
                    skip = Some(i + 1);
                    continue;
                }
                Node::Text(source)
                    if start < end && (selected || at_cursor && insert.is_some()) =>
                {
                    let left = range.start.clamp(start, end);
                    let right = range.end.clamp(left, end);
                    let mut units = text[start..left].to_vec();
                    if let Some(replacement) = insert.take() {
                        push_text(&mut result, &units, pre > 0);
                        units.clear();
                        replacement(&mut result, pre > 0)
                    }
                    units.extend_from_slice(&text[right..end]);
                    if pre == 0
                        && source.ends_with(|c: char| c.is_ascii_whitespace())
                        && end < text.len()
                        && text[end] == 32
                        && range.start > end
                    {
                        units.push(32)
                    }
                    push_text(&mut result, &units, pre > 0);
                    continue;
                }
                Node::Simple(..) if end > start && (selected || at_cursor) => {
                    if let Some(units) = insert.take() {
                        units(&mut result, pre > 0)
                    }
                    if selected {
                        continue;
                    }
                }
                _ => (),
            }
            result.push(node)
        }
        if let Some(units) = insert {
            let mut tail = vec![];
            units(&mut tail, false);
            let i = end_of_body.unwrap_or(result.len());
            result.splice(i..i, tail);
        }
        self.splice(0..self.nodes.len(), result);
    }
}
fn push_text(nodes: &mut Vec<Node>, units: &[u16], pre: bool) {
    if pre {
        if units.is_empty() {
            return;
        }
        if let Some(Node::Text(last)) = nodes.last_mut() {
            last.push_str(&String::from_utf16_lossy(units));
            return;
        }
        nodes.push(Node::Text(String::from_utf16_lossy(units)));
        return;
    }
    for (i, line) in units.split(|u| *u == 10).enumerate() {
        if i > 0 {
            nodes.push(Node::Simple(Tag("br".into()), Attributes::new()))
        }
        if !line.is_empty() {
            nodes.push(Node::Text(String::from_utf16_lossy(line)))
        }
    }
}

impl HTMLDocument {
    /// Write just the visible selection, reopening its enclosing inline styles.
    pub(super) fn fragment(&self, offsets: &[usize], text: &[u16], range: Range<usize>) -> String {
        let mut result = Self::default();
        let mut stack = Vec::new();
        let mut opened = 0;
        for (i, node) in self.nodes.iter().enumerate() {
            let start = offsets[i].min(text.len());
            if start >= range.end {
                break;
            }
            let end = offsets
                .get(i + 1)
                .copied()
                .unwrap_or(text.len())
                .min(text.len());
            let from = start.max(range.start);
            let to = end.min(range.end);
            if from < to {
                result.nodes.extend_from_slice(&stack[opened..]);
                opened = stack.len();
                match node {
                    Node::Simple(..) => result.nodes.push(node.clone()),
                    _ => push_text(&mut result.nodes, &text[from..to], false),
                }
            }
            match node {
                Node::Start(t, _)
                    if !t.is_block() && !matches!(t.0.as_str(), "html" | "body" | "head") =>
                {
                    stack.push(node.clone())
                }
                Node::End(t) if matches!(stack.last(),Some(Node::Start(top,_)) if top==t) => {
                    stack.pop();
                    if opened > stack.len() {
                        result.nodes.push(node.clone());
                        opened -= 1;
                    }
                }
                _ => (),
            }
        }
        for node in stack[..opened].iter().rev() {
            if let Node::Start(t, _) = node {
                result.nodes.push(Node::End(t.clone()))
            }
        }
        HTMLWriter::write(&result)
    }
}
