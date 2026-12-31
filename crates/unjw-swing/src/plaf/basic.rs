//! Basic look and feel painting through public graphics operations.
mod desktop;
pub use desktop::*;
mod dialogs;
pub use dialogs::*;
mod support;
pub use support::*;
mod buttons;
pub use buttons::*;
mod look;
pub use look::*;
mod containers;
pub use containers::*;
mod text;
pub use text::*;
mod menu;
pub use menu::*;
mod file_panel;
pub use file_panel::*;
mod files;
pub use files::*;
mod panes;
pub use panes::*;
mod data;
pub use data::*;
mod selection;
pub use selection::*;
mod choice;
pub use choice::*;
mod range;
use super::*;
use crate::{controls::*, utilities::*};
pub use range::*;
impl Component for JComponent {
    fn size(&self) -> Dimension {
        Dimension::new(self.bounds.width, self.bounds.height)
    }
    fn opaque_background(&self) -> Option<u32> {
        self.background.filter(|_| self.opaque)
    }
    fn accessible_children(&self) -> &[usize] {
        &self.children
    }
}
macro_rules! component{
 ($($ty:ty => $($field:ident).+),*)=>{$(
 impl Component for $ty{
 fn size(&self)->Dimension{self.$($field).+.size()}
 fn opaque_background(&self)->Option<u32>{self.$($field).+.opaque_background()}
 fn accessible_children(&self)->&[usize]{self.$($field).+.accessible_children()}
 }
 )*}
}
component!(JLabel=>component,AbstractButton=>label.component,JProgressBar=>component,JSeparator=>component,JPanel=>component,JToolTip=>component,JToolBar=>component,JSlider=>component,JScrollBar=>component);
pub struct BasicGraphicsUtils;
impl BasicGraphicsUtils {
    pub fn draw_dashed_rect(g: &mut dyn Graphics, color: u32, r: Rectangle) {
        for i in (0..r.width).step_by(2) {
            for y in [r.y, r.y + r.height - 1] {
                g.fill(color, Rectangle::new(r.x + i, y, 1, 1))
            }
        }
        for i in (0..r.height).step_by(2) {
            for x in [r.x, r.x + r.width - 1] {
                g.fill(color, Rectangle::new(x, r.y + i, 1, 1))
            }
        }
    }
    pub fn draw_etched_rect(
        g: &mut dyn Graphics,
        r: Rectangle,
        [shadow, dark, highlight, light]: [u32; 4],
    ) {
        let (x, y) = (r.x, r.y);
        let (u, v) = (x + r.width - 1, y + r.height - 1);
        g.line(shadow, x, y, u, y);
        g.line(shadow, x, y + 1, x, v - 1);
        g.line(dark, x + 1, y + 1, u - 2, y + 1);
        g.line(dark, x + 1, y + 2, x + 1, v - 2);
        g.line(light, u, y, u, v);
        g.line(light, x, v, u, v);
        g.line(highlight, u - 1, y + 1, u - 1, v - 2);
        g.line(highlight, x + 1, v - 1, u - 1, v - 1)
    }
    pub fn draw_string_underline_char_at(
        g: &mut dyn Graphics,
        m: &dyn FontMetrics,
        text: &str,
        index: Option<usize>,
        color: u32,
        r: Rectangle,
    ) {
        g.label(text, color, r);
        let Some(mut i) = index else { return };
        for (offset, ch) in text.char_indices() {
            if i < ch.len_utf16() {
                let x = r.x + m.width(&text[..offset]);
                let w = m.width(&text[offset..offset + ch.len_utf8()]);
                g.fill(color, Rectangle::new(x, r.y + m.ascent() + 1, w, 1));
                return;
            }
            i -= ch.len_utf16()
        }
    }
}
fn include_insets(mut d: Dimension, i: Insets) -> Dimension {
    d.width += i.left + i.right;
    d.height += i.top + i.bottom;
    d
}
pub struct BasicLabelUI<'a> {
    pub metrics: &'a dyn FontMetrics,
}
impl BasicLabelUI<'_> {
    fn paint_label(&self, g: &mut dyn Graphics, c: &JLabel, disabled: bool, shift: i32) {
        let mut view = compute_interior_area(&c.component);
        view.x += shift;
        view.y += shift;
        self.paint_in(g, c, disabled, view)
    }
    fn paint_in(&self, g: &mut dyn Graphics, c: &JLabel, disabled: bool, view: Rectangle) {
        let icon = if disabled {
            c.disabled_icon.or(c.icon)
        } else {
            c.icon
        };
        self.draw_with_icon(g, c, disabled, view, icon, icon)
    }
    fn draw_with_icon(
        &self,
        g: &mut dyn Graphics,
        c: &JLabel,
        disabled: bool,
        view: Rectangle,
        normal: Option<usize>,
        icon: Option<usize>,
    ) {
        let layout = layout_compound_label(c, self.metrics, view, normal);
        let r = layout.icon_bounds;
        if let Some(id) = icon {
            g.tile(id, r, (r.x, r.y))
        }
        if layout.text.is_empty() {
            return;
        }
        let mut t = layout.text_bounds;
        let mut draw =
            |color, r| layout.paint_text(g, self.metrics, c.displayed_mnemonic_index, color, r);
        if disabled {
            t.x += 1;
            t.y += 1;
            draw(0xffffffff, t);
            t.x -= 1;
            t.y -= 1;
            draw(0xff808080, t)
        } else {
            draw(c.component.foreground.unwrap_or(0xff000000), t)
        }
    }
}
impl ComponentUI<JLabel> for BasicLabelUI<'_> {
    fn install_ui(&self, c: &mut JLabel) {
        c.component.set_inherits_popup_menu(true);
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JLabel) {
        self.paint_label(g, c, c.component.disabled, 0)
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
        let r = layout_compound_label(c, self.metrics, Rectangle::new(0, 0, 32767, 32767), c.icon)
            .bounds;
        Some(include_insets(
            Dimension::new(r.width, r.height),
            c.component.insets(),
        ))
    }
    fn baseline(&self, c: &JLabel, size: Dimension) -> Option<i32> {
        let view = c
            .component
            .insets()
            .interior(Rectangle::new(0, 0, size.width, size.height));
        let l = layout_compound_label(c, self.metrics, view, c.icon);
        l.baseline(self.metrics)
    }
}
impl LabelUI<JLabel> for BasicLabelUI<'_> {}
pub struct BasicButtonUI<'a> {
    pub label: BasicLabelUI<'a>,
    pub text_shift_offset: i32,
}
impl ComponentUI<AbstractButton> for BasicButtonUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &AbstractButton) {
        let state = c.model.borrow().state();
        let shift = if state.pressed && state.armed && c.icons.pressed.is_none() {
            self.text_shift_offset
        } else {
            0
        };
        let mut view = compute_interior_area(&c.label.component);
        view.x += shift;
        view.y += shift;
        self.label.draw_with_icon(
            g,
            &c.label,
            !state.enabled,
            view,
            c.label.icon,
            c.state_icon(crate::controls::ButtonIconStyle::Push),
        )
    }
    fn minimum_size(&self, c: &AbstractButton) -> Option<Dimension> {
        self.label.minimum_size(&c.label)
    }
    fn maximum_size(&self, c: &AbstractButton) -> Option<Dimension> {
        self.label.maximum_size(&c.label)
    }
    fn preferred_size(&self, c: &AbstractButton) -> Option<Dimension> {
        if !c.accessible_children().is_empty() {
            return None;
        }
        self.label.preferred_size(&c.label)
    }
    fn baseline(&self, c: &AbstractButton, size: Dimension) -> Option<i32> {
        self.label.baseline(&c.label, size)
    }
}
impl ButtonUI<AbstractButton> for BasicButtonUI<'_> {}
pub struct BasicSeparatorUI {
    pub shadow: u32,
    pub highlight: u32,
}
impl ComponentUI<JSeparator> for BasicSeparatorUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JSeparator) {
        let size = c.size();
        for (offset, color) in [(0, self.shadow), (1, self.highlight)] {
            if c.orientation == Orientation::Vertical {
                g.line(color, offset, 0, offset, size.height)
            } else {
                g.line(color, 0, offset, size.width, offset)
            }
        }
    }
    fn preferred_size(&self, c: &JSeparator) -> Option<Dimension> {
        Some(if c.orientation == Orientation::Vertical {
            Dimension::new(2, 0)
        } else {
            Dimension::new(0, 2)
        })
    }
    fn minimum_size(&self, _: &JSeparator) -> Option<Dimension> {
        None
    }
    fn maximum_size(&self, _: &JSeparator) -> Option<Dimension> {
        None
    }
}
impl SeparatorUI<JSeparator> for BasicSeparatorUI {}
pub struct BasicProgressBarUI {
    pub frame: usize,
    pub frames: usize,
    pub cell_length: i32,
    pub cell_spacing: i32,
    pub selection_foreground: u32,
    pub selection_background: u32,
}
impl Default for BasicProgressBarUI {
    fn default() -> Self {
        Self {
            frame: 0,
            frames: 60,
            cell_length: 1,
            cell_spacing: 0,
            selection_foreground: 0xffffffff,
            selection_background: 0xff000000,
        }
    }
}
impl BasicProgressBarUI {
    pub fn tick(&mut self) {
        self.frame = (self.frame + 1) % self.frames.max(1)
    }
    pub fn filled_area(&self, c: &JProgressBar) -> Rectangle {
        let mut r = compute_interior_area(&c.component);
        let vertical = c.orientation == Orientation::Vertical;
        let length = if vertical { r.height } else { r.width };
        let (mut start, amount) = if c.indeterminate {
            let half = (self.frames / 2).max(1);
            let f = self.frame % (2 * half);
            let box_len = (length as f64 / 6.).round() as i32;
            (
                ((length - box_len) as f64 * f.min(2 * half - f) as f64 / half as f64).round()
                    as i32,
                box_len,
            )
        } else {
            (0, (c.percent_complete() * f64::from(length)).round() as i32)
        };
        if !c.indeterminate && (vertical || c.component.right_to_left) {
            start = length - start - amount
        }
        if vertical {
            r.y += start;
            r.height = amount
        } else {
            r.x += start;
            r.width = amount
        }
        r
    }
}
impl ComponentUI<JProgressBar> for BasicProgressBarUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JProgressBar) {
        let r = self.filled_area(c);
        let color = c.component.foreground.unwrap_or(0xff000080);
        if c.indeterminate || c.string_painted || self.cell_spacing <= 0 {
            g.fill(color, r)
        } else {
            let v = c.orientation == Orientation::Vertical;
            let len = if v { r.height } else { r.width };
            let cell = self.cell_length.max(1);
            for i in (0..len).step_by((cell + self.cell_spacing) as usize) {
                let n = cell.min(len - i);
                let d = if v || c.component.right_to_left {
                    len - i - n
                } else {
                    i
                };
                g.fill(
                    color,
                    if v {
                        Rectangle::new(r.x, r.y + d, r.width, n)
                    } else {
                        Rectangle::new(r.x + d, r.y, n, r.height)
                    },
                )
            }
        }
        if c.string_painted {
            let text = c.string();
            let full = compute_interior_area(&c.component);
            g.label(&text, self.selection_foreground, full);
            g.exclude(r);
            g.label(&text, self.selection_background, full);
            g.restore_clip();
        }
    }
    fn preferred_size(&self, c: &JProgressBar) -> Option<Dimension> {
        Some(include_insets(
            if c.orientation == Orientation::Horizontal {
                Dimension::new(146, 12)
            } else {
                Dimension::new(12, 146)
            },
            c.component.insets(),
        ))
    }
}
impl ProgressBarUI<JProgressBar> for BasicProgressBarUI {}

