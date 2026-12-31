use super::{EventListenerList, Rc};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Weak,
};

pub type Node<T> = Rc<DefaultMutableTreeNode<T>>;
pub type TreePath<T> = Vec<Node<T>>;
/// A vector/array supplies its elements as values. A map supplies keys as
/// values, and the mapped collections as their children.
pub struct DynamicUtilTreeNode<T> {
    pub value: T,
    pub children: Option<Vec<Self>>,
}
impl<T> DynamicUtilTreeNode<T> {
    pub fn leaf(value: T) -> Self {
        Self {
            value,
            children: None,
        }
    }
    pub fn branch(value: T, children: Vec<Self>) -> Self {
        Self {
            value,
            children: Some(children),
        }
    }
    pub fn into_node(self) -> Node<T> {
        let node = DefaultMutableTreeNode::new(self.value, self.children.is_some());
        node.dynamic.set(true);
        if let Some(items) = self.children {
            node.pending.replace(Some((Rc::downgrade(&node), items)));
        }
        node
    }
}
type PendingChildren<T> = (Weak<DefaultMutableTreeNode<T>>, Vec<DynamicUtilTreeNode<T>>);
pub struct DefaultMutableTreeNode<T> {
    dynamic: Cell<bool>,
    pending: RefCell<Option<PendingChildren<T>>>,
    value: RefCell<Rc<T>>,
    parent: RefCell<Weak<Self>>,
    children: RefCell<Vec<Node<T>>>,
    allows_children: Cell<bool>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TreeError {
    Cycle,
    Leaf,
    Index,
    NoParent,
}

impl<T> DefaultMutableTreeNode<T> {
    pub fn new(value: T, allows_children: bool) -> Node<T> {
        Self::with_object(Rc::new(value), allows_children)
    }
    pub fn user_object(&self) -> Rc<T> {
        self.value.borrow().clone()
    }
    pub fn set_user_object(&self, value: T) {
        self.value.replace(Rc::new(value));
    }
    fn with_object(value: Rc<T>, allows_children: bool) -> Node<T> {
        Rc::new(Self {
            dynamic: Cell::new(false),
            pending: Default::default(),
            value: RefCell::new(value),
            allows_children: Cell::new(allows_children),
            parent: Default::default(),
            children: Default::default(),
        })
    }
    pub fn children_loaded(&self) -> bool {
        self.pending.borrow().is_none()
    }
    fn load_children(&self) {
        let Some((parent, items)) = self.pending.take() else {
            return;
        };
        self.children
            .borrow_mut()
            .extend(items.into_iter().map(|item| {
                let child = item.into_node();
                child.parent.replace(parent.clone());
                child
            }));
    }
    pub fn parent(&self) -> Option<Node<T>> {
        self.parent.borrow().upgrade()
    }
    pub fn child(&self, index: usize) -> Option<Node<T>> {
        self.load_children();
        self.children.borrow().get(index).cloned()
    }
    pub fn child_count(&self) -> usize {
        self.load_children();
        self.children.borrow().len()
    }
    pub fn path(self: &Rc<Self>) -> TreePath<T> {
        let mut path = vec![self.clone()];
        while let Some(parent) = path.last().unwrap().parent() {
            path.push(parent);
        }
        path.reverse();
        path
    }
    fn detach(self: &Rc<Self>) -> Option<(Node<T>, usize)> {
        let parent = self.parent()?;
        let index = parent
            .children
            .borrow()
            .iter()
            .position(|n| Rc::ptr_eq(n, self))?;
        parent.children.borrow_mut().remove(index);
        *self.parent.borrow_mut() = Weak::new();
        Some((parent, index))
    }
}
pub enum TreeModelEvent<T> {
    Inserted(TreePath<T>, usize, Node<T>),
    Removed(TreePath<T>, usize, Node<T>),
    Changed(TreePath<T>),
    StructureChanged(TreePath<T>),
}
pub struct DefaultTreeModel<T> {
    pub root: Node<T>,
    pub asks_allows_children: bool,
    pub events: EventListenerList<TreeModelEvent<T>>,
}
impl<T> DefaultTreeModel<T> {
    pub fn new(root: Node<T>) -> Self {
        Self {
            root,
            asks_allows_children: false,
            events: Default::default(),
        }
    }
    pub fn is_leaf(&self, node: &Node<T>) -> bool {
        if self.asks_allows_children {
            !node.allows_children.get()
        } else {
            node.is_leaf()
        }
    }
    pub fn insert(&self, child: Node<T>, parent: &Node<T>, index: usize) -> Result<(), TreeError> {
        let path = parent.path();
        parent.insert(child.clone(), index)?;
        self.events
            .fire(TreeModelEvent::Inserted(path, index, child));
        Ok(())
    }
    pub fn remove(&self, child: &Node<T>) -> Result<(), TreeError> {
        let (parent, index) = child.detach().ok_or(TreeError::NoParent)?;
        self.events
            .fire(TreeModelEvent::Removed(parent.path(), index, child.clone()));
        Ok(())
    }
}

fn validate_insert(
    allows: bool,
    cycle: bool,
    same: bool,
    count: usize,
    index: usize,
) -> Result<(), TreeError> {
    if !allows {
        return Err(TreeError::Leaf);
    }
    if cycle {
        return Err(TreeError::Cycle);
    }
    if count
        .checked_sub(usize::from(same))
        .is_none_or(|n| index > n)
    {
        return Err(TreeError::Index);
    }
    Ok(())
}

/// The VM walks parent links using virtual TreeNode calls. Check the
/// destination before detaching a child, including moves within one parent.
pub fn tree_insert_status(allows: i32, cycle: i32, same: i32, count: i32, index: i32) -> i32 {
    match validate_insert(
        allows != 0,
        cycle != 0,
        same != 0,
        count as usize,
        index as usize,
    ) {
        Ok(()) => 0,
        Err(TreeError::Leaf) => 1,
        Err(TreeError::Cycle) => 2,
        Err(_) => 3,
    }
}

impl<T> DefaultMutableTreeNode<T> {
    pub fn allows_children(&self) -> bool {
        self.allows_children.get()
    }
    pub fn set_allows_children(&self, value: bool) {
        if self.allows_children.replace(value) && !value {
            self.remove_all_children();
        }
    }
    pub fn index(&self, child: &Node<T>) -> Option<usize> {
        self.load_children();
        self.children
            .borrow()
            .iter()
            .position(|n| Rc::ptr_eq(n, child))
    }
    pub fn children(&self) -> Vec<Node<T>> {
        self.load_children();
        self.children.borrow().clone()
    }
    pub fn insert(self: &Rc<Self>, child: Node<T>, index: usize) -> Result<(), TreeError> {
        let cycle = self.is_node_ancestor(&child);
        let same = child.parent().is_some_and(|p| Rc::ptr_eq(&p, self));
        validate_insert(
            self.allows_children(),
            cycle,
            same,
            self.child_count(),
            index,
        )?;
        child.detach();
        *child.parent.borrow_mut() = Rc::downgrade(self);
        self.children.borrow_mut().insert(index, child);
        Ok(())
    }
    pub fn add(self: &Rc<Self>, child: Node<T>) -> Result<(), TreeError> {
        let index = self.child_count() - usize::from(self.index(&child).is_some());
        self.insert(child, index)
    }
    pub fn remove_from_parent(self: &Rc<Self>) {
        self.detach();
    }
    pub fn remove(&self, index: usize) -> Result<Node<T>, TreeError> {
        if index >= self.child_count() {
            return Err(TreeError::Index);
        }
        let child = self.children.borrow_mut().remove(index);
        *child.parent.borrow_mut() = Weak::new();
        Ok(child)
    }
    pub fn remove_all_children(&self) {
        self.pending.take();
        for child in self.children.borrow_mut().drain(..) {
            *child.parent.borrow_mut() = Weak::new();
        }
    }
    pub fn is_node_ancestor(self: &Rc<Self>, node: &Node<T>) -> bool {
        std::iter::successors(Some(self.clone()), |n| n.parent()).any(|i| Rc::ptr_eq(&i, node))
    }
    pub fn is_node_descendant(self: &Rc<Self>, node: &Node<T>) -> bool {
        node.is_node_ancestor(self)
    }
    pub fn shared_ancestor(self: &Rc<Self>, other: &Node<T>) -> Option<Node<T>> {
        self.path()
            .into_iter()
            .zip(other.path())
            .take_while(|(x, y)| Rc::ptr_eq(x, y))
            .last()
            .map(|p| p.0)
    }
    pub fn is_node_related(self: &Rc<Self>, other: &Node<T>) -> bool {
        Rc::ptr_eq(&self.root(), &other.root())
    }
    pub fn is_root(&self) -> bool {
        self.parent().is_none()
    }
    pub fn root(self: &Rc<Self>) -> Node<T> {
        let mut n = self.clone();
        while let Some(p) = n.parent() {
            n = p;
        }
        n
    }
    pub fn level(&self) -> usize {
        std::iter::successors(self.parent(), |n| n.parent()).count()
    }
    pub fn depth(self: &Rc<Self>) -> usize {
        let mut stack = vec![(self.clone(), 0)];
        let mut depth = 0;
        while let Some((node, d)) = stack.pop() {
            depth = depth.max(d);
            node.load_children();
            stack.extend(node.children.borrow().iter().map(|c| (c.clone(), d + 1)));
        }
        depth
    }
    pub fn preorder(self: &Rc<Self>) -> impl Iterator<Item = Node<T>> {
        let mut stack = vec![self.clone()];
        std::iter::from_fn(move || {
            let n = stack.pop()?;
            n.load_children();
            stack.extend(n.children.borrow().iter().rev().cloned());
            Some(n)
        })
    }
    pub fn postorder(self: &Rc<Self>) -> impl Iterator<Item = Node<T>> {
        let mut stack = vec![(self.clone(), false)];
        std::iter::from_fn(move || {
            loop {
                let (node, visited) = stack.pop()?;
                if visited {
                    return Some(node);
                }
                stack.push((node.clone(), true));
                node.load_children();
                stack.extend(
                    node.children
                        .borrow()
                        .iter()
                        .rev()
                        .map(|c| (c.clone(), false)),
                );
            }
        })
    }
    pub fn breadth_first(self: &Rc<Self>) -> impl Iterator<Item = Node<T>> {
        let mut queue = VecDeque::from([self.clone()]);
        std::iter::from_fn(move || {
            let n = queue.pop_front()?;
            n.load_children();
            queue.extend(n.children.borrow().iter().cloned());
            Some(n)
        })
    }
    pub fn path_from_ancestor(self: &Rc<Self>, ancestor: &Node<T>) -> Option<TreePath<T>> {
        let mut path = self.path();
        let i = path.iter().position(|n| Rc::ptr_eq(n, ancestor))?;
        Some(path.split_off(i))
    }
    pub fn is_node_child(&self, node: &Node<T>) -> bool {
        self.index(node).is_some()
    }
    pub fn first_child(&self) -> Option<Node<T>> {
        self.child(0)
    }
    pub fn last_child(&self) -> Option<Node<T>> {
        self.load_children();
        self.children.borrow().last().cloned()
    }
    pub fn child_after(&self, node: &Node<T>) -> Option<Node<T>> {
        self.child(self.index(node)? + 1)
    }
    pub fn child_before(&self, node: &Node<T>) -> Option<Node<T>> {
        self.child(self.index(node)?.checked_sub(1)?)
    }
    pub fn is_node_sibling(self: &Rc<Self>, node: &Node<T>) -> bool {
        Rc::ptr_eq(self, node) || self.parent().is_some_and(|p| p.is_node_child(node))
    }
    pub fn sibling_count(&self) -> usize {
        self.parent().map_or(1, |p| p.child_count())
    }
    pub fn next_sibling(self: &Rc<Self>) -> Option<Node<T>> {
        self.parent()?.child_after(self)
    }
    pub fn previous_sibling(self: &Rc<Self>) -> Option<Node<T>> {
        self.parent()?.child_before(self)
    }
    pub fn is_leaf(&self) -> bool {
        if self.dynamic.get() {
            !self.allows_children()
        } else {
            self.child_count() == 0
        }
    }
    pub fn first_leaf(self: &Rc<Self>) -> Node<T> {
        let mut n = self.clone();
        while let Some(c) = n.first_child() {
            n = c;
        }
        n
    }
    pub fn last_leaf(self: &Rc<Self>) -> Node<T> {
        let mut n = self.clone();
        while let Some(c) = n.last_child() {
            n = c;
        }
        n
    }
    pub fn next_leaf(self: &Rc<Self>) -> Option<Node<T>> {
        let mut n = self.clone();
        loop {
            if let Some(s) = n.next_sibling() {
                return Some(s.first_leaf());
            }
            n = n.parent()?;
        }
    }
    pub fn previous_leaf(self: &Rc<Self>) -> Option<Node<T>> {
        let mut n = self.clone();
        loop {
            if let Some(s) = n.previous_sibling() {
                return Some(s.last_leaf());
            }
            n = n.parent()?;
        }
    }
    pub fn leaf_count(self: &Rc<Self>) -> usize {
        self.preorder().filter(|n| n.is_leaf()).count()
    }
    pub fn next_node(self: &Rc<Self>) -> Option<Node<T>> {
        if let Some(child) = self.first_child() {
            return Some(child);
        }
        let mut n = self.clone();
        loop {
            if let Some(s) = n.next_sibling() {
                return Some(s);
            }
            n = n.parent()?;
        }
    }
    pub fn previous_node(self: &Rc<Self>) -> Option<Node<T>> {
        self.previous_sibling()
            .map(|n| n.last_leaf())
            .or_else(|| self.parent())
    }
    pub fn shallow_clone(&self) -> Node<T> {
        Self::with_object(self.user_object(), self.allows_children())
    }
}
impl<T> DefaultTreeModel<T> {
    pub fn set_root(&mut self, root: Node<T>) {
        self.root = root;
        self.reload();
    }
    pub fn reload(&self) {
        self.reload_node(&self.root)
    }
    pub fn reload_node(&self, node: &Node<T>) {
        self.events
            .fire(TreeModelEvent::StructureChanged(node.path()));
    }
    pub fn value_for_path_changed(&self, path: &[Node<T>], value: T) {
        if let Some(node) = path.last() {
            node.set_user_object(value);
            self.node_changed(node)
        }
    }
    pub fn node_changed(&self, node: &Node<T>) {
        if self.root.is_node_descendant(node) {
            self.events.fire(TreeModelEvent::Changed(node.path()));
        }
    }
}

pub trait TreeNode<T> {
    fn parent(&self) -> Option<Node<T>>;
    fn child(&self, index: usize) -> Option<Node<T>>;
    fn child_count(&self) -> usize;
    fn index(&self, child: &Node<T>) -> Option<usize>;
    fn allows_children(&self) -> bool;
    fn is_leaf(&self) -> bool;
    fn children(&self) -> Vec<Node<T>>;
}
impl<T> TreeNode<T> for Node<T> {
    fn parent(&self) -> Option<Node<T>> {
        self.as_ref().parent()
    }
    fn child(&self, index: usize) -> Option<Node<T>> {
        self.as_ref().child(index)
    }
    fn child_count(&self) -> usize {
        self.as_ref().child_count()
    }
    fn index(&self, child: &Node<T>) -> Option<usize> {
        self.as_ref().index(child)
    }
    fn allows_children(&self) -> bool {
        self.as_ref().allows_children()
    }
    fn is_leaf(&self) -> bool {
        self.as_ref().is_leaf()
    }
    fn children(&self) -> Vec<Node<T>> {
        self.as_ref().children()
    }
}
pub trait MutableTreeNode<T>: TreeNode<T> {
    fn set_user_object(&self, value: T);
    fn insert_child(&self, child: Node<T>, index: usize) -> Result<(), TreeError>;
    fn remove_child(&self, index: usize) -> Result<Node<T>, TreeError>;
    fn detach_from_parent(&self);
}
impl<T> MutableTreeNode<T> for Node<T> {
    fn set_user_object(&self, value: T) {
        self.as_ref().set_user_object(value)
    }
    fn insert_child(&self, child: Node<T>, index: usize) -> Result<(), TreeError> {
        self.insert(child, index)
    }
    fn remove_child(&self, index: usize) -> Result<Node<T>, TreeError> {
        self.remove(index)
    }
    fn detach_from_parent(&self) {
        self.remove_from_parent()
    }
}
pub trait TreeModel<T> {
    fn value_for_path_changed(&self, path: &[Node<T>], value: T);
    fn root(&self) -> Node<T>;
    fn is_leaf(&self, node: &Node<T>) -> bool;
    fn child(&self, parent: &Node<T>, i: usize) -> Option<Node<T>> {
        parent.child(i)
    }
    fn child_count(&self, parent: &Node<T>) -> usize {
        parent.child_count()
    }
    fn index_of_child(&self, parent: &Node<T>, child: &Node<T>) -> Option<usize> {
        parent.index(child)
    }
}
impl<T> TreeModel<T> for DefaultTreeModel<T> {
    fn value_for_path_changed(&self, path: &[Node<T>], value: T) {
        DefaultTreeModel::value_for_path_changed(self, path, value)
    }
    fn root(&self) -> Node<T> {
        self.root.clone()
    }
    fn is_leaf(&self, node: &Node<T>) -> bool {
        DefaultTreeModel::is_leaf(self, node)
    }
}
