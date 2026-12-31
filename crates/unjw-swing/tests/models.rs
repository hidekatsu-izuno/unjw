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
    assert_eq!(*root.child(0).unwrap().user_object(), "leaf");
    m.remove(&leaf).unwrap();
    assert!(leaf.parent().is_none());
}
#[test]
fn text_history() {
    let mut doc = PlainDocument::default();
    doc.insert(0, &"𠮷\na".encode_utf16().collect::<Vec<_>>())
        .unwrap();
    assert_eq!(doc.line_starts().collect::<Vec<_>>(), [0, 3]);
    doc.remove(0, 2).unwrap();
    assert!(doc.undo());
    assert_eq!(doc.text().len(), 4);
    assert!(doc.redo());
    assert_eq!(doc.text(), [10, 97]);
    assert!(doc.undo());
    doc.filter_newlines = true;
    doc.insert(4, &[10]).unwrap();
    assert!(!doc.redo());
    assert_eq!(doc.text()[4], 32);
    doc.set_history_limit(Some(1));
    assert!(doc.undo());
    assert!(!doc.undo());
    assert!(doc.redo());
}
#[test]
fn layout() {
    let children = [
        SizeRequirements::new(10, 20, 30, 0.),
        SizeRequirements::new(10, 20, 30, 1.),
    ];
    assert_eq!(
        SizeRequirements::aligned(&children),
        SizeRequirements::new(20, 40, 60, 0.5)
    );
    assert_eq!(
        SizeRequirements::tiled_positions(30, &children, false),
        [
            Allocation {
                offset: 15,
                span: 15
            },
            Allocation {
                offset: 0,
                span: 15
            }
        ]
    );
    assert_eq!(
        SizeRequirements::tiled_positions(50, &children, true)[1],
        Allocation {
            offset: 25,
            span: 25
        }
    );
}
#[test]
fn button_events() {
    for (mut b, expected) in [
        (DefaultButtonModel::default(), "ccac"),
        (DefaultButtonModel::toggle(), "cccica"),
    ] {
        let log = Rc::new(RefCell::new(String::new()));
        let events = log.clone();
        b.events.add(move |e| {
            events.borrow_mut().push(match e {
                ButtonEvent::Change(_) => 'c',
                ButtonEvent::Item(_) => 'i',
                ButtonEvent::Action { .. } => 'a',
            })
        });
        b.set_armed(true);
        b.set_pressed(true, 0, 0);
        b.set_pressed(false, 1, 0);
        assert_eq!(*log.borrow(), expected);
        b.set_pressed(true, 2, 0);
        b.set_enabled(false);
        b.set_pressed(false, 3, 0);
        assert!(!b.state().pressed && !b.state().armed);
        assert_eq!(log.borrow().matches('a').count(), 1);
    }
}

#[test]
fn single_selection_sentinel_and_events() {
    let mut model = DefaultSingleSelectionModel::default();
    let received = Rc::new(RefCell::new(Vec::new()));
    let log = received.clone();
    model
        .changes
        .add(move |&index| log.borrow_mut().push(index));
    assert!(!model.is_selected());
    model.set_selected_index(0);
    model.set_selected_index(0);
    model.set_selected_index(-2);
    assert!(model.is_selected());
    model.clear_selection();
    model.clear_selection();
    assert_eq!(model.selected_index(), -1);
    assert_eq!(*received.borrow(), [0, -2, -1]);
}

#[test]
fn guest_list_transitions() {
    use ListEdit::*;
    let update =
        |op: ListEdit, index, before, after| list_transition(op as i32, index, before, after);
    assert_eq!(update(Splice, 2, 3, 6), (1, 2, 4));
    assert_eq!(update(Splice, 2, 6, 3), (2, 2, 4));
    assert_eq!(update(Resize, 0, 5, 2), (2, 2, 4));
    assert_eq!(update(Resize, 0, 3, 3), (-1, 0, 0));
    assert_eq!(update(Replace, 2, 4, 4), (0, 2, 2));
    assert_eq!(update(Selection, 0, 1, 1), (0, -1, -1));
    assert_eq!(update(AfterAppend, 1, 0, 1).0, 0);
    assert_eq!(update(AfterAppend, 0, 0, 1).0, -2);
    assert_eq!(update(BeforeRemoval, 0, 1, 0).0, -1);
    assert_eq!(update(BeforeRemoval, 0, 2, 0).0, 1);
    assert_eq!(update(BeforeRemoval, 2, 3, 0).0, 1);
}

