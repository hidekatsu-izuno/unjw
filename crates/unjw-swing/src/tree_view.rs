//! JTree maps model nodes to rows in expanded preorder.
pub mod changes;
pub mod dynamic;
pub mod editing;
pub mod geometry;
pub mod paths;
mod scrolling;
pub mod ui;
use crate::DefaultMutableTreeNode;
use crate::{
    CONTIGUOUS_TREE, DISCONTIGUOUS_TREE, DefaultTreeModel, EventListenerList, Node, SINGLE_TREE,
    TreePath, TreeSelectionEdit, tree_selection,
};
pub use scrolling::TreeViewport;
use std::rc::{Rc, Weak};
pub trait RowMapper<P> {
    fn rows_for_paths(&self, paths: &[P]) -> Vec<i32>;
}
pub struct DefaultTreeSelectionModel<T> {
    pub selection_mode: i32,
    selected: Vec<Node<T>>,
    lead: Option<Node<T>>,
    pub changes: EventListenerList<Vec<(Node<T>, bool)>>,
}
impl<T> Default for DefaultTreeSelectionModel<T> {
    fn default() -> Self {
        Self {
            selection_mode: DISCONTIGUOUS_TREE,
            selected: vec![],
            lead: None,
            changes: Default::default(),
        }
    }
}
impl<T> DefaultTreeSelectionModel<T> {
    pub fn set_selection_mode(&mut self, mode: i32) {
        self.selection_mode = match mode {
            SINGLE_TREE | CONTIGUOUS_TREE => mode,
            _ => DISCONTIGUOUS_TREE,
        }
    }
    pub fn is_selected(&self, n: &Node<T>) -> bool {
        self.selected.iter().any(|v| Rc::ptr_eq(v, n))
    }
    pub fn selection_count(&self) -> usize {
        self.selected.len()
    }
    pub fn selection_paths(&self) -> Vec<TreePath<T>> {
        self.selected.iter().map(|n| n.path()).collect()
    }
    pub fn lead_path(&self) -> Option<TreePath<T>> {
        self.lead.as_ref().map(|n| n.path())
    }
    pub fn edit(&mut self, op: TreeSelectionEdit, nodes: &[Node<T>], visible: &[Node<T>]) {
        let mut pool = self.selected.clone();
        let old_lead = self
            .lead
            .as_ref()
            .and_then(|n| pool.iter().position(|v| Rc::ptr_eq(n, v)));
        let ids: Vec<_> = nodes
            .iter()
            .map(|node| {
                Some(
                    pool.iter()
                        .position(|p| Rc::ptr_eq(p, node))
                        .unwrap_or_else(|| {
                            pool.push(node.clone());
                            pool.len() - 1
                        }),
                )
            })
            .collect();
        let rows: Vec<_> = pool.iter().map(|n| row_of(visible, n)).collect();
        let result = tree_selection(
            op,
            self.selection_mode,
            self.selected.len(),
            old_lead,
            &ids,
            Some(&rows),
        );
        self.selected = result.paths.into_iter().map(|i| pool[i].clone()).collect();
        self.lead = result.lead.map(|i| pool[i].clone());
        if !result.changed.is_empty() {
            self.changes.fire(
                result
                    .changed
                    .into_iter()
                    .map(|(i, added)| (pool[i].clone(), added))
                    .collect(),
            );
        }
    }
}
fn row_of<T>(rows: &[Node<T>], node: &Node<T>) -> i32 {
    rows.iter()
        .position(|n| Rc::ptr_eq(n, node))
        .map_or(-1, |i| i as i32)
}
type ExpansionVeto<T> = Rc<dyn Fn(&Node<T>, bool) -> bool>;
struct EditingNode<T> {
    stop: Box<dyn FnMut() -> Option<T>>,
    cancel: Box<dyn FnOnce()>,
}
pub struct JTree<T> {
    editing: Option<EditingNode<T>>,
    pub invokes_stop_cell_editing: bool,
    pub component: crate::controls::JComponent,
    pub anchor_selection_path: Option<TreePath<T>>,
    pub lead_selection_path: Option<TreePath<T>>,
    pub editing_path: Option<TreePath<T>>,
    pub model: DefaultTreeModel<T>,
    pub selection: DefaultTreeSelectionModel<T>,
    pub root_visible: bool,
    pub row_height: i32,
    pub visible_row_count: usize,
    pub shows_root_handles: bool,
    pub editable: bool,
    pub large_model: bool,
    pub scrolls_on_expand: bool,
    pub expands_selected_paths: bool,
    pub toggle_click_count: i32,
    expanded: Vec<(Weak<DefaultMutableTreeNode<T>>, bool)>,
    pub expansion_events: EventListenerList<(TreePath<T>, bool)>,
    pub veto: Option<ExpansionVeto<T>>,
}
impl<T> JTree<T> {
    pub fn new(model: DefaultTreeModel<T>) -> Self {
        let mut expanded = vec![];
        if !model.is_leaf(&model.root) {
            expanded.push((Rc::downgrade(&model.root), true));
        }
        Self {
            model,
            selection: Default::default(),
            root_visible: true,
            component: Default::default(),
            anchor_selection_path: None,
            lead_selection_path: None,
            editing_path: None,
            editing: None,
            invokes_stop_cell_editing: false,
            row_height: 16,
            visible_row_count: 20,
            shows_root_handles: false,
            editable: false,
            large_model: false,
            scrolls_on_expand: true,
            expands_selected_paths: true,
            toggle_click_count: 2,
            expanded,
            expansion_events: Default::default(),
            veto: None,
        }
    }
    fn state(&self, node: &Node<T>) -> Option<bool> {
        let key = Rc::downgrade(node);
        self.expanded
            .iter()
            .find(|(n, _)| n.ptr_eq(&key))
            .map(|p| p.1)
    }
    pub fn stop_editing(&mut self) -> bool {
        let Some(path) = self.editing_path.as_ref() else {
            return false;
        };
        if self.row_for_path(path) < 0 {
            self.cancel_editing();
            return false;
        }
        if let Some(editor) = &mut self.editing {
            let Some(value) = (editor.stop)() else {
                return false;
            };
            self.editing = None;
            let path = self.editing_path.take().unwrap();
            self.model.value_for_path_changed(&path, value);
            self.component.revalidate();
        } else {
            self.editing_path = None
        }
        self.component.repaint();
        true
    }
    pub fn cancel_editing(&mut self) {
        if let Some(editor) = self.editing.take() {
            (editor.cancel)()
        }
        if self.editing_path.take().is_some() {
            self.component.repaint()
        }
    }
    fn complete_editing(&mut self) {
        if self.editing_path.is_some() && (!self.invokes_stop_cell_editing || !self.stop_editing())
        {
            self.cancel_editing()
        }
    }
    pub fn start_editing(&mut self, path: &TreePath<T>) -> bool {
        let Some(node) = path.last() else {
            return false;
        };
        if !self.editable || !self.model.root.is_node_descendant(node) {
            return false;
        }
        if self.editing_path.is_some() && self.invokes_stop_cell_editing && !self.stop_editing() {
            return false;
        }
        self.cancel_editing();
        if !self.make_visible(node) || self.row_for_path(path) < 0 {
            return false;
        }
        self.editing_path = Some(path.clone());
        self.component.repaint();
        true
    }
    pub fn edit_path_with<E: TreeCellEditor + 'static>(
        &mut self,
        path: &TreePath<T>,
        editor: Rc<std::cell::RefCell<E>>,
        read: impl Fn(E::Value) -> T + 'static,
    ) -> bool
    where
        T: ToString,
    {
        if !editor.borrow().is_cell_editable(None) || !self.start_editing(path) {
            return false;
        }
        let node = path.last().unwrap();
        editor
            .borrow_mut()
            .edit_tree_cell(&node.user_object().to_string());
        if editor.borrow().should_select_cell(false) && !self.selection.is_selected(node) {
            self.selection.edit(
                TreeSelectionEdit::Replace,
                std::slice::from_ref(node),
                &self.visible_nodes(),
            );
            self.sync_selection_paths()
        }
        let commit = editor.clone();
        self.editing = Some(EditingNode {
            stop: Box::new(move || {
                let mut e = commit.borrow_mut();
                if !e.stop_cell_editing() {
                    return None;
                }
                Some(read(e.cell_editor_value()))
            }),
            cancel: Box::new(move || editor.borrow_mut().cancel_cell_editing()),
        });
        true
    }
    pub fn from_children(root: T, children: Vec<crate::DynamicUtilTreeNode<T>>) -> Self {
        let root = DefaultMutableTreeNode::new(root, true);
        for child in children {
            root.add(child.into_node()).expect("fresh child")
        }
        let mut tree = Self::new(DefaultTreeModel::new(root));
        tree.root_visible = false;
        tree.shows_root_handles = true;
        tree
    }
    pub fn remove_node(&mut self, node: &Node<T>) -> Result<(), crate::TreeError> {
        let parent = node.parent().ok_or(crate::TreeError::NoParent)?;
        self.model.remove(node)?;
        self.prune_subtree(node, true);
        if self.model.is_leaf(&parent) {
            self.expanded
                .retain(|(n, _)| !n.ptr_eq(&Rc::downgrade(&parent)))
        }
        Ok(())
    }
    pub fn reload_node(&mut self, node: &Node<T>) {
        let root = Rc::ptr_eq(node, &self.model.root);
        let expand = (root || self.is_expanded(node)) && !self.model.is_leaf(node);
        self.model.reload_node(node);
        self.prune_subtree(node, false);
        if expand {
            self.expanded.push((Rc::downgrade(node), true))
        }
    }
    fn prune_subtree(&mut self, node: &Node<T>, include_node: bool) {
        let removed = |item: &Node<T>| {
            node.is_node_descendant(item) && (include_node || !Rc::ptr_eq(node, item))
        };
        self.expanded.retain(|(key, _)| {
            key.upgrade()
                .is_some_and(|item| !node.is_node_descendant(&item))
        });
        if self
            .editing_path
            .as_ref()
            .and_then(|p| p.last())
            .is_some_and(removed)
        {
            self.cancel_editing()
        }
        let lost: Vec<_> = self
            .selection
            .selected
            .iter()
            .filter(|n| removed(n))
            .cloned()
            .collect();
        if !lost.is_empty() {
            self.selection
                .edit(TreeSelectionEdit::Remove, &lost, &self.visible_nodes());
            self.sync_selection_paths()
        }
        self.component.revalidate();
        self.component.repaint()
    }
    pub fn has_been_expanded(&self, n: &Node<T>) -> bool {
        self.state(n).is_some()
    }
    pub fn is_expanded(&self, n: &Node<T>) -> bool {
        n.path().iter().all(|p| self.state(p) == Some(true))
    }
    pub fn visible_nodes(&self) -> Vec<Node<T>> {
        let mut stack = vec![self.model.root.clone()];
        let mut rows = vec![];
        while let Some(node) = stack.pop() {
            if self.state(&node) == Some(true) {
                stack.extend(node.children().into_iter().rev());
            }
            if self.root_visible || !Rc::ptr_eq(&node, &self.model.root) {
                rows.push(node);
            }
        }
        rows
    }
    pub fn row_count(&self) -> usize {
        self.visible_nodes().len()
    }
    pub fn path_for_row(&self, i: usize) -> Option<TreePath<T>> {
        Some(self.visible_nodes().get(i)?.path())
    }
    pub fn row_for_path(&self, path: &[Node<T>]) -> i32 {
        let Some(n) = path.last() else { return -1 };
        if !n
            .path()
            .iter()
            .map(Rc::as_ptr)
            .eq(path.iter().map(Rc::as_ptr))
        {
            return -1;
        }
        row_of(&self.visible_nodes(), n)
    }
    fn change_expansion(&mut self, n: &Node<T>, expanded: bool) -> bool {
        if self.state(n).unwrap_or(false) == expanded {
            return true;
        }
        if self.veto.as_ref().is_some_and(|f| f(n, expanded)) {
            return false;
        }
        let key = Rc::downgrade(n);
        self.expanded
            .retain(|(e, _)| e.strong_count() > 0 && !e.ptr_eq(&key));
        self.expanded.push((key, expanded));
        self.expansion_events.fire((n.path(), expanded));
        self.component.revalidate();
        self.component.repaint();
        true
    }
    pub fn make_visible(&mut self, n: &Node<T>) -> bool {
        let mut path = n.path();
        path.pop();
        path.into_iter().all(|p| self.change_expansion(&p, true))
    }
    pub fn expand(&mut self, node: &Node<T>) -> bool {
        !self.model.is_leaf(node) && self.make_visible(node) && self.change_expansion(node, true)
    }
    pub fn collapse(&mut self, node: &Node<T>) -> bool {
        if !self.make_visible(node) || !self.change_expansion(node, false) {
            return false;
        }
        if self
            .editing_path
            .as_ref()
            .is_some_and(|p| self.row_for_path(p) < 0)
        {
            self.cancel_editing()
        }
        let hidden: Vec<_> = self
            .selection
            .selected
            .iter()
            .filter(|n| !Rc::ptr_eq(n, node) && node.is_node_descendant(n))
            .cloned()
            .collect();
        if !hidden.is_empty() {
            let rows = self.visible_nodes();
            self.selection
                .edit(TreeSelectionEdit::Remove, &hidden, &rows);
            if !self.selection.is_selected(node) {
                self.selection
                    .edit(TreeSelectionEdit::Add, std::slice::from_ref(node), &rows);
            }
            self.sync_selection_paths();
        }
        true
    }
    fn sync_selection_paths(&mut self) {
        self.lead_selection_path = self.selection.lead_path();
        self.anchor_selection_path = self.lead_selection_path.clone();
        self.component.repaint();
    }
    pub fn set_selection_rows(&mut self, indices: &[usize]) {
        self.complete_editing();
        let visible = self.visible_nodes();
        let nodes: Vec<_> = indices
            .iter()
            .filter_map(|&i| visible.get(i).cloned())
            .collect();
        self.selection
            .edit(TreeSelectionEdit::Replace, &nodes, &visible);
        self.sync_selection_paths();
    }
    pub fn set_selection_path(&mut self, path: &[Node<T>]) {
        if path.is_empty() {
            self.clear_selection()
        } else {
            self.edit_selection_paths(TreeSelectionEdit::Replace, &[path])
        }
    }
    pub fn add_selection_path(&mut self, path: &[Node<T>]) {
        self.edit_selection_paths(TreeSelectionEdit::Add, &[path])
    }
    pub fn remove_selection_path(&mut self, path: &[Node<T>]) {
        self.edit_selection_paths(TreeSelectionEdit::Remove, &[path])
    }
    pub fn edit_selection_paths(&mut self, op: TreeSelectionEdit, paths: &[&[Node<T>]]) {
        self.complete_editing();
        let nodes: Vec<_> = paths
            .iter()
            .filter_map(|path| path.last().cloned())
            .collect();
        if self.expands_selected_paths
            && matches!(op, TreeSelectionEdit::Replace | TreeSelectionEdit::Add)
        {
            for node in &nodes {
                self.make_visible(node);
            }
        }
        self.selection.edit(op, &nodes, &self.visible_nodes());
        self.sync_selection_paths()
    }
    pub fn selection_rows(&self) -> Vec<i32> {
        let rows = self.visible_nodes();
        let mut selected = self
            .selection
            .selected
            .iter()
            .map(|n| row_of(&rows, n))
            .collect::<Vec<_>>();
        if selected.contains(&-1) {
            selected.retain(|&r| r != -1);
            selected.reverse();
        }
        selected
    }
    pub fn clear_selection(&mut self) {
        self.complete_editing();
        self.selection.edit(TreeSelectionEdit::Clear, &[], &[]);
        self.sync_selection_paths();
    }
    pub fn selection_interval(&mut self, op: TreeSelectionEdit, start: usize, end: usize) {
        self.complete_editing();
        let visible = self.visible_nodes();
        let lo = start.min(end).min(visible.len());
        let hi = start.max(end).saturating_add(1).min(visible.len());
        self.selection.edit(op, &visible[lo..hi], &visible);
        self.sync_selection_paths();
    }
}
impl<T> RowMapper<TreePath<T>> for JTree<T> {
    fn rows_for_paths(&self, paths: &[TreePath<T>]) -> Vec<i32> {
        let rows = self.visible_nodes();
        paths
            .iter()
            .map(|p| p.last().map_or(-1, |n| row_of(&rows, n)))
            .collect()
    }
}

