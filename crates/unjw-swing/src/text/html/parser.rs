//! Binary HTML DTD, content model and entity lookup.
pub mod callback;
use std::{collections::BTreeMap, sync::LazyLock};
#[derive(Debug)]
pub struct Entity {
    pub kind: u32,
    pub data: String,
}
impl Entity {
    pub fn general(&self) -> bool {
        self.kind & 65536 != 0
    }
    pub fn parameter(&self) -> bool {
        self.kind & (1 << 18) != 0
    }
}
#[derive(Debug)]
pub struct ContentModel {
    pub operator: u8,
    pub element: Option<String>,
    pub children: Vec<Self>,
}
impl ContentModel {
    pub fn empty(&self) -> bool {
        match self.operator {
            b'*' | b'?' => true,
            b'+' | b'|' => self.children.iter().any(Self::empty),
            b',' | b'&' => self.children.iter().all(Self::empty),
            _ => false,
        }
    }
    pub fn elements<'a>(&'a self, out: &mut Vec<&'a str>) {
        if let Some(s) = &self.element {
            out.push(s)
        }
        for child in &self.children {
            child.elements(out)
        }
    }
    pub fn first(&self, tag: &str) -> bool {
        if let Some(s) = &self.element {
            return s == tag;
        }
        for child in &self.children {
            if child.first(tag) {
                return true;
            }
            if self.operator == b',' && !child.empty() {
                return false;
            }
        }
        false
    }
}
#[derive(Debug)]
pub struct AttributeList {
    pub name: String,
    pub kind: u8,
    pub modifier: u8,
    pub value: Option<String>,
    pub values: Vec<String>,
}
#[derive(Debug)]
pub struct Element {
    pub kind: u8,
    pub omit_start: bool,
    pub omit_end: bool,
    pub content: Vec<ContentModel>,
    pub exclusions: Vec<String>,
    pub inclusions: Vec<String>,
    pub attributes: Vec<AttributeList>,
}
impl Element {
    pub fn empty(&self) -> bool {
        self.kind == 17
    }
    pub fn attribute(&self, name: &str) -> Option<&AttributeList> {
        self.attributes.iter().find(|a| a.name == name)
    }
    pub fn attribute_by_value(&self, value: &str) -> Option<&AttributeList> {
        self.attributes
            .iter()
            .find(|a| a.values.iter().any(|s| s == value))
    }
}
#[derive(Debug, Default)]
pub struct DTD {
    pub entities: BTreeMap<String, Entity>,
    pub elements: BTreeMap<String, Element>,
}
struct Input<'a> {
    data: &'a [u8],
    names: Vec<String>,
}
impl Input<'_> {
    fn byte(&mut self) -> Option<u8> {
        let (&b, tail) = self.data.split_first()?;
        self.data = tail;
        Some(b)
    }
    fn short(&mut self) -> Option<usize> {
        Some(u16::from_be_bytes([self.byte()?, self.byte()?]) as usize)
    }
    fn utf(&mut self) -> Option<String> {
        let n = self.short()?;
        let (data, rest) = self.data.split_at_checked(n)?;
        self.data = rest;
        let mut units = Vec::new();
        let mut bytes = data.iter().copied();
        while let Some(b) = bytes.next() {
            let unit = match b {
                0..=127 => b as u16,
                192..=223 => ((b as u16 & 31) << 6) | (bytes.next()? as u16 & 63),
                224..=239 => {
                    ((b as u16 & 15) << 12)
                        | ((bytes.next()? as u16 & 63) << 6)
                        | (bytes.next()? as u16 & 63)
                }
                _ => return None,
            };
            units.push(unit)
        }
        String::from_utf16(&units).ok()
    }
    fn name(&mut self) -> Option<String> {
        let i = self.short()?;
        self.names.get(i).cloned()
    }
    fn names(&mut self) -> Option<Vec<String>> {
        (0..self.short()?).map(|_| self.name()).collect()
    }
    fn content(&mut self, depth: usize) -> Option<Vec<ContentModel>> {
        if depth > 256 {
            return None;
        }
        let mut result = Vec::new();
        loop {
            let flag = self.byte()?;
            if flag == 0 {
                return Some(result);
            }
            let operator = self.byte()?;
            let (element, children) = match flag {
                1 => (None, self.content(depth + 1)?),
                2 => (Some(self.name()?), vec![]),
                _ => return None,
            };
            result.push(ContentModel {
                operator,
                element,
                children,
            })
        }
    }
    fn attributes(&mut self) -> Option<Vec<AttributeList>> {
        let mut out = Vec::new();
        for _ in 0..self.byte()? {
            let name = self.name()?;
            let kind = self.byte()?;
            let modifier = self.byte()?;
            let index = self.short()?;
            let value = if index == 65535 {
                None
            } else {
                Some(self.names.get(index)?.clone())
            };
            out.push(AttributeList {
                name,
                kind,
                modifier,
                value,
                values: self.names()?,
            })
        }
        out.reverse();
        Some(out)
    }
}
impl DTD {
    pub fn read(data: &[u8]) -> Option<Self> {
        let mut input = Input {
            data: data.get(4..)?,
            names: vec![],
        };
        for _ in 0..input.short()? {
            let name = input.utf()?;
            input.names.push(name)
        }
        let mut dtd = Self::default();
        for _ in 0..input.short()? {
            let name = input.name()?;
            let kind = input.byte()? as u32 | 65536;
            let data = input.utf()?;
            dtd.entities.insert(name, Entity { kind, data });
        }
        for _ in 0..input.short()? {
            let name = input.name()?;
            let kind = input.byte()?;
            let flags = input.byte()?;
            dtd.elements.insert(
                name,
                Element {
                    kind,
                    omit_start: flags & 1 != 0,
                    omit_end: flags & 2 != 0,
                    content: input.content(0)?,
                    exclusions: input.names()?,
                    inclusions: input.names()?,
                    attributes: input.attributes()?,
                },
            );
        }
        Some(dtd)
    }
    pub fn decode(&self, source: &str) -> String {
        let mut output = String::new();
        let mut rest = source;
        while let Some((prefix, tail)) = rest.split_once('&') {
            output.push_str(prefix);
            let len = tail
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'#')
                .count();
            let (name, next) = tail.split_at(len);
            let numeric =
                if let Some(hex) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                    u32::from_str_radix(hex, 16).ok()
                } else {
                    name.strip_prefix('#').and_then(|n| n.parse().ok())
                };
            if let Some(c) = numeric.and_then(char::from_u32) {
                output.push(c)
            } else if let Some(entity) = self.entities.get(name) {
                output.push_str(&entity.data)
            } else {
                output.push('&');
                rest = tail;
                continue;
            }
            rest = next.strip_prefix(';').unwrap_or(next)
        }
        output.push_str(rest);
        output
    }
}
pub static HTML32: LazyLock<DTD> = LazyLock::new(|| {
    DTD::read(include_bytes!("../../../resources/html32.bdtd")).expect("local HTML 3.2 DTD")
});