#[test]
fn table_moves_match_row_rotations() {
    for rows in 1..=7 {
        for from in 0..rows {
            for end in from..rows {
                for to in 0..rows - (end - from) {
                    let change =
                        TableChange::new(TableEdit::Move as i32, rows, 2, from, end, to).unwrap();
                    let mut expected: Vec<_> = (0..rows).collect();
                    let moved: Vec<_> = expected.drain(from as usize..=end as usize).collect();
                    expected.splice(to as usize..to as usize, moved);
                    for (row, src) in expected.into_iter().enumerate() {
                        assert_eq!(change.source(row as i32, 1), Some(2 * src + 1));
                    }
                }
            }
        }
    }
    assert!(TableChange::new(TableEdit::Init as i32, 0, 0, i32::MAX, 2, 0).is_none());
    assert!(TableChange::new(TableEdit::Move as i32, 2, 1, 0, 1, 1).is_none());
    let add = TableChange::new(TableEdit::Insert as i32, 2, 1, 1, 0, 0).unwrap();
    assert_eq!(add.source(1, 0), None);
    assert_eq!(add.source(2, 0), Some(1));
}

#[test]
fn tree_insert_checks_destination_after_detach() {
    assert_eq!(tree_insert_status(1, 0, 1, 2, 1), 0);
    assert_eq!(tree_insert_status(1, 0, 1, 2, 2), 3);
    assert_eq!(tree_insert_status(1, 0, 0, 2, -1), 3);
    assert_eq!(tree_insert_status(0, 0, 0, 0, 0), 1);
    assert_eq!(tree_insert_status(1, 1, 0, 0, 0), 2);
}

#[test]
fn compact_selection_snapshots() {
    let run = |state: &[i32], name: &str, a, b, c| {
        let op = SELECTION_METHODS
            .iter()
            .position(|&(n, _)| name == n)
            .unwrap();
        selection_update(state, op as i32, a, b, c).unwrap()
    };
    let empty = run(&[], "<init>", 0, 0, 0).state;
    let full = run(&empty, "setSelectionInterval", 1, 1_000_000_000, 0);
    assert_eq!(full.state.len(), 9);
    let split = run(&full.state, "removeSelectionInterval", 3, 999_999_998, 0);
    assert_eq!(split.state.len(), 11);
    assert_eq!(
        run(&split.state, "getSelectedIndices", 0, 0, 0)
            .indices
            .unwrap()
            .into_iter()
            .flat_map(|(x, y)| x..=y)
            .collect::<Vec<_>>(),
        [1, 2, 999_999_999, 1_000_000_000]
    );
    let merged = run(&split.state, "removeIndexInterval", 3, 999_999_998, 0);
    assert_eq!(
        run(&merged.state, "getSelectedIndices", 0, 0, 0)
            .indices
            .unwrap()
            .into_iter()
            .flat_map(|(x, y)| x..=y)
            .collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );
    assert_eq!(
        run(&full.state, "getSelectedItemsCount", 0, 0, 0).result,
        1_000_000_000
    );
}

#[test]
fn rectangle_difference_preserves_covered_area() {
    let r = Rectangle::new(0, 0, 6, 5);
    for x in -3..=7 {
        for y in -3..=6 {
            let b = Rectangle::new(x, y, 3, 4);
            let clip = r.intersection(b);
            let pieces = r.difference(b);
            if clip.width == 0 || clip.height == 0 {
                assert!(pieces.is_empty());
                continue;
            }
            let mut area = clip.width * clip.height;
            for (i, p) in pieces.iter().enumerate() {
                assert!(r.contains(*p));
                for other in pieces[..i].iter().chain([&clip]) {
                    let shared = p.intersection(*other);
                    assert_eq!(shared.width * shared.height, 0);
                }
                area += p.width * p.height;
            }
            assert_eq!(area, 30);
        }
    }
    assert_eq!(r.inset(1, 2, 3, 4), Rectangle::new(2, 1, 0, 1));
}

#[test]
fn button_release_and_cancellation() {
    let armed_pressed = 8 | 1 | 4;
    assert_eq!(update_button(armed_pressed, 77, 4, 0, 0), (9, 77, 3));
    assert_eq!(update_button(armed_pressed, 77, 4, 0, 1), (13, 77, 5));
    assert_eq!(update_button(armed_pressed | 2, 77, 4, 0, 1), (15, 77, 4));
    assert_eq!(update_button(armed_pressed | 16, 77, 8, 0, 0), (16, 77, 1));
    assert_eq!(update_button(16, 77, 4, 1, 0), (16, 77, 0));
}

#[test]
fn look_and_feel_resources() {
    assert_eq!(INSTALLED.map(Theme::id), ["Metal", "Nimbus"]);
    for theme in INSTALLED {
        assert_eq!(
            theme
                .string("ja_JP", "FileChooser.cancelButtonText")
                .as_deref(),
            Some("取消")
        );
        assert_eq!(
            theme.string("en", "ColorChooser.cmykText").as_deref(),
            Some("CMYK")
        );
        assert_eq!(
            theme.string("en", "ColorChooser.cmykMnemonic").as_deref(),
            Some("77")
        );
        assert_eq!(
            theme
                .string("en", "ColorChooser.cmykDisplayedMnemonicIndex")
                .as_deref(),
            Some("1")
        );
        assert_eq!(theme.string("de", "not.a.key"), None);
    }
}

