use super::*;
use crate::internal::MenuItemLayoutHelper;
use crate::{
    action::KeyStroke,
    menu::{Element, JMenu, JMenuItem, JPopupMenu, MenuElement, MenuSelectionManager},
};
impl Component for JMenuItem {
    fn size(&self) -> Dimension {
        let r = self.bounds.get();
        Dimension::new(r.width, r.height)
    }
    fn opaque_background(&self) -> Option<u32> {
        self.button.opaque_background()
    }
}
impl Component for JMenu {
    fn size(&self) -> Dimension {
        self.item.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.item.opaque_background()
    }
}
impl Component for JPopupMenu {
    fn size(&self) -> Dimension {
        let r = self.bounds.get();
        Dimension::new(r.width, r.height)
    }
    fn opaque_background(&self) -> Option<u32> {
        None
    }
}
pub struct BasicMenuItemUI<'a> {
    pub metrics: &'a dyn FontMetrics,
    pub selection_background: u32,
    pub selection_foreground: u32,
    pub disabled_foreground: u32,
    pub accelerator_text: &'a dyn Fn(&KeyStroke) -> String,
    pub gap: i32,
    pub check_width: i32,
    pub arrow_width: i32,
}
impl BasicMenuItemUI<'_> {
    pub fn click(
        &self,
        c: &JMenuItem,
        manager: &mut MenuSelectionManager,
        when: i64,
        modifiers: i32,
    ) {
        if c.enabled() {
            manager.clear_selected_path();
            c.button.do_click(when, modifiers)
        }
    }
    pub fn measure(&self, c: &JMenuItem) -> MenuItemLayoutHelper {
        let l = &c.button.label;
        let icon = if c.enabled() {
            l.icon
        } else {
            l.disabled_icon.or(l.icon)
        };
        MenuItemLayoutHelper {
            check: self.check_width,
            arrow: self.arrow_width,
            accelerator: c
                .accelerator
                .as_ref()
                .map_or(0, |k| self.metrics.width(&(self.accelerator_text)(k))),
            icon: icon.map_or(0, |id| self.metrics.icon_size(id).width),
            text: layout_compound_label(l, self.metrics, Rectangle::new(0, 0, 32767, 32767), None)
                .text_bounds
                .width,
        }
    }
    pub fn paint_row(
        &self,
        g: &mut dyn Graphics,
        c: &JMenuItem,
        submenu: bool,
        columns: MenuItemLayoutHelper,
    ) {
        let state = c.button.model.borrow().state();
        let highlighted = state.armed || (submenu && state.selected);
        let size = c.size();
        let label = &c.button.label;
        let component = &label.component;
        let fg = if !state.enabled {
            self.disabled_foreground
        } else if highlighted {
            self.selection_foreground
        } else {
            component.foreground.unwrap_or(0xff000000)
        };
        if highlighted {
            g.fill(
                self.selection_background,
                Rectangle::new(0, 0, size.width, size.height),
            )
        }
        let r = component
            .insets()
            .interior(Rectangle::new(0, 0, size.width, size.height));
        let rtl = component.right_to_left;
        let center = r.y + r.height / 2;
        let [check, icon_area, text_area, acc, arrow] =
            columns.layout(r, self.gap, label.icon_text_gap, rtl);
        if check.width >= 4 && state.selected && !submenu {
            let x = check.x;
            g.line(fg, x, center, x + 3, center + 3);
            g.line(fg, x + 3, center + 3, x + check.width - 1, center - 3);
        }
        if submenu {
            for i in 0..arrow.width {
                let h = arrow.width - i;
                let x = arrow.x + if rtl { arrow.width - i - 1 } else { i };
                g.fill(fg, Rectangle::new(x, center - h + 1, 1, 2 * h - 1))
            }
        }
        self.paint_content(g, c, fg, icon_area, text_area, acc, center);
    }
    pub(crate) fn paint_content(
        &self,
        g: &mut dyn Graphics,
        c: &JMenuItem,
        fg: u32,
        icon_area: Rectangle,
        text_area: Rectangle,
        acc: Rectangle,
        center: i32,
    ) {
        let state = c.button.model.borrow().state();
        let label = &c.button.label;
        let rtl = label.component.right_to_left;
        if let Some(key) = &c.accelerator {
            let accel = (self.accelerator_text)(key);
            let w = self.metrics.width(&accel).min(acc.width);
            g.label(
                &accel,
                fg,
                Rectangle::new(
                    if rtl { acc.x } else { acc.x + acc.width - w },
                    center - self.metrics.height() / 2,
                    w,
                    self.metrics.height(),
                ),
            );
        }
        if let Some(id) = if state.enabled {
            label.icon
        } else {
            label.disabled_icon.or(label.icon)
        } {
            let d = self.metrics.icon_size(id);
            let b = Rectangle::new(
                icon_area.x + (icon_area.width - d.width) / 2,
                center - d.height / 2,
                d.width,
                d.height,
            );
            g.tile(id, b, (b.x, b.y));
        }
        let mut render = JLabel::new(label.text.clone(), None, Alignment::Leading);
        render.component.right_to_left = rtl;
        let l = layout_compound_label(&render, self.metrics, text_area, None);
        l.paint_text(
            g,
            self.metrics,
            label.displayed_mnemonic_index,
            fg,
            l.text_bounds,
        )
    }
}
impl ComponentUI<JMenuItem> for BasicMenuItemUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JMenuItem) {
        self.paint_row(g, c, false, self.measure(c))
    }
    fn preferred_size(&self, c: &JMenuItem) -> Option<Dimension> {
        let mut d = BasicLabelUI {
            metrics: self.metrics,
        }
        .preferred_size(&c.button.label)?;
        let label = &c.button.label;
        let i = label.component.insets();
        d.width = self
            .measure(c)
            .preferred_width(self.gap, label.icon_text_gap)
            + i.left
            + i.right;
        d.width |= 1;
        d.height |= 1;
        Some(d)
    }
}
impl ButtonUI<JMenuItem> for BasicMenuItemUI<'_> {}
impl MenuItemUI<JMenuItem> for BasicMenuItemUI<'_> {}
pub struct BasicMenuUI<'a>(pub BasicMenuItemUI<'a>);
impl ComponentUI<JMenu> for BasicMenuUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JMenu) {
        self.0.paint_row(g, &c.item, true, self.0.measure(&c.item))
    }
    fn preferred_size(&self, c: &JMenu) -> Option<Dimension> {
        self.0.preferred_size(&c.item)
    }
}
impl ButtonUI<JMenu> for BasicMenuUI<'_> {}
impl MenuItemUI<JMenu> for BasicMenuUI<'_> {}
pub struct BasicPopupMenuUI {
    pub background: u32,
    pub border: u32,
    pub create_popup: Rc<dyn Fn(&JPopupMenu, Point) -> usize>,
}
impl BasicPopupMenuUI {
    pub fn popup_trigger(event_id: i32, modifiers: i32) -> i32 {
        const MOUSE_RELEASED: i32 = 502;
        const BUTTON3_MASK: i32 = 4;
        i32::from(event_id == MOUSE_RELEASED && modifiers & BUTTON3_MASK != 0)
    }
    pub fn next_enabled(popup: &JPopupMenu, start: Option<usize>, forward: bool) -> Option<usize> {
        let n = popup.item_count();
        for distance in 0..n {
            let i = if forward {
                (start.map_or(0, |i| i + 1) + distance) % n
            } else {
                (start.unwrap_or(n) + n - distance - 1) % n
            };
            if popup
                .item(i)
                .is_some_and(|item| item.enabled() && item.showing())
            {
                return Some(i);
            }
        }
        None
    }
    pub fn select_next(
        manager: &mut MenuSelectionManager,
        popup: &Rc<JPopupMenu>,
        forward: bool,
    ) -> bool {
        let current = usize::try_from(popup.selection.borrow().selected_index()).ok();
        let Some(i) = Self::next_enabled(popup, current, forward) else {
            return false;
        };
        let mut path = manager.selected_path();
        let element: Element = popup.clone();
        if let Some(index) = path.iter().position(|p| Rc::ptr_eq(p, &element)) {
            path.truncate(index + 1)
        } else {
            path.push(element)
        }
        path.push(popup.item(i).unwrap());
        popup.selection.borrow_mut().set_selected_index(i as i32);
        manager.set_selected_path(&path);
        true
    }
    pub fn cancel(manager: &mut MenuSelectionManager, popup: &Rc<JPopupMenu>) {
        let mut path = manager.selected_path();
        let element: Element = popup.clone();
        if let Some(i) = path.iter().position(|e| Rc::ptr_eq(e, &element)) {
            path.truncate(if i <= 1 { 0 } else { i });
            popup.cancel();
            manager.set_selected_path(&path)
        }
    }
}
impl ComponentUI<JPopupMenu> for BasicPopupMenuUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JPopupMenu) {
        let d = c.size();
        let r = Rectangle::new(0, 0, d.width, d.height);
        g.fill(self.background, r);
        if c.border_painted() {
            g.stroke(self.border, r, 1., 0)
        }
    }
}
impl PopupMenuUI<JPopupMenu> for BasicPopupMenuUI {
    fn popup(&self, c: &JPopupMenu, p: Point) -> usize {
        (self.create_popup)(c, p)
    }
}

