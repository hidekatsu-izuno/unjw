//! Document editing, filters and element traversal. Offsets are UTF-16 indices.
use super::{
    BadLocation, PlainDocument,
    content::Position,
    style::SimpleAttributeSet,
    styled::{DefaultStyledDocument, Element},
};
use std::{any::Any, collections::HashMap, ops::Range, rc::Rc};
pub type BadLocationException = BadLocation;
#[derive(Clone)]
pub struct DocumentElement {
    pub name: &'static str,
    pub range: Range<usize>,
    pub attributes: SimpleAttributeSet,
    pub children: Vec<DocumentElement>,
}
impl DocumentElement {
    fn branch(name: &'static str, range: Range<usize>) -> Self {
        Self {
            name,
            range,
            attributes: Default::default(),
            children: vec![],
        }
    }
    pub fn element_index(&self, pos: usize) -> Option<usize> {
        if self.children.is_empty() {
            return None;
        }
        Some(
            self.children
                .partition_point(|e| e.range.end <= pos)
                .min(self.children.len() - 1),
        )
    }
    pub fn leaf_at(&self, pos: usize) -> &Self {
        let mut e = self;
        while let Some(i) = e.element_index(pos) {
            e = &e.children[i]
        }
        e
    }
}
#[derive(Clone)]
pub struct ElementIterator<'a> {
    root: &'a DocumentElement,
    stack: Vec<(&'a DocumentElement, usize)>,
    current: Option<&'a DocumentElement>,
    previous: Option<&'a DocumentElement>,
    started: bool,
}
impl<'a> ElementIterator<'a> {
    pub fn new(root: &'a DocumentElement) -> Self {
        Self {
            root,
            stack: vec![],
            current: None,
            previous: None,
            started: false,
        }
    }
    pub fn first(&mut self) -> &'a DocumentElement {
        self.started = true;
        self.stack.clear();
        self.previous = None;
        self.current = Some(self.root);
        if !self.root.children.is_empty() {
            self.stack.push((self.root, 0))
        }
        self.root
    }
    pub fn depth(&self) -> usize {
        self.stack.len()
    }
    pub fn current(&mut self) -> Option<&'a DocumentElement> {
        if !self.started {
            return Some(self.first());
        }
        self.stack.last().and(self.current)
    }
    pub fn previous(&self) -> Option<&'a DocumentElement> {
        self.previous
    }
}
impl<'a> Iterator for ElementIterator<'a> {
    type Item = &'a DocumentElement;
    fn next(&mut self) -> Option<Self::Item> {
        if !self.started {
            return Some(self.first());
        }
        while let Some((parent, i)) = self.stack.last_mut() {
            if let Some(child) = parent.children.get(*i) {
                *i += 1;
                if !child.children.is_empty() {
                    self.stack.push((child, 0))
                }
                self.previous = self.current.replace(child);
                return self.current;
            }
            self.stack.pop();
        }
        self.current = None;
        self.previous = None;
        None
    }
}
#[test]
fn single_leaf_has_no_stack_entry() {
    let leaf = DocumentElement::branch("content", 0..1);
    let mut it = ElementIterator::new(&leaf);
    assert!(std::ptr::eq(it.current().unwrap(), &leaf));
    assert_eq!(it.depth(), 0);
    assert!(it.current().is_none());
    assert!(it.next().is_none());
    assert!(std::ptr::eq(it.first(), &leaf));
    assert!(it.clone().current().is_none());
}

