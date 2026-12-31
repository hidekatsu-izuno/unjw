use super::{JTree, TreePath};
use crate::{
    Rectangle,
    controls::Orientation,
    panes::{Dimension, Point, Scrollable},
    plaf::TreeUI,
};

pub struct TreeViewport<'a, T> {
    tree: &'a JTree<T>,
    ui: &'a dyn TreeUI<JTree<T>, TreePath<T>>,
    extent: Dimension,
}
impl<T> JTree<T> {
    pub fn viewport<'a>(
        &'a self,
        ui: &'a dyn TreeUI<Self, TreePath<T>>,
        extent: Dimension,
    ) -> TreeViewport<'a, T> {
        TreeViewport {
            tree: self,
            ui,
            extent,
        }
    }
}
impl<T> TreeViewport<'_, T> {
    fn preferred(&self) -> Dimension {
        self.ui.preferred_size(self.tree).unwrap_or_default()
    }
    fn row_bounds(&self, row: usize) -> Option<Rectangle> {
        self.ui
            .path_bounds(self.tree, &self.ui.path_for_row(self.tree, row)?)
    }
}
impl<T> Scrollable for TreeViewport<'_, T> {
    fn preferred_scrollable_viewport_size(&self) -> Dimension {
        let rows = self.tree.visible_row_count;
        let height = if self.tree.row_height > 0 {
            self.tree.row_height.wrapping_mul(rows as i32)
        } else if rows > 0 && self.ui.row_count(self.tree) >= rows {
            self.row_bounds(rows - 1).map_or_else(
                || 16i32.wrapping_mul(rows as i32),
                |b| b.y.wrapping_add(b.height),
            )
        } else {
            self.row_bounds(0)
                .map_or(16, |b| b.height)
                .wrapping_mul(rows as i32)
        };
        Dimension::new(self.preferred().width, height)
    }
    fn unit_increment(&self, r: Rectangle, axis: Orientation, direction: i32) -> i32 {
        if axis == Orientation::Horizontal {
            return 4;
        }
        let Some(path) = self
            .ui
            .closest_path_for_location(self.tree, Point { x: 0, y: r.y })
        else {
            return 0;
        };
        let Some(b) = self.ui.path_bounds(self.tree, &path) else {
            return 0;
        };
        if direction >= 0 {
            return b.y.wrapping_add(b.height).wrapping_sub(r.y);
        }
        if b.y != r.y {
            return r.y.saturating_sub(b.y).max(0);
        }
        self.ui
            .row_for_path(self.tree, &path)
            .and_then(|row| row.checked_sub(1))
            .and_then(|row| self.row_bounds(row))
            .map_or(0, |b| b.height)
    }
    fn block_increment(&self, r: Rectangle, axis: Orientation, _direction: i32) -> i32 {
        if axis == Orientation::Vertical {
            r.height
        } else {
            r.width
        }
    }
    fn tracks_viewport_width(&self) -> bool {
        self.extent.width > self.preferred().width
    }
    fn tracks_viewport_height(&self) -> bool {
        self.extent.height > self.preferred().height
    }
}
