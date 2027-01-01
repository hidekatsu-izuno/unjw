//! Data flavor selection, drag actions and property transfer. Clipboard
//! access and property access are supplied by the embedding runtime.
use crate::panes::Point;
pub mod basic;
mod rows;
pub const NONE: i32 = 0;
pub const COPY: i32 = 1;
pub const MOVE: i32 = 2;
pub const COPY_OR_MOVE: i32 = 3;
pub const LINK: i32 = 1 << 30;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropLocation {
    pub point: Point,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferError {
    NotDrop,
    UnsupportedAction,
    UnsupportedFlavor,
    ClipboardUnavailable,
}
pub trait Transferable {
    type Value;
    fn flavors(&self) -> &[String];
    fn data(&self, flavor: &str) -> Result<Self::Value, TransferError>;
    fn supported(&self, flavor: &str) -> bool {
        self.flavors().iter().any(|s| s == flavor)
    }
}
struct DropInfo {
    location: DropLocation,
    user: i32,
    source: i32,
    action: Option<i32>,
    show: Option<bool>,
}
pub struct TransferSupport<'a, T: Transferable> {
    pub component: usize,
    pub transferable: &'a T,
    drop: Option<DropInfo>,
}
impl<'a, T: Transferable> TransferSupport<'a, T> {
    pub fn new(component: usize, transferable: &'a T) -> Self {
        Self {
            component,
            transferable,
            drop: None,
        }
    }
    pub fn for_drop(
        component: usize,
        transferable: &'a T,
        location: DropLocation,
        user: i32,
        source: i32,
    ) -> Self {
        Self {
            component,
            transferable,
            drop: Some(DropInfo {
                location,
                user,
                source,
                action: None,
                show: None,
            }),
        }
    }
    fn info(&self) -> Result<&DropInfo, TransferError> {
        self.drop.as_ref().ok_or(TransferError::NotDrop)
    }
    pub fn is_drop(&self) -> bool {
        self.drop.is_some()
    }
    pub fn drop_location(&self) -> Result<DropLocation, TransferError> {
        Ok(self.info()?.location)
    }
    pub fn set_show_drop_location(&mut self, show: bool) -> Result<(), TransferError> {
        self.drop.as_mut().ok_or(TransferError::NotDrop)?.show = Some(show);
        Ok(())
    }
    pub fn show_drop_location(&self, can_import: bool) -> Result<bool, TransferError> {
        Ok(self.info()?.show.unwrap_or(can_import))
    }
    pub fn set_drop_action(&mut self, action: i32) -> Result<(), TransferError> {
        let info = self.drop.as_mut().ok_or(TransferError::NotDrop)?;
        if !matches!(action & info.source, COPY | MOVE | LINK) {
            return Err(TransferError::UnsupportedAction);
        }
        info.action = Some(action);
        Ok(())
    }
    pub fn drop_action(&self) -> Result<i32, TransferError> {
        let info = self.info()?;
        Ok(info.action.unwrap_or(info.user))
    }
    pub fn user_drop_action(&self) -> Result<i32, TransferError> {
        Ok(self.info()?.user)
    }
    pub fn source_drop_actions(&self) -> Result<i32, TransferError> {
        Ok(self.info()?.source)
    }
}
#[derive(Default)]
pub struct TransferHandler {
    pub property: Option<String>,
    pub drag_image: Option<usize>,
    pub drag_image_offset: Point,
}
impl TransferHandler {
    pub fn source_actions(&self, readable: impl FnOnce(&str) -> bool) -> i32 {
        if self.property.as_deref().is_some_and(readable) {
            COPY
        } else {
            NONE
        }
    }
    pub fn export_as_drag(mouse: bool, action: i32, supported: i32) -> i32 {
        if mouse && matches!(action, COPY | MOVE | LINK) && supported & action != 0 {
            action
        } else {
            NONE
        }
    }
    pub fn allows_clipboard(action: i32, supported: i32) -> bool {
        matches!(action, COPY | MOVE) && supported & action != 0
    }
    pub fn export_to_clipboard<T>(
        action: i32,
        supported: i32,
        create: impl FnOnce() -> Option<T>,
        mut write: impl FnMut(&T) -> Result<(), TransferError>,
        done: impl FnOnce(Option<&T>, i32),
    ) -> Result<(), TransferError> {
        if Self::allows_clipboard(action, supported) {
            if let Some(data) = create() {
                let result = write(&data);
                done(Some(&data), if result.is_ok() { action } else { NONE });
                return result;
            }
        }
        done(None, NONE);
        Ok(())
    }
    pub fn import_data<T: Transferable>(
        &self,
        support: &TransferSupport<T>,
        mut accepts: impl FnMut(&str, &str) -> bool,
        set: impl FnOnce(&str, T::Value) -> bool,
    ) -> bool {
        let Some(property) = self.property.as_deref() else {
            return false;
        };
        let Some(flavor) = support
            .transferable
            .flavors()
            .iter()
            .find(|s| accepts(property, s))
        else {
            return false;
        };
        support
            .transferable
            .data(flavor)
            .is_ok_and(|v| set(property, v))
    }
}