pub struct DTDConstants;
impl DTDConstants {
    pub const CDATA: u8 = 1;
    pub const ENTITY: u8 = 2;
    pub const ENTITIES: u8 = 3;
    pub const ID: u8 = 4;
    pub const IDREF: u8 = 5;
    pub const IDREFS: u8 = 6;
    pub const NAME: u8 = 7;
    pub const NAMES: u8 = 8;
    pub const NMTOKEN: u8 = 9;
    pub const NMTOKENS: u8 = 10;
    pub const NOTATION: u8 = 11;
    pub const NUMBER: u8 = 12;
    pub const NUMBERS: u8 = 13;
    pub const NUTOKEN: u8 = 14;
    pub const NUTOKENS: u8 = 15;
    pub const RCDATA: u8 = 16;
    pub const EMPTY: u8 = 17;
    pub const MODEL: u8 = 18;
    pub const ANY: u8 = 19;
    pub const FIXED: u8 = 1;
    pub const REQUIRED: u8 = 2;
    pub const CURRENT: u8 = 3;
    pub const CONREF: u8 = 4;
    pub const IMPLIED: u8 = 5;
    pub const PUBLIC: u8 = 10;
    pub const SDATA: u8 = 11;
    pub const PI: u8 = 12;
    pub const STARTTAG: u8 = 13;
    pub const ENDTAG: u8 = 14;
    pub const MS: u8 = 15;
    pub const MD: u8 = 16;
    pub const SYSTEM: u8 = 17;
    pub const GENERAL: u32 = 1 << 16;
    pub const DEFAULT: u32 = 1 << 17;
    pub const PARAMETER: u32 = 1 << 18;
}

