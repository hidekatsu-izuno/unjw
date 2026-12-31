//! Basic list and tree selection gestures. The host maps the platform menu
//! shortcut modifier and supplies drag actions from its transfer handler.
use super::*;
use crate::{
    ListSelectionModel, SelectionMode, TreeSelectionEdit, choice::JList, tree_view::JTree,
};

#[derive(Default, Clone, Copy)]
pub struct SelectionGesture {
    pub extend: bool,
    pub toggle: bool,
}

#[derive(Default)]
pub struct ListMouseHandler {
    drag: DragRecognitionSupport,
    deferred: Option<(usize, SelectionGesture)>,
    adjusting: bool,
}
fn file_list<T>(c: &JList<T>) -> bool {
    c.component.client_property::<bool>("List.isFileList") == Some(&true)
}
impl BasicListUI<'_> {
    pub fn hit_index<T: ToString>(&self, c: &JList<T>, p: Point) -> Option<usize> {
        let row = self.location_to_index(c, p)?;
        if !file_list(c) {
            return Some(row);
        }
        let mut bounds = self.cell_bounds(c, row, row)?;
        let item = &c.model.items()[row];
        let width = if let Some(r) = &c.cell_renderer {
            BasicLabelUI {
                metrics: self.metrics,
            }
            .preferred_size(r.borrow_mut().render(item, row, false, false))?
            .width
        } else {
            self.metrics.width(&item.to_string()) + 2
        };
        if c.component.right_to_left {
            bounds.x += bounds.width - width
        }
        bounds.width = width;
        bounds
            .contains(Rectangle::new(p.x, p.y, 1, 1))
            .then_some(row)
    }
    pub fn type_ahead<T: ToString>(
        &self,
        list: &mut JList<T>,
        search: &mut TypeAhead,
        key: char,
        when: i64,
        timeout: i64,
    ) -> Option<Rectangle> {
        if list.component.disabled || key.is_control() {
            return None;
        }
        let items = list.model.items();
        let row = search.search(
            key,
            when,
            timeout,
            list.selection.lead(),
            items.len(),
            |i| items[i].to_string(),
        )?;
        list.set_selected_index(row);
        self.cell_bounds(list, row, row)
    }
}
impl ListMouseHandler {
    fn adjust<T>(list: &mut JList<T>, row: usize, m: SelectionGesture) {
        if row >= list.model.items().len() {
            return;
        }
        let file = file_list(list);
        let model = &mut list.selection;
        let anchor = model.anchor().filter(|&i| i < list.model.items().len());
        let start = anchor.unwrap_or(0);
        match (m.extend, m.toggle) {
            (false, false) => model.set_interval(row, row),
            (true, false) => model.set_interval(start, row),
            (false, true) if model.selected().contains(&row) => model.remove_interval(row, row),
            (false, true) => model.add_interval(row, row),
            (true, true) if anchor.is_some() && model.selected().contains(&start) => {
                model.add_interval(start, row)
            }
            (true, true) => {
                model.remove_interval(start, row);
                if file {
                    model.add_interval(row, row);
                    model.set_anchor_selection_index(Some(start))
                }
            }
        }
        list.component.repaint()
    }
    pub fn press<T: ToString>(
        &mut self,
        ui: &BasicListUI<'_>,
        list: &mut JList<T>,
        p: Point,
        m: SelectionGesture,
        drag: Option<(i32, u32)>,
    ) {
        if list.component.disabled {
            return;
        }
        self.deferred = None;
        self.drag.mouse_released(0);
        self.adjusting = drag.is_none();
        list.selection.set_adjusting(self.adjusting);
        let Some(row) = ui.hit_index(list, p) else {
            if file_list(list) && (!m.extend || list.selection.mode() == SelectionMode::Single) {
                list.selection.clear();
                list.component.repaint()
            }
            return;
        };
        if let Some((action, threshold)) = drag
            && self.drag.mouse_pressed(0, p, action, threshold)
            && (m.toggle || (!m.extend && list.selection.selected().contains(&row)))
        {
            if !m.toggle {
                list.selection.add_interval(row, row)
            }
            self.deferred = Some((row, m));
            return;
        }
        Self::adjust(list, row, m)
    }
    pub fn drag<T: ToString>(
        &mut self,
        ui: &BasicListUI<'_>,
        list: &mut JList<T>,
        p: Point,
        m: SelectionGesture,
        action: i32,
        mut export: impl FnMut(&JList<T>, Point, i32),
    ) -> Option<Rectangle> {
        if list.component.disabled {
            return None;
        }
        if !self.adjusting {
            self.drag.mouse_dragged(0, p, action, |origin, action| {
                if let Some((row, gesture)) = self.deferred.take()
                    && gesture.toggle
                    && row < list.model.items().len()
                {
                    list.selection.add_interval(row, row)
                }
                export(list, origin, action)
            });
            return None;
        }
        if m.extend || m.toggle || file_list(list) {
            return None;
        }
        let row = ui.location_to_index(list, p)?;
        Self::adjust(list, row, m);
        ui.cell_bounds(list, row, row)
    }
    pub fn release<T>(&mut self, list: &mut JList<T>) {
        if std::mem::take(&mut self.adjusting) {
            list.selection.set_adjusting(false)
        }
        if self.drag.mouse_released(0).is_some()
            && let Some((row, m)) = self.deferred.take()
        {
            Self::adjust(list, row, m)
        }
    }
}
impl BasicTreeUI<'_> {
    pub fn type_ahead<T: ToString>(
        &self,
        tree: &mut JTree<T>,
        search: &mut TypeAhead,
        key: char,
        when: i64,
        timeout: i64,
    ) -> Option<Rectangle> {
        if tree.component.disabled || tree.editing_path.is_some() || key.is_control() {
            return None;
        }
        let nodes = tree.visible_nodes();
        let lead = tree
            .lead_selection_path
            .as_ref()
            .and_then(|path| self.row_for_path(tree, path));
        let i = search.search(key, when, timeout, lead, nodes.len(), |j| {
            nodes[j].user_object().to_string()
        })?;
        let path = nodes[i].path();
        tree.set_selection_path(&path);
        self.path_bounds(tree, &path)
    }
    pub fn press<T: ToString>(
        &self,
        tree: &mut JTree<T>,
        p: Point,
        clicks: usize,
        m: SelectionGesture,
    ) -> bool {
        use TreeSelectionEdit::*;
        if tree.component.disabled {
            return false;
        }
        let Some(path) = self.closest_path_for_location(tree, p) else {
            return false;
        };
        let Some(b) = self.path_bounds(tree, &path) else {
            return false;
        };
        if p.y < b.y || p.y >= b.y + b.height {
            return false;
        }
        let node = path.last().unwrap();
        let handle = if tree.component.right_to_left {
            b.x + b.width + self.right_child_indent
        } else {
            b.x - self.right_child_indent
        };
        if (tree.shows_root_handles || node.level() > usize::from(!tree.root_visible))
            && p.x.abs_diff(handle) <= 4
            && !tree.model.is_leaf(node)
        {
            return self.toggle(tree, &path);
        }
        if p.x < b.x || p.x >= b.x + b.width {
            return false;
        }
        let Some(row) = self.row_for_path(tree, &path) else {
            return false;
        };
        if m.extend {
            let anchor = tree.anchor_selection_path.clone();
            if let Some(start) = anchor
                .as_ref()
                .and_then(|path| self.row_for_path(tree, path))
                && tree.selection.selection_mode != crate::SINGLE_TREE
            {
                if !m.toggle {
                    tree.selection_interval(Replace, start, row)
                } else if tree.selection_rows().contains(&(start as i32)) {
                    tree.selection_interval(Add, start, row)
                } else {
                    tree.selection_interval(Remove, start, row);
                    tree.selection_interval(Add, row, row)
                }
                tree.anchor_selection_path = anchor;
                tree.lead_selection_path = Some(path);
            } else {
                tree.set_selection_path(&path)
            }
        } else if m.toggle {
            let op = if tree.selection.is_selected(node) {
                Remove
            } else {
                Add
            };
            tree.selection_interval(op, row, row);
            tree.anchor_selection_path = Some(path.clone());
            tree.lead_selection_path = Some(path)
        } else {
            tree.set_selection_path(&path);
            if tree.toggle_click_count > 0
                && clicks > 0
                && clicks % tree.toggle_click_count as usize == 0
            {
                self.toggle(tree, &path);
            }
        }
        true
    }
}
