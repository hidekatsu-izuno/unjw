//! Basic look and feel painting through public graphics operations.
use super::*;
use crate::{controls::*, utilities::*};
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
        let icon = if disabled {
            c.disabled_icon.or(c.icon)
        } else {
            c.icon
        };
        let mut view = compute_interior_area(&c.component);
        view.x += shift;
        view.y += shift;
        let layout = layout_compound_label(c, self.metrics, view, icon);
        let r = layout.icon_bounds;
        if let Some(id) = icon {
            g.tile(id, r, (r.x, r.y))
        }
        if layout.text.is_empty() {
            return;
        }
        let mut t = layout.text_bounds;
        let mut draw = |color, r| {
            BasicGraphicsUtils::draw_string_underline_char_at(
                g,
                self.metrics,
                &layout.text,
                c.displayed_mnemonic_index,
                color,
                r,
            )
        };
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
    fn paint(&self, g: &mut dyn Graphics, c: &JLabel) {
        self.paint_label(g, c, c.component.disabled, 0)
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
        (!l.text.is_empty()).then(|| l.text_bounds.y + self.metrics.ascent())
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
        let shift = if state.pressed && state.armed {
            self.text_shift_offset
        } else {
            0
        };
        self.label.paint_label(g, &c.label, !state.enabled, shift)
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
