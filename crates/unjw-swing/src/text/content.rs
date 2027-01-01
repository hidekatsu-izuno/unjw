//! AbstractDocument.Content storage and sticky positions.
pub mod guest;
use super::BadLocation;
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
#[derive(Debug, Clone)]
pub struct Position(Rc<Cell<usize>>);
impl Position {
    pub fn offset(&self) -> usize {
        self.0.get()
    }
}
type Mark = Weak<Cell<usize>>;
pub struct GapVector {
    array: Vec<u16>,
    start: usize,
    end: usize,
}
impl GapVector {
    pub fn new(capacity: usize) -> Self {
        Self {
            array: vec![0; capacity],
            start: 0,
            end: capacity,
        }
    }
    pub fn gap(&self) -> std::ops::Range<usize> {
        self.start..self.end
    }
    pub fn length(&self) -> usize {
        self.array.len() - (self.end - self.start)
    }
    fn shift_gap(&mut self, offset: usize) {
        if offset < self.start {
            let n = self.start - offset;
            self.array.copy_within(offset..self.start, self.end - n);
            self.end -= n;
        } else {
            let n = offset - self.start;
            self.array.copy_within(self.end..self.end + n, self.start);
            self.end += n;
        }
        self.start = offset;
    }
    fn replace(&mut self, offset: usize, remove: usize, units: &[u16]) {
        self.shift_gap(offset);
        self.end += remove;
        let n = units.len();
        if n >= self.end - self.start {
            let needed = self.length() + n;
            let size = if needed < 512 * 1024 {
                (needed + 1) * 2
            } else {
                needed + 512 * 1024
            };
            let old = self.array.len();
            self.array.resize(size, 0);
            let end = self.end + (size - old);
            self.array.copy_within(self.end..old, end);
            self.end = end;
        }
        self.array[self.start..self.start + n].copy_from_slice(units);
        self.start += n;
    }
    fn slice(&self, offset: usize, len: usize, partial: bool) -> Cow<'_, [u16]> {
        if offset >= self.start {
            let start = offset + (self.end - self.start);
            return Cow::Borrowed(&self.array[start..start + len]);
        }
        if partial || offset + len <= self.start {
            return Cow::Borrowed(&self.array[offset..self.start.min(offset + len)]);
        }
        let mut out = Vec::with_capacity(len);
        out.extend_from_slice(&self.array[offset..self.start]);
        out.extend_from_slice(&self.array[self.end..self.end + (len - out.len())]);
        Cow::Owned(out)
    }
}
pub type GapContent = TextContent<true>;
pub type StringContent = TextContent<false>;
pub struct TextContent<const GAP: bool> {
    data: GapVector,
    marks: Marks,
}
pub struct ContentEdit {
    offset: usize,
    units: Vec<u16>,
    insert: bool,
    done: bool,
    positions: Vec<(Mark, usize)>,
}
impl<const GAP: bool> Default for TextContent<GAP> {
    fn default() -> Self {
        Self::new(10)
    }
}
impl<const GAP: bool> TextContent<GAP> {
    pub fn new(capacity: usize) -> Self {
        let mut data = GapVector::new(capacity.max(2));
        data.replace(0, 0, &[10]);
        Self {
            data,
            marks: Marks::default(),
        }
    }
    pub fn length(&self) -> usize {
        self.data.length()
    }
    pub fn create_position(&self, offset: usize) -> Position {
        self.marks.position(offset, GAP)
    }
    pub fn get_chars(
        &self,
        offset: usize,
        len: usize,
        partial: bool,
    ) -> Result<Cow<'_, [u16]>, BadLocation> {
        if offset > self.length() || len > self.length() - offset {
            return Err(BadLocation(offset));
        }
        Ok(self.data.slice(offset, len, partial))
    }
    pub fn get_string(&self, offset: usize, len: usize) -> Result<Vec<u16>, BadLocation> {
        Ok(self.get_chars(offset, len, false)?.into_owned())
    }
    fn replace(&mut self, offset: usize, remove: usize, units: &[u16]) -> Vec<(Mark, usize)> {
        let saved = self.marks.update(offset, remove, units.len());
        self.data.replace(offset, remove, units);
        if !GAP {
            self.data.shift_gap(self.length())
        }
        saved
    }
    pub fn insert_string(
        &mut self,
        offset: usize,
        units: &[u16],
    ) -> Result<ContentEdit, BadLocation> {
        if offset >= self.length() {
            return Err(BadLocation(self.length()));
        }
        self.replace(offset, 0, units);
        Ok(ContentEdit {
            offset,
            units: units.to_vec(),
            insert: true,
            done: true,
            positions: vec![],
        })
    }
    pub fn remove(&mut self, offset: usize, len: usize) -> Result<ContentEdit, BadLocation> {
        if offset.saturating_add(len) >= self.length() {
            return Err(BadLocation(self.length() + usize::from(GAP)));
        }
        let units = self.get_string(offset, len)?;
        let positions = self.replace(offset, len, &[]);
        Ok(ContentEdit {
            offset,
            units,
            insert: false,
            done: true,
            positions,
        })
    }
}
impl ContentEdit {
    fn apply<const GAP: bool>(&mut self, c: &mut TextContent<GAP>, redo: bool) -> bool {
        if self.done == redo || self.offset >= c.length() {
            return false;
        }
        if self.insert == redo {
            c.replace(self.offset, 0, &self.units);
            for (mark, at) in self.positions.drain(..) {
                if let Some(m) = mark.upgrade() {
                    m.set(at)
                }
            }
        } else {
            if self.units.len() >= c.length() - self.offset {
                return false;
            }
            self.positions = c.replace(self.offset, self.units.len(), &[]);
        }
        self.done = redo;
        true
    }
    pub fn undo<const GAP: bool>(&mut self, c: &mut TextContent<GAP>) -> bool {
        self.apply(c, false)
    }
    pub fn redo<const GAP: bool>(&mut self, c: &mut TextContent<GAP>) -> bool {
        self.apply(c, true)
    }
}
pub(super) type SavedPositions = Vec<(Mark, usize)>;
#[derive(Default)]
pub(super) struct Marks(RefCell<Vec<Mark>>);
impl Marks {
    pub fn position(&self, offset: usize, reuse: bool) -> Position {
        let mut marks = self.0.borrow_mut();
        if reuse {
            for mark in marks.iter().filter_map(Weak::upgrade) {
                if mark.get() == offset {
                    return Position(mark);
                }
            }
        }
        let p = Rc::new(Cell::new(offset));
        marks.push(Rc::downgrade(&p));
        Position(p)
    }

    pub fn update(&mut self, offset: usize, remove: usize, insert: usize) -> SavedPositions {
        let mut saved = Vec::new();
        self.0.get_mut().retain(|m| {
            let Some(p) = m.upgrade() else { return false };
            let at = p.get();
            if remove != 0 && (offset..=offset + remove).contains(&at) {
                saved.push((m.clone(), at));
                p.set(offset);
            } else if at >= offset && at != 0 {
                p.set(at - remove + insert)
            }
            true
        });

        saved
    }
}
