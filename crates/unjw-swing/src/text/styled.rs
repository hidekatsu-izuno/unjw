//! Styled paragraphs and runs. The last paragraph includes the content's
//! implicit newline, which is outside the document's editable range.
use super::{
    BadLocation,
    content::{GapContent, Position},
    style::*,
};
use crate::EventListenerList;
use std::{ops::Range, rc::Rc};
#[derive(Clone)]
pub struct Element {
    pub range: Range<usize>,
    pub attributes: SimpleAttributeSet,
}
impl Element {
    fn update(&mut self, attrs: &SimpleAttributeSet, replace: bool) {
        if replace {
            self.attributes = attrs.clone()
        } else {
            self.attributes.add_attributes(attrs)
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Update {
    Insert(Range<usize>),
    Remove(Range<usize>),
    Change(Range<usize>),
}
pub struct DefaultStyledDocument {
    content: GapContent,
    paragraphs: Vec<Element>,
    runs: Vec<Element>,
    pub styles: StyleContext,
    pub events: EventListenerList<Update>,
}
impl Default for DefaultStyledDocument {
    fn default() -> Self {
        Self::new(StyleContext::default())
    }
}
impl DefaultStyledDocument {
    pub fn new(styles: StyleContext) -> Self {
        let mut p = SimpleAttributeSet::default();
        p.set_resolve_parent(styles.style("default"));
        Self {
            content: GapContent::new(4096),
            paragraphs: vec![Element {
                range: 0..1,
                attributes: p,
            }],
            runs: vec![Element {
                range: 0..1,
                attributes: Default::default(),
            }],
            styles,
            events: Default::default(),
        }
    }
    pub fn length(&self) -> usize {
        self.content.length() - 1
    }
    pub fn get_text(&self, range: Range<usize>) -> Result<Vec<u16>, BadLocation> {
        self.content.get_string(range.start, range.len())
    }
    pub fn create_position(&self, offset: usize) -> Position {
        self.content.create_position(offset)
    }
    pub fn paragraphs(&self) -> &[Element] {
        &self.paragraphs
    }
    pub fn runs(&self) -> &[Element] {
        &self.runs
    }
    fn paragraph_index(&self, pos: usize) -> usize {
        self.paragraphs
            .partition_point(|p| p.range.end <= pos)
            .min(self.paragraphs.len() - 1)
    }
    pub fn paragraph_element(&self, pos: usize) -> &Element {
        &self.paragraphs[self.paragraph_index(pos)]
    }
    pub fn character_element(&self, pos: usize) -> &Element {
        &self.runs[self
            .runs
            .partition_point(|r| r.range.end <= pos)
            .min(self.runs.len() - 1)]
    }
    pub fn logical_style(&self, pos: usize) -> Option<Rc<Style>> {
        self.paragraph_element(pos).attributes.resolve_parent()
    }
    pub fn set_logical_style(&mut self, pos: usize, style: Option<Rc<Style>>) {
        let i = self.paragraph_index(pos);
        self.paragraphs[i].attributes.set_resolve_parent(style);
        self.events
            .fire(Update::Change(self.paragraphs[i].range.clone()))
    }
    fn split_run(&mut self, pos: usize) -> usize {
        let i = self.runs.partition_point(|r| r.range.end <= pos);
        if i == self.runs.len() || self.runs[i].range.start == pos {
            return i;
        }
        let mut right = self.runs[i].clone();
        right.range.start = pos;
        self.runs[i].range.end = pos;
        self.runs.insert(i + 1, right);
        i + 1
    }
    fn normalize(&mut self) {
        let mut i = 1;
        let mut paragraph = 0;
        while i < self.runs.len() {
            let start = self.runs[i].range.start;
            if self.paragraphs[paragraph].range.end == start {
                paragraph += 1;
                i += 1;
                continue;
            }
            if self.runs[i].attributes == self.runs[i - 1].attributes {
                let end = self.runs.remove(i).range.end;
                self.runs[i - 1].range.end = end
            } else {
                i += 1
            }
        }
    }
    pub fn set_character_attributes(
        &mut self,
        range: Range<usize>,
        attrs: &SimpleAttributeSet,
        replace: bool,
    ) {
        if range.is_empty() || range.end > self.content.length() {
            return;
        }
        let start = self.split_run(range.start);
        let end = self.split_run(range.end);
        for run in &mut self.runs[start..end] {
            run.update(attrs, replace)
        }
        self.events.fire(Update::Change(range))
    }
    pub fn set_paragraph_attributes(
        &mut self,
        range: Range<usize>,
        attrs: &SimpleAttributeSet,
        replace: bool,
    ) {
        let start = self.paragraph_index(range.start);
        let end = self.paragraph_index(range.start.max(range.end.saturating_sub(1)));
        for p in &mut self.paragraphs[start..=end] {
            p.update(attrs, replace)
        }
        self.events.fire(Update::Change(range))
    }
    pub fn insert_string(
        &mut self,
        pos: usize,
        units: &[u16],
        attrs: &SimpleAttributeSet,
    ) -> Result<(), BadLocation> {
        if units.is_empty() {
            return Ok(());
        }
        self.content.insert_string(pos, units)?;
        let i = self.split_run(pos);
        let p = self.paragraph_index(pos);
        let n = units.len();
        for r in &mut self.runs[i..] {
            r.range.start += n;
            r.range.end += n;
        }
        for r in &mut self.paragraphs[p + 1..] {
            r.range.start += n;
            r.range.end += n;
        }
        self.paragraphs[p].range.end += n;
        let mut start = pos;
        let mut paragraph = p;
        let mut index = i;
        for end in units
            .iter()
            .enumerate()
            .filter_map(|(k, &unit)| (unit == 10).then_some(pos + k + 1))
        {
            let mut right = self.paragraphs[paragraph].clone();
            right.range.start = end;
            self.paragraphs[paragraph].range.end = end;
            paragraph += 1;
            self.paragraphs.insert(paragraph, right);
            self.runs.insert(
                index,
                Element {
                    range: start..end,
                    attributes: attrs.clone(),
                },
            );
            index += 1;
            start = end
        }
        if start < pos + n {
            self.runs.insert(
                index,
                Element {
                    range: start..pos + n,
                    attributes: attrs.clone(),
                },
            )
        }
        self.normalize();
        self.events.fire(Update::Insert(pos..pos + n));
        Ok(())
    }
    pub fn remove(&mut self, range: Range<usize>) -> Result<(), BadLocation> {
        if range.is_empty() {
            return Ok(());
        }
        let n = range.len();
        self.content.remove(range.start, n)?;
        let i = self.split_run(range.start);
        let j = self.split_run(range.end);
        self.runs.drain(i..j);
        for r in &mut self.runs[i..] {
            r.range.start -= n;
            r.range.end -= n
        }
        let p = self.paragraph_index(range.start);
        let q = self.paragraph_index(range.end);
        self.paragraphs[p].range.end = self.paragraphs[q].range.end - n;
        self.paragraphs.drain(p + 1..q + 1);
        for r in &mut self.paragraphs[p + 1..] {
            r.range.start -= n;
            r.range.end -= n
        }
        self.normalize();
        self.events.fire(Update::Remove(range));
        Ok(())
    }
}