use crate::{Rectangle, size_sequence::SizeSequence};
pub trait TreeSelectionModel<T> {
    fn selection_mode(&self) -> i32;
    fn set_mode(&mut self, mode: i32);
    fn paths(&self) -> Vec<TreePath<T>>;
    fn lead_selection_path(&self) -> Option<TreePath<T>>;
    fn change_selection(&mut self, op: TreeSelectionEdit, nodes: &[Node<T>], rows: &[Node<T>]);
}
impl<T> TreeSelectionModel<T> for DefaultTreeSelectionModel<T> {
    fn selection_mode(&self) -> i32 {
        self.selection_mode
    }
    fn set_mode(&mut self, mode: i32) {
        self.set_selection_mode(mode)
    }
    fn paths(&self) -> Vec<TreePath<T>> {
        self.selection_paths()
    }
    fn lead_selection_path(&self) -> Option<TreePath<T>> {
        self.lead_path()
    }
    fn change_selection(&mut self, op: TreeSelectionEdit, nodes: &[Node<T>], rows: &[Node<T>]) {
        self.edit(op, nodes, rows)
    }
}
pub type NodeDimensions<T> = Rc<dyn Fn(&Node<T>, usize, usize, bool) -> Rectangle>;
pub struct AbstractLayoutCache<T, const FIXED: bool> {
    rows: Vec<Node<T>>,
    bounds: Vec<Rectangle>,
    heights: SizeSequence,
    dimensions: NodeDimensions<T>,
    height: i32,
    expanded: Vec<bool>,
    root: Node<T>,
    root_expanded: bool,
}
pub type FixedHeightLayoutCache<T> = AbstractLayoutCache<T, true>;
pub type VariableHeightLayoutCache<T> = AbstractLayoutCache<T, false>;
impl<T, const FIXED: bool> AbstractLayoutCache<T, FIXED> {
    pub fn new(tree: &JTree<T>, dimensions: NodeDimensions<T>) -> Self {
        let mut cache = Self {
            rows: vec![],
            bounds: vec![],
            heights: SizeSequence::default(),
            dimensions,
            height: 0,
            expanded: vec![],
            root: tree.model.root.clone(),
            root_expanded: false,
        };
        cache.refresh(tree);
        cache
    }
    pub fn refresh(&mut self, tree: &JTree<T>) {
        self.rows = tree.visible_nodes();
        self.root = tree.model.root.clone();
        self.root_expanded = tree.state(&self.root) == Some(true);
        self.expanded = self
            .rows
            .iter()
            .map(|n| tree.state(n) == Some(true))
            .collect();
        self.height = tree.row_height.max(if FIXED { 1 } else { 0 });
        self.invalidate_sizes()
    }
    fn measure(&self, row: usize) -> Rectangle {
        let node = &self.rows[row];
        let mut r = (self.dimensions)(node, row, node.level(), self.expanded[row]);
        r.height = if self.height > 0 {
            self.height
        } else {
            r.height.max(0)
        };
        r
    }
    pub fn invalidate_sizes(&mut self) {
        self.bounds = (0..self.rows.len()).map(|i| self.measure(i)).collect();
        if self.height == 0 {
            self.heights
                .set_sizes(self.bounds.iter().map(|r| r.height).collect())
        }
    }
    pub fn invalidate_path_bounds(&mut self, path: &[Node<T>]) {
        if let Ok(row) = usize::try_from(self.row_for_path(path)) {
            let r = self.measure(row);
            self.bounds[row] = r;
            if self.height == 0 {
                self.heights.set_size(row, r.height)
            }
        }
    }
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }
    pub fn path_for_row(&self, row: usize) -> Option<TreePath<T>> {
        Some(self.rows.get(row)?.path())
    }
    pub fn row_for_path(&self, path: &[Node<T>]) -> i32 {
        let Some(n) = path.last() else { return -1 };
        if !n
            .path()
            .iter()
            .map(Rc::as_ptr)
            .eq(path.iter().map(Rc::as_ptr))
        {
            return -1;
        }
        row_of(&self.rows, n)
    }
    pub fn is_expanded(&self, path: &[Node<T>]) -> bool {
        if path.len() == 1 && Rc::ptr_eq(&path[0], &self.root) {
            return self.root_expanded;
        }
        self.expanded
            .get(self.row_for_path(path) as usize)
            .copied()
            .unwrap_or(false)
    }
    pub fn set_expanded_state(
        &mut self,
        tree: &mut JTree<T>,
        path: &[Node<T>],
        open: bool,
    ) -> bool {
        let Some(node) = path.last() else {
            return false;
        };
        if !Rc::ptr_eq(&node.root(), &tree.model.root) {
            return false;
        }
        let changed = if open {
            tree.expand(node)
        } else {
            tree.collapse(node)
        };
        self.refresh(tree);
        changed
    }
    pub fn visible_child_count(&self, path: &[Node<T>]) -> usize {
        if !self.is_expanded(path) {
            return 0;
        }
        let start = (self.row_for_path(path) + 1) as usize;
        self.rows[start..]
            .iter()
            .take_while(|n| n.level() >= path.len())
            .count()
    }
    pub fn visible_paths_from(&self, path: &[Node<T>]) -> impl Iterator<Item = TreePath<T>> + '_ {
        let i = self.row_for_path(path) as usize;
        self.rows[i.min(self.rows.len())..].iter().map(|n| n.path())
    }
    fn y(&self, row: usize) -> i32 {
        if self.height > 0 {
            self.height.wrapping_mul(row as i32)
        } else {
            self.heights.position(row)
        }
    }
    pub fn bounds(&self, path: &[Node<T>]) -> Option<Rectangle> {
        let i = self.row_for_path(path) as usize;
        let mut r = *self.bounds.get(i)?;
        r.y = self.y(i);
        Some(r)
    }
    fn closest(&self, y: i32) -> usize {
        let row = if self.height > 0 {
            (y.max(0) / self.height) as usize
        } else {
            self.heights.index(y)
        };
        row.min(self.rows.len().saturating_sub(1))
    }
    pub fn path_closest_to(&self, _x: i32, y: i32) -> Option<TreePath<T>> {
        self.path_for_row(self.closest(y))
    }
    pub fn preferred_height(&self) -> i32 {
        self.y(self.rows.len())
    }
    pub fn preferred_width(&self, clip: Option<Rectangle>) -> i32 {
        let start = clip.map_or(0, |r| self.closest(r.y));
        self.bounds
            .iter()
            .enumerate()
            .skip(start)
            .take_while(|(i, _)| clip.is_none_or(|r| self.y(*i) < r.y.saturating_add(r.height)))
            .map(|(_, r)| r.x.saturating_add(r.width))
            .max()
            .unwrap_or(0)
    }
}
impl<T, const F: bool> RowMapper<TreePath<T>> for AbstractLayoutCache<T, F> {
    fn rows_for_paths(&self, paths: &[TreePath<T>]) -> Vec<i32> {
        paths.iter().map(|p| self.row_for_path(p)).collect()
    }
}