use crate::{
    Node, Rectangle,
    choice::{DropMode, JList, ListOrientation},
    internal::{Section, SwingUtilities2},
    plaf::{Component, ListUI},
    table_view::JTable,
    tree_view::JTree,
};
use std::rc::Rc;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListDropLocation {
    pub point: Point,
    pub index: Option<usize>,
    pub insert: bool,
}
impl<T> JList<T>
where
    Self: Component,
{
    pub fn drop_location_for_point(&self, ui: &dyn ListUI<Self>, p: Point) -> ListDropLocation {
        let insert = matches!(self.drop_mode(), DropMode::Insert | DropMode::OnOrInsert);
        let n = self.model.items().len();
        let cell = ui
            .location_to_index(self, p)
            .and_then(|i| Some((i, ui.cell_bounds(self, i, i)?)));
        let Some((i, b)) = cell else {
            return ListDropLocation {
                point: p,
                index: insert.then_some(n),
                insert,
            };
        };
        if !insert {
            let inside = b.contains(Rectangle::new(p.x, p.y, 1, 1));
            return ListDropLocation {
                point: p,
                index: inside.then_some(i),
                insert: false,
            };
        }
        let three = self.drop_mode() == DropMode::OnOrInsert;
        let section = if self.layout_orientation == ListOrientation::HorizontalWrap {
            if i + 1 == n && p.y >= b.y.saturating_add(b.height) {
                Section::Trailing
            } else {
                SwingUtilities2::lies_in_horizontal(b, p, !self.component.right_to_left, three)
            }
        } else {
            SwingUtilities2::lies_in_vertical(b, p, three)
        };
        ListDropLocation {
            point: p,
            index: Some(i + usize::from(section == Section::Trailing)),
            insert: section != Section::Middle,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableDropLocation {
    pub point: Point,
    pub row: Option<usize>,
    pub column: Option<usize>,
    pub insert_row: bool,
    pub insert_column: bool,
}
impl<T: Ord> JTable<T> {
    pub fn drop_location_for_point(
        &self,
        p: Point,
        mode: DropMode,
        preferred: Option<Rectangle>,
    ) -> TableDropLocation {
        use DropMode::*;
        let width = self.component.bounds.width;
        let row = self.row_at_point(p.y);
        let col = self.column_at_point(p.x, width);
        let at = |row, column, insert_row, insert_column| TableDropLocation {
            point: p,
            row,
            column,
            insert_row,
            insert_column,
        };
        let invalid = at(None, None, false, false);
        if matches!(mode, UseSelection | On) {
            if row.is_none()
                || col.is_none()
                || self.component.client_property::<bool>("Table.isFileList") == Some(&true)
                    && preferred.is_some_and(|r| !r.contains(Rectangle::new(p.x, p.y, 1, 1)))
            {
                return invalid;
            }
            return at(row, col, false, false);
        }
        if row.is_none() && col.is_none() {
            return if matches!(mode, Insert | OnOrInsert) {
                at(Some(0), Some(0), true, true)
            } else {
                invalid
            };
        }
        let mut cell = if let Some(c) = col {
            self.cell_rect(row.unwrap_or(0), c, true)
        } else if self.column_count() > 0 {
            let b = self.cell_rect(row.unwrap(), 0, true);
            Rectangle::new(if self.left_to_right { width } else { 0 }, b.y, 0, b.height)
        } else {
            let i = row.unwrap();
            Rectangle::new(
                0,
                (0..i).map(|r| self.row_height_at(r)).sum(),
                0,
                self.row_height_at(i),
            )
        };
        if !self.left_to_right && col.is_some() {
            cell.x += width - self.columns.total_column_width()
        }
        let horizontal =
            SwingUtilities2::lies_in_horizontal(cell, p, self.left_to_right, mode != InsertCols);
        let shift_col = horizontal == Section::Trailing;
        let column = match col {
            Some(c) => Some(c + usize::from(shift_col)),
            None => shift_col.then_some(0),
        };
        if matches!(mode, InsertCols | OnOrInsertCols) {
            if row.is_none() {
                return invalid;
            }
            if col.is_none() {
                // The checkout uses the column count as the row for INSERT_COLS.
                return if mode == InsertCols {
                    at(Some(self.column_count()), None, false, true)
                } else {
                    at(row, Some(self.column_count()), false, true)
                };
            }
            return at(row, column, false, horizontal != Section::Middle);
        }
        let rows_only = matches!(mode, InsertRows | OnOrInsertRows);
        let insert_col = !rows_only && horizontal != Section::Middle;
        let column = if rows_only { col } else { column };
        let Some(r) = row else {
            return at(Some(self.row_count()), column, true, insert_col);
        };
        let three = mode != InsertRows && (mode != Insert || insert_col);
        let vertical = SwingUtilities2::lies_in_vertical(cell, p, three);
        at(
            Some(r + usize::from(vertical == Section::Trailing)),
            column,
            vertical != Section::Middle,
            insert_col,
        )
    }
}

pub struct TreeDropLocation<T> {
    pub point: Point,
    pub target: Option<Node<T>>,
    pub child_index: Option<usize>,
}
impl<T> JTree<T> {
    pub fn drop_location_for_point(
        &self,
        p: Point,
        mode: DropMode,
        nearest: Option<(usize, Rectangle)>,
    ) -> TreeDropLocation<T> {
        let at = |target, child_index| TreeDropLocation {
            point: p,
            target,
            child_index,
        };
        let root = &self.model.root;
        let can_insert = !self.model.is_leaf(root) && self.is_expanded(root);
        let insert = matches!(mode, DropMode::Insert | DropMode::OnOrInsert);
        let rows = self.visible_nodes();
        let Some((i, b)) = nearest.filter(|(i, _)| *i < rows.len()) else {
            return if insert && can_insert {
                at(Some(root.clone()), Some(0))
            } else {
                at(None, None)
            };
        };
        let node = &rows[i];
        if !insert {
            return at(
                (p.y >= b.y && p.y < b.y.saturating_add(b.height)).then(|| node.clone()),
                None,
            );
        }
        let check = mode == DropMode::OnOrInsert || !self.model.is_leaf(node);
        let child = match SwingUtilities2::lies_in_vertical(b, p, check) {
            Section::Middle => return at(Some(node.clone()), None),
            Section::Leading => node,
            Section::Trailing => {
                let Some(next) = rows.get(i + 1) else {
                    return if can_insert {
                        at(Some(root.clone()), Some(root.child_count()))
                    } else {
                        at(None, None)
                    };
                };
                if let Some(previous) = node.parent()
                    && !next
                        .parent()
                        .is_some_and(|parent| Rc::ptr_eq(&previous, &parent))
                {
                    let end = previous.child_count();
                    return at(Some(previous), Some(end));
                }
                next
            }
        };
        if let Some(parent) = child.parent() {
            let index = parent.index(child);
            at(Some(parent), index)
        } else {
            at(
                (check || !self.model.is_leaf(root)).then(|| root.clone()),
                None,
            )
        }
    }
}

/// A drag may pass through many locations. Save the original selection once
/// and restore it on exit or rejection, including the keyboard range anchor.
pub struct DropSelection {
    selected: std::collections::BTreeSet<usize>,
    anchor: Option<usize>,
    lead: Option<usize>,
}
impl DropSelection {
    fn preview(
        state: &mut Option<Self>,
        selection: &mut crate::DefaultListSelectionModel,
        index: Option<usize>,
    ) {
        state.get_or_insert_with(|| Self {
            selected: selection.selected().clone(),
            anchor: selection.anchor(),
            lead: selection.lead(),
        });
        selection.update(index, index, index.into_iter().collect())
    }
    fn finish(
        state: &mut Option<Self>,
        selection: &mut crate::DefaultListSelectionModel,
        accepted: bool,
    ) {
        if let Some(old) = state.take()
            && !accepted
        {
            selection.update(old.anchor, old.lead, old.selected)
        }
    }
}
impl<T> JList<T> {
    pub fn set_drop_location(
        &mut self,
        location: Option<ListDropLocation>,
        state: &mut Option<DropSelection>,
        accepted: bool,
    ) {
        if let Some(at) = location {
            if self.drop_mode() == DropMode::UseSelection {
                DropSelection::preview(state, &mut self.selection, at.index)
            }
        } else {
            DropSelection::finish(state, &mut self.selection, accepted)
        }
        self.component
            .put_client_property("dropLocation".into(), location);
    }
}
#[derive(Default)]
pub struct TableDropState {
    rows: Option<DropSelection>,
    columns: Option<DropSelection>,
}
impl<T: Ord> JTable<T> {
    pub fn set_drop_location(
        &mut self,
        mode: DropMode,
        location: Option<TableDropLocation>,
        state: &mut TableDropState,
        accepted: bool,
    ) {
        if let Some(at) = location {
            if mode == DropMode::UseSelection {
                DropSelection::preview(&mut state.rows, &mut self.rows, at.row);
                DropSelection::preview(&mut state.columns, &mut self.columns.selection, at.column);
            }
        } else {
            DropSelection::finish(&mut state.rows, &mut self.rows, accepted);
            DropSelection::finish(&mut state.columns, &mut self.columns.selection, accepted);
        }
        self.component
            .put_client_property("dropLocation".into(), location);
    }
}

pub struct TreeDropState<T> {
    anchor: Option<crate::TreePath<T>>,
    lead: Option<crate::TreePath<T>>,
    selected: Option<Vec<Node<T>>>,
    expand: Option<(Node<T>, u64)>,
}
impl<T> Default for TreeDropState<T> {
    fn default() -> Self {
        Self {
            selected: None,
            expand: None,
            anchor: None,
            lead: None,
        }
    }
}
impl<T> TreeDropState<T> {
    pub fn hover(&mut self, tree: &JTree<T>, row: Option<usize>, now: u64) {
        let node = row.and_then(|i| tree.visible_nodes().get(i).cloned());
        let Some(node) = node.filter(|n| !tree.model.is_leaf(n) && !tree.is_expanded(n)) else {
            self.expand = None;
            return;
        };
        if !self
            .expand
            .as_ref()
            .is_some_and(|(old, _)| Rc::ptr_eq(old, &node))
        {
            self.expand = Some((node, now.saturating_add(2000)))
        }
    }
    pub fn advance(&mut self, tree: &mut JTree<T>, now: u64) -> bool {
        if self.expand.as_ref().is_some_and(|(_, time)| now >= *time) {
            let (node, _) = self.expand.take().unwrap();
            return tree.row_for_path(&node.path()) >= 0 && tree.expand(&node);
        }
        false
    }
}
impl<T: 'static> JTree<T> {
    pub fn set_drop_location(
        &mut self,
        mode: DropMode,
        location: Option<TreeDropLocation<T>>,
        state: &mut TreeDropState<T>,
        accepted: bool,
    ) {
        if let Some(at) = &location {
            if mode == DropMode::UseSelection {
                state.selected.get_or_insert_with(|| {
                    state.anchor = self.anchor_selection_path.clone();
                    state.lead = self.lead_selection_path.clone();
                    self.selection
                        .selection_paths()
                        .into_iter()
                        .filter_map(|mut p| p.pop())
                        .collect()
                });
                if let Some(n) = &at.target {
                    self.set_selection_path(&n.path())
                } else {
                    self.clear_selection()
                }
            }
        } else {
            state.expand = None;
            let anchor = state.anchor.take();
            let lead = state.lead.take();
            if let Some(original) = state.selected.take()
                && !accepted
            {
                self.selection.edit(
                    crate::TreeSelectionEdit::Replace,
                    &original,
                    &self.visible_nodes(),
                );
                self.anchor_selection_path = anchor;
                self.lead_selection_path = lead;
                self.component.repaint();
            }
        }
        self.component
            .put_client_property("dropLocation".into(), location);
    }
}
