//! Selection and data operations of JList, JComboBox and JTabbedPane.
use crate::{
    DefaultComboBoxModel, DefaultListModel, DefaultListSelectionModel, DefaultSingleSelectionModel,
    EventListenerList,
};
use std::rc::Rc;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DropMode {
    #[default]
    UseSelection,
    On,
    Insert,
    InsertRows,
    InsertCols,
    OnOrInsert,
    OnOrInsertRows,
    OnOrInsertCols,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListOrientation {
    #[default]
    Vertical,
    VerticalWrap,
    HorizontalWrap,
}
pub struct JList<T> {
    pub model: DefaultListModel<T>,
    pub selection: DefaultListSelectionModel,
    pub visible_row_count: usize,
    pub fixed_cell_width: i32,
    pub fixed_cell_height: i32,
    pub layout_orientation: ListOrientation,
    drop_mode: DropMode,
}
impl<T> JList<T> {
    pub fn new(items: Vec<T>) -> Self {
        Self {
            model: items.into(),
            selection: Default::default(),
            visible_row_count: 8,
            fixed_cell_width: -1,
            fixed_cell_height: -1,
            layout_orientation: Default::default(),
            drop_mode: Default::default(),
        }
    }
    pub fn set_model(&mut self, model: DefaultListModel<T>) {
        self.model = model;
        self.selection.clear()
    }
    pub fn selected_index(&self) -> Option<usize> {
        self.selection.selected().first().copied()
    }
    pub fn selected_value(&self) -> Option<&T> {
        self.model.items().get(self.selected_index()?)
    }
    pub fn selected_indices(&self) -> Vec<usize> {
        self.selection.selected().iter().copied().collect()
    }
    pub fn selected_values(&self) -> Vec<&T> {
        self.selection
            .selected()
            .iter()
            .filter_map(|&i| self.model.items().get(i))
            .collect()
    }
    pub fn set_selected_index(&mut self, index: usize) {
        if index < self.model.items().len() {
            self.selection.set_interval(index, index);
        }
    }
    pub fn set_selected_indices(&mut self, indices: &[usize]) {
        self.selection.clear();
        for &i in indices {
            if i < self.model.items().len() {
                self.selection.add_interval(i, i);
            }
        }
    }
    pub fn set_selected_value(&mut self, v: Option<&T>)
    where
        T: PartialEq,
    {
        if let Some(index) = v.and_then(|v| self.model.items().iter().position(|t| t == v)) {
            self.set_selected_index(index);
        } else {
            self.selection.clear();
        }
    }
    pub fn next_match(&self, prefix: &str, start: usize, forward: bool) -> Option<usize>
    where
        T: ToString,
    {
        let items = self.model.items();
        let n = items.len();
        if start >= n {
            return None;
        }
        let prefix = prefix.to_uppercase();
        (0..n)
            .map(|i| {
                if forward {
                    (start + i) % n
                } else {
                    (start + n - i) % n
                }
            })
            .find(|&i| items[i].to_string().to_uppercase().starts_with(&prefix))
    }
    pub fn drop_mode(&self) -> DropMode {
        self.drop_mode
    }
    pub fn set_drop_mode(&mut self, mode: DropMode) -> bool {
        if !matches!(
            mode,
            DropMode::UseSelection | DropMode::On | DropMode::Insert | DropMode::OnOrInsert
        ) {
            return false;
        }
        self.drop_mode = mode;
        true
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupState {
    Visible,
    Invisible,
    Canceled,
}
#[derive(Debug, Clone)]
pub enum ComboEvent<T> {
    Selected(Rc<T>),
    Deselected(Rc<T>),
    Action(String),
    Popup(PopupState),
}
pub struct JComboBox<T> {
    pub model: DefaultComboBoxModel<T>,
    pub editable: bool,
    pub maximum_row_count: i32,
    pub action_command: String,
    pub lightweight_popup_enabled: bool,
    popup_visible: bool,
    pub events: EventListenerList<ComboEvent<T>>,
}
impl<T: PartialEq> JComboBox<T> {
    pub fn new(items: Vec<Rc<T>>) -> Self {
        Self {
            model: items.into(),
            editable: false,
            maximum_row_count: 8,
            action_command: "comboBoxChanged".into(),
            lightweight_popup_enabled: true,
            popup_visible: false,
            events: Default::default(),
        }
    }
    pub fn item_count(&self) -> usize {
        self.model.list().items().len()
    }
    pub fn selected_index(&self) -> Option<usize> {
        let v = self.model.selected()?;
        self.model.list().items().iter().position(|i| i == v)
    }
    fn notify_change(&self, old: Option<Rc<T>>, force: bool) {
        let new = self.model.selected().cloned();
        if old != new {
            if let Some(v) = old {
                self.events.fire(ComboEvent::Deselected(v));
            }
            if let Some(v) = new {
                self.events.fire(ComboEvent::Selected(v));
            }
        } else if !force {
            return;
        }
        self.events
            .fire(ComboEvent::Action(self.action_command.clone()));
    }
    pub fn set_selected_item(&mut self, mut item: Option<Rc<T>>) -> bool {
        let old = self.model.selected().cloned();
        if !self.editable
            && let Some(value) = &item
        {
            let Some(found) = self.model.list().items().iter().find(|x| *x == value) else {
                return false;
            };
            item = Some(found.clone());
        }
        self.model.select(item);
        self.notify_change(old, true);
        true
    }
    pub fn set_selected_index(&mut self, index: Option<usize>) -> bool {
        let item = match index {
            None => None,
            Some(i) => match self.model.list().items().get(i) {
                Some(v) => Some(v.clone()),
                None => return false,
            },
        };
        self.set_selected_item(item)
    }
    pub fn add_item(&mut self, item: Rc<T>) {
        let old = self.model.selected().cloned();
        self.model.add(item);
        self.notify_change(old, false);
    }
    pub fn remove_item_at(&mut self, index: usize) -> Rc<T> {
        let old = self.model.selected().cloned();
        let item = self.model.remove(index);
        self.notify_change(old, false);
        item
    }
    pub fn remove_all_items(&mut self) {
        let old = self.model.selected().cloned();
        self.model.clear();
        self.notify_change(old, false);
    }
    pub fn select_with_key_char(&mut self, key: char) -> bool
    where
        T: ToString,
    {
        let n = self.item_count();
        let start = self.selected_index().map_or(0, |i| i + 1);
        let found = (0..n).map(|i| (start + i) % n).find(|&i| {
            self.model.list().items()[i]
                .to_string()
                .chars()
                .next()
                .is_some_and(|c| c.to_lowercase().eq(key.to_lowercase()))
        });
        found.is_some_and(|i| self.set_selected_index(Some(i)))
    }
    pub fn is_popup_visible(&self) -> bool {
        self.popup_visible
    }
    pub fn set_popup_visible(&mut self, visible: bool) {
        if self.popup_visible != visible {
            self.popup_visible = visible;
            self.events.fire(ComboEvent::Popup(if visible {
                PopupState::Visible
            } else {
                PopupState::Invisible
            }));
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Placement {
    #[default]
    Top,
    Left,
    Bottom,
    Right,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TabLayoutPolicy {
    #[default]
    Wrap,
    Scroll,
}
pub struct Page<C> {
    pub title: String,
    pub component: Option<Rc<C>>,
    pub icon: Option<usize>,
    pub disabled_icon: Option<usize>,
    pub tip: Option<String>,
    pub enabled: bool,
    pub mnemonic: i32,
    pub mnemonic_index: Option<usize>,
    pub tab_component: Option<Rc<C>>,
}
impl<C> Page<C> {
    pub fn new(title: String, component: Option<Rc<C>>) -> Self {
        Self {
            title,
            component,
            icon: None,
            disabled_icon: None,
            tip: None,
            enabled: true,
            mnemonic: 0,
            mnemonic_index: None,
            tab_component: None,
        }
    }
}
pub struct JTabbedPane<C> {
    pub placement: Placement,
    pub layout_policy: TabLayoutPolicy,
    pub model: DefaultSingleSelectionModel,
    pages: Vec<Page<C>>,
}
impl<C> Default for JTabbedPane<C> {
    fn default() -> Self {
        Self {
            placement: Default::default(),
            layout_policy: Default::default(),
            model: Default::default(),
            pages: vec![],
        }
    }
}
impl<C> JTabbedPane<C> {
    pub fn tabs(&self) -> &[Page<C>] {
        &self.pages
    }
    pub fn index_of_tab(&self, title: &str) -> Option<usize> {
        self.pages.iter().position(|p| p.title == title)
    }
    pub fn index_of_component(&self, c: &Rc<C>) -> Option<usize> {
        self.pages
            .iter()
            .position(|p| p.component.as_ref().is_some_and(|v| Rc::ptr_eq(v, c)))
    }
    pub fn selected_component(&self) -> Option<&Rc<C>> {
        self.pages
            .get(self.model.selected_index() as usize)?
            .component
            .as_ref()
    }
    pub fn set_selected_index(&mut self, i: i32) -> bool {
        if i < -1 || i >= self.pages.len() as i32 {
            return false;
        }
        self.model.set_selected_index(i);
        true
    }
    pub fn set_selected_component(&mut self, c: &Rc<C>) -> bool {
        self.index_of_component(c)
            .is_some_and(|i| self.set_selected_index(i as i32))
    }
    pub fn insert_tab(&mut self, mut i: usize, page: Page<C>) {
        if let Some(old) = page
            .component
            .as_ref()
            .and_then(|c| self.index_of_component(c))
        {
            self.remove_tab_at(old);
            if i > old {
                i -= 1;
            }
        }
        let current = self.model.selected_index();
        self.pages.insert(i, page);
        if self.pages.len() == 1 {
            self.model.set_selected_index(0);
        } else if current >= i as i32 {
            self.model.set_selected_index(current + 1);
        }
    }
    pub fn add_tab(&mut self, page: Page<C>) {
        self.insert_tab(self.pages.len(), page)
    }
    pub fn remove_tab_at(&mut self, i: usize) -> Page<C> {
        let current = self.model.selected_index();
        let old = self.pages.remove(i);
        if current > i as i32 || current >= self.pages.len() as i32 {
            self.model.set_selected_index(current - 1);
        } else if current == i as i32 {
            self.model.changes.fire(current);
        }
        old
    }
    pub fn remove_all(&mut self) {
        self.model.clear_selection();
        self.pages.clear();
    }
}
