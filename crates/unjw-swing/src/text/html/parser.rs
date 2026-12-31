//! Binary HTML DTD, content model and entity lookup.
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
