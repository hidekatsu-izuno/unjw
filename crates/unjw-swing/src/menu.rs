//! Menu element hierarchy, selection paths and input routing.
use crate::{
    DefaultSingleSelectionModel, EventListenerList, Rectangle, action::KeyStroke,
    choice::PopupState, controls::AbstractButton,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
pub type Element = Rc<dyn MenuElement>;
pub trait MenuElement {
    fn menu_selection_changed(&self, included: bool);
    fn sub_elements(&self) -> Vec<Element>;
    fn enabled(&self) -> bool;
    fn showing(&self) -> bool;
    fn bounds(&self) -> Rectangle;
    fn process_key_event(&self, key: &KeyStroke, path: &[Element]) -> bool;
    fn process_mouse_event(&self, mouse: Mouse, path: &[Element]) -> bool;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseKind {
    Entered,
    Exited,
    Pressed,
    Released,
    Dragged,
    Moved,
}
#[derive(Debug, Clone, Copy)]
pub struct Mouse {
    pub kind: MouseKind,
    pub x: i32,
    pub y: i32,
    pub when: i64,
    pub modifiers: i32,
}
#[derive(Default)]
pub struct MenuSelectionManager {
    selection: Vec<Element>,
    pub changes: EventListenerList<Vec<Element>>,
}
impl MenuSelectionManager {
    pub fn selected_path(&self) -> Vec<Element> {
        self.selection.clone()
    }
    pub fn set_selected_path(&mut self, path: &[Element]) {
        let common = self
            .selection
            .iter()
            .zip(path)
            .take_while(|(a, b)| Rc::ptr_eq(a, b))
            .count();
        while self.selection.len() > common {
            self.selection.pop().unwrap().menu_selection_changed(false);
        }
        for e in &path[common..] {
            self.selection.push(e.clone());
            e.menu_selection_changed(true);
        }
        self.changes.fire(self.selected_path());
    }
    pub fn clear_selected_path(&mut self) {
        if !self.selection.is_empty() {
            self.set_selected_path(&[]);
        }
    }
    pub fn is_component_part_of_current_menu(&self, component: &Element) -> bool {
        fn contains(root: &Element, target: &Element) -> bool {
            Rc::ptr_eq(root, target)
                || root
                    .sub_elements()
                    .iter()
                    .any(|child| contains(child, target))
        }
        self.selection
            .first()
            .is_some_and(|root| contains(root, component))
    }
    pub fn process_key_event(&self, key: &KeyStroke) -> bool {
        for i in (0..self.selection.len()).rev() {
            for child in self.selection[i].sub_elements() {
                if !child.showing() || !child.enabled() {
                    continue;
                }
                let mut path = self.selection[..=i].to_vec();
                path.push(child.clone());
                if child.process_key_event(key, &path) {
                    return true;
                }
            }
        }
        self.selection
            .first()
            .is_some_and(|e| e.process_key_event(key, &self.selection[..1]))
    }
    fn path_at(&self, x: i32, y: i32) -> Option<Vec<Element>> {
        for i in (0..self.selection.len()).rev() {
            for child in self.selection[i].sub_elements() {
                let r = child.bounds();
                if child.showing()
                    && x >= r.x
                    && y >= r.y
                    && x - r.x < r.width
                    && y - r.y < r.height
                {
                    let mut path = self.selection[..=i].to_vec();
                    path.push(child);
                    return Some(path);
                }
            }
        }
        None
    }
    pub fn component_for_point(&self, x: i32, y: i32) -> Option<Element> {
        self.path_at(x, y)?.pop()
    }
    pub fn process_mouse_event(&self, mouse: Mouse) -> bool {
        let Some(path) = self.path_at(mouse.x, mouse.y) else {
            return false;
        };
        let target = path.last().unwrap();
        if let Some(old) = self.selection.last()
            && !Rc::ptr_eq(old, target)
        {
            old.process_mouse_event(
                Mouse {
                    kind: MouseKind::Exited,
                    ..mouse
                },
                &self.selection,
            );
            target.process_mouse_event(
                Mouse {
                    kind: MouseKind::Entered,
                    ..mouse
                },
                &path,
            );
        }
        target.process_mouse_event(mouse, &path)
    }
}
pub struct JMenuItem {
    pub button: AbstractButton,
    pub accelerator: Option<KeyStroke>,
    pub bounds: Cell<Rectangle>,
    pub visible: Cell<bool>,
    pub mouse: EventListenerList<Mouse>,
}
impl JMenuItem {
    pub fn new(text: String) -> Self {
        Self::with_model(text, false, false)
    }
    fn with_model(text: String, toggle: bool, selected: bool) -> Self {
        let mut button = AbstractButton::new(Some(text), toggle, selected);
        button.focus_painted = false;
        Self {
            button,
            accelerator: None,
            bounds: Default::default(),
            visible: Cell::new(true),
            mouse: Default::default(),
        }
    }
    pub fn set_armed(&self, armed: bool) {
        self.button.model.borrow_mut().set_armed(armed)
    }
    pub fn is_armed(&self) -> bool {
        self.button.model.borrow().state().armed
    }
}
impl MenuElement for JMenuItem {
    fn menu_selection_changed(&self, included: bool) {
        self.set_armed(included)
    }
    fn sub_elements(&self) -> Vec<Element> {
        vec![]
    }
    fn enabled(&self) -> bool {
        self.button.model.borrow().state().enabled
    }
    fn showing(&self) -> bool {
        self.visible.get()
    }
    fn bounds(&self) -> Rectangle {
        self.bounds.get()
    }
    fn process_key_event(&self, key: &KeyStroke, _: &[Element]) -> bool {
        if self.enabled() && self.accelerator.as_ref() == Some(key) {
            self.button.do_click(0, key.modifiers);
            true
        } else {
            false
        }
    }
    fn process_mouse_event(&self, m: Mouse, _: &[Element]) -> bool {
        if !self.enabled() {
            return false;
        }
        match m.kind {
            MouseKind::Entered => self.set_armed(true),
            MouseKind::Exited => self.set_armed(false),
            MouseKind::Released if self.is_armed() => self.button.do_click(m.when, m.modifiers),
            _ => {}
        }
        self.mouse.fire(m);
        true
    }
}
pub struct JCheckBoxMenuItem(pub Rc<JMenuItem>);
impl JCheckBoxMenuItem {
    pub fn new(text: String, selected: bool) -> Self {
        Self(Rc::new(JMenuItem::with_model(text, true, selected)))
    }
    pub fn state(&self) -> bool {
        self.0.button.is_selected()
    }
    pub fn set_state(&self, value: bool) {
        self.0.button.set_selected(value)
    }
}
pub struct JRadioButtonMenuItem(pub Rc<JMenuItem>);
impl JRadioButtonMenuItem {
    pub fn new(text: String, selected: bool) -> Self {
        Self(Rc::new(JMenuItem::with_model(text, true, selected)))
    }
}
#[derive(Default)]
pub struct JPopupMenu {
    pub label: Option<String>,
    items: RefCell<Vec<Option<Element>>>,
    pub selection: RefCell<DefaultSingleSelectionModel>,
    pub bounds: Cell<Rectangle>,
    visible: Cell<bool>,
    pub events: EventListenerList<PopupState>,
}
impl JPopupMenu {
    pub fn add(&self, item: Element) {
        self.items.borrow_mut().push(Some(item))
    }
    pub fn add_separator(&self) {
        self.items.borrow_mut().push(None)
    }
    pub fn insert(&self, index: usize, item: Option<Element>) {
        let mut items = self.items.borrow_mut();
        let index = index.min(items.len());
        items.insert(index, item);
    }
    pub fn remove(&self, i: usize) -> Option<Element> {
        self.items.borrow_mut().remove(i)
    }
    pub fn remove_all(&self) {
        self.items.borrow_mut().clear()
    }
    pub fn item_count(&self) -> usize {
        self.items.borrow().len()
    }
    pub fn item(&self, i: usize) -> Option<Element> {
        self.items.borrow().get(i)?.clone()
    }
    pub fn set_visible(&self, visible: bool) {
        if visible == self.visible.get() {
            return;
        }
        if !visible {
            self.selection.borrow_mut().clear_selection();
        }
        self.events.fire(if visible {
            PopupState::Visible
        } else {
            PopupState::Invisible
        });
        self.visible.set(visible)
    }
    pub fn cancel(&self) {
        if self.visible.get() {
            self.events.fire(PopupState::Canceled);
            self.set_visible(false);
        }
    }
}
impl MenuElement for JPopupMenu {
    fn menu_selection_changed(&self, included: bool) {
        self.set_visible(included)
    }
    fn sub_elements(&self) -> Vec<Element> {
        self.items.borrow().iter().flatten().cloned().collect()
    }
    fn enabled(&self) -> bool {
        true
    }
    fn showing(&self) -> bool {
        self.visible.get()
    }
    fn bounds(&self) -> Rectangle {
        self.bounds.get()
    }
    fn process_key_event(&self, key: &KeyStroke, path: &[Element]) -> bool {
        self.sub_elements()
            .iter()
            .any(|e| e.enabled() && e.process_key_event(key, path))
    }
    fn process_mouse_event(&self, m: Mouse, path: &[Element]) -> bool {
        let Some(i) = usize::try_from(self.selection.borrow().selected_index()).ok() else {
            return false;
        };
        self.item(i).is_some_and(|e| e.process_mouse_event(m, path))
    }
}
pub struct JMenu {
    pub item: JMenuItem,
    pub popup: Rc<JPopupMenu>,
    pub delay: u32,
    pub selection_events: EventListenerList<bool>,
}
impl JMenu {
    pub fn new(title: String) -> Self {
        Self {
            item: JMenuItem::new(title),
            popup: Rc::default(),
            delay: 200,
            selection_events: Default::default(),
        }
    }
    pub fn add(&self, item: Element) {
        self.popup.add(item)
    }
    pub fn add_separator(&self) {
        self.popup.add_separator()
    }
    pub fn set_selected(&self, selected: bool) {
        if self.item.button.is_selected() != selected {
            self.item.button.set_selected(selected);
            self.selection_events.fire(selected);
        }
    }
    pub fn set_popup_menu_visible(&self, visible: bool) {
        if !visible || self.enabled() && self.showing() {
            self.popup.set_visible(visible)
        }
    }
}
impl MenuElement for JMenu {
    fn menu_selection_changed(&self, included: bool) {
        self.set_selected(included)
    }
    fn sub_elements(&self) -> Vec<Element> {
        vec![self.popup.clone()]
    }
    fn enabled(&self) -> bool {
        self.item.enabled()
    }
    fn showing(&self) -> bool {
        self.item.showing()
    }
    fn bounds(&self) -> Rectangle {
        self.item.bounds()
    }
    fn process_key_event(&self, key: &KeyStroke, path: &[Element]) -> bool {
        self.item.process_key_event(key, path)
    }
    fn process_mouse_event(&self, m: Mouse, path: &[Element]) -> bool {
        self.item.process_mouse_event(m, path)
    }
}
#[derive(Default)]
pub struct JMenuBar {
    pub menus: Vec<Rc<JMenu>>,
    pub selection: DefaultSingleSelectionModel,
}
impl JMenuBar {
    pub fn add(&mut self, menu: Rc<JMenu>) {
        self.menus.push(menu)
    }
    pub fn set_selected(&mut self, menu: &Rc<JMenu>) {
        self.selection.set_selected_index(
            self.menus
                .iter()
                .position(|m| Rc::ptr_eq(m, menu))
                .map_or(-1, |i| i as i32),
        )
    }
    pub fn is_selected(&self) -> bool {
        self.selection.is_selected()
    }
}