pub trait Document {
    fn length(&self) -> usize;
    fn get_text(&self, range: Range<usize>) -> Result<Vec<u16>, BadLocation>;
    fn create_position(&self, offset: usize) -> Position;
    fn start_position(&self) -> Position {
        self.create_position(0)
    }
    fn end_position(&self) -> Position {
        self.create_position(self.length() + 1)
    }
    fn default_root_element(&self) -> DocumentElement;
    fn replace(
        &mut self,
        range: Range<usize>,
        units: &[u16],
        attrs: &SimpleAttributeSet,
    ) -> Result<(), BadLocation>;
}
fn check(range: &Range<usize>, max: usize) -> Result<(), BadLocation> {
    if range.start > range.end || range.end > max {
        Err(BadLocation(range.start))
    } else {
        Ok(())
    }
}
impl Document for PlainDocument {
    fn length(&self) -> usize {
        self.text().len()
    }
    fn get_text(&self, r: Range<usize>) -> Result<Vec<u16>, BadLocation> {
        let n = self.length();
        check(&r, n + 1)?;
        let mut text = self.text()[r.start.min(n)..r.end.min(n)].to_vec();
        if r.start <= n && r.end > n {
            text.push(10)
        }
        Ok(text)
    }
    fn create_position(&self, offset: usize) -> Position {
        self.content.marks.position(offset, true)
    }
    fn default_root_element(&self) -> DocumentElement {
        let mut root = DocumentElement::branch("paragraph", 0..self.length() + 1);
        let mut from = 0;
        for to in self
            .line_starts()
            .skip(1)
            .chain(std::iter::once(self.length() + 1))
        {
            root.children
                .push(DocumentElement::branch("content", from..to));
            from = to;
        }
        root
    }
    fn replace(
        &mut self,
        r: Range<usize>,
        units: &[u16],
        _: &SimpleAttributeSet,
    ) -> Result<(), BadLocation> {
        check(&r, self.length())?;
        self.remove(r.start, r.len())?;
        self.insert(r.start, units)
    }
}
impl Document for DefaultStyledDocument {
    fn length(&self) -> usize {
        DefaultStyledDocument::length(self)
    }
    fn get_text(&self, r: Range<usize>) -> Result<Vec<u16>, BadLocation> {
        check(&r, self.length() + 1)?;
        DefaultStyledDocument::get_text(self, r)
    }
    fn create_position(&self, offset: usize) -> Position {
        DefaultStyledDocument::create_position(self, offset)
    }
    fn default_root_element(&self) -> DocumentElement {
        let mut root = DocumentElement::branch("section", 0..self.length() + 1);
        let mut runs = self.runs().iter().peekable();
        for p in self.paragraphs() {
            let mut para = DocumentElement::branch("paragraph", p.range.clone());
            para.attributes = p.attributes.clone();
            while let Some(run) = runs.peek() {
                if run.range.start >= p.range.end {
                    break;
                }
                let mut leaf = DocumentElement::branch(
                    "content",
                    run.range.start.max(p.range.start)..run.range.end.min(p.range.end),
                );
                leaf.attributes = run.attributes.clone();
                para.children.push(leaf);
                if run.range.end > p.range.end {
                    break;
                }
                runs.next();
            }
            root.children.push(para)
        }
        root
    }
    fn replace(
        &mut self,
        r: Range<usize>,
        units: &[u16],
        attrs: &SimpleAttributeSet,
    ) -> Result<(), BadLocation> {
        check(&r, self.length())?;
        let pos = r.start;
        self.remove(r)?;
        self.insert_string(pos, units, attrs)
    }
}
pub trait StyledDocument: Document {
    fn paragraph(&self, offset: usize) -> &Element;
    fn character(&self, offset: usize) -> &Element;
    fn set_character_attributes(
        &mut self,
        r: Range<usize>,
        attrs: &SimpleAttributeSet,
        replace: bool,
    );
    fn set_paragraph_attributes(
        &mut self,
        r: Range<usize>,
        attrs: &SimpleAttributeSet,
        replace: bool,
    );
}
impl StyledDocument for DefaultStyledDocument {
    fn paragraph(&self, offset: usize) -> &Element {
        self.paragraph_element(offset)
    }
    fn character(&self, offset: usize) -> &Element {
        self.character_element(offset)
    }
    fn set_character_attributes(&mut self, r: Range<usize>, a: &SimpleAttributeSet, replace: bool) {
        DefaultStyledDocument::set_character_attributes(self, r, a, replace)
    }
    fn set_paragraph_attributes(&mut self, r: Range<usize>, a: &SimpleAttributeSet, replace: bool) {
        DefaultStyledDocument::set_paragraph_attributes(self, r, a, replace)
    }
}
pub trait DocumentFilter {
    fn replace(
        &self,
        bypass: &mut dyn Document,
        r: Range<usize>,
        units: &[u16],
        attrs: &SimpleAttributeSet,
    ) -> Result<(), BadLocation> {
        bypass.replace(r, units, attrs)
    }
    fn insert_string(
        &self,
        bypass: &mut dyn Document,
        offset: usize,
        units: &[u16],
        attrs: &SimpleAttributeSet,
    ) -> Result<(), BadLocation> {
        bypass.replace(offset..offset, units, attrs)
    }
    fn remove(&self, bypass: &mut dyn Document, r: Range<usize>) -> Result<(), BadLocation> {
        bypass.replace(r, &[], &Default::default())
    }
}
#[derive(Default)]
pub struct AbstractDocument<D> {
    pub document: D,
    pub filter: Option<Rc<dyn DocumentFilter>>,
    properties: HashMap<String, Rc<dyn Any>>,
}
impl<D: Document> AbstractDocument<D> {
    pub fn property<T: Any>(&self, name: &str) -> Option<&T> {
        self.properties.get(name)?.downcast_ref()
    }
    pub fn put_property(&mut self, name: String, value: Option<Rc<dyn Any>>) {
        if let Some(v) = value {
            self.properties.insert(name, v);
        } else {
            self.properties.remove(&name);
        }
    }
    pub fn insert_string(
        &mut self,
        pos: usize,
        text: &[u16],
        attrs: &SimpleAttributeSet,
    ) -> Result<(), BadLocation> {
        if text.is_empty() {
            return Ok(());
        }
        if let Some(f) = &self.filter {
            f.insert_string(&mut self.document, pos, text, attrs)
        } else {
            self.document.replace(pos..pos, text, attrs)
        }
    }
    pub fn remove(&mut self, r: Range<usize>) -> Result<(), BadLocation> {
        if let Some(f) = &self.filter {
            f.remove(&mut self.document, r)
        } else {
            self.document.replace(r, &[], &Default::default())
        }
    }
}
impl<D: Document> Document for AbstractDocument<D> {
    fn length(&self) -> usize {
        self.document.length()
    }
    fn get_text(&self, r: Range<usize>) -> Result<Vec<u16>, BadLocation> {
        self.document.get_text(r)
    }
    fn create_position(&self, offset: usize) -> Position {
        self.document.create_position(offset)
    }
    fn default_root_element(&self) -> DocumentElement {
        self.document.default_root_element()
    }
    fn replace(
        &mut self,
        r: Range<usize>,
        text: &[u16],
        attrs: &SimpleAttributeSet,
    ) -> Result<(), BadLocation> {
        if r.start == r.end && text.is_empty() {
            return Ok(());
        }
        if let Some(f) = &self.filter {
            f.replace(&mut self.document, r, text, attrs)
        } else {
            self.document.replace(r, text, attrs)
        }
    }
}

