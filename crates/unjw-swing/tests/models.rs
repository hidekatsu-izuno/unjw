use std::{cell::RefCell, rc::Rc};
use unjw_swing::*;

#[test]
fn range_events() {
    assert!(DefaultBoundedRangeModel::new(i32::MAX, 1, 0, i32::MAX).is_none());
    let mut range = DefaultBoundedRangeModel::new(0, 2, 0, 10).unwrap();
    let log = Rc::new(RefCell::new(Vec::new()));
    let add = |label| {
        let log = log.clone();
        range
            .changes
            .add(move |r| log.borrow_mut().push((label, r.value)))
    };
    add(1);
    let second = add(2);
    range.set_value(12);
    range.set_value(13);
    range.changes.remove(&second);
    range.set_minimum(11);
    assert_eq!(*log.borrow(), [(2, 8), (1, 8), (1, 11)]);
    range.set_maximum(-10);
    assert_eq!(
        range.state(),
        Range {
            min: -10,
            max: -10,
            value: -10,
            extent: 0,
            adjusting: false
        }
    );
}

#[test]
fn list_and_combo() {
    let mut items = DefaultListModel::default();
    items.add_all(0, vec!["one", "two"]);
    assert_eq!(items.remove(0), "one");
    assert_eq!(items.items(), ["two"]);
    let mut combo = DefaultComboBoxModel::default();
    let events = Rc::new(RefCell::new(vec![]));
    let log = events.clone();
    combo.list().events.add(move |e| log.borrow_mut().push(*e));
    combo.add(Rc::new("one"));
    combo.add(Rc::new("two"));
    combo.remove(0);
    assert_eq!(combo.selected().map(|x| **x), Some("two"));
    use ListDataEvent::*;
    assert_eq!(
        *events.borrow(),
        [
            Added(0, 0),
            SelectionChanged,
            Added(1, 1),
            SelectionChanged,
            Removed(0, 0)
        ]
    );
}
#[test]
fn selection() {
    let mut m = DefaultListSelectionModel::default();
    let log = Rc::new(RefCell::new(vec![]));
    let events = log.clone();
    m.events
        .add(move |e| events.borrow_mut().push((e.first, e.last, e.adjusting)));
    m.set_adjusting(true);
    m.set_interval(6, 3);
    m.remove_interval(4, 5);
    m.set_adjusting(false);
    assert_eq!(m.selected().iter().copied().collect::<Vec<_>>(), [3, 6]);
    assert_eq!(log.borrow().last(), Some(&(3, 6, false)));
    m.set_mode(SelectionMode::SingleInterval);
    m.add_interval(4, 7);
    m.remove_interval(5, 6);
    assert_eq!(m.selected().last(), Some(&4));
}
#[test]
fn table() {
    let mut m = DefaultTableModel::new(1, 2);
    m.set_value_at(Some("hello"), 0, 1);
    m.insert_row(0, vec![Some("a")]);
    m.insert_row(1, vec![Some("b")]);
    m.move_row(0, 1, 1);
    assert_eq!(
        m.rows(),
        [
            vec![None, Some("hello")],
            vec![Some("a"), None],
            vec![Some("b"), None]
        ]
    );
    assert_eq!(m.column_name(26), "AA");
    assert_eq!(m.column_name(701), "ZZ");
}
#[test]
fn tree() {
    let root = DefaultMutableTreeNode::new("root", true);
    let child = DefaultMutableTreeNode::new("child", true);
    let leaf = DefaultMutableTreeNode::new("leaf", false);
    let m = DefaultTreeModel::new(root.clone());
    m.insert(child.clone(), &root, 0).unwrap();
    m.insert(leaf.clone(), &child, 0).unwrap();
    assert_eq!(m.insert(root.clone(), &child, 0), Err(TreeError::Cycle));
    assert_eq!(m.insert(child.clone(), &leaf, 0), Err(TreeError::Leaf));
    assert_eq!(leaf.path().len(), 3);
    m.insert(leaf.clone(), &root, 0).unwrap();
    assert_eq!(child.child_count(), 0);
    assert_eq!(root.child(0).unwrap().value, "leaf");
    m.remove(&leaf).unwrap();
    assert!(leaf.parent().is_none());
}
