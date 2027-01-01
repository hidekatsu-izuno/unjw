pub mod components;
pub mod content;
pub mod document;
pub mod editor;
pub mod element_cursor;
pub mod formatter;
pub mod grid;
pub mod html;
pub mod rtf;
pub mod scrolling;
pub mod style;
pub mod styled;
pub mod tabs;
pub mod view;
pub mod zones;
use super::EventListenerList;

pub trait UndoableEdit<T> {
    fn significant(&self) -> bool {
        true
    }
    fn undo(&self, target: &mut T);
    fn redo(&self, target: &mut T);
}

pub struct UndoManager<E> {
    edits: Vec<E>,
    cursor: usize,
    limit: Option<usize>,
}

impl<E> Default for UndoManager<E> {
    fn default() -> Self {
        Self {
            edits: vec![],
            cursor: 0,
            limit: Some(100),
        }
    }
}

impl<E> UndoManager<E> {
    pub fn discard_all(&mut self) {
        self.edits.clear();
        self.cursor = 0;
    }
    pub fn add(&mut self, edit: E) {
        self.edits.truncate(self.cursor);
        self.edits.push(edit);
        self.cursor += 1;
        self.trim();
    }
    pub fn set_limit(&mut self, limit: Option<usize>) {
        self.limit = limit;
        self.trim();
    }
    fn trim(&mut self) {
        let Some(n) = self.limit else {
            return;
        };
        if n >= self.edits.len() {
            return;
        }
        let first = history_start(self.edits.len(), self.cursor, n);
        self.edits.truncate(first + n);
        self.edits.drain(..first);
        self.cursor -= first;
    }
    pub fn undo<T>(&mut self, target: &mut T) -> bool
    where
        E: UndoableEdit<T>,
    {
        let Some(index) = self.edits[..self.cursor].iter().rposition(E::significant) else {
            return false;
        };
        for edit in self.edits[index..self.cursor].iter().rev() {
            edit.undo(target);
        }
        self.cursor = index;
        true
    }
    pub fn redo<T>(&mut self, target: &mut T) -> bool
    where
        E: UndoableEdit<T>,
    {
        let Some(index) = self.edits[self.cursor..].iter().position(E::significant) else {
            return false;
        };
        let end = self.cursor + index + 1;
        for edit in &self.edits[self.cursor..end] {
            edit.redo(target);
        }
        self.cursor = end;
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentEvent {
    Insert(usize, usize),
    Remove(usize, usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadLocation(pub usize);

struct Edit {
    positions: std::cell::RefCell<content::SavedPositions>,
    offset: usize,
    units: Vec<u16>,
    insert: bool,
}
struct Content {
    marks: content::Marks,
    units: Vec<u16>,
    events: EventListenerList<DocumentEvent>,
    caret_updates: EventListenerList<(DocumentEvent, usize, bool)>,
}
impl Edit {
    fn apply(&self, content: &mut Content, insert: bool, replay: bool) {
        let n = self.units.len();
        if insert {
            content.marks.update(self.offset, 0, n);
            for (mark, at) in self.positions.borrow_mut().drain(..) {
                if let Some(m) = mark.upgrade() {
                    m.set(at)
                }
            }
            content
                .units
                .splice(self.offset..self.offset, self.units.iter().copied());
        } else {
            *self.positions.borrow_mut() = content.marks.update(self.offset, n, 0);
            content.units.drain(self.offset..self.offset + n);
        }
        let event = if insert {
            DocumentEvent::Insert(self.offset, n)
        } else {
            DocumentEvent::Remove(self.offset, n)
        };
        content.events.fire(event);
        content
            .caret_updates
            .fire((event, content.units.len(), replay));
    }
}
impl UndoableEdit<Content> for Edit {
    fn undo(&self, c: &mut Content) {
        self.apply(c, !self.insert, true);
    }
    fn redo(&self, c: &mut Content) {
        self.apply(c, self.insert, true);
    }
}

/// Java document offsets count UTF-16 code units, including unpaired surrogates.
pub struct PlainDocument {
    content: Content,
    history: UndoManager<Edit>,
    pub filter_newlines: bool,
    pub tab_size: Option<i32>,
}
impl Default for PlainDocument {
    fn default() -> Self {
        Self {
            content: Content {
                marks: Default::default(),
                units: vec![],
                events: Default::default(),
                caret_updates: Default::default(),
            },
            history: Default::default(),
            filter_newlines: false,
            tab_size: Some(8),
        }
    }
}
impl PlainDocument {
    pub fn events(&self) -> &EventListenerList<DocumentEvent> {
        &self.content.events
    }
    pub fn text(&self) -> &[u16] {
        &self.content.units
    }
    pub fn line_starts(&self) -> impl Iterator<Item = usize> + '_ {
        std::iter::once(0).chain(
            self.text()
                .iter()
                .enumerate()
                .filter_map(|(i, &c)| (c == 10).then_some(i + 1)),
        )
    }
    pub fn insert(&mut self, offset: usize, text: &[u16]) -> Result<(), BadLocation> {
        if text.is_empty() {
            return Ok(());
        }
        if offset > self.text().len() {
            return Err(BadLocation(offset));
        }
        let mut units = text.to_vec();
        if self.filter_newlines {
            for unit in &mut units {
                if *unit == 10 {
                    *unit = 32;
                }
            }
        }
        self.apply(Edit {
            positions: Default::default(),
            offset,
            units,
            insert: true,
        });
        Ok(())
    }
    pub fn remove(&mut self, offset: usize, length: usize) -> Result<(), BadLocation> {
        if length == 0 {
            return Ok(());
        }
        let end = offset.checked_add(length).ok_or(BadLocation(offset))?;
        let units = self
            .text()
            .get(offset..end)
            .ok_or(BadLocation(offset))?
            .to_vec();
        self.apply(Edit {
            positions: Default::default(),
            offset,
            units,
            insert: false,
        });
        Ok(())
    }
    fn apply(&mut self, edit: Edit) {
        edit.apply(&mut self.content, edit.insert, false);
        self.history.add(edit);
    }
    pub fn undo(&mut self) -> bool {
        self.history.undo(&mut self.content)
    }
    pub fn redo(&mut self) -> bool {
        self.history.redo(&mut self.content)
    }
    pub fn set_history_limit(&mut self, limit: Option<usize>) {
        self.history.set_limit(limit);
    }
}

/// Operations on the UTF-16 snapshot owned by a guest Document. The
/// terminating newline is visible to getText, but not to getLength or edits.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum TextOperation {
    Read,
    Insert,
    Remove,
    LineCount,
    LineOfOffset,
    LineStart,
    LineEnd,
}

pub struct TextResult {
    pub units: Option<Vec<u16>>,
    pub value: i32,
}

impl PlainDocument {
    pub fn from_units(units: Vec<u16>) -> Self {
        let mut doc = Self::default();
        doc.content.units = units;
        doc.set_history_limit(Some(0));
        doc
    }
    pub fn line_of_offset(&self, offset: usize) -> Result<usize, BadLocation> {
        let prefix = self.text().get(..offset).ok_or(BadLocation(offset))?;
        Ok(prefix.iter().filter(|&&unit| unit == 10).count())
    }
    pub fn line_bounds(&self, line: usize) -> Result<std::ops::Range<usize>, BadLocation> {
        let mut starts = self.line_starts();
        let first = starts.nth(line).ok_or(BadLocation(line))?;
        Ok(first..starts.next().unwrap_or(self.text().len()))
    }
}

/// Return the requested position for BadLocationException on failure.
pub fn document_operation(
    units: Vec<u16>,
    op: i32,
    offset: i32,
    length: i32,
    addition: &[u16],
    filter: bool,
) -> Result<TextResult, i32> {
    use TextOperation::*;
    let op = [
        Read,
        Insert,
        Remove,
        LineCount,
        LineOfOffset,
        LineStart,
        LineEnd,
    ]
    .get(op as usize)
    .copied()
    .ok_or(-1)?;
    let mut doc = PlainDocument::from_units(units);
    doc.filter_newlines = filter;
    let n = i32::try_from(doc.text().len()).map_err(|_| -1)?;
    let after = n.saturating_add(1);
    let index = offset as usize;
    let mut result = TextResult {
        units: None,
        value: 0,
    };
    match op {
        Read => {
            if length < 0 {
                return Err(length);
            }
            let end = offset.checked_add(length).ok_or(-1)?;
            if offset < 0 {
                return Err(-1);
            }
            if end > after {
                return Err(after.saturating_add(1));
            }
            if end > n {
                doc.content.units.push(10);
            }
            result.units = Some(doc.content.units[index..end as usize].to_vec());
        }
        Insert if !addition.is_empty() => {
            if offset > n {
                return Err(n);
            }
            doc.insert(index, addition).map_err(|_| after)?;
            result.units = Some(doc.content.units);
            result.value = addition.len() as i32;
        }
        Remove if length > 0 => {
            doc.remove(index, length as usize).map_err(|_| after)?;
            result.units = Some(doc.content.units);
            result.value = length;
        }
        Insert | Remove => {}
        LineCount => result.value = doc.line_starts().count() as i32,
        LineOfOffset | LineStart | LineEnd => {
            if offset < 0 {
                return Err(-1);
            }
            result.value = match op {
                LineOfOffset => doc.line_of_offset(index).map_err(|_| after)?,
                _ => {
                    let range = doc.line_bounds(index).map_err(|_| after)?;
                    if op == LineStart {
                        range.start
                    } else {
                        range.end
                    }
                }
            } as i32;
        }
    }
    Ok(result)
}

/// Positions are UTF-16 offsets. A backwards selection keeps the moving
/// endpoint (dot) before the fixed endpoint (mark).
#[repr(i32)]
#[derive(Clone, Copy)]
pub enum CaretOperation {
    Read,
    Set,
    Move,
    Select,
}

/// Returns mark, dot, ordered selection bounds, and an invalid-position flag.
pub fn update_caret(
    op: i32,
    length: i32,
    mark: i32,
    dot: i32,
    a: i32,
    b: i32,
) -> (i32, i32, i32, i32, i32) {
    use CaretOperation::*;
    let length = length.max(0);
    let mark = mark.clamp(0, length);
    let dot = dot.clamp(0, length);
    let (mark, dot, error) = if op == Read as i32 {
        (mark, dot, 0)
    } else if op == Select as i32 {
        let start = a.clamp(0, length);
        (start, b.clamp(start, length), 0)
    } else if !(0..=length).contains(&a) {
        (mark, dot, 1)
    } else if op == Set as i32 {
        (a, a, 0)
    } else if op == Move as i32 {
        (mark, a, 0)
    } else {
        (mark, dot, 1)
    };
    (mark, dot, mark.min(dot), mark.max(dot), error)
}

/// A Position at zero stays there. Other positions follow inserted text,
/// and positions inside removed text collapse to the deletion point.
pub fn shift_position(position: i32, offset: i32, delta: i32) -> i32 {
    if position <= 0 || position < offset {
        position.max(0)
    } else {
        position.saturating_add(delta).max(offset)
    }
}

impl PlainDocument {
    /// Includes the implicit newline, unlike JTextArea's last line.
    pub fn element_boundaries(&self) -> impl Iterator<Item = i32> + '_ {
        self.line_starts()
            .chain(std::iter::once(self.text().len() + 1))
            .map(|i| i as i32)
    }
}

/// Find the line containing a UTF-16 offset using the cached boundaries.
pub fn paragraph_index<E>(
    lines: i32,
    offset: i32,
    mut boundary: impl FnMut(i32) -> Result<i32, E>,
) -> Result<i32, E> {
    let mut lo = 0;
    let mut hi = lines;
    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        if boundary(mid)? <= offset {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(lo)
}

/// Map retained leaf elements across an edit. Splitting or merging a line
/// replaces the affected range. Inserting immediately after a newline also
/// rebuilds the preceding line, as in PlainDocument.insertUpdate.
pub fn replacement_lines(
    edges: &[i32],
    previous: usize,
    offset: i32,
    inserted: i32,
) -> std::ops::Range<usize> {
    let count = edges.len().saturating_sub(1);
    if previous == 0 {
        return 0..count;
    }
    let after_break = inserted > 0 && offset > 0 && edges.binary_search(&offset).is_ok();
    if previous == count && !after_break {
        return 0..0;
    }
    let first = edges
        .partition_point(|&p| p <= offset)
        .saturating_sub(1 + usize::from(after_break));
    let last = first
        + 1
        + count.saturating_sub(previous)
        + usize::from(
            after_break
                && edges
                    .binary_search(&offset.saturating_add(inserted))
                    .is_err(),
        );
    first..last.min(count)
}

fn history_start(size: usize, cursor: usize, limit: usize) -> usize {
    cursor
        .saturating_sub(limit.div_ceil(2))
        .min(size.saturating_sub(limit))
}

/// Return the retained half-open interval for trimForLimit. Negative limits
/// retain the entire history, and odd limits favor the next undo operation.
pub fn history_window(size: i32, cursor: i32, limit: i32) -> (i32, i32) {
    let size = size.max(0) as usize;
    let n = usize::try_from(limit).unwrap_or(size).min(size);
    let first = history_start(size, cursor.max(0) as usize, n);
    (first as i32, (first + n) as i32)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateInvariantError(pub String);
impl std::fmt::Display for StateInvariantError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for StateInvariantError {}
