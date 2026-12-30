use super::{EventListenerList, Rc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListDataEvent {
    Added(usize, usize),
    Removed(usize, usize),
    Changed(usize, usize),
    SelectionChanged,
}

pub struct DefaultListModel<T> {
    items: Vec<T>,
    pub events: EventListenerList<ListDataEvent>,
}
impl<T> Default for DefaultListModel<T> {
    fn default() -> Self {
        Self::from(Vec::new())
    }
}
impl<T> From<Vec<T>> for DefaultListModel<T> {
    fn from(items: Vec<T>) -> Self {
        Self {
            items,
            events: Default::default(),
        }
    }
}
impl<T> DefaultListModel<T> {
    fn splice_event(&self, index: usize, before: usize) {
        if let Some(event) = ListEdit::Splice.event(index, before, self.items.len()) {
            self.events.fire(event);
        }
    }
    pub fn items(&self) -> &[T] {
        &self.items
    }
    pub fn add(&mut self, item: T) {
        self.insert(self.items.len(), item);
    }
    pub fn insert(&mut self, index: usize, item: T) {
        self.items.insert(index, item);
        self.splice_event(index, self.items.len() - 1);
    }
    pub fn add_all(&mut self, index: usize, items: Vec<T>) {
        assert!(index <= self.items.len());
        if items.is_empty() {
            return;
        }
        let before = self.items.len();
        self.items.splice(index..index, items);
        self.splice_event(index, before);
    }
    pub fn set(&mut self, index: usize, item: T) -> T {
        let old = std::mem::replace(&mut self.items[index], item);
        self.events.fire(ListDataEvent::Changed(index, index));
        old
    }
    pub fn remove(&mut self, index: usize) -> T {
        let old = self.items.remove(index);
        self.splice_event(index, self.items.len() + 1);
        old
    }
    pub fn remove_range(&mut self, first: usize, last: usize) {
        assert!(first <= last);
        self.items.drain(first..=last);
        self.splice_event(first, self.items.len() + (last - first) + 1);
    }
    pub fn clear(&mut self) {
        if !self.items.is_empty() {
            self.remove_range(0, self.items.len() - 1);
        }
    }
}

pub struct DefaultComboBoxModel<T> {
    list: DefaultListModel<Rc<T>>,
    selected: Option<Rc<T>>,
}
impl<T> Default for DefaultComboBoxModel<T> {
    fn default() -> Self {
        Self::from(Vec::new())
    }
}
impl<T> From<Vec<Rc<T>>> for DefaultComboBoxModel<T> {
    fn from(items: Vec<Rc<T>>) -> Self {
        Self {
            selected: items.first().cloned(),
            list: items.into(),
        }
    }
}
impl<T: PartialEq> DefaultComboBoxModel<T> {
    pub fn list(&self) -> &DefaultListModel<Rc<T>> {
        &self.list
    }
    pub fn selected(&self) -> Option<&Rc<T>> {
        self.selected.as_ref()
    }
    pub fn select(&mut self, item: Option<Rc<T>>) {
        if item != self.selected {
            self.selected = item;
            self.list.events.fire(ListDataEvent::SelectionChanged);
        }
    }
    pub fn add(&mut self, item: Rc<T>) {
        self.list.add(item.clone());
        if select_first(self.list.items.len(), self.selected.is_none()) {
            self.select(Some(item));
        }
    }
    pub fn insert(&mut self, index: usize, item: Rc<T>) {
        self.list.insert(index, item);
    }
    pub fn add_all(&mut self, index: usize, items: Vec<Rc<T>>) {
        self.list.add_all(index, items);
    }
    pub fn remove(&mut self, index: usize) -> Rc<T> {
        // Selection changes use equals, removal tests reference identity.
        if self
            .selected
            .as_ref()
            .is_some_and(|s| Rc::ptr_eq(s, &self.list.items[index]))
        {
            self.select(neighbor(index, self.list.items.len()).map(|i| self.list.items[i].clone()));
        }
        self.list.remove(index)
    }
    pub fn clear(&mut self) {
        self.selected = None;
        self.list.clear();
    }
}

/// The same interval rules apply to Rust collections and to the guest's
/// java.util.Vector. The latter must keep object references in WasmGC so
/// applications can share a Vector with a combo box.
#[derive(Clone, Copy)]
#[repr(i32)]
pub enum ListEdit {
    Splice,
    Resize,
    Replace,
    Selection,
    AfterAppend,
    BeforeRemoval,
}

impl ListEdit {
    pub fn event(self, index: usize, before: usize, after: usize) -> Option<ListDataEvent> {
        let first = if matches!(self, Self::Resize) {
            before.min(after)
        } else {
            index
        };
        match self {
            Self::Selection => Some(ListDataEvent::SelectionChanged),
            Self::Replace => Some(ListDataEvent::Changed(first, first)),
            Self::Splice | Self::Resize if before < after => {
                Some(ListDataEvent::Added(first, first + (after - before) - 1))
            }
            Self::Splice | Self::Resize if before > after => {
                Some(ListDataEvent::Removed(first, first + (before - after) - 1))
            }
            _ => None,
        }
    }
}

fn neighbor(index: usize, len: usize) -> Option<usize> {
    if index > 0 {
        Some(index - 1)
    } else {
        (len > 1).then_some(1)
    }
}
fn select_first(len: usize, unselected: bool) -> bool {
    len == 1 && unselected
}

/// Ordinary transitions return the ListDataEvent type and its inclusive
/// bounds. For combo selection, the first result is a replacement index
/// (-1 clears the selection, -2 leaves it unchanged).
pub fn list_transition(op: i32, index: i32, before: i32, after: i32) -> (i32, i32, i32) {
    use ListEdit::*;
    if op == AfterAppend as i32 {
        return (
            if select_first(after as usize, index != 0) {
                0
            } else {
                -2
            },
            0,
            0,
        );
    }
    if op == BeforeRemoval as i32 {
        return (
            neighbor(index as usize, before as usize).map_or(-1, |i| i as i32),
            0,
            0,
        );
    }
    let edit = match op {
        n if n == Splice as i32 => Splice,
        n if n == Resize as i32 => Resize,
        n if n == Replace as i32 => Replace,
        n if n == Selection as i32 => Selection,
        _ => return (-1, 0, 0),
    };
    if index < 0 || before < 0 || after < 0 {
        return (-1, 0, 0);
    }
    match edit.event(index as usize, before as usize, after as usize) {
        Some(ListDataEvent::Added(a, b)) => (1, a as i32, b as i32),
        Some(ListDataEvent::Removed(a, b)) => (2, a as i32, b as i32),
        Some(ListDataEvent::Changed(a, b)) => (0, a as i32, b as i32),
        Some(ListDataEvent::SelectionChanged) => (0, -1, -1),
        None => (-1, 0, 0),
    }
}
