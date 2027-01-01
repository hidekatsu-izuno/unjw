//! Values supplied by the installed UI delegate.  The cross-axis size is
//! calculated once, while the span along the row or column varies by page.
use super::*;
pub struct Measurements {
    pub area: Insets,
    pub content: Insets,
    pub selected: Insets,
    pub overlay: i32,
    pub cross: i32,
    pub overlap: i32,
    pub spans: Vec<i32>,
}
impl Measurements {
    pub(super) fn apply_overlap(
        &self,
        layout: &TabLayout,
        tabs: &mut [Rectangle],
        runs: &[std::ops::Range<usize>],
    ) {
        if self.overlap == 0 || layout.scroll {
            return;
        }
        let horizontal = matches!(layout.placement, Placement::Top | Placement::Bottom);
        for range in runs {
            for tab in tabs[range.clone()].iter_mut().skip(1) {
                if horizontal {
                    tab.x = if layout.rtl {
                        tab.x.wrapping_sub(self.overlap)
                    } else {
                        tab.x.wrapping_add(self.overlap)
                    };
                    tab.width = tab.width.wrapping_add(self.overlap.wrapping_abs());
                } else {
                    tab.y = tab.y.wrapping_add(self.overlap);
                    tab.height = tab.height.wrapping_add(self.overlap.wrapping_abs());
                }
            }
        }
    }
    pub(super) fn pad(&self, layout: &TabLayout, tabs: &mut [Rectangle]) {
        if layout.metal || layout.scroll {
            return;
        }
        let Some(r) = tabs.get_mut(layout.selected as usize) else {
            return;
        };
        let i = self.selected;
        r.x = r.x.wrapping_sub(i.left);
        r.y = r.y.wrapping_sub(i.top);
        r.width = r.width.wrapping_add(i.left).wrapping_add(i.right);
        r.height = r.height.wrapping_add(i.top).wrapping_add(i.bottom);
        let b = layout.border;
        let (pos, len, min, max) = if matches!(layout.placement, Placement::Left | Placement::Right)
        {
            (
                &mut r.y,
                &mut r.height,
                b.top,
                layout.size.height.wrapping_sub(b.bottom),
            )
        } else {
            (
                &mut r.x,
                &mut r.width,
                b.left,
                layout.size.width.wrapping_sub(b.right),
            )
        };
        if *pos < min {
            *len = len.wrapping_sub(min.wrapping_sub(*pos));
            *pos = min;
        }
        if pos.wrapping_add(*len) > max {
            *len = max.wrapping_sub(*pos);
        }
    }
}
