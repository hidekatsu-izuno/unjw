use super::*;
use crate::utilities::SwingConstants as S;

#[derive(Default)]
pub struct BasicButtonListener {
    last_pressed: Option<i64>,
    discard_release: bool,
}
impl BasicButtonListener {
    pub fn mouse_pressed(
        &mut self,
        b: &AbstractButton,
        p: Point,
        left: bool,
        when: i64,
        modifiers: i32,
    ) -> bool {
        if !self.accept_press(b, p, left, when) {
            return false;
        }
        let step = b.transition();
        step.change(|m| m.set_armed(true));
        step.change(|m| m.set_pressed(true, when, modifiers));
        true
    }
    fn accept_press(&mut self, b: &AbstractButton, p: Point, left: bool, when: i64) -> bool {
        let size = b.size();
        if !left || p.x < 0 || p.y < 0 || p.x >= size.width || p.y >= size.height {
            return false;
        }
        if let Some(previous) = self.last_pressed.replace(when) {
            let elapsed = when.wrapping_sub(previous);
            if elapsed > 0 && (elapsed as u64) < b.multi_click_threshold {
                self.discard_release = true;
                return false;
            }
        }
        b.model.borrow().state().enabled
    }
    pub fn mouse_pressed_shared(
        &mut self,
        b: &Rc<std::cell::RefCell<AbstractButton>>,
        p: Point,
        left: bool,
        when: i64,
        modifiers: i32,
        request_focus: impl FnOnce(),
    ) -> bool {
        if !self.accept_press(&b.borrow(), p, left, when) {
            return false;
        }
        AbstractButton::press_shared(b, true, when, modifiers);
        if !b.borrow().label.component.request_focus_disabled {
            request_focus()
        }
        true
    }
    pub fn mouse_released_shared(
        &mut self,
        b: &Rc<std::cell::RefCell<AbstractButton>>,
        left: bool,
        when: i64,
        modifiers: i32,
    ) {
        if left && !std::mem::take(&mut self.discard_release) {
            AbstractButton::press_shared(b, false, when, modifiers)
        }
    }
    pub fn mouse_released(&mut self, b: &AbstractButton, left: bool, when: i64, modifiers: i32) {
        if !left || std::mem::take(&mut self.discard_release) {
            return;
        }
        let step = b.transition();
        step.change(|m| m.set_pressed(false, when, modifiers));
        step.change(|m| m.set_armed(false))
    }
    pub fn mouse_entered(&self, b: &AbstractButton, left: bool) {
        let step = b.transition();
        if b.rollover_enabled && !left {
            step.change(|m| m.set_rollover(true))
        }
        if b.model.borrow().state().pressed {
            step.change(|m| m.set_armed(true))
        }
    }
    pub fn mouse_exited(&self, b: &AbstractButton) {
        let step = b.transition();
        if b.rollover_enabled {
            step.change(|m| m.set_rollover(false))
        }
        step.change(|m| m.set_armed(false))
    }
    pub fn focus_lost(&self, b: &AbstractButton) {
        let step = b.transition();
        step.change(|m| m.set_armed(false));
        step.change(|m| m.set_pressed(false, 0, 0))
    }
}
pub struct BasicArrowButton {
    pub button: JButton,
    pub direction: i32,
    pub shadow: u32,
    pub dark_shadow: u32,
    pub highlight: u32,
}
impl BasicArrowButton {
    pub fn new(
        direction: i32,
        background: u32,
        shadow: u32,
        dark_shadow: u32,
        highlight: u32,
    ) -> Self {
        let mut button = JButton::new(None);
        button.default_capable = false;
        button.button.label.component.background = Some(background);
        Self {
            button,
            direction,
            shadow,
            dark_shadow,
            highlight,
        }
    }
    pub fn paint_triangle(
        &self,
        g: &mut dyn Graphics,
        x: i32,
        y: i32,
        size: i32,
        direction: i32,
        enabled: bool,
    ) {
        if !matches!(direction, S::NORTH | S::SOUTH | S::EAST | S::WEST) {
            return;
        }
        let n = size.max(2);
        let middle = n / 2 - 1;
        let reverse = matches!(direction, S::SOUTH | S::EAST);
        let vertical = matches!(direction, S::NORTH | S::SOUTH);
        let mut line = |color, from, to, at| {
            if vertical {
                g.line(color, x + from, y + at, x + to, y + at)
            } else {
                g.line(color, x + at, y + from, x + at, y + to)
            }
        };
        if reverse && !enabled {
            for i in 0..n {
                line(self.highlight, middle - i + 1, middle + i + 1, n - i)
            }
        }
        for i in 0..n {
            line(
                if enabled {
                    self.dark_shadow
                } else {
                    self.shadow
                },
                middle - i,
                middle + i,
                if reverse { n - 1 - i } else { i },
            )
        }
        if !reverse && !enabled {
            line(self.highlight, middle - n + 2, middle + n, n)
        }
    }
    pub fn paint(&self, g: &mut dyn Graphics) {
        let b = &self.button.button;
        let s = b.size();
        let (w, h) = (s.width, s.height);
        let state = b.model.borrow().state();
        let rect = Rectangle::new(0, 0, w, h);
        self.paint_at(g, rect, state.enabled, state.pressed)
    }
    pub(super) fn paint_at(
        &self,
        g: &mut dyn Graphics,
        rect: Rectangle,
        enabled: bool,
        pressed: bool,
    ) {
        let b = &self.button.button;
        let (w, h) = (rect.width, rect.height);
        if w <= 0 || h <= 0 {
            return;
        }
        let bg = b.label.component.background.unwrap_or(0xffc0c0c0);
        g.fill(bg, rect);
        if let Some(border) = &b.label.component.border {
            border.paint(g, rect)
        } else if pressed {
            g.stroke(self.shadow, rect, 1., 0)
        } else {
            BasicGraphicsUtils::draw_etched_rect(
                g,
                rect,
                [self.highlight, bg, self.dark_shadow, self.shadow],
            )
        }
        if w < 5 || h < 5 {
            return;
        }
        let n = ((w.min(h) - 4) / 3).max(2);
        let offset = i32::from(pressed);
        self.paint_triangle(
            g,
            rect.x + (w - n) / 2 + offset,
            rect.y + (h - n) / 2 + offset,
            n,
            self.direction,
            enabled,
        )
    }
    pub fn preferred_size(&self) -> Dimension {
        Dimension::new(16, 16)
    }
    pub fn minimum_size(&self) -> Dimension {
        Dimension::new(5, 5)
    }
}
pub struct BasicToggleButtonUI<'a> {
    pub metrics: &'a dyn FontMetrics,
    pub default_icon: Option<usize>,
    pub selected_icon: Option<usize>,
    pub pressed_icon: Option<usize>,
    pub rollover_icon: Option<usize>,
    pub disabled_selected_icon: Option<usize>,
}
impl<'a> BasicToggleButtonUI<'a> {
    pub fn new(metrics: &'a dyn FontMetrics) -> Self {
        Self {
            metrics,
            default_icon: None,
            selected_icon: None,
            pressed_icon: None,
            rollover_icon: None,
            disabled_selected_icon: None,
        }
    }
    pub fn icon(&self, c: &AbstractButton) -> Option<usize> {
        let icons = crate::controls::ButtonIcons {
            selected: c.icons.selected.or(self.selected_icon),
            pressed: c.icons.pressed.or(self.pressed_icon),
            rollover: c.icons.rollover.or(self.rollover_icon),
            disabled_selected: c.icons.disabled_selected.or(self.disabled_selected_icon),
            ..c.icons
        };
        icons.resolve(
            c,
            c.label.icon.or(self.default_icon),
            crate::controls::ButtonIconStyle::Toggle,
        )
    }
}
impl ComponentUI<AbstractButton> for BasicToggleButtonUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &AbstractButton) {
        let label = &c.label;
        let l = layout_compound_label(
            label,
            self.metrics,
            compute_interior_area(&label.component),
            label.icon.or(self.default_icon),
        );
        if let Some(icon) = self.icon(c) {
            let r = l.icon_bounds;
            g.tile(icon, r, (r.x, r.y))
        }
        if !l.text.is_empty() {
            let ink = if c.model.borrow().state().enabled {
                label.component.foreground.unwrap_or(0xff000000)
            } else {
                0xff808080
            };
            l.paint_text(
                g,
                self.metrics,
                label.displayed_mnemonic_index,
                ink,
                l.text_bounds,
            )
        }
    }
    fn preferred_size(&self, c: &AbstractButton) -> Option<Dimension> {
        let l = layout_compound_label(
            &c.label,
            self.metrics,
            Rectangle::new(0, 0, 32767, 32767),
            c.label.icon.or(self.default_icon),
        );
        Some(include_insets(
            Dimension::new(l.bounds.width, l.bounds.height),
            c.label.component.insets(),
        ))
    }
}
impl ButtonUI<AbstractButton> for BasicToggleButtonUI<'_> {}
pub type BasicRadioButtonUI<'a> = BasicToggleButtonUI<'a>;
pub type BasicCheckBoxUI<'a> = BasicToggleButtonUI<'a>;

