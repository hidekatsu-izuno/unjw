mod desktop;
pub use desktop::*;
mod files;
pub use files::*;
mod containers;
pub use containers::*;
mod choice;
pub use choice::*;
mod borders;
pub use borders::*;
mod buttons;
pub use buttons::*;
mod range;
pub use range::*;
mod icons;
pub use icons::*;
mod theme;
use crate::defaults::{UIDefaults, Value};
pub use theme::*;
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MetalTheme {
    pub name: &'static str,
    pub primary: [u32; 3],
    pub secondary: [u32; 3],
    pub black: u32,
    pub white: u32,
}
impl MetalTheme {
    pub const fn steel() -> Self {
        Self {
            name: "Steel",
            primary: [0xff666699, 0xff9999cc, 0xffccccff],
            secondary: [0xff666666, 0xff999999, 0xffcccccc],
            black: 0xff000000,
            white: 0xffffffff,
        }
    }
    pub const fn ocean() -> Self {
        Self {
            name: "Ocean",
            primary: [0xff6382bf, 0xffa3b8cc, 0xffb8cfe5],
            secondary: [0xff7a8a99, 0xffb8cfe5, 0xffeeeeee],
            black: 0xff333333,
            white: 0xffffffff,
        }
    }
    pub fn defaults(self) -> UIDefaults {
        let mut d = UIDefaults::default();
        let [p1, p2, p3] = self.primary;
        let [s1, s2, s3] = self.secondary;
        for (key, value) in [
            ("control", s3),
            ("controlShadow", s2),
            ("controlDkShadow", s1),
            ("controlHighlight", self.white),
            ("controlText", self.black),
            ("text", self.white),
            ("textText", self.black),
            ("textHighlight", p3),
            ("textHighlightText", self.black),
            ("textInactiveText", s2),
            ("activeCaption", p3),
            ("inactiveCaption", s3),
            ("window", self.white),
            ("windowText", self.black),
            ("desktop", p2),
            ("menu", s3),
            ("menuText", self.black),
            ("Button.background", s3),
            ("Button.foreground", self.black),
            ("Button.focus", p2),
            ("Button.select", p3),
            ("Label.foreground", self.black),
            ("Label.background", s3),
            ("Separator.foreground", p1),
            ("MenuItem.selectionBackground", p2),
        ] {
            d.put(key, Some(Value::Color(value)));
        }
        d
    }
}
pub const DEFAULT_METAL_THEME: MetalTheme = MetalTheme::steel();
pub const OCEAN_THEME: MetalTheme = MetalTheme::ocean();