#[test]
fn document_utf16_and_implicit_line_break() {
    use TextOperation::*;
    let input = vec![0xd83d, 0xde03, 10, 0xd800, 10];
    let run =
        |op: TextOperation, at, n| document_operation(input.clone(), op as i32, at, n, &[], false);
    assert_eq!(run(Read, 3, 3).unwrap().units.unwrap(), [0xd800, 10, 10]);
    assert_eq!(run(Read, 6, 0).unwrap().units.unwrap(), []);
    assert_eq!(run(Read, 5, 2).err(), Some(7));
    assert_eq!(run(Remove, 5, 1).err(), Some(6));
    assert_eq!(run(LineCount, 0, 0).unwrap().value, 3);
    assert_eq!(run(LineStart, 1, 0).unwrap().value, 3);
    assert_eq!(run(LineEnd, 2, 0).unwrap().value, 5);
    assert_eq!(run(LineOfOffset, 2, 0).unwrap().value, 0);
    assert_eq!(run(LineOfOffset, 5, 0).unwrap().value, 2);
    assert_eq!(run(LineStart, -1, 0).err(), Some(-1));
    let filtered = document_operation(vec![], Insert as i32, 0, 0, &[65, 10, 66], true).unwrap();
    assert_eq!(filtered.units.unwrap(), [65, 32, 66]);
}

#[test]
fn caret_preserves_direction_and_bounds() {
    use unjw_swing::{CaretOperation::*, update_caret};
    assert_eq!(update_caret(Move as i32, 6, 4, 4, 1, 0), (4, 1, 1, 4, 0));
    assert_eq!(update_caret(Set as i32, 6, 4, 1, 7, 0), (4, 1, 1, 4, 1));
    assert_eq!(update_caret(Select as i32, 6, 4, 1, 5, -1), (5, 5, 5, 5, 0));
    assert_eq!(update_caret(Select as i32, 6, 4, 1, -1, 9), (0, 6, 0, 6, 0));
    assert_eq!(update_caret(Read as i32, 2, 4, 1, 0, 0), (2, 1, 1, 2, 0));
}

#[test]
fn paragraph_positions() {
    let doc = PlainDocument::from_units("a\n😀\n".encode_utf16().collect());
    let edges: Vec<_> = doc.element_boundaries().collect();
    assert_eq!(edges, [0, 2, 5, 6]);
    for (pos, expected) in [(-1, 0), (1, 0), (2, 1), (4, 1), (5, 2), (100, 2)] {
        assert_eq!(
            paragraph_index(3, pos, |i| Ok::<_, ()>(edges[i as usize])),
            Ok(expected)
        );
    }
    assert_eq!(shift_position(0, 0, 3), 0);
    assert_eq!(shift_position(3, 3, 2), 5);
    assert_eq!(shift_position(4, 2, -4), 2);
    assert_eq!(shift_position(7, 2, -4), 3);
}

#[test]
fn split_and_merge_preserve_unaffected_lines() {
    assert_eq!(replacement_lines(&[0, 3, 6, 9], 3, 1, 1), 0..0);
    assert_eq!(replacement_lines(&[0, 3, 6, 9], 2, 4, 1), 1..3);
    assert_eq!(replacement_lines(&[0, 3, 6, 9], 4, 4, 0), 1..2);
    assert_eq!(replacement_lines(&[0, 3, 6, 9], 3, 3, 1), 0..2);
    assert_eq!(replacement_lines(&[0, 3, 6, 9], 2, 3, 3), 0..2);
}

#[test]
fn history_limit_bounds() {
    assert_eq!(history_window(5, 2, 3), (0, 3));
    assert_eq!(history_window(6, 3, 3), (1, 4));
    assert_eq!(history_window(6, 6, 3), (3, 6));
    assert_eq!(history_window(2, 2, 0), (2, 2));
    assert_eq!(history_window(2, 1, -1), (0, 2));
}

#[test]
fn column_width_changes() {
    assert_eq!(update_column(0, -5, 0, 0, 0, 0), (0, 0, 0, i32::MAX));
    assert_eq!(update_column(3, 50, 10, 75, 5, 100), (50, 75, 50, 100));
    assert_eq!(update_column(4, 10, 50, 75, 20, 100), (20, 20, 20, 20));
    assert_eq!(update_column(1, 50, 30, 75, 10, 100), (50, 75, 10, 100));
}

#[test]
fn table_column_growth_and_labels() {
    let change = TableChange::new(TableEdit::AddColumn as i32, 2, 3, 4, 0, 0).unwrap();
    assert_eq!((change.rows, change.columns), (4, 4));
    assert_eq!(change.source(1, 2), Some(5));
    assert_eq!(change.source(1, 3), None);
    assert_eq!(change.source(2, 0), None);
    assert_eq!(change.event, Some(TableModelEvent::Structure));
    for (at, label) in [(0, "A"), (25, "Z"), (26, "AA"), (701, "ZZ"), (702, "AAA")] {
        assert_eq!(default_column_name(at), label);
    }
}