/// The rectangles returned by layoutCL include positions even for empty
/// text or a missing icon. Applications may override that method.
pub fn label_preferred_size(icon: Rectangle, text: Rectangle, padding: Dimension) -> Dimension {
    let extent = |a: i32, da: i32, b: i32, db: i32| {
        a.wrapping_add(da)
            .max(b.wrapping_add(db))
            .wrapping_sub(a.min(b))
    };
    Dimension::new(
        extent(icon.x, icon.width, text.x, text.width).wrapping_add(padding.width),
        extent(icon.y, icon.height, text.y, text.height).wrapping_add(padding.height),
    )
}

pub trait LabelPainter {
    type Error;
    fn paint_icon(&mut self, x: i32, y: i32) -> Result<(), Self::Error>;
    fn ascent(&mut self) -> Result<i32, Self::Error>;
    fn enabled(&mut self) -> Result<bool, Self::Error>;
    fn paint_text(&mut self, enabled: bool, x: i32, y: i32) -> Result<(), Self::Error>;
    fn paint(
        &mut self,
        icon: Option<Rectangle>,
        text: Option<Rectangle>,
    ) -> Result<(), Self::Error> {
        if let Some(icon) = icon {
            self.paint_icon(icon.x, icon.y)?;
        }
        if let Some(text) = text {
            let y = text.y.wrapping_add(self.ascent()?);
            let enabled = self.enabled()?;
            self.paint_text(enabled, text.x, y)?;
        }
        Ok(())
    }
}