use crate::{border::BorderFactory, graphics::Icon};
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BasicIconFactory {
    EmptyFrame,
    CheckBox,
    RadioButton,
    CheckBoxMenuItem,
    RadioButtonMenuItem,
    MenuItemCheck,
    MenuItemArrow,
    MenuArrow,
}
pub struct BasicIcon {
    pub kind: BasicIconFactory,
    pub selected: bool,
    pub color: u32,
}
impl BasicIconFactory {
    pub fn icon(self, selected: bool, color: u32) -> BasicIcon {
        BasicIcon {
            kind: self,
            selected,
            color,
        }
    }
}
impl Icon for BasicIcon {
    fn icon_width(&self) -> i32 {
        use BasicIconFactory::*;
        match self.kind {
            EmptyFrame => 14,
            CheckBox | RadioButton => 13,
            CheckBoxMenuItem | MenuItemCheck => 9,
            RadioButtonMenuItem => 6,
            MenuArrow | MenuItemArrow => 4,
        }
    }
    fn icon_height(&self) -> i32 {
        use BasicIconFactory::*;
        match self.kind {
            EmptyFrame => 16,
            MenuArrow | MenuItemArrow => 8,
            _ => self.icon_width(),
        }
    }
    fn paint_icon(&self, _: Option<usize>, g: &mut dyn Graphics, x: i32, y: i32) {
        use BasicIconFactory::*;
        match self.kind {
            MenuArrow => {
                for i in 0..4 {
                    g.line(self.color, x + i, y + i, x + i, y + 7 - i)
                }
            }
            CheckBoxMenuItem if self.selected => {
                for (i, dy) in [3, 4, 5, 4, 3, 2, 1].into_iter().enumerate() {
                    g.line(
                        self.color,
                        x + i as i32 + 1,
                        y + dy,
                        x + i as i32 + 1,
                        y + dy + 2,
                    )
                }
            }
            RadioButtonMenuItem if self.selected => {
                for (i, inset) in [2, 1, 0, 0, 1, 2].into_iter().enumerate() {
                    g.line(
                        self.color,
                        x + 1 + inset,
                        y + i as i32 + 1,
                        x + 6 - inset,
                        y + i as i32 + 1,
                    )
                }
            }
            _ => {}
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BasicBorderKind {
    Button,
    Toggle,
    Radio,
    MenuBar,
    Field,
    SplitPane,
    Progress,
    InternalFrame,
}
pub struct BasicBorders {
    pub kind: BasicBorderKind,
    pub colors: [u32; 4],
    pub pressed: bool,
    pub default_button: bool,
    pub margin: Insets,
}
impl BasicBorders {
    pub fn new(kind: BasicBorderKind, colors: [u32; 4]) -> Self {
        Self {
            kind,
            colors,
            pressed: false,
            default_button: false,
            margin: Insets::default(),
        }
    }
}
impl Border for BasicBorders {
    fn insets(&self) -> Insets {
        use BasicBorderKind::*;
        let b = match self.kind {
            Button => Insets {
                top: 2,
                left: 3,
                bottom: 3,
                right: 3,
            },
            MenuBar => Insets {
                bottom: 2,
                ..Default::default()
            },
            SplitPane => Insets::uniform(1),
            InternalFrame => Insets::uniform(3),
            _ => Insets::uniform(2),
        };
        let m = self.margin;
        Insets {
            left: b.left + m.left,
            right: b.right + m.right,
            top: b.top + m.top,
            bottom: b.bottom + m.bottom,
        }
    }
    fn paint(&self, g: &mut dyn Graphics, mut r: Rectangle) {
        use BasicBorderKind::*;
        let [shadow, dark, highlight, light] = self.colors;
        match self.kind {
            MenuBar => {
                let y = r.y + r.height - 2;
                g.line(shadow, r.x, y, r.x + r.width - 1, y);
                g.line(light, r.x, y + 1, r.x + r.width - 1, y + 1)
            }
            Field => BasicGraphicsUtils::draw_etched_rect(g, r, self.colors),
            Progress => g.stroke(0xff00ff00, r, 2., 0),
            SplitPane => g.stroke(shadow, r, 1., 0),
            _ => {
                if self.default_button || self.kind == InternalFrame {
                    g.stroke(dark, r, 1., 0);
                    r = r.inset(1, 1, 1, 1)
                }
                BorderFactory::bevel(!self.pressed, [light, highlight], [dark, shadow]).paint(g, r)
            }
        }
    }
}

impl BasicButtonListener {
    pub fn install_keyboard_actions(
        &self,
        b: &mut AbstractButton,
        kind: ButtonKind,
        defaults: &mut crate::defaults::UIManager,
        window: usize,
        id: usize,
        keyboard: &mut crate::managers::KeyboardManager,
    ) {
        use crate::{
            action::{InputMap, KeyStroke},
            bindings::Condition::*,
        };
        let map = match kind {
            ButtonKind::Push => "Button.focusInputMap",
            ButtonKind::Toggle => "ToggleButton.focusInputMap",
            ButtonKind::Radio => "RadioButton.focusInputMap",
            ButtonKind::Check => "CheckBox.focusInputMap",
        };
        let key = b.model.borrow().state().mnemonic;
        let c = &mut b.label.component;
        defaults.install_input_map(c, Focused, map);
        let mut input = InputMap::default();
        if key != 0 {
            for mask in [8, 8 | 8192] {
                input.put(KeyStroke::pressed(key, mask, false), Some("pressed".into()));
                input.put(KeyStroke::pressed(key, mask, true), Some("released".into()));
            }
            input.put(KeyStroke::pressed(key, 0, true), Some("released".into()));
        }
        c.input_map(InFocusedWindow).set_ui_parent(input);
        keyboard.update_window_bindings(window, id, Some(c))
    }
    pub fn perform_action(
        &self,
        b: &Rc<std::cell::RefCell<AbstractButton>>,
        name: &str,
        when: i64,
        modifiers: i32,
        request_focus: impl FnOnce(),
    ) -> bool {
        if !b.borrow().model.borrow().state().enabled {
            return false;
        }
        let press = match name {
            "pressed" => true,
            "released" => false,
            _ => return false,
        };
        AbstractButton::press_shared(b, press, when, modifiers);
        if press {
            request_focus()
        }
        true
    }
}
