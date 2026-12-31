//! SwingUtilities layout and text measurement through public font metrics.
use crate::{
    Rectangle as Rect,
    controls::{Alignment, JLabel},
    panes::Dimension,
};
pub trait FontMetrics {
    fn width(&self, text: &str) -> i32;
    fn height(&self) -> i32;
    fn ascent(&self) -> i32;
    fn left_side_bearing(&self, _: &str) -> i32 {
        0
    }
    fn icon_size(&self, icon: usize) -> Dimension;
}
pub fn clip_string(metrics: &dyn FontMetrics, text: &str, available: i32) -> String {
    if text.is_empty() || metrics.width(text) <= available {
        return text.into();
    }
    let limit = available - metrics.width("...");
    let mut end = 0;
    if limit > 0 {
        for (i, c) in text.char_indices() {
            let next = i + c.len_utf8();
            if metrics.width(&text[..next]) > limit {
                break;
            }
            end = next;
        }
    }
    format!("{}...", &text[..end])
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompoundLabel {
    pub text: String,
    pub icon_bounds: Rect,
    pub text_bounds: Rect,
    pub bounds: Rect,
}
pub fn layout_compound_label(
    label: &JLabel,
    metrics: &dyn FontMetrics,
    view: Rect,
    icon: Option<usize>,
) -> CompoundLabel {
    use Alignment::*;
    let resolve = |a| match (a, label.component.right_to_left) {
        (Leading, false) | (Trailing, true) => Left,
        (Trailing, false) | (Leading, true) => Right,
        _ => a,
    };
    let h = resolve(label.horizontal_text_position);
    let size = icon.map(|id| metrics.icon_size(id)).unwrap_or_default();
    let mut image = Rect::new(0, 0, size.width, size.height);
    let raw = label.text.as_deref().unwrap_or_default();
    let gap = if !raw.is_empty() && icon.is_some() {
        label.icon_text_gap
    } else {
        0
    };
    let available = if h == Center {
        view.width
    } else {
        view.width - size.width - gap
    };
    let bearing = if raw.is_empty() {
        0
    } else {
        metrics.left_side_bearing(raw).min(0)
    };
    let mut text = raw.to_owned();
    let mut t = Rect::default();
    if !raw.is_empty() {
        t.width = metrics.width(raw) - bearing;
        if t.width > available {
            text = clip_string(metrics, raw, available);
            t.width = metrics.width(&text)
        }
        t.height = metrics.height();
    }
    t.y = match (label.vertical_text_position, h) {
        (Top, Center) => -t.height - gap,
        (Top, _) => 0,
        (Bottom, Center) => size.height + gap,
        (Bottom, _) => size.height - t.height,
        _ => size.height / 2 - t.height / 2,
    };
    t.x = match h {
        Left => -t.width - gap,
        Center => size.width / 2 - t.width / 2,
        _ => size.width + gap,
    };
    let (x, y) = (t.x.min(0), t.y.min(0));
    let (w, h) = (
        (t.x + t.width).max(size.width) - x,
        (t.y + t.height).max(size.height) - y,
    );
    let left = view.x
        + match resolve(label.horizontal_alignment) {
            Left => 0,
            Right => view.width - w,
            _ => view.width / 2 - w / 2,
        };
    let top = view.y
        + match label.vertical_alignment {
            Top => 0,
            Bottom => view.height - h,
            _ => view.height / 2 - h / 2,
        };
    image.x = left - x;
    image.y = top - y;
    t.x += image.x - bearing;
    t.y += image.y;
    t.width += bearing;
    CompoundLabel {
        text,
        icon_bounds: image,
        text_bounds: t,
        bounds: Rect::new(left, top, w, h),
    }
}
pub fn convert_rectangle(mut r: Rect, source_to_root: &[Rect], target_to_root: &[Rect]) -> Rect {
    for p in source_to_root {
        r.x = r.x.wrapping_add(p.x);
        r.y = r.y.wrapping_add(p.y)
    }
    for p in target_to_root {
        r.x = r.x.wrapping_sub(p.x);
        r.y = r.y.wrapping_sub(p.y)
    }
    r
}
pub fn compute_interior_area(c: &crate::controls::JComponent) -> Rect {
    c.insets()
        .interior(Rect::new(0, 0, c.bounds.width, c.bounds.height))
}
