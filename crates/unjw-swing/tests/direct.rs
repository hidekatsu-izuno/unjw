use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};
use unjw_swing::{
    action::*,
    border::*,
    colorchooser::*,
    size_sequence::SizeSequence,
    spinner::*,
    spring::{Spring, UNSET},
    undo::*,
};
#[test]
fn spring_strain() {
    let a = Spring::range(0, 10, 20);
    let b = Spring::range(0, 10, 40);
    let sum = Spring::sum(a.clone(), b.clone());
    assert_eq!(sum.value(), 20);
    sum.set_value(40);
    assert_eq!((a.value(), b.value()), (15, 25));
    sum.set_value(UNSET);
    assert_eq!(sum.value(), 20);
    assert_eq!(Spring::scale(a, -1.5).minimum_value(), -30);
}
#[test]
fn sizes() {
    let mut s = SizeSequence::from_sizes(vec![1, 3, 0, 4]);
    assert_eq!((s.index(0), s.index(4), s.index(8)), (0, 3, 4));
    s.set_size(2, 2);
    s.insert_entries(1, 2, 5);
    s.remove_entries(0, 1);
    assert_eq!(s.sizes(), [5, 5, 3, 2, 4]);
    assert_eq!(s.position(4), 15);
}
#[test]
fn spinners() {
    let mut n = SpinnerNumberModel::new(5, Some(0), Some(10), 3).unwrap();
    let changes = Rc::new(Cell::new(0));
    let log = changes.clone();
    n.model()
        .add_change_listener(move || log.set(log.get() + 1));
    n.set_value(8).unwrap();
    n.set_value(8).unwrap();
    assert_eq!(changes.get(), 1);
    assert_eq!(n.next_value(), None);
    assert_eq!(n.previous_value(), Some(5));
    let mut list = SpinnerListModel::new(vec!["a", "b", "abc"]).unwrap();
    list.set_value("b").unwrap();
    assert_eq!(list.find_next_match("a"), Some(&"abc"));
    let date = SpinnerDateModel::new(10, Some(10), Some(12), 5, |v, _, delta| v + delta).unwrap();
    assert_eq!((date.previous_value(), date.next_value()), (None, Some(11)));
}
#[test]
fn actions() {
    let parent = Rc::new(RefCell::new(ActionMap::default()));
    parent.borrow_mut().put("save", Some(1));
    let mut m = ActionMap::default();
    m.set_parent(Some(parent));
    m.put("save", Some(2));
    assert_eq!(m.get(&"save"), Some(2));
    m.remove(&"save");
    assert_eq!(m.get(&"save"), Some(1));
    let mut a = AbstractAction::<()>::new(Some("write".into()), None);
    a.set_enabled(false);
    assert_eq!(a.value("enabled"), Some(ActionValue::Bool(false)));
}
#[test]
fn undo_state_and_batches() {
    struct Item(i32);
    impl StateEditable for Item {
        type Key = i32;
        type Value = i32;
        fn store_state(&self) -> HashMap<i32, i32> {
            HashMap::from([(1, self.0), (2, 5)])
        }
        fn restore_state(&mut self, s: &HashMap<i32, i32>) {
            assert_eq!(s.len(), 1);
            self.0 = s[&1];
        }
    }
    let item = Rc::new(RefCell::new(Item(1)));
    let manager = Rc::new(RefCell::new(UndoManager::default()));
    let target = manager.clone();
    let mut support = UndoableEditSupport::default();
    support
        .listeners
        .add(move |e| target.borrow_mut().undoable_edit_happened(e));
    support.begin_update();
    support.begin_update();
    for i in 2..=4 {
        let mut edit = StateEdit::new(item.clone(), "increment".into());
        item.borrow_mut().0 = i;
        edit.end();
        support.post_edit(Rc::new(RefCell::new(edit)));
    }
    support.end_update();
    assert!(!manager.borrow().can_undo());
    support.end_update();
    assert_eq!(manager.borrow().undo_presentation_name(), "Undo increment");
    manager.borrow_mut().undo().unwrap();
    assert_eq!(item.borrow().0, 1);
    manager.borrow_mut().redo().unwrap();
    assert_eq!(item.borrow().0, 4);
}
#[test]
fn colors_and_borders() {
    for model in [
        ColorModel::Rgb,
        ColorModel::Hsv,
        ColorModel::Hsl,
        ColorModel::Cmyk,
    ] {
        for c in [0xffff0000, 0xff00ff00, 0xff0000ff, 0xff000000, 0xffffffff] {
            assert_eq!(model.color(model.components(c)), c);
        }
    }
    let border = CompoundBorder {
        outside: Some(Box::new(EmptyBorder(Insets::uniform(3)))),
        inside: Some(Box::new(LineBorder {
            color: 0,
            thickness: 2,
            rounded: false,
        })),
    };
    assert_eq!(border.insets(), Insets::uniform(5));
    assert!(!border.is_opaque());
}
#[test]
fn timer_dispatch() {
    use unjw_swing::timer::*;
    let t = Rc::new(Timer::new(3));
    let mut q = TimerQueue::default();
    t.start(&mut q, 0);
    q.expire(3);
    q.expire(6);
    assert_eq!(q.dispatch(10), 1);
    t.set_coalesce(false);
    q.expire(9);
    q.expire(12);
    assert_eq!(q.dispatch(12), 2);
    q.expire(15);
    t.stop(&mut q);
    assert_eq!(q.dispatch(15), 0);
}
#[test]
fn text_fields() {
    use unjw_swing::text::components::*;
    let mut f = JTextField::new(&"ab\n😀".encode_utf16().collect::<Vec<_>>(), 5);
    assert_eq!(f.text.text().len(), 5);
    assert_eq!(f.text.text()[2], 32);
    f.text.set_caret_position(5).unwrap();
    f.text.move_caret_position(3).unwrap();
    assert_eq!(f.text.selected_text().unwrap().len(), 2);
    f.text.replace_selection(&[65]).unwrap();
    assert_eq!(f.text.text(), [97, 98, 32, 65]);
    let mut p = JPasswordField::new(&[65, 66], 4);
    p.field.text.select_all();
    assert_eq!(p.cut(), None);
}
#[test]
fn menu_paths() {
    use unjw_swing::menu::*;
    let mut manager = MenuSelectionManager::default();
    let root = Rc::new(JMenu::new("Items".into()));
    let item = Rc::new(JMenuItem::new("Open".into()));
    root.add(item.clone());
    manager.set_selected_path(&[root.clone(), root.popup.clone(), item.clone()]);
    assert!(item.is_armed() && root.popup.showing());
    manager.clear_selected_path();
    assert!(!item.is_armed() && !root.popup.showing());
}
#[test]
fn layers_and_frames() {
    use unjw_swing::{desktop::*, panes::*};
    let mut desktop = JDesktopPane::default();
    let a = Rc::new(RefCell::new(JInternalFrame::default()));
    let b = Rc::new(RefCell::new(JInternalFrame::default()));
    a.borrow_mut().show();
    b.borrow_mut().show();
    desktop.add_frame(a.clone(), 0);
    desktop.add_frame(b.clone(), 100);
    assert!(Rc::ptr_eq(&desktop.select_frame(true).unwrap(), &b));
    assert!(Rc::ptr_eq(&desktop.select_frame(true).unwrap(), &a));
    a.borrow_mut().veto = Some(Rc::new(|k, _| k == FrameProperty::Closed));
    a.borrow_mut().do_default_close_action();
    assert!(!a.borrow().is_closed());
    let mut view = JViewport::default();
    view.set_extent_size(Dimension::new(100, 50));
    view.set_view_size(Dimension::new(300, 100));
    view.scroll_rect_to_visible(unjw_swing::Rectangle::new(95, 55, 25, 10), true);
    assert_eq!(view.view_position(), Point { x: 20, y: 15 });
}
#[test]
fn tree_traversal_and_expansion() {
    use unjw_swing::{DefaultMutableTreeNode as Node, DefaultTreeModel, tree_view::JTree};
    let root = Node::new(0, true);
    let a = Node::new(1, true);
    let b = Node::new(2, false);
    let c = Node::new(3, false);
    root.add(a.clone()).unwrap();
    root.add(b.clone()).unwrap();
    a.add(c.clone()).unwrap();
    assert_eq!(
        root.preorder().map(|n| n.value).collect::<Vec<_>>(),
        [0, 1, 3, 2]
    );
    assert_eq!(
        root.breadth_first().map(|n| n.value).collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
    assert_eq!(
        root.postorder().map(|n| n.value).collect::<Vec<_>>(),
        [3, 1, 2, 0]
    );
    assert_eq!(root.depth(), 2);
    assert!(Rc::ptr_eq(&c.next_leaf().unwrap(), &b));
    let mut tree = JTree::new(DefaultTreeModel::new(root));
    tree.set_selection_path(&c.path());
    assert_eq!(tree.selection_rows(), [2]);
    tree.collapse(&a);
    assert_eq!(tree.selection_rows(), [1]);
}
#[test]
fn table_views() {
    use unjw_swing::{DefaultTableModel, table_view::JTable};
    let mut m = DefaultTableModel::new(3, 2);
    for (i, x) in [3, 1, 2].into_iter().enumerate() {
        m.set_value_at(Some(x), i, 0);
    }
    let mut table = JTable::new(m);
    table.sorter.toggle_sort_order(0, &table.model);
    assert_eq!(table.value_at(0, 0), Some(&1));
    table.columns.move_column(0, 1);
    assert_eq!(table.value_at(2, 1), Some(&3));
    table.set_row_height_at(1, 45);
    assert_eq!(table.row_at_point(60), Some(1));
    assert_eq!(table.cell_rect(2, 1, true).y, 61);
}
