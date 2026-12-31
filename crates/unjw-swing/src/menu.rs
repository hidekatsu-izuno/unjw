//! Menu element hierarchy, selection paths and input routing.
pub mod access;
pub mod routing;
use crate::{
    DefaultSingleSelectionModel, EventListenerList, Rectangle, action::KeyStroke,
    choice::PopupState, controls::AbstractButton,
};
use crate::{
    managers::{Popup, PopupFactory},
    panes::{Dimension, Point},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
pub type Element = Rc<dyn MenuElement>;
pub trait MenuElement {
    fn popup_delay(&self) -> u32 {
        0
    }
    fn popup(&self) -> Option<&JPopupMenu> {
        None
    }
    fn submenu(&self) -> Option<Rc<JPopupMenu>> {
        None
    }
    fn menu_bar(&self) -> Option<&JMenuBar> {
        None
    }
    fn menu_item(&self) -> Option<&JMenuItem> {
        None
    }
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
    pending_popup: Option<i64>,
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
        if common != path.len() || common != self.selection.len() {
            self.pending_popup = None;
        }
        while self.selection.len() > common {
            self.selection.pop().unwrap().menu_selection_changed(false);
        }
        for e in &path[common..] {
            self.selection.push(e.clone());
            e.menu_selection_changed(true);
        }
        for (index, e) in path.iter().enumerate() {
            if let Some(popup) = e.popup() {
                let selected = path.get(index + 1).and_then(|child| {
                    (0..popup.item_count())
                        .find(|&i| popup.item(i).is_some_and(|item| Rc::ptr_eq(&item, child)))
                });
                popup
                    .selection
                    .borrow_mut()
                    .set_selected_index(selected.map_or(-1, |i| i as i32));
            }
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
    pub fn popup_deadline(&self) -> Option<i64> {
        self.pending_popup
    }
    pub fn post_submenu(&mut self, now: i64) -> bool {
        if !self.pending_popup.is_some_and(|deadline| deadline <= now) {
            return false;
        }
        self.pending_popup = None;
        let mut path = self.selected_path();
        let Some(popup) = path
            .last()
            .filter(|e| e.enabled() && e.showing())
            .and_then(|e| e.submenu())
        else {
            return false;
        };
        path.push(popup);
        self.set_selected_path(&path);
        true
    }
    pub fn press_menu(&mut self, bar: &Rc<JMenuBar>, index: usize) -> bool {
        let Some(menu) = bar.menus.get(index).filter(|m| m.enabled() && m.showing()) else {
            return false;
        };
        if menu.item.button.is_selected() && menu.popup.visible.get() {
            self.clear_selected_path()
        } else {
            self.set_selected_path(&[bar.clone(), menu.clone(), menu.popup.clone()])
        }
        true
    }
    pub fn process_mouse_event(&mut self, mouse: Mouse) -> bool {
        use MouseKind::*;
        let Some(mut path) = self.path_at(mouse.x, mouse.y) else {
            if matches!(mouse.kind, Pressed | Released) {
                for e in self.selection.iter().rev() {
                    if let Some(popup) = e.popup() {
                        popup.cancel()
                    }
                }
                self.clear_selected_path()
            }
            return false;
        };
        let target = path.last().unwrap().clone();
        if !target.enabled() {
            return false;
        }
        let Some(item) = target.menu_item() else {
            if target.popup().is_some() {
                return false;
            }
            return target.process_mouse_event(mouse, &path);
        };
        let same = self
            .selection
            .last()
            .is_some_and(|e| Rc::ptr_eq(e, &target));
        if !same && mouse.kind != Exited {
            if let Some(old) = self.selection.last().filter(|e| e.menu_item().is_some()) {
                old.process_mouse_event(
                    Mouse {
                        kind: Exited,
                        ..mouse
                    },
                    &self.selection,
                );
            }
            if mouse.kind != Entered {
                item.mouse.fire(Mouse {
                    kind: Entered,
                    ..mouse
                })
            }
        }
        if let Some(popup) = target.submenu() {
            let top = path.len() == 2 && path[0].menu_bar().is_some();
            if top && mouse.kind == Pressed && popup.visible.get() {
                self.clear_selected_path()
            } else if !popup.visible.get()
                && matches!(mouse.kind, Pressed | Dragged | Moved | Entered)
            {
                if top || target.popup_delay() == 0 {
                    path.push(popup);
                    self.set_selected_path(&path)
                } else if !same || self.pending_popup.is_none() {
                    self.set_selected_path(&path);
                    self.pending_popup =
                        Some(mouse.when.saturating_add(i64::from(target.popup_delay())));
                }
            }
            item.mouse.fire(mouse);
            return true;
        }
        if mouse.kind == Released {
            self.clear_selected_path();
            item.button.do_click(mouse.when, mouse.modifiers);
            item.mouse.fire(mouse);
            return true;
        }
        if mouse.kind == Exited {
            if same {
                path.pop();
                self.set_selected_path(&path)
            }
        } else if !same {
            self.set_selected_path(&path)
        }
        target.process_mouse_event(mouse, &path)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItemKind {
    Plain,
    Check,
    Radio,
}
pub struct JMenuItem {
    pub kind: MenuItemKind,
    pub button: AbstractButton,
    pub accelerator: Option<KeyStroke>,
    pub bounds: Cell<Rectangle>,
    pub visible: Cell<bool>,
    pub mouse: EventListenerList<Mouse>,
}
impl JMenuItem {
    pub fn new(text: String) -> Self {
        Self::with_model(text, MenuItemKind::Plain, false)
    }
    fn with_model(text: String, kind: MenuItemKind, selected: bool) -> Self {
        let mut button = AbstractButton::new(Some(text), kind != MenuItemKind::Plain, selected);
        button.focus_painted = false;
        Self {
            button,
            kind,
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
    fn menu_item(&self) -> Option<&JMenuItem> {
        Some(self)
    }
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
        Self(Rc::new(JMenuItem::with_model(
            text,
            MenuItemKind::Check,
            selected,
        )))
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
        Self(Rc::new(JMenuItem::with_model(
            text,
            MenuItemKind::Radio,
            selected,
        )))
    }
}
#[derive(Default)]
pub struct JPopupMenu {
    invoker: Cell<Option<usize>>,
    border_hidden: Cell<bool>,
    heavyweight: Cell<bool>,
    requested_location: Cell<Option<Point>>,
    presentation: RefCell<Option<MenuPresentation>>,
    pub component: crate::controls::JComponent,
    pub label: Option<String>,
    items: RefCell<Vec<Option<Element>>>,
    pub selection: RefCell<DefaultSingleSelectionModel>,
    pub bounds: Cell<Rectangle>,
    visible: Cell<bool>,
    pub events: EventListenerList<PopupState>,
}
struct MenuPresentation {
    factory: Rc<RefCell<PopupFactory>>,
    contents: usize,
    screen: Rectangle,
    force_heavy: bool,
    active: Option<Popup>,
}
impl MenuPresentation {
    fn hide(&mut self) {
        if let Some(p) = self.active.take() {
            p.hide(&mut self.factory.borrow_mut())
        }
    }
}
impl JPopupMenu {
    pub fn set_light_weight_popup_enabled(&self, enabled: bool) {
        self.heavyweight.set(!enabled)
    }
    pub fn light_weight_popup_enabled(&self) -> bool {
        !self.heavyweight.get()
    }
    pub fn set_border_painted(&self, painted: bool) {
        self.border_hidden.set(!painted)
    }
    pub fn border_painted(&self) -> bool {
        !self.border_hidden.get()
    }
    pub fn component_index(&self, item: &Element) -> Option<usize> {
        self.items
            .borrow()
            .iter()
            .position(|entry| entry.as_ref().is_some_and(|e| Rc::ptr_eq(e, item)))
    }
    pub fn set_selected(&self, item: Option<&Element>) {
        let index = item
            .and_then(|e| self.component_index(e))
            .map_or(-1, |i| i as i32);
        self.selection.borrow_mut().set_selected_index(index)
    }
    pub fn popup_type(&self) -> Option<crate::managers::PopupType> {
        self.presentation
            .borrow()
            .as_ref()?
            .active
            .as_ref()
            .map(|p| p.kind)
    }
    pub fn invoker(&self) -> Option<usize> {
        self.invoker.get()
    }
    pub fn set_invoker(&self, invoker: Option<usize>) {
        if self.invoker.replace(invoker) != invoker {
            self.component.revalidate()
        }
    }
    pub fn set_popup_size(&self, size: Dimension) {
        let mut r = self.bounds.get();
        if (size.width, size.height) == (r.width, r.height) {
            return;
        }
        r.width = size.width;
        r.height = size.height;
        self.bounds.set(r);
        if self.visible.get() {
            self.show_popup()
        }
    }
    pub fn set_location(&self, location: Point) {
        if self.requested_location.replace(Some(location)) != Some(location) && self.visible.get() {
            self.show_popup()
        }
    }
    pub fn show(&self, invoker: Option<(usize, Point)>, offset: Point) {
        self.set_invoker(invoker.map(|(id, _)| id));
        let origin = invoker.map(|(_, origin)| origin).unwrap_or_default();
        self.set_location(Point {
            x: origin.x.saturating_add(offset.x),
            y: origin.y.saturating_add(offset.y),
        });
        self.set_visible(true)
    }
    /// The supplied screen rectangle excludes any reserved desktop insets.
    pub fn attach_popup_factory(
        &self,
        factory: Rc<RefCell<PopupFactory>>,
        contents: usize,
        screen: Rectangle,
        force_heavy: bool,
    ) {
        if let Some(mut old) = self.presentation.replace(Some(MenuPresentation {
            factory,
            contents,
            screen,
            force_heavy,
            active: None,
        })) {
            old.hide()
        }
        if self.visible.get() {
            self.show_popup()
        }
    }
    pub fn popup_id(&self) -> Option<usize> {
        self.presentation
            .borrow()
            .as_ref()?
            .active
            .as_ref()
            .map(|p| p.id)
    }
    fn show_popup(&self) {
        let mut host = self.presentation.borrow_mut();
        let mut r = self.bounds.get();
        let desired = self
            .requested_location
            .get()
            .unwrap_or(Point { x: r.x, y: r.y });
        r.x = desired.x;
        r.y = desired.y;
        if let Some(host) = host.as_mut() {
            host.hide();
            let screen = host.screen;
            let fit = |x: i32, size: i32, origin: i32, extent: i32| {
                let last = origin as i64 + extent as i64 - size as i64;
                (x as i64).min(last).max(origin as i64) as i32
            };
            r.x = fit(r.x, r.width, screen.x, screen.width);
            r.y = fit(r.y, r.height, screen.y, screen.height);
            let mut popup = host.factory.borrow_mut().popup(
                self.invoker(),
                host.contents,
                r,
                screen,
                true,
                host.force_heavy || self.heavyweight.get(),
            );
            popup.show();
            host.active = Some(popup);
        }
        self.bounds.set(r);
    }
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
        if visible {
            self.show_popup()
        } else if let Some(host) = self.presentation.borrow_mut().as_mut() {
            host.hide()
        }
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
    fn popup(&self) -> Option<&JPopupMenu> {
        Some(self)
    }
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
    fn popup_delay(&self) -> u32 {
        self.delay
    }
    fn submenu(&self) -> Option<Rc<JPopupMenu>> {
        Some(self.popup.clone())
    }
    fn menu_item(&self) -> Option<&JMenuItem> {
        Some(&self.item)
    }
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
    pub component: crate::controls::JComponent,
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
impl MenuElement for JMenuBar {
    fn menu_bar(&self) -> Option<&JMenuBar> {
        Some(self)
    }
    fn menu_selection_changed(&self, _included: bool) {}
    fn sub_elements(&self) -> Vec<Element> {
        self.menus.iter().map(|m| m.clone() as Element).collect()
    }
    fn enabled(&self) -> bool {
        !self.component.disabled
    }
    fn showing(&self) -> bool {
        self.component.bounds.width > 0 && self.component.bounds.height > 0
    }
    fn bounds(&self) -> Rectangle {
        self.component.bounds
    }
    fn process_key_event(&self, key: &KeyStroke, path: &[Element]) -> bool {
        self.menus
            .iter()
            .any(|m| m.enabled() && m.process_key_event(key, path))
    }
    fn process_mouse_event(&self, mouse: Mouse, path: &[Element]) -> bool {
        self.menus
            .iter()
            .find(|m| m.showing() && m.bounds().contains(Rectangle::new(mouse.x, mouse.y, 1, 1)))
            .is_some_and(|m| m.process_mouse_event(mouse, path))
    }
}

/// Menu bars and popups may contain arbitrary AWT children. Their indices
/// count every child, but menu paths only contain MenuElement instances.
pub trait MenuChildren {
    type Node: Copy;
    type Error;
    fn count(&mut self) -> Result<i32, Self::Error>;
    fn child(&mut self, index: i32) -> Result<Self::Node, Self::Error>;
    fn same(&mut self, a: Self::Node, b: Self::Node) -> Result<bool, Self::Error>;
    fn accepts(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn at(&mut self, index: i32, filter: bool) -> Result<Option<Self::Node>, Self::Error> {
        if index < 0 || index >= self.count()? {
            return Ok(None);
        }
        let node = self.child(index)?;
        Ok((!filter || self.accepts(node)?).then_some(node))
    }
    fn index(&mut self, node: Self::Node) -> Result<i32, Self::Error> {
        for i in 0..self.count()? {
            let child = self.child(i)?;
            if self.same(node, child)? {
                return Ok(i);
            }
        }
        Ok(-1)
    }
    fn elements(&mut self) -> Result<Vec<Self::Node>, Self::Error> {
        let mut elements = Vec::new();
        for i in 0..self.count()? {
            let child = self.child(i)?;
            if self.accepts(child)? {
                elements.push(child)
            }
        }
        Ok(elements)
    }
}

#[test]
fn menu_indices_include_non_menu_components() {
    struct Bar;
    impl MenuChildren for Bar {
        type Node = i32;
        type Error = std::convert::Infallible;
        fn count(&mut self) -> Result<i32, Self::Error> {
            Ok(4)
        }
        fn child(&mut self, i: i32) -> Result<i32, Self::Error> {
            Ok(i + 10)
        }
        fn same(&mut self, a: i32, b: i32) -> Result<bool, Self::Error> {
            Ok(a == b)
        }
        fn accepts(&mut self, n: i32) -> Result<bool, Self::Error> {
            Ok(n % 2 == 0)
        }
    }
    assert_eq!(Bar.elements(), Ok(vec![10, 12]));
    assert_eq!(Bar.index(12), Ok(2));
    assert_eq!(Bar.index(14), Ok(-1));
    assert_eq!(Bar.at(-1, false), Ok(None));
    assert_eq!(Bar.at(4, false), Ok(None));
    assert_eq!(Bar.at(1, false), Ok(Some(11)));
    assert_eq!(Bar.at(1, true), Ok(None));
}

/// Store before notifying listeners, which may synchronously read the new
/// value. A null old margin also invalidates layout on a null assignment.
pub trait MenuBarProperty {
    type Object: Copy;
    type Error;
    fn write(&mut self, value: Self::Object) -> Result<(), Self::Error>;
    fn notify(&mut self, old: Self::Object, new: Self::Object) -> Result<(), Self::Error>;
    fn equal(&mut self, old: Self::Object, new: Self::Object) -> Result<bool, Self::Error>;
    fn refresh(&mut self) -> Result<(), Self::Error>;
    fn replace(
        &mut self,
        old: Self::Object,
        new: Self::Object,
        margin: bool,
    ) -> Result<(), Self::Error> {
        self.write(new)?;
        self.notify(old, new)?;
        if margin && !self.equal(old, new)? {
            self.refresh()?;
        }
        Ok(())
    }
}

/// A release belongs to menu drag tracking only after a drag in this item.
/// Entering or leaving an item resets its tracking flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemInput {
    Entered,
    Exited,
    Dragged,
    Released,
    KeyPressed,
    KeyReleased,
    KeyTyped,
}
impl ItemInput {
    pub fn mouse(id: i32, dragged: &mut bool) -> Option<Self> {
        match id {
            504 | 505 => {
                *dragged = false;
                Some(if id == 504 {
                    Self::Entered
                } else {
                    Self::Exited
                })
            }
            506 => {
                *dragged = true;
                Some(Self::Dragged)
            }
            502 if *dragged => Some(Self::Released),
            _ => None,
        }
    }
    pub fn key(id: i32) -> Option<Self> {
        match id {
            400 => Some(Self::KeyTyped),
            401 => Some(Self::KeyPressed),
            402 => Some(Self::KeyReleased),
            _ => None,
        }
    }
    pub fn dispatch<E>(count: i32, mut send: impl FnMut(i32) -> Result<(), E>) -> Result<(), E> {
        // EventListenerList.getListeners already returns newest first.
        for i in 0..count {
            send(i)?;
        }
        Ok(())
    }
}
#[test]
fn item_drag_stays_within_one_entry() {
    use ItemInput::*;
    let mut dragged = false;
    for (id, expected) in [
        (502, None),
        (504, Some(Entered)),
        (506, Some(Dragged)),
        (502, Some(Released)),
        (505, Some(Exited)),
        (502, None),
    ] {
        assert_eq!(ItemInput::mouse(id, &mut dragged), expected);
    }
    assert_eq!(ItemInput::key(400), Some(KeyTyped));
    assert_eq!(ItemInput::key(401), Some(KeyPressed));
    assert_eq!(ItemInput::key(402), Some(KeyReleased));
    assert_eq!(ItemInput::key(403), None);
}

/// The component callbacks are observable, so insertion removes the suffix
/// first, then appends it again in order after adding the new item.
pub trait PopupEdits {
    type Child: Copy;
    type Error;
    fn length(&mut self) -> Result<i32, Self::Error>;
    fn get(&mut self, i: i32) -> Result<Self::Child, Self::Error>;
    fn remove(&mut self, i: i32) -> Result<(), Self::Error>;
    fn add(&mut self, node: Self::Child) -> Result<(), Self::Error>;
    fn insert(&mut self, i: i32, node: Self::Child) -> Result<bool, Self::Error> {
        if i < 0 {
            return Ok(false);
        }
        let mut tail = Vec::new();
        for _ in i..self.length()? {
            tail.push(self.get(i)?);
            self.remove(i)?;
        }
        self.add(node)?;
        for child in tail {
            self.add(child)?;
        }
        Ok(true)
    }
}
#[test]
fn popup_insertion_replays_the_suffix() {
    #[derive(Default)]
    struct List(Vec<i32>, Vec<i32>);
    impl PopupEdits for List {
        type Child = i32;
        type Error = std::convert::Infallible;
        fn length(&mut self) -> Result<i32, Self::Error> {
            Ok(self.0.len() as i32)
        }
        fn get(&mut self, i: i32) -> Result<i32, Self::Error> {
            Ok(self.0[i as usize])
        }
        fn remove(&mut self, i: i32) -> Result<(), Self::Error> {
            self.1.push(-self.0.remove(i as usize));
            Ok(())
        }
        fn add(&mut self, n: i32) -> Result<(), Self::Error> {
            self.0.push(n);
            self.1.push(n);
            Ok(())
        }
    }
    let mut list = List(vec![1, 3, 4], vec![]);
    assert_eq!(list.insert(-1, 8), Ok(false));
    assert_eq!(list.insert(1, 2), Ok(true));
    assert_eq!(list.1, [-3, -4, 2, 3, 4]);
    assert_eq!(list.insert(42, 5), Ok(true));
    assert_eq!(list.0, [1, 2, 3, 4, 5]);
}

/// Queries on a menu must not create its popup until an operation actually
/// needs one. In particular an untouched menu has no MenuElement children.
pub trait MenuHierarchy {
    type Node: Copy;
    type Error;
    fn same(&mut self, a: Self::Node, b: Self::Node) -> Result<bool, Self::Error>;
    fn popup(&mut self) -> Result<Option<Self::Node>, Self::Error>;
    fn create_popup(&mut self) -> Result<Self::Node, Self::Error>;
    fn set_invoker(&mut self, popup: Self::Node) -> Result<(), Self::Error>;
    fn attach_listener(&mut self, _popup: Self::Node) -> Result<(), Self::Error> {
        Ok(())
    }
    fn is_invoker(&mut self, popup: Self::Node) -> Result<bool, Self::Error>;
    fn visible(&mut self, popup: Self::Node) -> Result<bool, Self::Error>;
    fn select(&mut self, value: bool) -> Result<(), Self::Error>;
    fn is_menu(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn is_popup(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn children(&mut self) -> Result<Vec<Self::Node>, Self::Error>;
    fn contains_child(&mut self, menu: Self::Node, child: Self::Node) -> Result<bool, Self::Error>;
    fn ensure_popup(&mut self) -> Result<Self::Node, Self::Error> {
        if let Some(p) = self.popup()? {
            return Ok(p);
        }
        let p = self.create_popup()?;
        self.set_invoker(p)?;
        self.attach_listener(p)?;
        Ok(p)
    }
    fn selection_changed(&mut self, included: bool) -> Result<(), Self::Error> {
        if included
            && let Some(p) = self.popup()?
            && !self.visible(p)?
            && !self.is_invoker(p)?
        {
            self.set_invoker(p)?;
        }
        self.select(included)
    }
    fn contains(&mut self, menu: Self::Node, node: Self::Node) -> Result<bool, Self::Error> {
        if self.same(menu, node)? {
            return Ok(true);
        }
        if self.is_popup(node)? {
            let popup = self.ensure_popup()?;
            if self.same(popup, node)? {
                return Ok(true);
            }
        }
        for child in self.children()? {
            if self.same(child, node)?
                || (self.is_menu(child)? && self.contains_child(child, node)?)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[test]
fn submenu_creates_its_popup_on_demand_and_restores_invoker() {
    #[derive(Default)]
    struct Menu {
        created: bool,
        own: bool,
        visible: bool,
        selected: bool,
    }
    impl MenuHierarchy for Menu {
        type Node = u8;
        type Error = std::convert::Infallible;
        fn same(&mut self, a: u8, b: u8) -> Result<bool, Self::Error> {
            Ok(a == b)
        }
        fn popup(&mut self) -> Result<Option<u8>, Self::Error> {
            Ok(self.created.then_some(1))
        }
        fn create_popup(&mut self) -> Result<u8, Self::Error> {
            assert!(!self.created);
            self.created = true;
            Ok(1)
        }
        fn set_invoker(&mut self, p: u8) -> Result<(), Self::Error> {
            assert_eq!(p, 1);
            self.own = true;
            Ok(())
        }
        fn is_invoker(&mut self, _: u8) -> Result<bool, Self::Error> {
            Ok(self.own)
        }
        fn visible(&mut self, _: u8) -> Result<bool, Self::Error> {
            Ok(self.visible)
        }
        fn select(&mut self, b: bool) -> Result<(), Self::Error> {
            self.selected = b;
            Ok(())
        }
        fn is_menu(&mut self, n: u8) -> Result<bool, Self::Error> {
            Ok(n == 2)
        }
        fn is_popup(&mut self, n: u8) -> Result<bool, Self::Error> {
            Ok(n == 1)
        }
        fn children(&mut self) -> Result<Vec<u8>, Self::Error> {
            Ok(if self.created { vec![2, 3] } else { vec![] })
        }
        fn contains_child(&mut self, menu: u8, node: u8) -> Result<bool, Self::Error> {
            Ok(menu == 2 && node == 4)
        }
    }
    let mut m = Menu::default();
    assert_eq!(m.contains(0, 0), Ok(true));
    assert_eq!(m.contains(0, 4), Ok(false));
    m.selection_changed(true).unwrap();
    assert!(m.selected && !m.created);
    assert_eq!(m.ensure_popup(), Ok(1));
    assert!(m.own);
    for i in 1..=4 {
        assert_eq!(m.contains(0, i), Ok(true));
    }
    assert_eq!(m.contains(0, 5), Ok(false));
    m.own = false;
    m.visible = true;
    m.selection_changed(true).unwrap();
    assert!(!m.own);
    m.visible = false;
    m.selection_changed(false).unwrap();
    assert!(!m.own && !m.selected);
    m.selection_changed(true).unwrap();
    assert!(m.own && m.selected);
}

/// Guest popup lifecycle. Callers may override the UI factory, the selection
/// model and all three notifications. Re-read the active popup after callbacks.
pub trait PopupLifecycle {
    type Popup: Copy;
    type Error;
    fn active(&mut self) -> Result<Option<Self::Popup>, Self::Error>;
    fn store(&mut self, popup: Option<Self::Popup>) -> Result<(), Self::Error>;
    fn create(&mut self) -> Result<Self::Popup, Self::Error>;
    fn show(&mut self, p: Self::Popup) -> Result<(), Self::Error>;
    fn hide(&mut self, p: Self::Popup) -> Result<(), Self::Error>;
    fn clear_selection(&mut self) -> Result<(), Self::Error>;
    fn selected_path(&mut self, include: bool) -> Result<(), Self::Error>;
    fn notify(&mut self, event: PopupState) -> Result<(), Self::Error>;
    fn take_canceled(&mut self) -> Result<bool, Self::Error>;
    fn visibility_changed(&mut self, visible: bool) -> Result<(), Self::Error>;
    fn refresh(&mut self) -> Result<(), Self::Error> {
        if let Some(p) = self.active()? {
            self.hide(p)?;
        }
        let popup = self.create()?;
        self.store(Some(popup))?;
        self.show(popup)
    }
    fn set_visible(&mut self, visible: bool) -> Result<(), Self::Error> {
        if self.active()?.is_some() == visible {
            return Ok(());
        }
        if visible {
            self.selected_path(true)?;
            self.notify(PopupState::Visible)?;
            self.refresh()?;
            self.visibility_changed(true)
        } else {
            if self.take_canceled()? {
                self.notify(PopupState::Canceled)?;
            }
            self.clear_selection()?;
            if let Some(p) = self.active()? {
                self.notify(PopupState::Invisible)?;
                self.hide(p)?;
                self.store(None)?;
                self.visibility_changed(false)?;
                self.selected_path(false)?;
            }
            Ok(())
        }
    }
}
#[test]
fn popup_lifecycle_order() {
    #[derive(Default)]
    struct Host {
        popup: Option<u8>,
        events: Vec<&'static str>,
    }
    impl PopupLifecycle for Host {
        type Popup = u8;
        type Error = std::convert::Infallible;
        fn active(&mut self) -> Result<Option<u8>, Self::Error> {
            Ok(self.popup)
        }
        fn store(&mut self, p: Option<u8>) -> Result<(), Self::Error> {
            self.popup = p;
            Ok(())
        }
        fn create(&mut self) -> Result<u8, Self::Error> {
            self.events.push("create");
            Ok(1)
        }
        fn show(&mut self, p: u8) -> Result<(), Self::Error> {
            assert_eq!(self.popup, Some(p));
            self.events.push("show");
            Ok(())
        }
        fn hide(&mut self, p: u8) -> Result<(), Self::Error> {
            assert_eq!(self.popup, Some(p));
            self.events.push("hide");
            Ok(())
        }
        fn clear_selection(&mut self) -> Result<(), Self::Error> {
            self.events.push("clear");
            Ok(())
        }
        fn selected_path(&mut self, b: bool) -> Result<(), Self::Error> {
            self.events.push(if b { "select" } else { "deselect" });
            Ok(())
        }
        fn notify(&mut self, e: PopupState) -> Result<(), Self::Error> {
            self.events.push(match e {
                PopupState::Visible => "visible",
                PopupState::Invisible => "invisible",
                PopupState::Canceled => "cancel",
            });
            Ok(())
        }
        fn take_canceled(&mut self) -> Result<bool, Self::Error> {
            Ok(true)
        }
        fn visibility_changed(&mut self, b: bool) -> Result<(), Self::Error> {
            assert_eq!(self.popup.is_some(), b);
            self.events.push("property");
            Ok(())
        }
    }
    let mut h = Host::default();
    h.set_visible(true).unwrap();
    h.set_visible(true).unwrap();
    h.refresh().unwrap();
    h.set_visible(false).unwrap();
    h.set_visible(false).unwrap();
    assert_eq!(
        h.events,
        [
            "select",
            "visible",
            "create",
            "show",
            "property",
            "hide",
            "create",
            "show",
            "cancel",
            "clear",
            "invisible",
            "hide",
            "property",
            "deselect"
        ]
    );
}

pub fn popup_position(x: i32, y: i32, dx: i32, dy: i32) -> (i32, i32) {
    (x.saturating_add(dx), y.saturating_add(dy))
}

/// The host supplies the usable rectangle of the screen containing the menu,
/// after reserved insets. Return the origin relative to the invoking menu.
pub fn popup_origin(
    menu: Rectangle,
    popup: Dimension,
    screen: Rectangle,
    offset: Point,
    submenu: bool,
    ltr: bool,
) -> Point {
    let (w, h) = (menu.width, menu.height);
    let right = offset.x.wrapping_add(if submenu { w } else { 0 });
    let left = w.wrapping_sub(right).wrapping_sub(popup.width);
    let down = offset.y.wrapping_add(if submenu { 0 } else { h });
    let up = h.wrapping_sub(down).wrapping_sub(popup.height);
    let x = menu.x.wrapping_sub(screen.x);
    let y = menu.y.wrapping_sub(screen.y);
    let left_room = x.wrapping_mul(2);
    let remaining = screen.width.wrapping_sub(w);
    let extend_right = if ltr {
        !(x.wrapping_add(right).wrapping_add(popup.width) >= screen.width && remaining < left_room)
    } else {
        x.wrapping_add(left) < 0 && remaining > left_room
    };
    let above = y.wrapping_add(down).wrapping_add(popup.height) >= screen.height
        && screen.height.wrapping_sub(h) < y.wrapping_mul(2);
    let constrain = |pos: i32, delta: i32, span: i32| {
        pos.wrapping_add(delta)
            .max(0)
            .min(span.saturating_sub(1))
            .wrapping_sub(pos)
    };
    Point {
        x: constrain(x, if extend_right { right } else { left }, screen.width),
        y: constrain(y, if above { up } else { down }, screen.height),
    }
}

#[test]
fn popup_fits_the_invokers_monitor() {
    let screen = Rectangle {
        x: -800,
        y: 30,
        width: 800,
        height: 570,
    };
    let mut menu = Rectangle {
        x: -50,
        y: 540,
        width: 40,
        height: 20,
    };
    let size = Dimension::new(160, 120);
    let offset = Point { x: -4, y: -3 };
    assert_eq!(
        popup_origin(menu, size, screen, offset, true, true),
        Point { x: -156, y: -97 }
    );
    assert_eq!(
        popup_origin(menu, size, screen, Point::default(), false, true),
        Point { x: -120, y: -120 }
    );
    menu.x = -799;
    menu.y = 30;
    assert_eq!(
        popup_origin(menu, size, screen, offset, true, false),
        Point { x: 36, y: 0 }
    );
    assert_eq!(
        popup_position(i32::MAX, i32::MIN, 5, -6),
        (i32::MAX, i32::MIN)
    );
}