use crate::menu::JMenuBar;
impl Component for JMenuBar {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
pub struct BasicMenuBarUI<'a> {
    pub menu_ui: BasicMenuUI<'a>,
}
impl BasicMenuBarUI<'_> {
    pub fn take_focus(&self, bar: &Rc<JMenuBar>, manager: &mut MenuSelectionManager) {
        if let Some(menu) = bar.menus.first() {
            let path: [Element; 3] = [bar.clone(), menu.clone(), menu.popup.clone()];
            manager.set_selected_path(&path)
        }
    }
    pub fn layout(&self, bar: &JMenuBar) {
        let r = compute_interior_area(&bar.component);
        let rtl = bar.component.right_to_left;
        let mut x = if rtl { r.x + r.width } else { r.x };
        for menu in &bar.menus {
            let w = self.menu_ui.preferred_size(menu).unwrap_or_default().width;
            if rtl {
                x -= w
            }
            menu.item.bounds.set(Rectangle::new(x, r.y, w, r.height));
            if !rtl {
                x += w
            }
        }
    }
}
impl ComponentUI<JMenuBar> for BasicMenuBarUI<'_> {
    fn install_ui(&self, c: &mut JMenuBar) {
        c.component.opaque = true
    }
    fn preferred_size(&self, c: &JMenuBar) -> Option<Dimension> {
        let mut size = Dimension::default();
        for m in &c.menus {
            let s = self.menu_ui.preferred_size(m)?;
            size.width += s.width;
            size.height = size.height.max(s.height)
        }
        Some(include_insets(size, c.component.insets()))
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JMenuBar) {
        for menu in &c.menus {
            let b = menu.bounds();
            let label = &menu.item.button.label;
            let selected = menu.item.button.is_selected();
            let ink = if !menu.enabled() {
                self.menu_ui.0.disabled_foreground
            } else if selected {
                self.menu_ui.0.selection_foreground
            } else {
                label.component.foreground.unwrap_or(0xff000000)
            };
            if selected {
                g.fill(self.menu_ui.0.selection_background, b)
            }
            let layout = layout_compound_label(label, self.menu_ui.0.metrics, b, label.icon);
            if let Some(icon) = label.icon {
                g.image(icon, layout.icon_bounds, None)
            }
            layout.paint_text(
                g,
                self.menu_ui.0.metrics,
                label.displayed_mnemonic_index,
                ink,
                layout.text_bounds,
            )
        }
    }
}
impl MenuBarUI<JMenuBar> for BasicMenuBarUI<'_> {}
pub struct DefaultMenuLayout;
impl DefaultMenuLayout {
    pub fn preferred_size(items: &[Dimension], insets: Insets) -> Dimension {
        if items.is_empty() {
            return Dimension::default();
        }
        include_insets(
            Dimension::new(
                items.iter().map(|d| d.width).max().unwrap_or(0),
                items.iter().map(|d| d.height).sum(),
            ),
            insets,
        )
    }
    pub fn layout(area: Rectangle, items: &[Dimension]) -> Vec<Rectangle> {
        let mut y = area.y;
        items
            .iter()
            .map(|d| {
                let r = Rectangle::new(area.x, y, area.width, d.height);
                y += d.height;
                r
            })
            .collect()
    }
}
pub type BasicCheckBoxMenuItemUI<'a> = BasicMenuItemUI<'a>;
pub type BasicRadioButtonMenuItemUI<'a> = BasicMenuItemUI<'a>;
pub type BasicPopupMenuSeparatorUI = BasicSeparatorUI;
pub struct BasicToolBarSeparatorUI {
    pub separator_size: Dimension,
}
impl ComponentUI<JSeparator> for BasicToolBarSeparatorUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JSeparator) {
        if let Some(bg) = c.opaque_background() {
            let s = c.size();
            g.fill(bg, Rectangle::new(0, 0, s.width, s.height))
        }
    }
    fn preferred_size(&self, c: &JSeparator) -> Option<Dimension> {
        let size = self.separator_size;
        Some(if c.orientation == Orientation::Vertical {
            Dimension::new(size.height, size.width)
        } else {
            size
        })
    }
}
impl SeparatorUI<JSeparator> for BasicToolBarSeparatorUI {}

