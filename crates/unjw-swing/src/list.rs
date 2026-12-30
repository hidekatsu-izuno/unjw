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
    pub fn items(&self) -> &[T] {
        &self.items
    }
    pub fn add(&mut self, item: T) {
        self.insert(self.items.len(), item);
    }
    pub fn insert(&mut self, index: usize, item: T) {
        self.items.insert(index, item);
        self.events.fire(ListDataEvent::Added(index, index));
    }
    pub fn add_all(&mut self, index: usize, items: Vec<T>) {
        assert!(index <= self.items.len());
        if items.is_empty() {
            return;
        }
        let last = index + items.len() - 1;
        self.items.splice(index..index, items);
        self.events.fire(ListDataEvent::Added(index, last));
    }
    pub fn set(&mut self, index: usize, item: T) -> T {
        let old = std::mem::replace(&mut self.items[index], item);
        self.events.fire(ListDataEvent::Changed(index, index));
        old
    }
    pub fn remove(&mut self, index: usize) -> T {
        let old = self.items.remove(index);
        self.events.fire(ListDataEvent::Removed(index, index));
        old
    }
    pub fn remove_range(&mut self, first: usize, last: usize) {
        assert!(first <= last);
        self.items.drain(first..=last);
        self.events.fire(ListDataEvent::Removed(first, last));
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
        if self.list.items.len() == 1 && self.selected.is_none() {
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
            let replacement = if index == 0 { 1 } else { index - 1 };
            self.select(self.list.items.get(replacement).cloned());
        }
        self.list.remove(index)
    }
    pub fn clear(&mut self) {
        self.selected = None;
        self.list.clear();
    }
}