pub struct AbstractWriter {
    pub range: Range<usize>,
    pub max_line_length: usize,
    pub indent_space: usize,
    pub can_wrap_lines: bool,
    pub line_separator: Vec<u16>,
    indent_level: usize,
    excess_indent: usize,
    current_length: usize,
    empty: bool,
    output: Vec<u16>,
}
impl AbstractWriter {
    pub fn new(range: Range<usize>) -> Self {
        Self {
            range,
            max_line_length: 100,
            indent_space: 2,
            can_wrap_lines: true,
            line_separator: vec![10],
            indent_level: 0,
            excess_indent: 0,
            current_length: 0,
            empty: true,
            output: vec![],
        }
    }
    pub fn output(&self) -> &[u16] {
        &self.output
    }
    pub fn into_output(self) -> Vec<u16> {
        self.output
    }
    pub fn current_line_length(&self) -> usize {
        self.current_length
    }
    pub fn is_line_empty(&self) -> bool {
        self.empty
    }
    pub fn indent_level(&self) -> usize {
        self.indent_level
    }
    pub fn in_range(&self, e: &DocumentElement) -> bool {
        self.range.start < e.range.end && e.range.start < self.range.end
    }
    pub fn text(&mut self, doc: &dyn Document, e: &DocumentElement) -> Result<(), BadLocation> {
        let range = self.range.start.max(e.range.start)..self.range.end.min(e.range.end);
        if !range.is_empty() {
            self.write(&doc.get_text(range)?)
        }
        Ok(())
    }
    pub fn incr_indent(&mut self) {
        if self.excess_indent > 0
            || (self.indent_level + 1).saturating_mul(self.indent_space) >= self.max_line_length
        {
            self.excess_indent += 1
        } else {
            self.indent_level += 1
        }
    }
    pub fn decr_indent(&mut self) {
        if self.excess_indent > 0 {
            self.excess_indent -= 1
        } else {
            self.indent_level = self.indent_level.saturating_sub(1)
        }
    }
    pub fn indent(&mut self) {
        let n = self.indent_space * self.indent_level;
        self.output.resize(self.output.len() + n, 32);
        self.current_length += n
    }
    pub fn write_line_separator(&mut self) {
        self.output.extend_from_slice(&self.line_separator);
        self.empty = true;
        self.current_length = 0
    }
    fn emit(&mut self, units: &[u16]) {
        if !units.is_empty() {
            self.output.extend_from_slice(units);
            self.current_length += units.len();
            self.empty = false
        }
    }
    pub fn write(&mut self, mut units: &[u16]) {
        fn space(v: &u16) -> bool {
            matches!(*v,9..=13|28..=32|0x1680|0x2000..=0x2006|0x2008..=0x200a|0x2028|0x2029|0x205f|0x3000)
        }
        while !units.is_empty() {
            let nl = units.iter().position(|&v| v == 10);
            let room = self.max_line_length.saturating_sub(self.current_length);
            let (count, force) = if !self.can_wrap_lines || nl.unwrap_or(units.len()) < room {
                let Some(n) = nl else {
                    self.emit(units);
                    break;
                };
                (n, true)
            } else {
                let limit = room.saturating_sub(1).min(units.len());
                if let Some(i) = units[..limit].iter().rposition(space) {
                    (i + 1, false)
                } else if let Some(i) = units.iter().position(space) {
                    if units[i] == 10 {
                        (i, true)
                    } else {
                        (i + 1, false)
                    }
                } else {
                    self.emit(units);
                    break;
                }
            };
            self.emit(&units[..count]);
            units = &units[count + usize::from(force)..];
            self.write_line_separator();
            if self.can_wrap_lines && (!units.is_empty() || !force) {
                self.indent()
            }
        }
    }
}