use super::{
    ButtonUI, Component, ComponentUI, LabelUI, SeparatorUI,
    basic::{BasicLabelUI, BasicSeparatorUI},
    nimbus::derive_argb,
};
use crate::{
    ButtonState, Rectangle as Rect,
    border::Graphics,
    controls::{AbstractButton, JLabel, JSeparator},
    panes::Dimension,
    utilities::{FontMetrics, compute_interior_area, layout_compound_label},
};
pub const HIGH_CONTRAST_THEME: MetalTheme = MetalTheme {
    name: "Contrast",
    primary: [0xff000000, 0xffcccccc, 0xffffffff],
    secondary: [0xff666666, 0xffcccccc, 0xffffffff],
    black: 0xff000000,
    white: 0xffffffff,
};
pub struct MetalUtils;
impl MetalUtils {
    pub fn draw_flush_3d_border(g: &mut dyn Graphics, t: MetalTheme, r: Rect) {
        let (x, y, w, h) = (r.x, r.y, r.width, r.height);
        g.stroke(t.secondary[0], Rect::new(x, y, w - 1, h - 1), 1., 0);
        g.stroke(t.white, Rect::new(x + 1, y + 1, w - 1, h - 1), 1., 0);
        g.line(t.secondary[2], x, y + h - 1, x + 1, y + h - 2);
        g.line(t.secondary[2], x + w - 1, y, x + w - 2, y + 1)
    }
    pub fn draw_pressed_3d_border(g: &mut dyn Graphics, t: MetalTheme, r: Rect) {
        Self::draw_flush_3d_border(g, t, r);
        g.line(
            t.secondary[1],
            r.x + 1,
            r.y + 1,
            r.x + 1,
            r.y + r.height - 2,
        );
        g.line(t.secondary[1], r.x + 1, r.y + 1, r.x + r.width - 2, r.y + 1)
    }
    pub fn draw_focus_rect(g: &mut dyn Graphics, color: u32, label: Rect, size: Dimension) {
        let x = (label.x - 1).max(0);
        let y = (label.y - 1).max(0);
        let u = (size.width - 1).min(label.x + label.width);
        let v = (size.height - 1).min(label.y + label.height);
        if u >= x && v >= y {
            g.stroke(color, Rect::new(x, y, u - x + 1, v - y + 1), 1., 0)
        }
    }
    pub fn draw_gradient(
        g: &mut dyn Graphics,
        r: Rect,
        vertical: bool,
        ratios: [f32; 2],
        [a, b, c]: [u32; 3],
    ) {
        let n = if vertical { r.height } else { r.width };
        let [first, second] = ratios.map(|v| (v * n as f32) as i32);
        let last = first * 2 + second;
        for i in 0..n {
            let color = if i < first {
                derive_argb(a, b, i as f32 / first as f32)
            } else if i < first + second {
                b
            } else if i < last {
                derive_argb(b, a, (i - first - second) as f32 / first as f32)
            } else {
                derive_argb(a, c, (i - last) as f32 / (n - last) as f32)
            };
            let line = if vertical {
                Rect::new(r.x, r.y + i, r.width, 1)
            } else {
                Rect::new(r.x + i, r.y, 1, r.height)
            };
            g.fill(color, line)
        }
    }
}
pub struct MetalCheckBoxIcon {
    pub theme: MetalTheme,
}
impl MetalCheckBoxIcon {
    pub const SIZE: i32 = 13;
    pub fn paint_icon(&self, g: &mut dyn Graphics, state: ButtonState, flat: bool, x: i32, y: i32) {
        let t = self.theme;
        let r = Rect::new(x, y, 13, 13);
        if !state.enabled {
            g.stroke(t.secondary[1], r, 1., 0)
        } else {
            if flat {
                g.stroke(t.secondary[0], Rect::new(x + 1, y, 13, 13), 1., 0)
            }
            if state.armed && state.pressed {
                if flat {
                    g.fill(t.secondary[1], Rect::new(x + 2, y + 1, 11, 11))
                } else {
                    g.fill(t.secondary[1], Rect::new(x, y, 12, 12));
                    MetalUtils::draw_pressed_3d_border(g, t, r)
                }
            } else if !flat {
                MetalUtils::draw_flush_3d_border(g, t, r)
            }
        }
        if state.selected {
            let x = x + i32::from(flat);
            let color = if state.enabled {
                t.black
            } else {
                t.secondary[1]
            };
            g.fill(color, Rect::new(x + 3, y + 5, 2, 5));
            g.line(color, x + 9, y + 3, x + 5, y + 7);
            g.line(color, x + 9, y + 4, x + 5, y + 8)
        }
    }
}
pub struct MetalComboBoxIcon {
    pub theme: MetalTheme,
}
impl MetalComboBoxIcon {
    pub fn paint_icon(&self, g: &mut dyn Graphics, enabled: bool, x: i32, y: i32) {
        let color = if enabled {
            self.theme.black
        } else {
            self.theme.secondary[1]
        };
        for i in 0..5 {
            g.fill(color, Rect::new(x + i, y + i, 10 - i * 2, 1))
        }
    }
}
pub struct MetalLabelUI<'a> {
    pub theme: MetalTheme,
    pub metrics: &'a dyn FontMetrics,
}
impl MetalLabelUI<'_> {
    fn draw(&self, g: &mut dyn Graphics, label: &JLabel, enabled: bool) -> Rect {
        let icon = if enabled {
            label.icon
        } else {
            label.disabled_icon.or(label.icon)
        };
        self.draw_icon(g, label, enabled, icon)
    }
    fn draw_icon(
        &self,
        g: &mut dyn Graphics,
        label: &JLabel,
        enabled: bool,
        icon: Option<usize>,
    ) -> Rect {
        let layout = layout_compound_label(
            label,
            self.metrics,
            compute_interior_area(&label.component),
            icon,
        );
        let r = layout.icon_bounds;
        if let Some(id) = icon {
            g.tile(id, r, (r.x, r.y))
        }
        let color = if enabled {
            label.component.foreground.unwrap_or(self.theme.black)
        } else {
            self.theme.secondary[1]
        };
        if !layout.text.is_empty() {
            layout.paint_text(
                g,
                self.metrics,
                label.displayed_mnemonic_index,
                color,
                layout.text_bounds,
            )
        }
        match (icon.is_some(), layout.text.is_empty()) {
            (true, true) => r,
            (true, false) => r.union(layout.text_bounds),
            (false, false) => layout.text_bounds,
            _ => Rect::default(),
        }
    }
}
impl ComponentUI<JLabel> for MetalLabelUI<'_> {
    fn install_ui(&self, c: &mut JLabel) {
        c.component.set_inherits_popup_menu(true);
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JLabel) {
        self.draw(g, c, !c.component.disabled);
    }
    fn minimum_size(&self, c: &JLabel) -> Option<Dimension> {
        Some(crate::plaf::basic::BasicHTML::size_limit(
            c,
            self.metrics,
            self.preferred_size(c)?,
            false,
        ))
    }
    fn maximum_size(&self, c: &JLabel) -> Option<Dimension> {
        Some(crate::plaf::basic::BasicHTML::size_limit(
            c,
            self.metrics,
            self.preferred_size(c)?,
            true,
        ))
    }
    fn preferred_size(&self, c: &JLabel) -> Option<Dimension> {
        BasicLabelUI {
            metrics: self.metrics,
        }
        .preferred_size(c)
    }
    fn baseline(&self, c: &JLabel, size: Dimension) -> Option<i32> {
        BasicLabelUI {
            metrics: self.metrics,
        }
        .baseline(c, size)
    }
}
impl LabelUI<JLabel> for MetalLabelUI<'_> {}
pub struct MetalButtonUI<'a> {
    pub label: MetalLabelUI<'a>,
    pub focused: bool,
    pub toolbar: bool,
    pub toggle: bool,
}
impl ComponentUI<AbstractButton> for MetalButtonUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &AbstractButton) {
        let state = c.model.borrow().state();
        let t = self.label.theme;
        let size = c.size();
        let bounds = Rect::new(0, 0, size.width, size.height);
        if c.content_area_filled {
            if (state.armed && state.pressed) || (self.toggle && state.selected) {
                g.fill(t.primary[2], bounds)
            } else if t == OCEAN_THEME
                && state.enabled
                && (!self.toolbar || state.rollover)
                && c.label.component.background.is_none()
            {
                MetalUtils::draw_gradient(
                    g,
                    bounds,
                    true,
                    [0.3, 0.],
                    [0xffdde8f3, t.white, t.secondary[1]],
                )
            }
        }
        use crate::controls::ButtonIconStyle;
        let style = if self.toggle {
            ButtonIconStyle::Toggle
        } else {
            ButtonIconStyle::Push
        };
        let focus = self
            .label
            .draw_icon(g, &c.label, state.enabled, c.state_icon(style));
        if self.focused && c.focus_painted {
            MetalUtils::draw_focus_rect(g, t.primary[1], focus, size)
        }
    }
    fn minimum_size(&self, c: &AbstractButton) -> Option<Dimension> {
        self.label.minimum_size(&c.label)
    }
    fn maximum_size(&self, c: &AbstractButton) -> Option<Dimension> {
        self.label.maximum_size(&c.label)
    }
    fn preferred_size(&self, c: &AbstractButton) -> Option<Dimension> {
        self.label.preferred_size(&c.label)
    }
    fn baseline(&self, c: &AbstractButton, size: Dimension) -> Option<i32> {
        self.label.baseline(&c.label, size)
    }
}
impl ButtonUI<AbstractButton> for MetalButtonUI<'_> {}
pub struct MetalSeparatorUI {
    pub theme: MetalTheme,
}
impl MetalSeparatorUI {
    fn base(&self, c: &JSeparator) -> BasicSeparatorUI {
        BasicSeparatorUI {
            shadow: c.component.foreground.unwrap_or(self.theme.primary[0]),
            highlight: c.component.background.unwrap_or(self.theme.white),
        }
    }
}
impl ComponentUI<JSeparator> for MetalSeparatorUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JSeparator) {
        self.base(c).paint(g, c)
    }
    fn preferred_size(&self, c: &JSeparator) -> Option<Dimension> {
        self.base(c).preferred_size(c)
    }
    fn minimum_size(&self, _: &JSeparator) -> Option<Dimension> {
        None
    }
    fn maximum_size(&self, _: &JSeparator) -> Option<Dimension> {
        None
    }
}
impl SeparatorUI<JSeparator> for MetalSeparatorUI {}