#[derive(Clone)]
struct Pending<'a> {
    model: &'a ContentModel,
    repeated: bool,
    used: Vec<bool>,
}
impl<'a> Pending<'a> {
    fn new(model: &'a ContentModel) -> Self {
        let used = if model.operator == b'&' {
            vec![false; model.children.len()]
        } else {
            vec![]
        };
        Self {
            model,
            repeated: false,
            used,
        }
    }
    fn optional(&self) -> bool {
        match self.model.operator {
            b'+' => self.repeated || self.model.empty(),
            b'&' => self
                .model
                .children
                .iter()
                .zip(&self.used)
                .all(|(c, used)| *used || c.empty()),
            _ => self.model.empty(),
        }
    }
}
#[derive(Clone)]
pub struct ContentModelState<'a> {
    pending: Vec<Pending<'a>>,
}
impl<'a> ContentModelState<'a> {
    pub fn new(model: &'a ContentModel) -> Self {
        Self {
            pending: vec![Pending::new(model)],
        }
    }
    pub fn terminate(&self) -> bool {
        self.pending.iter().all(Pending::optional)
    }
    pub fn first(&self) -> Option<&'a str> {
        let top = self.pending.last()?;
        if top.repeated {
            return None;
        }
        let mut model = top.model;
        loop {
            if let Some(s) = model.element.as_deref() {
                return Some(s);
            }
            if !matches!(model.operator, b',' | b'+') {
                return None;
            }
            model = model.children.first()?
        }
    }
    pub fn advance(&self, name: &str) -> Option<Self> {
        let mut next = self.clone();
        while let Some(mut item) = next.pending.pop() {
            let m = item.model;
            if let Some(element) = &m.element {
                if element == name {
                    return Some(next);
                }
                return None;
            }
            match m.operator {
                b',' => next
                    .pending
                    .extend(m.children.iter().rev().map(Pending::new)),
                b'*' | b'+' | b'?' => {
                    let child = m.children.first()?;
                    if child.first(name) {
                        if m.operator != b'?' {
                            item.repeated = true;
                            next.pending.push(item)
                        }
                        next.pending.push(Pending::new(child))
                    } else if !item.optional() {
                        return None;
                    }
                }
                b'|' => {
                    if let Some(child) = m.children.iter().find(|v| v.first(name)) {
                        next.pending.push(Pending::new(child))
                    } else if !item.optional() {
                        return None;
                    }
                }
                b'&' => {
                    if let Some((i, child)) = m
                        .children
                        .iter()
                        .enumerate()
                        .find(|(i, c)| !item.used[*i] && c.first(name))
                    {
                        item.used[i] = true;
                        next.pending.push(item);
                        next.pending.push(Pending::new(child))
                    } else if !item.optional() {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        None
    }
}
#[derive(Clone)]
pub struct TagElement<'a> {
    pub name: &'a str,
    pub element: &'a Element,
    pub fictional: bool,
}
impl<'a> TagElement<'a> {
    pub fn lookup(dtd: &'a DTD, name: &str, fictional: bool) -> Option<Self> {
        let (name, element) = dtd.elements.get_key_value(name)?;
        Some(Self {
            name,
            element,
            fictional,
        })
    }
    pub fn breaks_flow(&self) -> bool {
        super::Tag(self.name.into()).breaks_flow()
    }
    pub fn preformatted(&self) -> bool {
        matches!(self.name, "pre" | "textarea")
    }
}
pub struct TagStack<'a> {
    pub tag: TagElement<'a>,
    pub state: Option<ContentModelState<'a>>,
    pub preformatted: bool,
    inclusions: std::collections::BTreeSet<&'a str>,
    exclusions: std::collections::BTreeSet<&'a str>,
}
impl<'a> TagStack<'a> {
    pub fn new(tag: TagElement<'a>, parent: Option<&Self>) -> Self {
        let mut inclusions = parent.map(|p| p.inclusions.clone()).unwrap_or_default();
        let mut exclusions = parent.map(|p| p.exclusions.clone()).unwrap_or_default();
        inclusions.extend(tag.element.inclusions.iter().map(String::as_str));
        exclusions.extend(tag.element.exclusions.iter().map(String::as_str));
        let preformatted = tag.preformatted() || parent.is_some_and(|p| p.preformatted);
        let state = tag.element.content.first().map(ContentModelState::new);
        Self {
            tag,
            state,
            preformatted,
            inclusions,
            exclusions,
        }
    }
    pub fn advance(&mut self, name: &str) -> bool {
        if self.exclusions.contains(name) {
            return false;
        }
        if let Some(state) = &self.state {
            if let Some(next) = state.advance(name) {
                self.state = Some(next);
                return true;
            }
        } else if self.tag.element.kind == DTDConstants::ANY {
            return true;
        }
        self.inclusions.contains(name)
    }
    pub fn terminate(&self) -> bool {
        self.state.as_ref().is_none_or(ContentModelState::terminate)
    }
    pub fn first(&self) -> Option<&'a str> {
        self.state.as_ref()?.first()
    }
}

