//! Styled paragraphs and runs. The last paragraph includes the content's
//! implicit newline, which is outside the document's editable range.
use super::{
    BadLocation,
    content::{ContentEdit, GapContent, Position},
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
    history: super::UndoManager<StyledEdit>,
    paragraphs: Vec<Element>,
    runs: Vec<Element>,
    pub styles: StyleContext,
    pub document_attributes: SimpleAttributeSet,
    pub events: EventListenerList<Update>,
    pub(super) caret_updates: EventListenerList<(super::DocumentEvent, usize, bool)>,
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
            history: Default::default(),
            paragraphs: vec![Element {
                range: 0..1,
                attributes: p,
            }],
            runs: vec![Element {
                range: 0..1,
                attributes: Default::default(),
            }],
            styles,
            document_attributes: Default::default(),
            events: Default::default(),
            caret_updates: Default::default(),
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
        let saved = self.snapshot(i, i);
        self.paragraphs[i].attributes.set_resolve_parent(style);
        self.record(
            saved,
            None,
            Update::Change(self.paragraphs[i].range.clone()),
        )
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
    fn normalize(&mut self, mut paragraph: usize, last: usize) {
        let mut i = self
            .runs
            .partition_point(|r| r.range.end <= self.paragraphs[paragraph].range.start)
            + 1;
        while i < self.runs.len() && self.runs[i].range.start < self.paragraphs[last].range.end {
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
        let saved = self.snapshot(
            self.paragraph_index(range.start),
            self.paragraph_index(range.end - 1),
        );
        let start = self.split_run(range.start);
        let end = self.split_run(range.end);
        for run in &mut self.runs[start..end] {
            run.update(attrs, replace)
        }
        self.record(saved, None, Update::Change(range))
    }
    pub fn set_paragraph_attributes(
        &mut self,
        range: Range<usize>,
        attrs: &SimpleAttributeSet,
        replace: bool,
    ) {
        let start = self.paragraph_index(range.start);
        let end = self.paragraph_index(range.start.max(range.end.saturating_sub(1)));
        let saved = self.snapshot(start, end);
        for p in &mut self.paragraphs[start..=end] {
            p.update(attrs, replace)
        }
        self.record(saved, None, Update::Change(range))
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
        let content = self.content.insert_string(pos, units)?;
        let p = self.paragraph_index(pos);
        let saved = self.snapshot(p, p);
        let i = self.split_run(pos);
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
        self.normalize(p, paragraph);
        self.record(saved, Some(content), Update::Insert(pos..pos + n));
        Ok(())
    }
    pub fn remove(&mut self, range: Range<usize>) -> Result<(), BadLocation> {
        if range.is_empty() {
            return Ok(());
        }
        let n = range.len();
        let content = self.content.remove(range.start, n)?;
        let saved = self.snapshot(
            self.paragraph_index(range.start),
            self.paragraph_index(range.end),
        );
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
        self.normalize(p, p);
        self.record(saved, Some(content), Update::Remove(range));
        Ok(())
    }
}

/// Save complete affected paragraphs, including the implicit final newline.
/// Prefix and suffix counts stay stable across splits and joins in this edit.
struct Fragment {
    start: usize,
    suffix: usize,
    elements: Vec<Element>,
}
impl Fragment {
    fn capture(elements: &[Element], span: Range<usize>) -> Self {
        Self {
            start: span.start,
            suffix: elements.len() - span.end,
            elements: elements[span].to_vec(),
        }
    }
    fn swap(&mut self, live: &mut Vec<Element>) {
        let end = live.len() - self.suffix;
        let old_end = live[end - 1].range.end;
        let new_end = self.elements.last().unwrap().range.end;
        for e in &mut live[end..] {
            e.range = (e.range.start - old_end + new_end)..(e.range.end - old_end + new_end)
        }
        self.elements = live
            .splice(self.start..end, self.elements.drain(..))
            .collect()
    }
}
struct StyledEdit {
    data: std::cell::RefCell<(Fragment, Fragment, Option<ContentEdit>)>,
    event: Update,
}
impl StyledEdit {
    fn apply(&self, doc: &mut DefaultStyledDocument, redo: bool) {
        let mut data = self.data.borrow_mut();
        let (paragraphs, runs, content) = &mut *data;
        if let Some(edit) = content {
            let ok = if redo {
                edit.redo(&mut doc.content)
            } else {
                edit.undo(&mut doc.content)
            };
            assert!(ok, "content and paragraph history diverged");
        }
        paragraphs.swap(&mut doc.paragraphs);
        runs.swap(&mut doc.runs);
        let event = match &self.event {
            Update::Insert(r) if !redo => Update::Remove(r.clone()),
            Update::Remove(r) if !redo => Update::Insert(r.clone()),
            e => e.clone(),
        };
        doc.notify(event, true)
    }
}
impl super::UndoableEdit<DefaultStyledDocument> for StyledEdit {
    fn undo(&self, doc: &mut DefaultStyledDocument) {
        self.apply(doc, false)
    }
    fn redo(&self, doc: &mut DefaultStyledDocument) {
        self.apply(doc, true)
    }
}
impl DefaultStyledDocument {
    fn snapshot(&self, first: usize, last: usize) -> Option<(Fragment, Fragment)> {
        if self.history.limit == Some(0) {
            return None;
        }
        let start = self.paragraphs[first].range.start;
        let end = self.paragraphs[last].range.end;
        let lo = self.runs.partition_point(|r| r.range.end <= start);
        let hi = self.runs.partition_point(|r| r.range.start < end);
        Some((
            Fragment::capture(&self.paragraphs, first..last + 1),
            Fragment::capture(&self.runs, lo..hi),
        ))
    }
    fn record(
        &mut self,
        saved: Option<(Fragment, Fragment)>,
        content: Option<ContentEdit>,
        event: Update,
    ) {
        if let Some((paragraphs, runs)) = saved {
            self.history.add(StyledEdit {
                data: std::cell::RefCell::new((paragraphs, runs, content)),
                event: event.clone(),
            });
        }
        self.notify(event, false)
    }
    fn notify(&self, event: Update, replay: bool) {
        use super::DocumentEvent;
        let edit = match &event {
            Update::Insert(r) => Some(DocumentEvent::Insert(r.start, r.len())),
            Update::Remove(r) => Some(DocumentEvent::Remove(r.start, r.len())),
            Update::Change(_) => None,
        };
        self.events.fire(event);
        if let Some(edit) = edit {
            self.caret_updates.fire((edit, self.length(), replay))
        }
    }
    pub fn undo(&mut self) -> bool {
        let mut history = std::mem::take(&mut self.history);
        let ok = history.undo(self);
        self.history = history;
        ok
    }
    pub fn redo(&mut self) -> bool {
        let mut history = std::mem::take(&mut self.history);
        let ok = history.redo(self);
        self.history = history;
        ok
    }
    pub fn set_history_limit(&mut self, limit: Option<usize>) {
        self.history.set_limit(limit)
    }
    pub fn discard_history(&mut self) {
        self.history.discard_all()
    }
}

impl DefaultStyledDocument {
    pub fn validate_structure(&self) -> Result<(), super::StateInvariantError> {
        use super::StateInvariantError;
        let mut start = 0;
        let mut runs = self.runs.iter();
        for (i, p) in self.paragraphs.iter().enumerate() {
            if p.range.start != start || p.range.end <= start || p.range.end > self.content.length()
            {
                return Err(StateInvariantError(format!(
                    "invalid paragraph {i} at {start}"
                )));
            }
            let line = self
                .content
                .get_chars(start, p.range.len(), false)
                .map_err(|_| StateInvariantError(format!("cannot read paragraph {i}")))?;
            if line.last() != Some(&10) || line[..line.len() - 1].contains(&10) {
                return Err(StateInvariantError(format!(
                    "line break mismatch in paragraph {i}"
                )));
            }
            while start < p.range.end {
                let run = runs.next().ok_or_else(|| {
                    StateInvariantError(format!("missing character run at {start}"))
                })?;
                if run.range.start != start || run.range.end <= start || run.range.end > p.range.end
                {
                    return Err(StateInvariantError(format!(
                        "invalid character run at {start}"
                    )));
                }
                start = run.range.end;
            }
        }
        if start != self.content.length() || runs.next().is_some() {
            return Err(StateInvariantError(format!("element tree ends at {start}")));
        }
        Ok(())
    }
}

pub mod runs;
