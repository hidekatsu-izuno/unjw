//! JList's scrolling calculations depend on the installed ListUI.
use super::{JList, ListOrientation::*};
use crate::{
    ListDataEvent, Rectangle,
    controls::Orientation,
    panes::{Dimension, Point, Scrollable},
    plaf::ListUI,
};

impl<T> JList<T> {
    pub fn insert_items(&mut self, index: usize, items: Vec<T>) {
        if items.is_empty() {
            return;
        }
        let last = index + items.len() - 1;
        self.model.add_all(index, items);
        self.list_data_changed(ListDataEvent::Added(index, last));
    }
    pub fn remove_items(&mut self, first: usize, last: usize) {
        self.model.remove_range(first, last);
        self.list_data_changed(ListDataEvent::Removed(first, last));
    }
    pub fn list_data_changed(&mut self, event: ListDataEvent) {
        match event {
            ListDataEvent::Added(a, b) => {
                self.selection
                    .insert_index_interval(a.min(b), a.abs_diff(b) + 1, true)
            }
            ListDataEvent::Removed(a, b) => self.selection.remove_index_interval(a, b),
            _ => {}
        }
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn viewport<'a>(
        &'a self,
        ui: &'a dyn ListUI<Self>,
        extent: Dimension,
        font_size: Option<i32>,
    ) -> ListViewport<'a, T> {
        ListViewport {
            list: self,
            ui,
            extent,
            font_size,
        }
    }
}

pub struct ListViewport<'a, T> {
    list: &'a JList<T>,
    ui: &'a dyn ListUI<JList<T>>,
    extent: Dimension,
    font_size: Option<i32>,
}
impl<T> ListViewport<'_, T> {
    fn at(&self, x: i32, y: i32) -> Option<(usize, Rectangle)> {
        let i = self.ui.location_to_index(self.list, Point { x, y })?;
        Some((i, self.ui.cell_bounds(self.list, i, i)?))
    }
    fn edge(&self, r: Rectangle, leading: bool) -> i32 {
        if leading == self.list.component.right_to_left {
            r.x.saturating_add(r.width).saturating_sub(1)
        } else {
            r.x
        }
    }
    pub fn first_visible_index(&self, r: Rectangle) -> Option<usize> {
        let (i, b) = self.at(self.edge(r, true), r.y)?;
        let clip = r.intersection(b);
        (clip.width > 0 && clip.height > 0).then_some(i)
    }
    pub fn last_visible_index(&self, r: Rectangle) -> Option<usize> {
        if r.width <= 0 || r.height <= 0 {
            return None;
        }
        let x = self.edge(r, false);
        let y = r.y.saturating_add(r.height - 1);
        let (i, b) = self.at(x, y)?;
        let clip = r.intersection(b);
        if clip.width > 0 && clip.height > 0 {
            return Some(i);
        }
        // An incomplete row or column can leave the trailing corner blank.
        let horizontal = self.list.layout_orientation == HorizontalWrap;
        let (mut u, mut v) = if horizontal {
            (x, r.y)
        } else {
            (self.edge(r, true), y)
        };
        let mut last = None;
        while let Some((j, cell)) = self.at(u, v) {
            if j == i || Some(j) == last || !cell.contains(Rectangle::new(u, v, 1, 1)) {
                break;
            }
            last = Some(j);
            if horizontal {
                v = cell.y.saturating_add(cell.height);
                if v >= y {
                    break;
                }
            } else if self.list.component.right_to_left {
                u = cell.x.saturating_sub(1);
                if u < x {
                    break;
                }
            } else {
                u = cell.x.saturating_add(cell.width);
                if u > x {
                    break;
                }
            }
        }
        last
    }
    fn preferred(&self) -> Dimension {
        self.ui.preferred_size(self.list).unwrap_or_default()
    }
}