#[derive(Default)]
pub struct MenuNavigation {
    pub hide_menu_tree: bool,
    pub preserve_top_level: bool,
    pub disabled_navigable: bool,
}
impl MenuNavigation {
    fn next(&self, parent: &Element, current: Option<&Element>, forward: bool) -> Option<Element> {
        let items = parent.sub_elements();
        let n = items.len();
        let start = current.and_then(|item| items.iter().position(|e| Rc::ptr_eq(item, e)));
        (0..n)
            .map(|offset| {
                if forward {
                    (start.map_or(0, |i| i + 1) + offset) % n
                } else {
                    (start.unwrap_or(n) + n - 1 - offset) % n
                }
            })
            .map(|i| items[i].clone())
            .find(|e| e.showing() && (e.enabled() || self.disabled_navigable))
    }
    pub fn perform_action(
        &self,
        manager: &mut MenuSelectionManager,
        name: &str,
        when: i64,
        modifiers: i32,
    ) -> bool {
        let mut path = manager.selected_path();
        let Some(last) = path.last().cloned() else {
            return false;
        };
        let n = path.len();
        let popup_index = path.iter().rposition(|e| e.popup().is_some());
        let top = path[0].menu_bar();
        match name {
            "return" => {
                if !last.enabled() {
                    return false;
                }
                if let Some(popup) = last.submenu() {
                    path.push(popup)
                } else if let Some(item) = last.menu_item() {
                    manager.clear_selected_path();
                    item.button.do_click(when, modifiers);
                    return true;
                } else {
                    return false;
                }
            }
            "cancel" => {
                if let Some(popup) = popup_index.and_then(|i| path[i].popup()) {
                    popup.cancel()
                }
                let remove = if let Some(popup) = last.popup()
                    && n > 2
                {
                    if path[n - 2].enabled() && popup.item_count() > 0 {
                        1
                    } else {
                        3
                    }
                } else {
                    2
                };
                let keep = n.saturating_sub(remove);
                path.truncate(
                    if self.hide_menu_tree || (keep <= 2 && !self.preserve_top_level) {
                        0
                    } else {
                        keep
                    },
                );
            }
            "selectNext" | "selectPrevious" => {
                let forward = name == "selectNext";
                if n == 2 && top.is_some() {
                    let Some(popup) = last.submenu() else {
                        return false;
                    };
                    path.push(popup);
                    if let Some(item) = self.next(&path[2], None, true) {
                        path.push(item)
                    }
                } else {
                    let Some(i) = popup_index else { return false };
                    let Some(next) = self.next(&path[i], path.get(i + 1), forward) else {
                        return false;
                    };
                    path.truncate(i + 1);
                    path.push(next)
                }
            }
            "selectChild" | "selectParent" => {
                let child = name == "selectChild";
                if child
                    && (n > 2 || top.is_none())
                    && last.enabled()
                    && let Some(popup) = last.submenu()
                {
                    path.push(popup);
                    if let Some(next) = self.next(&path[n], None, true) {
                        path.push(next)
                    }
                } else if !child
                    && let Some(i) = popup_index
                    && i > 0
                    && (top.is_none() || i > 2)
                {
                    path.truncate(i)
                } else if let Some(bar) = top {
                    let forward = child != bar.component.right_to_left;
                    let Some(next) = self.next(&path[0], path.get(1), forward) else {
                        return false;
                    };
                    path.truncate(1);
                    path.push(next.clone());
                    if n > 2
                        && let Some(popup) = next.submenu()
                    {
                        path.push(popup)
                    }
                } else {
                    return false;
                }
            }
            _ => return false,
        }
        manager.set_selected_path(&path);
        true
    }
}

