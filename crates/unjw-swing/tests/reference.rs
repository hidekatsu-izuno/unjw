//! Compare with the local Java implementation, never the JDK implementation.
use std::{cell::RefCell, fmt::Write, path::Path, process::Command, rc::Rc};
use unjw_swing::*;

fn reference(main: &str, work: &Path) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture = root.join("tests/fixtures").join(format!("{main}.java"));
    assert!(
        Command::new("javac")
            .args(["--release", "8", "-Xlint:-options", "-d"])
            .arg(work)
            .arg(fixture)
            .status()
            .unwrap()
            .success()
    );
    let result = Command::new("java")
        .arg("--patch-module")
        .arg(format!("java.desktop={}/models", work.display()))
        .arg("-cp")
        .arg(work)
        .arg(main)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}
#[test]
#[ignore = "needs javac and java"]
fn compare_models() {
    let work = std::env::temp_dir().join(format!("unjw-swing-models-{}", std::process::id()));
    std::fs::create_dir(&work).unwrap();
    let java = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../java");
    assert!(
        Command::new("javac")
            .current_dir(java)
            .args(["--release", "8", "-Xlint:-options", "-d"])
            .arg(work.join("models"))
            .arg("@swing/swing-models.list")
            .status()
            .unwrap()
            .success()
    );
    let output = Rc::new(RefCell::new(String::new()));
    let mut list = DefaultListModel::default();
    list.add("one");
    list.add("two");
    writeln!(
        output.borrow_mut(),
        "{}/{}",
        list.remove(0),
        list.items()[0]
    )
    .unwrap();
    let mut combo = DefaultComboBoxModel::default();
    combo.add(Rc::new("first"));
    writeln!(output.borrow_mut(), "{}", combo.selected().unwrap()).unwrap();
    let mut r = DefaultBoundedRangeModel::new(0, 2, 0, 10).unwrap();
    let log = output.clone();
    r.changes
        .add(move |e| writeln!(log.borrow_mut(), "change {}", e.value).unwrap());
    r.set_value(12);
    let mut table = DefaultTableModel::new(1, 2);
    let log = output.clone();
    table.events.add(move |e| {
        if let TableModelEvent::Update {
            column: Some(i), ..
        } = e
        {
            writeln!(log.borrow_mut(), "column {i}").unwrap();
        }
    });
    table.set_value_at(Some("hello"), 0, 1);
    writeln!(output.borrow_mut(), "{}", table.rows()[0][1].unwrap()).unwrap();
    let tree = DefaultTreeModel::new(DefaultMutableTreeNode::new("root", true));
    tree.insert(DefaultMutableTreeNode::new("child", true), &tree.root, 0)
        .unwrap();
    writeln!(
        output.borrow_mut(),
        "{}",
        tree.root.child(0).unwrap().user_object()
    )
    .unwrap();
    assert_eq!(*output.borrow(), reference("OptionalSwing", &work));

    output.borrow_mut().clear();
    let mut r = DefaultBoundedRangeModel::default();
    let log = output.clone();
    r.changes.add(move |e| {
        writeln!(
            log.borrow_mut(),
            "{}/{}/{}/{}/{}",
            e.value,
            e.extent,
            e.min,
            e.max,
            e.adjusting
        )
        .unwrap()
    });
    for (value, extent, min, max, adjusting) in [
        (30, 999, 40, 10, true),
        (30, 999, 40, 10, true),
        (i32::MAX - 2, i32::MAX, 0, i32::MAX, false),
        (i32::MIN, i32::MAX, 0, i32::MAX, true),
        (-12, -8, 0, 10, false),
    ] {
        r.set_range_properties(Range {
            value,
            extent,
            min,
            max,
            adjusting,
        });
    }
    r.set_adjusting(true);
    r.set_adjusting(true);
    let count = output.borrow().lines().count();
    writeln!(output.borrow_mut(), "notifications={count}").unwrap();
    assert_eq!(*output.borrow(), reference("SwingRange", &work));
    std::fs::remove_dir_all(work).unwrap();
}

