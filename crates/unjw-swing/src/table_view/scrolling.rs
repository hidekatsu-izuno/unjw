use super::JTable;
use crate::{
    Rectangle,
    controls::Orientation,
    panes::{Dimension, Scrollable},
};

// Distances increase from the leading edge for both component orientations.
struct Axis<'a, T> {
    table: &'a JTable<T>,
    vertical: bool,
}
impl<T: Ord> Axis<'_, T> {
    fn extent(&self, r: Rectangle) -> (i32, i32) {
        if self.vertical {
            (r.y, r.height)
        } else if self.table.left_to_right {
            (r.x, r.width)
        } else {
            (
                self.table
                    .component
                    .bounds
                    .width
                    .wrapping_sub(r.x)
                    .wrapping_sub(r.width),
                r.width,
            )
        }
    }
    fn at(&self, distance: i32) -> Option<(usize, i32, i32)> {
        let table = self.table;
        if self.vertical {
            let i = table.row_at_point(distance)?;
            let r = table.cell_rect(i, 0, true);
            Some((i, r.y, r.height))
        } else {
            let width = table.component.bounds.width;
            let x = if table.left_to_right {
                distance
            } else {
                width.wrapping_sub(distance).wrapping_sub(1)
            };
            let i = table.column_at_point(x, width)?;
            let (start, size) = self.extent(table.cell_rect(0, i, true));
            Some((i, start, size))
        }
    }
}

impl<T: Ord> Scrollable for JTable<T> {
    fn preferred_scrollable_viewport_size(&self) -> Dimension {
        self.preferred_viewport_size
    }
    fn tracks_viewport_width(&self) -> bool {
        JTable::tracks_viewport_width(self)
    }
    fn tracks_viewport_height(&self) -> bool {
        self.fills_viewport_height
            && self.viewport_height.is_some_and(|h| {
                let border = self.component.insets();
                h > self
                    .total_height()
                    .saturating_add(border.top)
                    .saturating_add(border.bottom)
            })
    }
    fn unit_increment(&self, r: Rectangle, orientation: Orientation, direction: i32) -> i32 {
        let vertical = orientation == Orientation::Vertical;
        let axis = Axis {
            table: self,
            vertical,
        };
        let (leading, _) = axis.extent(r);
        let Some((index, start, size)) = axis.at(leading) else {
            return if vertical { self.row_height } else { 100 };
        };
        let hidden = leading.wrapping_sub(start).wrapping_abs();
        if hidden == 0 && direction < 0 {
            return (0..index)
                .rev()
                .map(|i| {
                    if vertical {
                        self.row_height_at(i)
                    } else {
                        self.columns.columns[i].widths.width
                    }
                })
                .find(|&size| size != 0)
                .unwrap_or(0);
        }
        if direction > 0 || hidden == 0 {
            size.wrapping_sub(hidden)
        } else {
            hidden
        }
    }
    fn block_increment(&self, r: Rectangle, orientation: Orientation, direction: i32) -> i32 {
        let vertical = orientation == Orientation::Vertical;
        let axis = Axis {
            table: self,
            vertical,
        };
        let (leading, size) = axis.extent(r);
        if vertical
            && (self.row_count() == 0
                || (self.heights.is_none()
                    && axis
                        .at(leading)
                        .is_some_and(|(_, start, _)| start == leading)))
        {
            return self
                .row_height
                .max((size / self.row_height) * self.row_height);
        }
        if self.row_count() == 0 {
            return size;
        }
        let edge = if direction < 0 {
            let target = leading.wrapping_sub(size);
            let Some((_, start, length)) = axis.at(target) else {
                return leading.wrapping_abs();
            };
            let end = start.wrapping_add(length);
            if end >= leading || target == start {
                start
            } else {
                end
            }
        } else {
            let target = leading.wrapping_add(size);
            let Some((_, start, length)) = axis.at(target.wrapping_sub(1)) else {
                return size;
            };
            let end = start.wrapping_add(length);
            if start <= leading || target == end {
                end
            } else {
                start
            }
        };
        edge.wrapping_sub(leading).wrapping_abs()
    }
}