/// A submenu opens on KEY_TYPED. For a leaf, suppress the typed event
/// following KEY_PRESSED even when the activation has closed the popup.
#[derive(Default)]
pub struct MenuKeyListener {
    pending: Option<(Element, Element)>,
    consume_typed: bool,
}
impl MenuKeyListener {
    pub fn pressed(
        &mut self,
        manager: &mut MenuSelectionManager,
        ch: char,
        when: i64,
        modifiers: i32,
    ) -> bool {
        self.pending = None;
        self.consume_typed = false;
        if !ch.is_alphanumeric() {
            return false;
        }
        let mut path = manager.selected_path();
        let Some(i) = path.iter().rposition(|e| e.popup().is_some()) else {
            return false;
        };
        path.truncate(i + 1);
        let popup = &path[i];
        let mut matches = Vec::new();
        let mut next = 0;
        for e in popup.sub_elements() {
            let Some(item) = e.menu_item() else { continue };
            let code = item.button.model.borrow().state().mnemonic;
            if e.enabled()
                && e.showing()
                && char::from_u32(code as u32)
                    .is_some_and(|key| key.to_lowercase().eq(ch.to_lowercase()))
            {
                matches.push(e.clone())
            }
            if item.is_armed() || item.button.is_selected() {
                next = matches.len()
            }
        }
        match matches.as_slice() {
            [] => return false,
            [menu] if menu.submenu().is_some() => {
                self.pending = Some((popup.clone(), menu.clone()))
            }
            [entry] => {
                manager.clear_selected_path();
                self.consume_typed = true;
                entry.menu_item().unwrap().button.do_click(when, modifiers)
            }
            _ => {
                path.push(matches[next % matches.len()].clone());
                manager.set_selected_path(&path)
            }
        }
        true
    }
    pub fn typed(&mut self, manager: &mut MenuSelectionManager) -> bool {
        if std::mem::take(&mut self.consume_typed) {
            return true;
        }
        let Some((parent, menu)) = self.pending.take() else {
            return false;
        };
        let mut path = manager.selected_path();
        let Some(i) = path.iter().rposition(|e| Rc::ptr_eq(e, &parent)) else {
            return false;
        };
        if !menu.enabled() || !parent.sub_elements().iter().any(|e| Rc::ptr_eq(e, &menu)) {
            return false;
        }
        let Some(popup) = menu.submenu() else {
            return false;
        };
        path.truncate(i + 1);
        path.push(menu);
        path.push(popup.clone());
        if let Some(item) =
            BasicPopupMenuUI::next_enabled(&popup, None, true).and_then(|i| popup.item(i))
        {
            path.push(item)
        }
        manager.set_selected_path(&path);
        true
    }
}