/// AWT exposes advances in UTF-16 code units.
pub trait UnderlinedText {
    type Error;
    fn draw(&mut self, x: i32, y: i32) -> Result<(), Self::Error>;
    fn prefix_width(&mut self, units: i32) -> Result<i32, Self::Error>;
    fn char_width(&mut self, index: i32) -> Result<i32, Self::Error>;
    fn underline(&mut self, x: i32, y: i32, width: i32) -> Result<(), Self::Error>;
    fn draw_with_mnemonic(
        &mut self,
        x: i32,
        y: i32,
        index: i32,
        length: i32,
    ) -> Result<(), Self::Error> {
        self.draw(x, y)?;
        if index >= 0 && index < length {
            let left = x.wrapping_add(self.prefix_width(index)?);
            let width = self.char_width(index)?;
            self.underline(left, y.wrapping_add(1), width)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod label_tests {
    use super::{Dimension, LabelPainter, Rectangle, UnderlinedText, label_preferred_size};
    #[derive(Default)]
    struct Trace(Vec<(&'static str, i32, i32, i32)>);
    impl LabelPainter for Trace {
        type Error = ();
        fn paint_icon(&mut self, x: i32, y: i32) -> Result<(), ()> {
            self.0.push(("icon", x, y, 0));
            Ok(())
        }
        fn ascent(&mut self) -> Result<i32, ()> {
            Ok(9)
        }
        fn enabled(&mut self) -> Result<bool, ()> {
            Ok(false)
        }
        fn paint_text(&mut self, enabled: bool, x: i32, y: i32) -> Result<(), ()> {
            self.0.push(("caption", x, y, i32::from(enabled)));
            Ok(())
        }
    }
    impl UnderlinedText for Trace {
        type Error = ();
        fn draw(&mut self, x: i32, y: i32) -> Result<(), ()> {
            self.0.push(("draw", x, y, 0));
            Ok(())
        }
        fn prefix_width(&mut self, n: i32) -> Result<i32, ()> {
            Ok(6 * n)
        }
        fn char_width(&mut self, _: i32) -> Result<i32, ()> {
            Ok(4)
        }
        fn underline(&mut self, x: i32, y: i32, w: i32) -> Result<(), ()> {
            self.0.push(("line", x, y, w));
            Ok(())
        }
    }
    #[test]
    fn label_uses_override_rectangles_and_omits_clipped_mnemonics() {
        let image = Rectangle::new(2, 3, 7, 5);
        let caption = Rectangle::new(14, 1, 20, 13);
        let mut trace = Trace::default();
        assert_eq!(
            label_preferred_size(image, caption, Dimension::new(8, 6)),
            Dimension::new(40, 19)
        );
        trace.paint(Some(image), Some(caption)).unwrap();
        trace.draw_with_mnemonic(14, 10, 2, 3).unwrap();
        trace.draw_with_mnemonic(4, 5, 3, 3).unwrap();
        assert_eq!(
            trace.0,
            [
                ("icon", 2, 3, 0),
                ("caption", 14, 10, 0),
                ("draw", 14, 10, 0),
                ("line", 26, 11, 4),
                ("draw", 4, 5, 0)
            ]
        );
    }
}

/// A label accepts the mnemonic in the containing window. While the label
/// has focus, releasing either Alt or the mnemonic transfers focus to its target.
pub trait LabelKeyboard {
    type Error;
    type Map: Copy;
    fn map(&mut self, window: bool, create: bool) -> Result<Option<Self::Map>, Self::Error>;
    fn clear(&mut self, map: Self::Map) -> Result<(), Self::Error>;
    fn bind(
        &mut self,
        map: Self::Map,
        key: i32,
        mask: i32,
        release: bool,
        remove: bool,
    ) -> Result<(), Self::Error>;
    fn actions(&mut self) -> Result<(), Self::Error>;
    fn focus(&mut self, target: bool) -> Result<(), Self::Error>;

    fn install(&mut self, key: i32, has_target: bool) -> Result<(), Self::Error> {
        let active = key != 0 && has_target;
        if active {
            self.actions()?;
        }
        if let Some(map) = self.map(true, active)? {
            self.clear(map)?;
            if active {
                for mask in [8, 8 | 8192] {
                    self.bind(map, key, mask, false, false)?;
                }
            }
        }
        Ok(())
    }
    fn press(&mut self, key: i32) -> Result<(), Self::Error> {
        if let Some(map) = self.map(false, true)? {
            for (code, mask) in [(key, 8), (key, 8 | 8192), (key, 0), (18, 0)] {
                self.bind(map, code, mask, true, false)?;
            }
        }
        self.focus(false)
    }
    fn release(&mut self, key: i32, focused: bool, command: bool) -> Result<(), Self::Error> {
        let strokes = [(key, 8), (key, 8 | 8192), (key, 0), (18, 0)];
        if focused && let Some(map) = self.map(false, false)? {
            for (code, mask) in strokes {
                self.bind(map, code, mask, true, true)?;
            }
        }
        if let Some(map) = self.map(true, focused)? {
            for (i, (code, mask)) in strokes.into_iter().enumerate() {
                if (i == 3) == (focused == command) {
                    self.bind(map, code, mask, true, !focused)?;
                }
            }
        }
        if focused {
            self.focus(true)?;
        }
        Ok(())
    }
}