pub struct ExpandVetoException<T> {
    pub path: TreePath<T>,
    pub expanding: bool,
    pub message: Option<String>,
}
pub trait TreeCellRenderer<T> {
    fn render(
        &self,
        tree: &JTree<T>,
        node: &Node<T>,
        selected: bool,
        focus: bool,
    ) -> crate::controls::JLabel;
}
pub use crate::plaf::basic::DefaultTreeCellRenderer;
impl<T: ToString> TreeCellRenderer<T> for DefaultTreeCellRenderer {
    fn render(
        &self,
        tree: &JTree<T>,
        node: &Node<T>,
        selected: bool,
        focus: bool,
    ) -> crate::controls::JLabel {
        use crate::controls::{Alignment, JLabel};
        let mut label = JLabel::new(
            Some(node.user_object().to_string()),
            self.icon(tree.model.is_leaf(node), tree.is_expanded(node)),
            Alignment::Leading,
        );
        let c = &mut label.component;
        c.foreground = Some(if selected {
            self.selected_foreground
        } else {
            self.foreground
        });
        c.background = if selected {
            Some(self.selection_background)
        } else {
            tree.component.background
        };
        c.disabled = tree.component.disabled;
        c.right_to_left = tree.component.right_to_left;
        if focus {
            if let Some(color) = self.selection_border {
                c.put_client_property("Tree.selectionBorderColor".into(), Some(color))
            }
        }
        label
    }
}
use crate::cells::{CellEditor, DefaultCellEditor, EditorComponent, TreeCellEditor};
pub struct TreeClick {
    pub time: u64,
    pub left: bool,
    pub count: usize,
    pub x: i32,
    pub bounds: Rectangle,
    pub rtl: bool,
}
pub struct DefaultTreeCellEditor<T, E = DefaultCellEditor<String>> {
    pub editor: E,
    pub offset: i32,
    pending: Option<(u64, Node<T>)>,
}
impl<T> Default for DefaultTreeCellEditor<T> {
    fn default() -> Self {
        let mut editor = DefaultCellEditor::new(EditorComponent::Text(
            crate::text::components::JTextField::new(&[], 0),
        ));
        editor.click_count_to_start = 1;
        Self::new(editor)
    }
}
impl<T, E: TreeCellEditor> DefaultTreeCellEditor<T, E> {
    pub fn new(editor: E) -> Self {
        Self {
            editor,
            offset: 0,
            pending: None,
        }
    }
    pub fn in_hit_region(&self, event: &TreeClick) -> bool {
        let r = event.bounds;
        if self.offset >= r.width - 5 {
            return true;
        }
        if event.rtl {
            event.x < r.x + r.width - self.offset + 5 && event.x > r.x + 5
        } else {
            event.x > r.x + self.offset
        }
    }
    pub fn click(&mut self, tree: &JTree<T>, node: &Node<T>, event: &TreeClick) -> bool {
        self.pending = None;
        if !tree.editable
            || !event.left
            || !self.in_hit_region(event)
            || !self.editor.is_cell_editable(Some(event.count))
        {
            return false;
        }
        if event.count == 1
            && tree.selection.selection_count() == 1
            && tree.selection.is_selected(node)
        {
            self.pending = Some((event.time.saturating_add(1200), node.clone()));
        }
        event.count > 2
    }
    pub fn expire(&mut self, tree: &mut JTree<T>, now: u64) -> bool
    where
        T: ToString,
    {
        let Some((deadline, node)) = &self.pending else {
            return false;
        };
        if now < *deadline {
            return false;
        }
        let path = node.path();
        let edit = tree.editable
            && tree.selection.selection_count() == 1
            && tree.selection.is_selected(node)
            && tree.row_for_path(&path) >= 0;
        self.pending = None;
        if edit && tree.start_editing(&path) {
            self.editor
                .edit_tree_cell(&path.last().unwrap().user_object().to_string());
            true
        } else {
            false
        }
    }
}
impl<T, E: TreeCellEditor> CellEditor for DefaultTreeCellEditor<T, E> {
    type Value = E::Value;
    fn cell_editor_value(&self) -> E::Value {
        self.editor.cell_editor_value()
    }
    fn is_cell_editable(&self, clicks: Option<usize>) -> bool {
        self.editor.is_cell_editable(clicks) && clicks.is_none_or(|n| n > 2)
    }
    fn should_select_cell(&self, dragged: bool) -> bool {
        self.editor.should_select_cell(dragged)
    }
    fn stop_cell_editing(&mut self) -> bool {
        self.pending = None;
        self.editor.stop_cell_editing()
    }
    fn cancel_cell_editing(&mut self) {
        self.pending = None;
        self.editor.cancel_cell_editing()
    }
}
impl<T, E: TreeCellEditor> TreeCellEditor for DefaultTreeCellEditor<T, E> {
    fn edit_tree_cell(&mut self, text: &str) {
        self.pending = None;
        self.editor.edit_tree_cell(text)
    }
}

/// Build the sample model using either native nodes or VM-owned nodes.
pub fn example_tree<T: Clone, E>(
    mut add: impl FnMut(Option<T>, &'static str) -> Result<T, E>,
) -> Result<T, E> {
    let root = add(None, "JTree")?;
    for (category, children) in [
        ("colors", ["blue", "violet", "red", "yellow"]),
        ("sports", ["basketball", "soccer", "football", "hockey"]),
        ("food", ["hot dogs", "pizza", "ravioli", "bananas"]),
    ] {
        let parent = add(Some(root.clone()), category)?;
        for child in children {
            add(Some(parent.clone()), child)?;
        }
    }
    Ok(root)
}
impl Default for JTree<String> {
    fn default() -> Self {
        let root = example_tree(|parent: Option<Node<String>>, s| {
            let node = DefaultMutableTreeNode::new(s.to_owned(), true);
            if let Some(parent) = parent {
                parent.add(node.clone())?;
            }
            Ok::<_, crate::tree::TreeError>(node)
        })
        .expect("new sample nodes have no parent");
        Self::new(DefaultTreeModel::new(root))
    }
}
