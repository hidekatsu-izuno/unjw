//! Primary-axis layout for BasicSplitPaneUI and its Metal and Synth subclasses.
use super::{Dimension, Orientation, Rect};
use crate::border::Insets;

#[derive(Clone, Copy, Debug, Default)]
pub struct Side {
    pub visible: bool,
    pub minimum: Dimension,
    pub preferred: Dimension,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SplitLayout {
    pub orientation: Orientation,
    pub size: Dimension,
    pub insets: Insets,
    pub divider: Dimension,
    pub sides: [Option<Side>; 2],
    pub weight: f64,
}
pub fn fraction(length: i32, divider: i32, ratio: f64) -> Option<i32> {
    // Java checks the bounds with two comparisons. NaN passes and narrows to zero.
    if ratio < 0. || ratio > 1. {
        None
    } else {
        Some((f64::from(length.wrapping_sub(divider)) * ratio) as i32)
    }
}
impl SplitLayout {
    fn horizontal(self) -> bool {
        self.orientation == Orientation::Horizontal
    }
    fn axis(self, d: Dimension) -> i32 {
        if self.horizontal() { d.width } else { d.height }
    }
    fn edges(self) -> (i32, i32) {
        let i = self.insets;
        if self.horizontal() {
            (i.left, i.right)
        } else {
            (i.top, i.bottom)
        }
    }
    fn visible(self) -> [Option<Side>; 2] {
        self.sides.map(|s| s.filter(|v| v.visible))
    }
    pub fn limits(self) -> (i32, i32) {
        let (before, after) = self.edges();
        let [a, b] = self.visible();
        let min = a.map_or(0, |s| before + self.axis(s.minimum));
        let max = if self.sides[1].is_none() {
            0
        } else {
            self.axis(self.size)
                - b.map_or(0, |s| self.axis(s.minimum))
                - self.axis(self.divider)
                - if self.horizontal() { after } else { before }
        };
        (min, max.max(min))
    }
    pub fn measured(self, preferred: bool) -> Dimension {
        let mut size = self.divider;
        for side in self.visible().into_iter().flatten() {
            let d = if preferred {
                side.preferred
            } else {
                side.minimum
            };
            if self.horizontal() {
                size.width += d.width;
                size.height = size.height.max(d.height);
            } else {
                size.height += d.height;
                size.width = size.width.max(d.width);
            }
        }
        let i = self.insets;
        Dimension::new(
            size.width + i.left + i.right,
            size.height + i.top + i.bottom,
        )
    }
    fn sizes(self, available: i32, requested: Option<i32>) -> [i32; 2] {
        let (a, b) = match self.visible() {
            [Some(a), Some(b)] => (a, b),
            [Some(_), None] => return [available.max(0), 0],
            [None, Some(_)] => return [0, available.max(0)],
            _ => return [0, 0],
        };
        if let Some(first) = requested {
            let first = first.min(available).max(0);
            return [first, (available - first).max(0)];
        }
        let [a_min, b_min] = [a, b].map(|s| self.axis(s.minimum));
        let [mut left, mut right] = [a, b].map(|s| self.axis(s.preferred));
        if left + right > available {
            left = a_min;
            right = b_min;
        }
        let extra = available - left - right;
        left += (f64::from(extra) * self.weight) as i32;
        let first = if available >= a_min + b_min {
            left.clamp(a_min, available - b_min)
        } else {
            left.clamp(0, available.max(0))
        };
        [first, (available - first).max(0)]
    }
    /// Requested positions include the leading inset. Explicit requests can
    /// collapse a side, even if it has a nonzero minimum size.
    pub fn bounds(self, location: i32) -> [Rect; 3] {
        let (before, after) = self.edges();
        let divider = self.axis(self.divider);
        let available = self.axis(self.size) - before - after - divider;
        let [a, b] = self.sizes(available, (location >= 0).then_some(location - before));
        let inner = self
            .insets
            .interior(Rect::new(0, 0, self.size.width, self.size.height));
        let rect = |offset, span| {
            if self.horizontal() {
                Rect::new(offset, inner.y, span, inner.height)
            } else {
                Rect::new(inner.x, offset, inner.width, span)
            }
        };
        [
            rect(before, a),
            rect(before + a, divider),
            rect(before + a + divider, b),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_uses_minima_when_preferences_do_not_fit() {
        let child = |width| {
            Some(Side {
                visible: true,
                minimum: Dimension::new(width, 10),
                preferred: Dimension::new(60, 30),
            })
        };
        let mut l = SplitLayout {
            size: Dimension::new(104, 50),
            insets: Insets::uniform(2),
            divider: Dimension::new(10, 1),
            sides: [child(20), child(30)],
            weight: 0.25,
            ..Default::default()
        };
        assert_eq!(l.limits(), (22, 62));
        assert_eq!(l.measured(true), Dimension::new(134, 34));
        assert_eq!(l.bounds(-1).map(|r| r.width), [30, 10, 60]);
        assert_eq!(l.bounds(2).map(|r| r.width), [0, 10, 90]);
        l.sides[0].as_mut().unwrap().visible = false;
        assert_eq!(l.bounds(35).map(|r| r.width), [0, 10, 90]);
        assert_eq!(l.limits(), (0, 62));
    }
    #[test]
    fn proportions_follow_java_narrowing() {
        assert_eq!(fraction(105, 10, 0.5), Some(47));
        assert_eq!(fraction(0, 10, 0.75), Some(-7));
        assert_eq!(fraction(80, 10, f64::NAN), Some(0));
        assert_eq!(fraction(80, 10, 1.25), None);
    }
}

/// Shadow and highlight runs for BasicBorders.SplitPaneBorder. Child bounds
/// are in pane coordinates, including the one-pixel insets.
pub fn border_lines(
    horizontal: bool,
    first: Option<Rect>,
    second: Option<Rect>,
) -> Vec<(bool, [i32; 4])> {
    let mut lines = Vec::with_capacity(8);
    if let Some(r) = first {
        let x = r.width + 1;
        let y = r.height + 1;
        lines.push((false, [0, 0, x, 0]));
        if horizontal {
            lines.push((false, [0, 1, 0, y]));
            lines.push((true, [0, y, x, y]));
        } else {
            lines.push((false, [0, 1, 0, r.height]));
            lines.push((true, [x, 0, x, y]));
            lines.push((true, [0, y, 0, y]));
        }
    }
    if let Some(r) = second {
        let x = r.x + r.width;
        let y = r.y + r.height;
        if horizontal {
            lines.push((false, [r.x - 1, 0, x, 0]));
            lines.push((true, [r.x - 1, y, x, y]));
            lines.push((true, [x, 0, x, y + 1]));
        } else {
            lines.push((false, [0, r.y - 1, 0, y]));
            lines.push((false, [x, r.y - 1, x, r.y - 1]));
            lines.push((true, [0, y, r.width + 1, y]));
            lines.push((true, [x, r.y, x, y]));
        }
    }
    lines
}
