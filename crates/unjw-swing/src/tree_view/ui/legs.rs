//! Geometry of BasicTreeUI connector lines. The renderer and its clip use
//! component coordinates, and line endpoints are inclusive.
use crate::Rectangle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment {
    pub axis: i32,
    pub start: i32,
    pub end: i32,
}

pub struct Lines {
    pub clip: Rectangle,
    pub left_to_right: bool,
    pub right_indent: i32,
    pub buffer: i32,
}
impl Lines {
    pub fn horizontal(&self, bounds: Rectangle) -> Option<Segment> {
        let y = bounds.y.wrapping_add(bounds.height / 2);
        if y < self.clip.y || y >= self.clip.y.wrapping_add(self.clip.height) {
            return None;
        }
        let (left, right) = if self.left_to_right {
            (
                bounds.x.wrapping_sub(self.right_indent),
                bounds.x.wrapping_sub(self.buffer),
            )
        } else {
            let edge = bounds.x.wrapping_add(bounds.width);
            (
                edge.wrapping_add(self.buffer),
                edge.wrapping_add(self.right_indent),
            )
        };
        if left >= right || right < self.clip.x || left >= self.clip.x.wrapping_add(self.clip.width)
        {
            return None;
        }
        Some(Segment {
            axis: y,
            start: left,
            end: right.wrapping_sub(1),
        })
    }
    /// The first child supplies the top endpoint only when the root is hidden.
    pub fn vertical(
        &self,
        child_x: i32,
        parent_bottom: i32,
        last_center: i32,
        first_center: Option<i32>,
    ) -> Option<Segment> {
        let axis = if self.left_to_right {
            child_x.wrapping_sub(self.right_indent)
        } else {
            child_x.wrapping_add(self.right_indent).wrapping_sub(1)
        };
        if axis < self.clip.x || axis > self.clip.x.wrapping_add(self.clip.width.wrapping_sub(1)) {
            return None;
        }
        let start = parent_bottom
            .wrapping_add(self.buffer)
            .max(first_center.unwrap_or(self.clip.y));
        let end = last_center.min(self.clip.y.wrapping_add(self.clip.height));
        (start <= end).then_some(Segment { axis, start, end })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mirrored_connectors() {
        let mut lines = Lines {
            clip: Rectangle::new(0, 0, 100, 100),
            left_to_right: true,
            right_indent: 11,
            buffer: 2,
        };
        let bounds = Rectangle::new(20, 20, 30, 16);
        assert_eq!(
            lines.horizontal(bounds),
            Some(Segment {
                axis: 28,
                start: 9,
                end: 17
            })
        );
        assert_eq!(
            lines.vertical(20, 16, 56, None),
            Some(Segment {
                axis: 9,
                start: 18,
                end: 56
            })
        );
        lines.left_to_right = false;
        assert_eq!(
            lines.horizontal(bounds),
            Some(Segment {
                axis: 28,
                start: 52,
                end: 60
            })
        );
        assert_eq!(
            lines.vertical(50, 0, 56, Some(12)),
            Some(Segment {
                axis: 60,
                start: 12,
                end: 56
            })
        );
    }
    #[test]
    fn vertical_clip_and_empty_legs() {
        let mut lines = Lines {
            clip: Rectangle::new(0, 10, 30, 42),
            left_to_right: true,
            right_indent: 8,
            buffer: 1,
        };
        assert_eq!(
            lines.vertical(9, 1, 100, None),
            Some(Segment {
                axis: 1,
                start: 10,
                end: 52
            })
        );
        assert_eq!(lines.vertical(8, 52, 100, None), None);
        assert_eq!(lines.horizontal(Rectangle::new(15, 44, 36, 16)), None);
        lines.buffer = 8;
        assert_eq!(lines.horizontal(Rectangle::new(15, 20, 36, 16)), None);
    }
}