pub struct MetalLookAndFeel {
    pub current_theme: MetalTheme,
}
impl Default for MetalLookAndFeel {
    fn default() -> Self {
        Self {
            current_theme: OCEAN_THEME,
        }
    }
}
impl crate::defaults::LookAndFeel for MetalLookAndFeel {
    fn theme(&self) -> crate::Theme {
        crate::Theme::Metal
    }
    fn metal_theme(&self) -> MetalTheme {
        self.current_theme
    }
    fn defaults(&self) -> UIDefaults {
        use super::basic::BasicLookAndFeel;
        let mut d = self.current_theme.defaults();
        BasicLookAndFeel::init_class_defaults(&mut d);
        for name in [
            "Button",
            "CheckBox",
            "ComboBox",
            "DesktopIcon",
            "FileChooser",
            "InternalFrame",
            "Label",
            "MenuBar",
            "PopupMenuSeparator",
            "ProgressBar",
            "RadioButton",
            "ScrollBar",
            "ScrollPane",
            "Separator",
            "Slider",
            "SplitPane",
            "TabbedPane",
            "TextField",
            "ToggleButton",
            "ToolBar",
            "ToolTip",
            "Tree",
            "RootPane",
        ] {
            d.put(
                &format!("{name}UI"),
                Some(Value::Text(format!("javax.swing.plaf.metal.Metal{name}UI"))),
            );
        }
        for (name, value) in [
            ("info", self.current_theme.secondary[2]),
            ("infoText", self.current_theme.black),
            ("controlLtHighlight", self.current_theme.white),
            ("scrollbar", self.current_theme.secondary[2]),
            ("activeCaptionText", self.current_theme.black),
            ("inactiveCaptionText", self.current_theme.secondary[0]),
            ("windowBorder", self.current_theme.secondary[0]),
        ] {
            d.put(name, Some(Value::Color(value)));
        }
        BasicLookAndFeel::init_component_defaults(&mut d);
        crate::internal::install_keys(&mut d, include_str!("../../resources/metal-keys.tsv"));
        d.put(
            "Button.defaultButtonFollowsFocus",
            Some(Value::Boolean(true)),
        );
        self.current_theme.install_component_defaults(&mut d);
        d
    }
}

/// Ocean uses sRGB luminance and preserves the original alpha channel.
pub fn ocean_disabled_pixel(minimum: i32, maximum: i32, pixel: i32) -> i32 {
    let factor = maximum.wrapping_sub(minimum) as f32 / 255.0;
    let channel = |shift: u32| ((pixel >> shift) & 255) as f32;
    let luminance = 0.2125 * channel(16) + 0.7154 * channel(8) + 0.0721 * channel(0);
    let value = (((luminance + 0.5) * factor + minimum as f32) as i32).min(255);
    (pixel & !0xffffff) | (value << 16) | (value << 8) | value
}