/// Actions taken by BasicMenuItemUI's drag listener. Coordinates are
/// relative to the menu item and exclude its bottom and right edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragAction {
    Ignore,
    SelectPath,
    ClearPath,
    Click,
}
impl DragAction {
    pub fn for_event(id: i32, enabled: bool, x: i32, y: i32, width: i32, height: i32) -> Self {
        match id {
            504 | 506 => Self::SelectPath,
            502 if enabled => {
                if (0..width).contains(&x) && (0..height).contains(&y) {
                    Self::Click
                } else {
                    Self::ClearPath
                }
            }
            _ => Self::Ignore,
        }
    }
}
#[test]
fn release_must_hit_an_enabled_item() {
    use DragAction::*;
    for (x, y, action) in [
        (0, 0, Click),
        (19, 9, Click),
        (20, 9, ClearPath),
        (0, 10, ClearPath),
        (-1, 0, ClearPath),
    ] {
        assert_eq!(DragAction::for_event(502, true, x, y, 20, 10), action);
        assert_eq!(DragAction::for_event(502, false, x, y, 20, 10), Ignore);
    }
    assert_eq!(DragAction::for_event(504, true, 0, 0, 0, 0), SelectPath);
    assert_eq!(DragAction::for_event(505, true, 0, 0, 0, 0), Ignore);
}