use super::{Node, ParserCallback, ParserDelegator, Tag};
use crate::text::editor::ChangedCharSetException;
pub struct Parser<'d, 'c> {
    pub dtd: &'d DTD,
    callback: &'c mut dyn ParserCallback,
    stack: Vec<Option<TagStack<'d>>>,
    ignore_charset: bool,
    error: Option<ChangedCharSetException>,
}
pub struct DocumentParser;
impl DocumentParser {
    pub fn parse(
        source: &str,
        callback: &mut dyn ParserCallback,
        ignore_charset: bool,
    ) -> Result<(), ChangedCharSetException> {
        Parser::new(&HTML32, callback, ignore_charset).parse(source)
    }
}
impl<'d, 'c> Parser<'d, 'c> {
    pub fn new(dtd: &'d DTD, callback: &'c mut dyn ParserCallback, ignore_charset: bool) -> Self {
        Self {
            dtd,
            callback,
            stack: vec![],
            ignore_charset,
            error: None,
        }
    }
    pub fn parse(mut self, source: &str) -> Result<(), ChangedCharSetException> {
        ParserDelegator::tokenize(source, &mut self);
        self.error.map_or(Ok(()), Err)
    }
    fn close_top(&mut self, pos: usize) {
        if let Some(Some(entry)) = self.stack.pop() {
            self.callback
                .handle(Node::End(Tag(entry.tag.name.into())), pos)
        }
    }
    fn accept(&mut self, name: &str, pos: usize) {
        while let Some(Some(parent)) = self.stack.last_mut() {
            if parent.advance(name) {
                break;
            }
            if !parent.tag.element.omit_end || !parent.terminate() {
                break;
            }
            self.close_top(pos)
        }
    }
}
impl ParserCallback for Parser<'_, '_> {
    fn handle(&mut self, node: Node, pos: usize) {
        if self.error.is_some() {
            return;
        }
        match &node {
            Node::Simple(tag, a) | Node::Start(tag, a) => {
                if tag.0 == "meta" && !self.ignore_charset {
                    if let (Some(key), Some(content)) = (a.get("http-equiv"), a.get("content")) {
                        let charset = key.eq_ignore_ascii_case("charset");
                        if charset
                            || key.eq_ignore_ascii_case("content-type")
                                && !content.eq_ignore_ascii_case("text/html")
                                && !content.eq_ignore_ascii_case("text/plain")
                        {
                            self.error = Some(ChangedCharSetException {
                                char_set_spec: content.clone(),
                                key_equals_char_set: charset,
                            });
                            return;
                        }
                    }
                }
                let known = TagElement::lookup(self.dtd, &tag.0, false);
                if known.is_some() {
                    self.accept(&tag.0, pos)
                }
                if matches!(node, Node::Start(..)) {
                    let parent = self.stack.last().and_then(Option::as_ref);
                    let entry = known.map(|tag| TagStack::new(tag, parent));
                    self.stack.push(entry);
                }
            }
            Node::End(tag) => {
                if self.dtd.elements.contains_key(&tag.0) {
                    let Some(i) = self
                        .stack
                        .iter()
                        .rposition(|entry| entry.as_ref().is_some_and(|s| s.tag.name == tag.0))
                    else {
                        return;
                    };
                    while self.stack.len() > i + 1 {
                        self.close_top(pos)
                    }
                }
                self.stack.pop();
            }
            Node::Text(s) if !s.trim().is_empty() => self.accept("#pcdata", pos),
            _ => {}
        }
        self.callback.handle(node, pos)
    }
}