#[test]
#[ignore = "needs javac and java 25 for the local desktop module"]
fn compare_components() {
    use unjw_swing::{
        accessible::{Accessible, AccessibleAction, AccessibleValue, State},
        controls::*,
        text::{
            style::{MutableAttributeSet, SimpleAttributeSet, StyleConstants, Value},
            styled::DefaultStyledDocument,
        },
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let work = std::env::temp_dir().join(format!("unjw-swing-components-{}", std::process::id()));
    std::fs::create_dir(&work).unwrap();
    let output = Command::new("bash")
        .current_dir(&root)
        .args([
            "-ec",
            r#"
        work=$1
        bash tests/compile-swing-reference.sh "$work"
        javac --release 8 -Xlint:-options -d "$work/app" tests/fixtures/SwingDirect.java
        java -Djava.awt.headless=true --patch-module "java.desktop=$work/models:$work/host" \
            -cp "$work/app" javax.swing.SwingHost SwingDirect
    "#,
            "reference",
        ])
        .arg(&work)
        .output()
        .unwrap();
    std::fs::remove_dir_all(work).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut actual = String::new();
    let mut group = ButtonGroup::default();
    let a = JRadioButton::new(Some("a".into()), true).0;
    let b = JRadioButton::new(Some("b".into()), true).0;
    group.add(&a);
    group.add(&b);
    writeln!(actual, "{}/{}", a.is_selected(), b.is_selected()).unwrap();
    b.do_click(0, 0);
    b.do_click(0, 0);
    b.set_selected(false);
    writeln!(actual, "{}/{}", a.is_selected(), b.is_selected()).unwrap();
    group.clear_selection();
    writeln!(actual, "{}", group.selection().is_none()).unwrap();
    let mut check = JCheckBox::new(Some("Save".into()), false);
    check.do_action(0, 0);
    let ctx = check.accessible_context();
    writeln!(
        actual,
        "{}/{}",
        ctx.name.unwrap(),
        ctx.states.contains(&State::Checked)
    )
    .unwrap();
    let bar = JScrollBar::new(Orientation::Vertical, 12, 8, 0, 100).unwrap();
    writeln!(actual, "{}", bar.value_range().max).unwrap();

    let mut doc = DefaultStyledDocument::default();
    doc.insert_string(
        0,
        &"a\nbc\nd\ne".encode_utf16().collect::<Vec<_>>(),
        &Default::default(),
    )
    .unwrap();
    let mut bold = SimpleAttributeSet::default();
    bold.add_attribute(StyleConstants::Bold, Value::Bool(true));
    doc.set_character_attributes(2..4, &bold, true);
    let mark = doc.create_position(3);
    doc.remove(1..6).unwrap();
    for i in 0..3 {
        let text =
            String::from_utf16_lossy(&doc.get_text(0..doc.length()).unwrap()).replace('\n', "|");
        writeln!(
            actual,
            "{text}/{}/{}/{}",
            doc.paragraphs().len(),
            mark.offset(),
            doc.character_element(2).attributes.font().bold
        )
        .unwrap();
        if i == 0 {
            assert!(doc.undo())
        }
        if i == 1 {
            assert!(doc.redo())
        }
    }
    use unjw_swing::table_view::{AutoResizeMode::*, JTable, JTableHeader};
    for (index, mode) in [Off, NextColumn, SubsequentColumns, LastColumn, AllColumns]
        .into_iter()
        .enumerate()
    {
        let mut table = JTable::new(DefaultTableModel::<i32>::new(2, 3));
        let mut header = JTableHeader::default();
        table.set_auto_resize_mode(mode, Some(&mut header));
        table.component.bounds = Rectangle::new(0, 0, 251, 60);
        for (i, c) in table.columns.columns.iter_mut().enumerate() {
            let i = i as i32;
            c.set_preferred_width(60 + 12 * i);
            c.set_min_width(20 + 3 * i);
            c.set_max_width(98 + 28 * i);
        }
        table.do_layout(Some(&header), false);
        header.resize(&mut table, 0, 96);
        table.do_layout(Some(&header), false);
        for (i, c) in table.columns.columns.iter().enumerate() {
            writeln!(
                actual,
                "{index}/{i}/{}/{}",
                c.widths.width, c.widths.preferred
            )
            .unwrap();
        }
    }
    use unjw_swing::{
        border::{EmptyBorder, Insets},
        cells::{CellValue, DefaultCellEditor, EditorComponent},
    };
    let mut grid = JTable::new(DefaultTableModel::<String>::new(0, 2));
    for (r, k) in ["c", "a", "b"].into_iter().enumerate() {
        grid.insert_row(r, vec![Some(k.into()), Some((r + 1).to_string())]);
    }
    grid.component.bounds = Rectangle::new(0, 0, 209, 99);
    grid.component.set_border(Some(Rc::new(EmptyBorder(Insets {
        top: 2,
        left: 3,
        bottom: 4,
        right: 5,
    }))));
    grid.left_to_right = false;
    grid.set_row_height_at(0, 23);
    grid.change_selection(0, 1, false, false);
    let editor = Rc::new(RefCell::new(DefaultCellEditor::<String>::new(
        EditorComponent::Text(Default::default()),
    )));
    assert!(grid.edit_cell_at(
        0,
        1,
        None,
        editor.clone(),
        |v| CellValue::Item(v.cloned().map(Rc::new)),
        |v| match v {
            CellValue::Text(text) => String::from_utf16(&text).ok(),
            _ => None,
        }
    ));
    editor
        .borrow_mut()
        .set_value(CellValue::Text("updated".encode_utf16().collect()));
    grid.toggle_sort_order(0);
    writeln!(
        actual,
        "{}/{}",
        grid.editing_cell().unwrap().0,
        grid.rows.lead().unwrap()
    )
    .unwrap();
    assert!(grid.stop_cell_editing());
    writeln!(actual, "{}", grid.value_at(2, 1).unwrap()).unwrap();
    for r in -1..=3 {
        for c in -1..=2 {
            let b = grid.cell_bounds(r, c, false);
            writeln!(actual, "{}/{}/{}/{}", b.x, b.y, b.width, b.height).unwrap();
        }
    }
    use unjw_swing::panes::Scrollable;
    for x in [55, 79, 89, 130] {
        let r = Rectangle::new(x, x - 55, 74, 31);
        for axis in [Orientation::Vertical, Orientation::Horizontal] {
            for direction in [-1, 1] {
                writeln!(
                    actual,
                    "{}/{}",
                    grid.unit_increment(r, axis, direction),
                    grid.block_increment(r, axis, direction)
                )
                .unwrap();
            }
        }
    }
    use unjw_swing::text::components::{DefaultCaret, JTextArea, UpdatePolicy::*};
    let mut area = JTextArea::new(&[97; 5], 0, 0);
    area.text.set_caret(DefaultCaret::default());
    area.text.select(1, 4);
    for policy in [UpdateWhenOnEdt, AlwaysUpdate, NeverUpdate] {
        area.text.caret.set_update_policy(policy);
        area.text
            .edit_document(false, |doc| doc.insert(0, &[120]))
            .unwrap();
        writeln!(
            actual,
            "{}/{}",
            area.text.caret.mark(),
            area.text.caret.dot()
        )
        .unwrap();
        area.text
            .edit_document(false, |doc| doc.remove(0, 2))
            .unwrap();
        writeln!(
            actual,
            "{}/{}",
            area.text.caret.mark(),
            area.text.caret.dot()
        )
        .unwrap();
    }
    let mut pane = unjw_swing::text::editor::JTextPane::default();
    pane.replace_selection(&"abcd".encode_utf16().collect::<Vec<_>>())
        .unwrap();
    pane.select(1, 3);
    for key in [
        "font-bold",
        "font-size-18",
        "font-underline",
        "center-justify",
        "insert-break",
    ] {
        assert!(pane.perform_style_action(key).unwrap());
    }
    pane.replace_selection(&[88]).unwrap();
    let styled = &pane.document;
    for (i, unit) in styled
        .get_text(0..styled.length())
        .unwrap()
        .iter()
        .enumerate()
    {
        let attrs = &styled.character_element(i).attributes;
        writeln!(
            actual,
            "{unit}/{}/{}/{}/{}",
            attrs.font().bold,
            attrs.font().size,
            attrs.flag(StyleConstants::Underline),
            styled
                .paragraph_element(i)
                .attributes
                .integer(StyleConstants::Alignment)
        )
        .unwrap();
    }
    use unjw_swing::text::formatter::{
        DefaultFormatterFactory, JFormattedTextField, MaskFormatter,
    };
    for overwrite in [true, false] {
        let mut mask = MaskFormatter::new(&"##-##".encode_utf16().collect::<Vec<_>>());
        mask.base.overwrite_mode = overwrite;
        mask.base.commits_on_valid_edit = true;
        let mut f = JFormattedTextField::new(
            DefaultFormatterFactory::new(Rc::new(mask)),
            Some("12-34".encode_utf16().collect()),
        );
        f.field.text.select(3, 3);
        for delete in [true, false] {
            if delete {
                assert!(f.delete_range(2..3))
            } else {
                assert!(f.replace_selection(&[57]))
            }
            writeln!(
                actual,
                "{}/{}/{}/{}",
                String::from_utf16_lossy(f.field.text.text()),
                f.field.text.caret.dot(),
                f.edit_valid(),
                String::from_utf16_lossy(f.value().unwrap())
            )
            .unwrap();
        }
    }
    {
        use unjw_swing::{
            border::{EmptyBorder, Insets},
            cells::ListCellRenderer,
            choice::JList,
            controls::JLabel,
            panes::{Dimension, Point},
            plaf::{ListUI, basic::BasicListUI},
            utilities::FontMetrics,
        };
        struct Metrics;
        impl FontMetrics for Metrics {
            fn width(&self, _: &str) -> i32 {
                22
            }
            fn height(&self) -> i32 {
                10
            }
            fn ascent(&self) -> i32 {
                8
            }
            fn icon_size(&self, _: usize) -> Dimension {
                Dimension::default()
            }
        }
        struct Rows(JLabel);
        impl ListCellRenderer<i32> for Rows {
            fn render(&mut self, h: &i32, _: usize, _: bool, _: bool) -> &JLabel {
                self.0.component.border = Some(Rc::new(EmptyBorder(Insets {
                    top: *h - 10,
                    ..Default::default()
                })));
                &self.0
            }
        }
        let mut list = JList::new(vec![12, 30, 18]);
        list.component.bounds = Rectangle::new(0, 0, 100, 60);
        list.set_cell_renderer(Some(Rc::new(RefCell::new(Rows(JLabel::new(
            Some("row".into()),
            None,
            Default::default(),
        ))))));
        let ui = BasicListUI {
            metrics: &Metrics,
            selection_foreground: 0,
            selection_background: 0,
        };
        let view = list.viewport(&ui, Dimension::new(100, 20), None);
        for y in [0, 11, 12, 30, 41, 42, 59] {
            let row = ui.location_to_index(&list, Point { x: 0, y }).unwrap();
            let b = ui.cell_bounds(&list, row, row).unwrap();
            let inc = view.unit_increment(Rectangle::new(0, y, 100, 20), Orientation::Vertical, 1);
            writeln!(actual, "{row}/{}/{}/{inc}", b.y, b.height).unwrap()
        }
    }
    for inverted in [false, true] {
        use unjw_swing::{
            controls::{JScrollBar, JSlider},
            panes::{Dimension, JScrollPane},
            plaf::basic::{BasicScrollBarUI, BasicScrollPaneUI, BasicSliderUI},
        };
        let mut slider = JSlider::default();
        slider.minor_tick_spacing = 5;
        slider.inverted = inverted;
        slider.snap_to_ticks = inverted;
        let mut bar = JScrollBar::new(Orientation::Horizontal, 25, 10, 0, 100).unwrap();
        for name in [
            "positiveUnitIncrement",
            "positiveBlockIncrement",
            "negativeUnitIncrement",
            "negativeBlockIncrement",
            "minScroll",
            "maxScroll",
        ] {
            assert!(BasicSliderUI::default().perform_action(&mut slider, name));
            assert!(BasicScrollBarUI::default().perform_action(&mut bar, name));
            writeln!(actual, "{}/{}", slider.value(), bar.value()).unwrap()
        }
        let mut scroll = JScrollPane::default();
        scroll.left_to_right = !inverted;
        scroll.viewport.set_extent_size(Dimension::new(60, 30));
        scroll.viewport.set_view_size(Dimension::new(220, 90));
        let ui = BasicScrollPaneUI {
            viewport_border: None,
        };
        for name in [
            "scrollHome",
            "scrollRight",
            "unitScrollLeft",
            "scrollDown",
            "scrollEnd",
            "unitScrollUp",
            "scrollLeft",
        ] {
            assert!(ui.perform_action(&mut scroll, name, None));
            let p = scroll.viewport.view_position();
            writeln!(actual, "{}/{}", p.x, p.y).unwrap();
        }
    }
    {
        use unjw_swing::{
            choice::JList,
            plaf::basic::{BasicTransferable, TransferData},
            table_view::JTable,
            transfer::Transferable,
            tree_view::JTree,
        };
        let mut list = JList::new(vec!["a < b & c", "skip", "<html>ok</html>"]);
        list.set_selected_indices(&[0, 2]);
        let mut model = DefaultTableModel::new(2, 2);
        for (i, row) in [["b", "1"], ["a", "2"]].into_iter().enumerate() {
            for (j, value) in row.into_iter().enumerate() {
                model.set_value_at(Some(value), i, j)
            }
        }
        let mut table = JTable::new(model);
        table.toggle_sort_order(0);
        table.columns.move_column(1, 0);
        table.rows.set_interval(0, 1);
        let mut tree = JTree::from_children(
            "root",
            ["First", "Second", "Third"]
                .into_iter()
                .map(DynamicUtilTreeNode::leaf)
                .collect(),
        );
        tree.set_selection_rows(&[2, 0]);
        for export in [
            BasicTransferable::from_list(&list),
            BasicTransferable::from_table(&table),
            BasicTransferable::from_tree(&tree),
        ] {
            let transfer = export.unwrap();
            for mime in ["text/plain", "text/html"] {
                let TransferData::String(text) = transfer
                    .data(&format!("{mime};class=java.lang.String"))
                    .unwrap()
                else {
                    unreachable!()
                };
                writeln!(actual, "{text}").unwrap();
            }
        }
    }
    {
        use unjw_swing::text::{
            editor::JTextPane,
            style::{AttributeSet, StyleConstants, Value},
        };
        let mut p = JTextPane::default();
        for i in 0..6 {
            match i {
                0 => p
                    .document
                    .insert_string(0, &[97, 98, 99], &Default::default())
                    .unwrap(),
                1 => p.select(1, 3),
                2 => p
                    .document
                    .insert_string(0, &[100], &Default::default())
                    .unwrap(),
                3 => p.document.remove(1..3).unwrap(),
                4 => assert!(p.document.undo()),
                _ => assert!(p.document.redo()),
            }
            writeln!(actual, "{}/{}", p.caret.mark(), p.caret.dot()).unwrap();
        }
        p.insert_icon(12).unwrap();
        p.select(1, 2);
        let mut dest = JTextPane::default();
        let pasted = dest
            .paste_transfer(&p.copy_selection().unwrap().unwrap())
            .unwrap();
        let attrs = &dest.document.character_element(0).attributes;
        writeln!(
            actual,
            "{pasted}/{}",
            matches!(
                attrs.get_attribute(&StyleConstants::Icon),
                Some(Value::Object(12))
            )
        )
        .unwrap();
        let mut typed = JTextPane::default();
        typed
            .document
            .insert_string(0, &[97, 98, 99], &Default::default())
            .unwrap();
        typed.select(2, 2);
        let mut bold = unjw_swing::text::style::SimpleAttributeSet::default();
        unjw_swing::text::style::MutableAttributeSet::add_attribute(
            &mut bold,
            StyleConstants::Bold,
            Value::Bool(true),
        );
        typed.document.set_character_attributes(1..2, &bold, true);
        writeln!(
            actual,
            "{}",
            typed.input_attributes().flag(StyleConstants::Bold)
        )
        .unwrap();
        typed.replace_selection(&[120]).unwrap();
        writeln!(
            actual,
            "{}",
            typed
                .document
                .character_element(2)
                .attributes
                .flag(StyleConstants::Bold)
        )
        .unwrap();
        typed.set_document(Default::default());
        writeln!(
            actual,
            "{}",
            typed.input_attributes().flag(StyleConstants::Bold)
        )
        .unwrap();
    }
    {
        use unjw_swing::{
            accessible::{Accessible, AccessibleAction, AccessibleValue, Role},
            spinner::{JSpinner, SpinnerNumberModel},
            text::editor::JEditorPane,
            windows::{JOptionPane, MessageType},
        };
        let mut spinner = JSpinner::new(SpinnerNumberModel::new(3, Some(1), Some(5), 2).unwrap());
        writeln!(
            actual,
            "{}",
            spinner.accessible_context().role == Role::SpinBox
        )
        .unwrap();
        for i in [0, 0, 1, 2] {
            writeln!(
                actual,
                "{}/{}",
                spinner.do_action(i, 0),
                spinner.value_range().value
            )
            .unwrap();
        }
        let mut numbers =
            JSpinner::new(SpinnerNumberModel::new(-1234, Some(-10000), Some(300), 1).unwrap());
        let field = &numbers.text_editor.as_ref().unwrap().field;
        writeln!(
            actual,
            "{}/{}/{}",
            numbers.display_text(),
            field.columns,
            field.horizontal_alignment == unjw_swing::controls::Alignment::Trailing
        )
        .unwrap();
        numbers
            .text_editor
            .as_mut()
            .unwrap()
            .edit(&"-2,500".encode_utf16().collect::<Vec<_>>());
        numbers.commit_editor().unwrap();
        writeln!(actual, "{}", numbers.value()).unwrap();
        let decimals =
            JSpinner::new(SpinnerNumberModel::new(1234.1237, Some(0.), Some(5000.), 0.5).unwrap());
        writeln!(actual, "{}", decimals.display_text()).unwrap();
        let mut list = JSpinner::new(
            unjw_swing::spinner::SpinnerListModel::new(vec!["East", "West"]).unwrap(),
        );
        let input = list.text_editor.as_mut().unwrap();
        input.field.text.select_all();
        assert!(input.replace_selection(&[87]));
        let selection = input.field.text.caret.selection();
        writeln!(
            actual,
            "{}/{}/{}",
            list.display_text(),
            selection.start,
            selection.end
        )
        .unwrap();
        list.commit_editor().unwrap();
        writeln!(actual, "{}", list.value()).unwrap();
        let mut message = JOptionPane::new("msg");
        message.message_type = MessageType::Error;
        writeln!(
            actual,
            "{}",
            message.accessible_context().role == Role::Alert
        )
        .unwrap();
        message.message_type = MessageType::Question;
        writeln!(
            actual,
            "{}",
            message.accessible_context().role == Role::OptionPane
        )
        .unwrap();
        let mut editor = JEditorPane::default();
        editor.set_content_type("text/html");
        writeln!(
            actual,
            "{}",
            editor.accessible_context().description.unwrap()
        )
        .unwrap();
    }
    {
        use std::{cell::RefCell, rc::Rc};
        use unjw_swing::DefaultBoundedRangeModel;
        let mut slider = JSlider::new(Orientation::Horizontal, 0, 40, 15).unwrap();
        slider.set_major_tick_spacing(10);
        slider.set_paint_labels(true);
        slider.labels.insert(20, "custom".into());
        slider.set_minimum(2);
        slider.set_maximum(35);
        for (index, label) in slider.labels {
            writeln!(actual, "{index}={label}").unwrap()
        }
        let log = Rc::new(RefCell::new(String::new()));
        let mut bar = JScrollBar::default();
        let sink = log.clone();
        bar.changes
            .add(move |r| writeln!(sink.borrow_mut(), "{}/{}", r.value, r.adjusting).unwrap());
        bar.set_value_is_adjusting(true);
        bar.set_values(13, 8, 0, 70);
        bar.set_value_is_adjusting(false);
        bar.set_model(DefaultBoundedRangeModel::default());
        bar.set_value(5);
        let mut p = JProgressBar::default();
        let sink = log.clone();
        p.changes
            .add(move |r| writeln!(sink.borrow_mut(), "{}", r.value).unwrap());
        p.set_model(DefaultBoundedRangeModel::new(4, 7, 0, 100).unwrap());
        p.set_value(55);
        actual.push_str(&log.borrow());
    }
    {
        use unjw_swing::{colorchooser::*, plaf::basic::BasicColorChooserUI};
        let mut chooser = JColorChooser::new(DefaultColorSelectionModel::new(0x33123456));
        let ui = BasicColorChooserUI::default();
        ui.rebuild(&chooser);
        writeln!(actual, "{:x}", chooser.color()).unwrap();
        let n = ui.panels.borrow().len();
        for i in 0..n {
            ui.panels.borrow_mut()[i]
                .set_color_transparency_selection_enabled(false, &mut chooser.model);
            ui.selection_changed(&chooser);
            writeln!(actual, "{:x}", chooser.color()).unwrap();
        }
    }
    assert_eq!(actual, String::from_utf8(output.stdout).unwrap());
}
