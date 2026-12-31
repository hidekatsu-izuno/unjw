//! JTree maps model nodes to rows in expanded preorder.
use crate::DefaultMutableTreeNode;
use crate::{
    CONTIGUOUS_TREE, DISCONTIGUOUS_TREE, DefaultTreeModel, EventListenerList, Node, SINGLE_TREE,
    TreePath, TreeSelectionEdit, tree_selection,
};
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
pub struct JTree<T> {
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
        path.last().map_or(-1, |n| row_of(&self.visible_nodes(), n))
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
        }
        true
    }
    pub fn set_selection_rows(&mut self, indices: &[usize]) {
        let visible = self.visible_nodes();
        let nodes: Vec<_> = indices
            .iter()
            .filter_map(|&i| visible.get(i).cloned())
            .collect();
        self.selection
            .edit(TreeSelectionEdit::Replace, &nodes, &visible);
    }
    pub fn set_selection_path(&mut self, path: &[Node<T>]) {
        if let Some(n) = path.last() {
            if self.expands_selected_paths {
                self.make_visible(n);
            }
            self.selection.edit(
                TreeSelectionEdit::Replace,
                std::slice::from_ref(n),
                &self.visible_nodes(),
            );
        } else {
            self.clear_selection();
        }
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
        self.selection.edit(TreeSelectionEdit::Clear, &[], &[])
    }
    pub fn selection_interval(&mut self, op: TreeSelectionEdit, start: usize, end: usize) {
        let visible = self.visible_nodes();
        let lo = start.min(end).min(visible.len());
        let hi = start.max(end).saturating_add(1).min(visible.len());
        self.selection.edit(op, &visible[lo..hi], &visible);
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
