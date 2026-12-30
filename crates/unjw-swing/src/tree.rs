use super::{EventListenerList, Rc};
use std::{cell::RefCell, rc::Weak};

pub type Node<T> = Rc<DefaultMutableTreeNode<T>>;
pub type TreePath<T> = Vec<Node<T>>;
pub struct DefaultMutableTreeNode<T> {
    pub value: T,
    parent: RefCell<Weak<Self>>,
    children: RefCell<Vec<Node<T>>>,
    allows_children: bool,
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
        Rc::new(Self {
            value,
            allows_children,
            parent: Default::default(),
            children: Default::default(),
        })
    }
    pub fn parent(&self) -> Option<Node<T>> {
        self.parent.borrow().upgrade()
    }
    pub fn child(&self, index: usize) -> Option<Node<T>> {
        self.children.borrow().get(index).cloned()
    }
    pub fn child_count(&self) -> usize {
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
            !node.allows_children
        } else {
            node.child_count() == 0
        }
    }
    pub fn insert(&self, child: Node<T>, parent: &Node<T>, index: usize) -> Result<(), TreeError> {
        let path = parent.path();
        let cycle = path.iter().any(|node| Rc::ptr_eq(node, &child));
        let same = child.parent().is_some_and(|old| Rc::ptr_eq(&old, parent));
        validate_insert(
            parent.allows_children,
            cycle,
            same,
            parent.child_count(),
            index,
        )?;
        child.detach();
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().insert(index, child.clone());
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