impl<T> Scrollable for ListViewport<'_, T> {
    fn preferred_scrollable_viewport_size(&self) -> Dimension {
        let list = self.list;
        if list.layout_orientation != Vertical {
            return self.preferred();
        }
        let inset = list.component.insets();
        let (w, h, n) = (
            list.fixed_cell_width,
            list.fixed_cell_height,
            list.visible_row_count as i32,
        );
        let height = |h: i32| {
            n.wrapping_mul(h)
                .wrapping_add(inset.top)
                .wrapping_add(inset.bottom)
        };
        if w > 0 && h > 0 {
            Dimension::new(
                w.wrapping_add(inset.left).wrapping_add(inset.right),
                height(h),
            )
        } else if list.model.items().is_empty() {
            Dimension::new(
                if w > 0 { w } else { 256 },
                n.wrapping_mul(if h > 0 { h } else { 16 }),
            )
        } else {
            Dimension::new(
                self.preferred().width,
                self.ui
                    .cell_bounds(list, 0, 0)
                    .map_or(1, |r| height(r.height)),
            )
        }
    }
    fn tracks_viewport_width(&self) -> bool {
        (self.list.layout_orientation == HorizontalWrap && self.list.visible_row_count == 0)
            || self.extent.width > self.preferred().width
    }
    fn tracks_viewport_height(&self) -> bool {
        (self.list.layout_orientation == VerticalWrap && self.list.visible_row_count == 0)
            || self.extent.height > self.preferred().height
    }
    fn unit_increment(&self, r: Rectangle, axis: Orientation, direction: i32) -> i32 {
        if axis == Orientation::Vertical {
            let Some((i, b)) = self.at(r.x, r.y) else {
                return 0;
            };
            let offset = r.y.saturating_sub(b.y);
            if direction > 0 {
                return b.height.saturating_sub(offset);
            }
            if offset != 0 {
                return offset;
            }
            if i == 0 {
                return 0;
            }
            return self
                .at(b.x, b.y.saturating_sub(1))
                .filter(|(_, prev)| prev.y < b.y)
                .map_or(0, |(_, prev)| prev.height);
        }
        let x = self.edge(r, true);
        if self.list.layout_orientation != Vertical
            && let Some((_, b)) = self.at(x, r.y)
            && b.contains(Rectangle::new(x, r.y, 1, 1))
        {
            let offset = self.edge(b, true).abs_diff(x) as i32;
            return if direction < 0 && offset != 0 {
                offset
            } else {
                b.width - offset
            };
        }
        self.font_size.unwrap_or(1)
    }
    fn block_increment(&self, r: Rectangle, axis: Orientation, direction: i32) -> i32 {
        let vertical = axis == Orientation::Vertical;
        let span = if vertical { r.height } else { r.width };
        if !vertical && self.list.layout_orientation == Vertical {
            return span;
        }
        let rtl = self.list.component.right_to_left;
        if direction > 0 {
            let (x, y) = if vertical {
                (r.x, r.y.saturating_add(span).saturating_sub(1))
            } else {
                (self.edge(r, false), r.y)
            };
            let Some((last, b)) = self.at(x, y) else {
                return span;
            };
            let amount = if vertical {
                b.y.saturating_sub(r.y)
            } else if rtl {
                self.edge(r, true).saturating_sub(self.edge(b, true))
            } else {
                b.x.saturating_sub(r.x)
            };
            if amount == 0 && last + 1 < self.list.model.items().len() {
                return if vertical { b.height } else { b.width };
            }
            return if amount < 0 && !vertical {
                amount.saturating_add(b.width)
            } else {
                amount
            };
        }
        if vertical {
            let Some((mut i, mut b)) = self.at(r.x, r.y.saturating_sub(span)) else {
                return span;
            };
            let Some(first) = self
                .first_visible_index(r)
                .and_then(|j| self.ui.cell_bounds(self.list, j, j))
                .or_else(|| self.at(r.x, r.y).map(|(_, b)| b))
            else {
                return span;
            };
            while b.y < first.y && b.y.saturating_add(span) < first.y.saturating_add(first.height) {
                i += 1;
                let Some(next) = self.ui.cell_bounds(self.list, i, i) else {
                    break;
                };
                b = next;
            }
            if b.y >= r.y
                && b.y > 0
                && i > 0
                && let Some(prev) = self.ui.cell_bounds(self.list, i - 1, i - 1)
            {
                b = prev
            }
            return r.y.saturating_sub(b.y);
        }
        let x = if rtl {
            self.edge(r, true).saturating_add(span)
        } else {
            r.x.saturating_sub(span)
        };
        let Some((_, cell)) = self.at(x, r.y) else {
            return span;
        };
        let amount = if rtl {
            self.edge(cell, true).saturating_sub(self.edge(r, true))
        } else {
            r.x.saturating_sub(cell.x)
        };
        if amount > span && amount > cell.width {
            amount - cell.width
        } else {
            amount
        }
    }
}
