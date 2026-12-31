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
        root.preorder()
            .map(|n| *n.user_object())
            .collect::<Vec<_>>(),
        [0, 1, 3, 2]
    );
    assert_eq!(
        root.breadth_first()
            .map(|n| *n.user_object())
            .collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
    assert_eq!(
        root.postorder()
            .map(|n| *n.user_object())
            .collect::<Vec<_>>(),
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
#[test]
fn box_overlay_and_spring_layout() {
    use unjw_swing::{
        Axis, BoxLayout, LayoutChild, OverlayLayout, Rectangle,
        panes::Dimension,
        spring::{Constraints, Edge::*, SpringLayout},
    };
    let item = LayoutChild::rigid_area(Dimension::new(12, 6));
    let children = [item, LayoutChild::horizontal_glue(), item];
    let size = Dimension::new(60, 10);
    let r = BoxLayout { axis: Axis::Line }
        .requests(&children, true, false)
        .layout(size, Insets::uniform(1));
    assert_eq!((r[0].x, r[1].width, r[2].x), (47, 34, 1));
    let r = OverlayLayout
        .requests(&[item, item])
        .layout(size, Insets::default());
    assert_eq!(r[0], Rectangle::new(24, 2, 12, 6));
    assert_eq!(r[0], r[1]);
    let mut layout = SpringLayout::default();
    for id in 0..3 {
        layout.children.insert(id, Constraints::for_child(item));
    }
    layout.put_constraint((1, East), Spring::constant(-2), (0, East));
    layout.put_constraint((2, East), Spring::constant(-3), (1, West));
    for width in [60, 94] {
        let bounds = layout
            .layout_container(0, Dimension::new(width, 10), Insets::uniform(1))
            .unwrap();
        assert_eq!(bounds[&2].x, width - 30);
    }
    layout.put_constraint((1, East), Spring::constant(0), (2, East));
    assert!(layout.constraint((2, West)).is_none());
}
#[test]
fn label_and_progress_geometry() {
    use unjw_swing::{
        Rectangle,
        controls::*,
        panes::Dimension,
        plaf::{ComponentUI, basic::*},
        utilities::*,
    };
    struct Metrics;
    impl FontMetrics for Metrics {
        fn width(&self, text: &str) -> i32 {
            text.len() as i32 * 5
        }
        fn height(&self) -> i32 {
            10
        }
        fn ascent(&self) -> i32 {
            8
        }
        fn icon_size(&self, _: usize) -> Dimension {
            Dimension::new(10, 12)
        }
    }
    let mut label = JLabel::new(Some("abcdef".into()), Some(1), Alignment::Leading);
    let ui = BasicLabelUI { metrics: &Metrics };
    ui.install_ui(&mut label);
    assert!(label.component.inherits_popup_menu);
    assert_eq!(ui.preferred_size(&label), Some(Dimension::new(44, 12)));
    label.component.right_to_left = true;
    let layout = layout_compound_label(&label, &Metrics, Rectangle::new(0, 0, 34, 12), label.icon);
    assert_eq!(layout.text, "a...");
    assert_eq!(layout.icon_bounds.x, 24);
    let mut bar = JProgressBar::default();
    bar.component.bounds = Rectangle::new(0, 0, 80, 8);
    bar.component.right_to_left = true;
    bar.set_value(25);
    assert_eq!(
        BasicProgressBarUI::default().filled_area(&bar),
        Rectangle::new(60, 0, 20, 8)
    );
}
#[test]
fn text_storage_marks_and_undo() {
    use unjw_swing::text::content::TextContent;
    fn check<const GAP: bool>() {
        let mut content = TextContent::<GAP>::new(2);
        let zero = content.create_position(0);
        content.insert_string(0, &[65, 66, 67, 68]).unwrap();
        let middle = content.create_position(2);
        let mut remove = content.remove(1, 2).unwrap();
        assert_eq!(middle.offset(), 1);
        assert_eq!(content.get_string(0, 3).unwrap(), [65, 68, 10]);
        assert!(remove.undo(&mut content));
        assert_eq!(middle.offset(), 2);
        assert_eq!(
            content.get_chars(0, 5, true).unwrap().len(),
            if GAP { 3 } else { 5 }
        );
        assert!(remove.redo(&mut content));
        assert_eq!(zero.offset(), 0);
        assert_eq!(middle.offset(), 1);
        assert!(content.remove(2, 1).is_err());
    }
    check::<true>();
    check::<false>();
}
#[test]
fn styled_document_runs_and_paragraphs() {
    use unjw_swing::text::{style::*, styled::DefaultStyledDocument};
    let mut d = DefaultStyledDocument::default();
    let parent = d.styles.style("default").unwrap();
    parent.update(|a| a.add_attribute(StyleConstants::FontSize, Value::Int(18)));
    let mut bold = SimpleAttributeSet::default();
    bold.add_attribute(StyleConstants::Bold, Value::Bool(true));
    d.insert_string(0, &[65, 66, 10, 67], &bold).unwrap();
    assert_eq!(d.paragraphs().len(), 2);
    assert_eq!(d.paragraph_element(3).attributes.font().size, 18);
    d.set_character_attributes(1..2, &SimpleAttributeSet::default(), true);
    assert!(!d.character_element(1).attributes.font().bold);
    d.remove(1..3).unwrap();
    assert_eq!(d.paragraphs().len(), 1);
    assert_eq!(d.runs()[0].range, 0..2);
    assert_eq!(d.get_text(0..3).unwrap(), [65, 67, 10]);
}
#[test]
fn formatter_focus_and_editor() {
    use unjw_swing::text::{components::JTextComponent, editor::*, formatter::*, style::*};
    let utf = |s: &str| s.encode_utf16().collect::<Vec<_>>();
    let mut mask = MaskFormatter::new(&utf("UU-##"));
    mask.value_contains_literal_characters = false;
    let factory = DefaultFormatterFactory::new(Rc::new(mask));
    let mut field = JFormattedTextField::new(factory, Some(utf("ab42")));
    assert_eq!(field.field.text.text(), utf("AB-42"));
    field.focus_changed(true);
    field.edit(&utf("AB-4X"));
    assert!(!field.edit_valid());
    field.focus_changed(false);
    assert_eq!(field.field.text.text(), utf("AB-42"));
    let mut kit = DefaultEditorKit::default();
    let mut c = JTextComponent::default();
    kit.read(&mut c, 0, &utf("a\r\nb😀")).unwrap();
    c.set_caret_position(5).unwrap();
    assert!(DefaultEditorKit::delete_character(&mut c, true).unwrap());
    assert_eq!(kit.write(c.text(), 0..3).unwrap(), utf("a\r\nb"));
    let mut pane = JTextPane::default();
    pane.replace_selection(&utf("ab")).unwrap();
    pane.select(0, 1);
    pane.insert_icon(42).unwrap();
    assert_eq!(
        pane.document
            .character_element(0)
            .attributes
            .get_attribute(&StyleConstants::Icon),
        Some(Value::Object(42))
    );
}
#[test]
fn rtf_groups_unicode_and_binary() {
    use unjw_swing::text::rtf::*;
    let doc = RTFEditorKit::read(
        br"{\rtf1\ansi{\fonttbl ignored}{\b ab}{\pict\bin3 }{}}{x}\u-10179?\u-8704?\'80\par}",
    )
    .unwrap();
    let text = doc.get_text(0..doc.length()).unwrap();
    assert_eq!(String::from_utf16_lossy(&text), "abx😀€\n");
    assert!(doc.character_element(0).attributes.font().bold);
    assert!(!doc.character_element(2).attributes.font().bold);
    let out = RTFEditorKit::write(&doc).unwrap();
    let doc = RTFEditorKit::read(&out).unwrap();
    assert_eq!(doc.get_text(0..doc.length()).unwrap(), text);
    for table in ["mac", "pc", "pca", "next"] {
        RTFEditorKit::read(format!("\\{table} test").as_bytes()).unwrap();
    }
}
#[test]
fn rtf_font_and_color_tables() {
    use unjw_swing::text::{rtf::RTFEditorKit, style::*, styled::DefaultStyledDocument};
    let mut doc = DefaultStyledDocument::default();
    let mut attrs = SimpleAttributeSet::default();
    attrs.add_attribute(
        StyleConstants::FontFamily,
        Value::Text("ＭＳ ゴシック".into()),
    );
    attrs.add_attribute(StyleConstants::Foreground, Value::Color(0xff003084));
    attrs.add_attribute(StyleConstants::Background, Value::Color(0xfff0eeee));
    doc.insert_string(0, &[97], &attrs).unwrap();
    let doc = RTFEditorKit::read(&RTFEditorKit::write(&doc).unwrap()).unwrap();
    let read = &doc.character_element(0).attributes;
    for key in [
        StyleConstants::FontFamily,
        StyleConstants::Foreground,
        StyleConstants::Background,
    ] {
        assert_eq!(read.get_attribute(&key), attrs.get_attribute(&key));
    }
}
#[test]
fn local_html_dtd() {
    use unjw_swing::text::html::parser::HTML32;
    assert_eq!(HTML32.decode("&lt;&amp;&gt;&#x1F600;"), "<&>😀");
    assert!(HTML32.elements["br"].empty());
    assert!(HTML32.elements["a"].attribute("href").is_some());
}
#[test]
fn html_editing_and_css() {
    use unjw_swing::text::html::{css::*, *};
    let mut doc = HTMLEditorKit::read(
        "<body><p id='here' class='note' style='padding: 1px 2px'>a &amp; b<br></p></body>",
    );
    let index = doc.element("here").unwrap();
    let mut sheet = StyleSheet::basic();
    sheet.add_rule("body .note { color:red } #here {color:green} p {color:blue}");
    let attrs = sheet.for_element(&doc, index).unwrap();
    assert_eq!(attrs["color"], "green");
    assert_eq!(attrs["padding-left"], "2px");
    assert_eq!(attrs["margin-top"], "15");
    assert_eq!(CSS::length("1in", 0., 0., true), Some(96.));
    assert!(doc.insert_html(index, Insertion::BeforeEnd, "<i>かき</i>"));
    assert!(HTMLWriter::write(&doc).contains("a &amp; b<br><i>かき</i>"));
    assert!(doc.insert_html(index, Insertion::Inner, "text"));
    assert!(HTMLWriter::write(&doc).contains(">text</p>"));
}
#[test]
fn html_controls_and_maps() {
    use unjw_swing::{
        panes::{Dimension, Point},
        text::html::{forms::*, *},
    };
    let doc = HTMLEditorKit::read(
        "<form method='post'><input name='a' value='x y'><select name='s' multiple><option selected>あ<option selected value='2'>two</select><input type='checkbox' name='c' checked><input type='submit' name='go' value='yes'></form>",
    );
    let mut form = FormView::new(&doc, 0).unwrap();
    let trigger = form.controls.last().unwrap().index;
    let event = form.submit(trigger, None);
    assert_eq!(event.method, Method::Post);
    assert_eq!(event.data, "a=x+y&s=%E3%81%82&s=2&c=on&go=yes");
    if let Control::Text(text) = &mut form.controls[0].model {
        text.text.clear()
    }
    form.reset();
    assert_eq!(form.submit(trigger, None), event);
    let mut map = Map::default();
    map.add_area(
        [
            ("shape".into(), "circle".into()),
            ("coords".into(), "50%,50%,10%".into()),
        ]
        .into(),
    );
    assert!(
        map.area(Point { x: 100, y: 60 }, Dimension::new(200, 100))
            .is_some()
    );
}
#[test]
fn text_view_and_highlights() {
    use unjw_swing::{
        Rectangle,
        panes::Point,
        plaf::Bias,
        text::{content::GapContent, view::*},
    };
    struct Mono;
    impl Metrics for Mono {
        fn width(&self, t: &[u16]) -> i32 {
            t.len() as i32 * 5
        }
        fn height(&self) -> i32 {
            10
        }
        fn ascent(&self) -> i32 {
            8
        }
    }
    let units = [65, 9, 66, 10, 67];
    let view = PlainView::new(&units, &Mono, 4);
    let r = Rectangle::new(5, 10, 80, 40);
    assert_eq!(view.preferred_size().width, 25);
    assert_eq!(view.model_to_view(2, r, Bias::Forward).unwrap().x, 25);
    assert_eq!(view.view_to_model(Point { x: 25, y: 11 }, r).0, 2);
    let wrap = WrappedPlainView::new(&units, &Mono, 4, 20, false);
    assert_eq!(wrap.lines(), &[0..2, 2..3, 4..5]);
    assert_eq!(wrap.model_to_view(2, r, Bias::Backward).unwrap().y, 10);
    assert_eq!(wrap.model_to_view(2, r, Bias::Forward).unwrap().y, 20);
    let mut doc = GapContent::default();
    doc.insert_string(0, &units).unwrap();
    let mut highlights = DefaultHighlighter::default();
    let id = highlights
        .add_highlight(doc.create_position(1), doc.create_position(3), None)
        .unwrap();
    doc.insert_string(1, &[65]).unwrap();
    assert_eq!(highlights.highlights()[0].range(), 2..4);
    assert!(highlights.remove_highlight(id));
    assert_eq!(highlights.take_damage(), vec![1..3, 2..4]);
}
#[test]
fn window_close_spinner_and_option_results() {
    use unjw_swing::{desktop::WindowConstants, windows::*};
    let mut pane = JOptionPane::new("choices");
    pane.option_type = OptionType::OkCancel;
    pane.set_selection_values(Some(vec!["a", "b"]));
    let mut dialog = pane.create_dialog(None, "title".into(), Rc::new(1), Rc::new(2), true);
    assert!(!dialog.set_default_close_operation(WindowConstants::ExitOnClose));
    dialog.window.set_visible(true);
    assert!(pane.choose(1, Some("a")));
    assert_eq!(pane.result(), 2);
    assert_eq!(pane.input_value, PaneValue::Uninitialized);
    assert_eq!(dialog.close(), CloseResult::Hidden);
    assert!(dialog.window.is_displayable());
    dialog.window.dispose();
    assert!(!dialog.window.is_displayable());
    let mut spinner = JSpinner::new(SpinnerNumberModel::default());
    assert!(spinner.step(true).unwrap());
    assert_eq!(*spinner.value(), 1);
}
#[test]
fn dirty_regions_and_keys() {
    use unjw_swing::{Rectangle, managers::*};
    let mut manager = RepaintManager::default();
    let nodes = [
        (
            0,
            PaintNode {
                parent: None,
                bounds: Rectangle::new(0, 0, 60, 50),
                visible: true,
                validate_root: true,
            },
        ),
        (
            1,
            PaintNode {
                parent: Some(0),
                bounds: Rectangle::new(45, 10, 40, 30),
                visible: true,
                validate_root: false,
            },
        ),
    ]
    .into();
    manager.add_invalid_component(1, &nodes);
    manager.add_invalid_component(0, &nodes);
    let mut validated = vec![];
    manager.validate_invalid_components(|i| validated.push(i));
    assert_eq!(validated, [0]);
    manager.mark_completely_dirty(1);
    manager.add_dirty_region(0, Rectangle::new(0, 0, 5, 5));
    let mut painted = vec![];
    manager.paint_dirty_regions(&nodes, |id, r| painted.push((id, r)));
    assert_eq!(painted, [(0, Rectangle::new(0, 0, 60, 40))]);
    let key = KeyStroke::pressed(13, 0, false);
    let mut keyboard = KeyboardManager::default();
    for i in 1..=3 {
        keyboard.register(0, key.clone(), i)
    }
    let mut calls = vec![];
    assert!(keyboard.fire_keyboard_action(
        0,
        &key,
        None,
        |id| id != 2,
        |id, _| {
            calls.push(id);
            id == 1
        }
    ));
    assert_eq!(calls, [3, 1]);
}
#[test]
fn chooser_popup_and_tooltip_timers() {
    use unjw_swing::{
        Rectangle,
        managers::*,
        panes::{Dimension, Point},
    };
    let mut c = JColorChooser::default();
    c.set_packed_rgb(0x123456);
    assert_eq!(c.color(), 0xff123456);
    assert_eq!(c.panels().len(), 5);
    let mut t = ToolTipManager::default();
    let tip = ToolTip {
        owner: 3,
        text: "save".into(),
        pointer: Point { x: 90, y: 75 },
        preferred_location: None,
    };
    t.mouse_moved(100, Some(tip.clone()));
    t.advance(849);
    assert!(t.visible().is_none());
    t.advance(850);
    assert_eq!(t.visible(), Some(&tip));
    t.mouse_exited(900);
    t.mouse_moved(1000, Some(tip.clone()));
    assert_eq!(t.visible(), Some(&tip));
    t.advance(5000);
    assert!(t.visible().is_none());
    let screen = Rectangle::new(0, 0, 100, 100);
    let bounds = tip.bounds(Point::default(), Dimension::new(30, 12), screen, true);
    assert_eq!((bounds.x, bounds.y), (70, 88));
    let mut factory = PopupFactory::default();
    let popup = factory.popup(Some(1), 3, bounds, screen, true, false);
    let id = popup.id;
    popup.hide(&mut factory);
    assert_eq!(
        factory.popup(Some(1), 4, bounds, screen, true, false).id,
        id
    );
    assert!(BorderFactory::dashed(0, 1., 1., -1., false).is_none());
}
#[test]
fn worker_publish_and_cancel() {
    use std::time::Duration;
    use unjw_swing::worker::*;
    let w = SwingWorker::<i32, i32>::default();
    assert_eq!(w.get(Some(Duration::ZERO)), Err(WorkerError::Timeout));
    w.execute(
        |job| job(),
        |worker| {
            worker.publish(vec![1]);
            worker.set_progress(20);
            worker.publish(vec![2]);
            worker.set_progress(80);
            Ok(42)
        },
    );
    let mut events = vec![];
    w.dispatch(|e| events.push(e));
    use StateValue::*;
    assert_eq!(
        events,
        [
            WorkerEvent::State(Pending, Started),
            WorkerEvent::Process(vec![1, 2]),
            WorkerEvent::Progress(0, 80),
            WorkerEvent::Done,
            WorkerEvent::State(Started, Done)
        ]
    );
    assert_eq!(*w.get(None).unwrap(), 42);
    assert!(!w.cancel(false));
    let cancelled = SwingWorker::<i32, i32>::default();
    assert!(cancelled.cancel(true));
    assert!(!cancelled.run(|_| Ok(1)));
    assert_eq!(cancelled.get(None), Err(WorkerError::Cancelled));
}
#[test]
fn drop_and_clipboard() {
    use unjw_swing::transfer::*;
    struct Text(Vec<String>);
    impl Transferable for Text {
        type Value = String;
        fn flavors(&self) -> &[String] {
            &self.0
        }
        fn data(&self, _: &str) -> Result<String, TransferError> {
            Ok("hello".into())
        }
    }
    let text = Text(vec!["text/plain".into()]);
    let mut support = TransferSupport::for_drop(
        1,
        &text,
        DropLocation {
            point: Default::default(),
        },
        COPY,
        COPY_OR_MOVE,
    );
    assert!(support.set_drop_action(LINK).is_err());
    support.set_drop_action(MOVE).unwrap();
    assert_eq!(support.drop_action(), Ok(MOVE));
    let handler = TransferHandler {
        property: Some("text".into()),
        ..Default::default()
    };
    assert!(handler.import_data(
        &support,
        |_, flavor| flavor == "text/plain",
        |name, data| name == "text" && data == "hello"
    ));
    let mut result = MOVE;
    assert!(
        TransferHandler::export_to_clipboard(
            COPY,
            COPY,
            || Some(text),
            |_| Err(TransferError::ClipboardUnavailable),
            |_, a| result = a
        )
        .is_err()
    );
    assert_eq!(result, NONE);
}
#[test]
fn group_layout_and_synth_state() {
    use Group::*;
    use unjw_swing::{
        LayoutChild, SizeRequirements, group_layout::*, panes::Dimension, plaf::synth::*,
    };
    let mut l = GroupLayout::new(
        Sequential(vec![Component(1), Group::fixed_gap(6), Component(2)]),
        Group::parallel(Alignment::Baseline, vec![Component(1), Component(2)]),
    );
    for (id, max, b) in [(1, 12, 7), (2, 40, 9)] {
        let mut c = LayoutChild::rigid_area(Dimension::new(10, 12));
        c.x = SizeRequirements::new(5, 10, max, 0.5);
        l.children.insert(id, c);
        l.baselines.insert(id, b);
    }
    let result = l
        .layout(Dimension::new(46, 14), Insets::default(), true)
        .unwrap();
    assert_eq!(result[&1].width, 12);
    assert_eq!(result[&2].width, 28);
    assert_eq!(result[&1].y, 2);
    use SynthConstants as S;
    let mut style = SynthStyle::default();
    for (mask, color) in [(0, 1), (S::SELECTED, 2), (S::SELECTED | S::ENABLED, 3)] {
        style.states.push(StateInfo {
            mask,
            colors: [(ColorType::Foreground, color)].into(),
            ..Default::default()
        });
    }
    assert_eq!(
        style.color_for_state(S::SELECTED | S::ENABLED | S::FOCUSED, ColorType::Foreground),
        Some(3)
    );
    assert_eq!(
        style.color_for_state(S::MOUSE_OVER, ColorType::Foreground),
        Some(1)
    );
}
#[test]
fn nimbus_effects_and_cache() {
    use unjw_swing::{Rectangle, panes::Dimension, plaf::nimbus::*};
    let mut pixels = [0; 25];
    pixels[12] = 0xffffffff;
    let blurred = EffectUtils::gaussian_blur(&pixels, 5, 5, 2).unwrap();
    assert_eq!(blurred[11], blurred[13]);
    assert!(blurred[12] > blurred[11]);
    let inner = InnerGlowEffect::default()
        .apply_effect(&pixels, 5, 5)
        .unwrap();
    assert_eq!(inner[0] >> 24, 0);
    assert_eq!(inner[12] & 0xffffff, 0xffffd3);
    let mut cache = ImageCache::new(2, 2);
    for key in 0..2 {
        cache.set(key, 1, 1, Rc::from([key]));
    }
    cache.get(&0, 1, 1);
    cache.set(2, 1, 1, Rc::from([2]));
    assert!(cache.get(&1, 1, 1).is_none());
    let mut area = 0;
    ImageScalingHelper::paint(
        Dimension::new(8, 8),
        Rectangle::new(0, 0, 15, 13),
        Insets::uniform(2),
        Insets::uniform(2),
        PaintType::Paint9Tile,
        512 | 16,
        |_, r| area += r.width * r.height,
    );
    assert_eq!(area, 15 * 13 - 11 * 9);
}
#[test]
fn metal_and_nimbus_painting() {
    use unjw_swing::plaf::ComponentUI;
    use unjw_swing::{
        Rectangle as R,
        panes::Dimension,
        plaf::{metal::*, nimbus::*},
    };
    #[derive(Default)]
    struct Recorder {
        images: Vec<(usize, R)>,
        strokes: Vec<(u32, R)>,
        lines: Vec<(u32, i32, i32, i32, i32)>,
        fills: Vec<(u32, R)>,
        labels: Vec<(String, u32)>,
        rects: Vec<[f32; 4]>,
        paths: Vec<Vec<Segment>>,
    }
    impl Graphics for Recorder {
        fn image(&mut self, id: usize, bounds: R, _observer: Option<usize>) {
            self.images.push((id, bounds))
        }
        fn line(&mut self, color: u32, x: i32, y: i32, u: i32, v: i32) {
            self.lines.push((color, x, y, u, v))
        }
        fn fill(&mut self, color: u32, area: R) {
            self.fills.push((color, area))
        }
        fn stroke(&mut self, color: u32, rect: R, _: f32, _: i32) {
            self.strokes.push((color, rect))
        }
        fn tile(&mut self, _: usize, _: R, _: (i32, i32)) {
            unreachable!()
        }
        fn exclude(&mut self, _: R) {
            unreachable!()
        }
        fn restore_clip(&mut self) {
            unreachable!()
        }
        fn label(&mut self, text: &str, color: u32, _: R) {
            self.labels.push((text.into(), color))
        }
    }
    impl Graphics2D for Recorder {
        fn rectangle(&mut self, r: [f32; 4], _: f32, _: Paint<'_>) {
            self.rects.push(r)
        }
        fn ellipse(&mut self, r: [f32; 4], _: Paint<'_>) {
            self.rects.push(r)
        }
        fn path(&mut self, p: &[Segment], _: Paint<'_>) {
            self.paths.push(p.to_vec())
        }
    }
    let mut g = Recorder::default();
    {
        use unjw_swing::graphics::*;
        let mut info = DebugGraphicsInfo::default();
        info.set_debug_options(1, DebugGraphics::LOG_OPTION);
        info.set_debug_options(2, DebugGraphics::FLASH_OPTION);
        let mut debug = DebugGraphics::new(&mut g, &info, &[2, 1]);
        debug.fill(42, R::default());
        assert_eq!(debug.log.len(), 1);
        assert_eq!(
            g.fills.iter().map(|p| p.0).collect::<Vec<_>>(),
            [info.flash_color, 42, info.flash_color, 42]
        );
        g.fills.clear();
    }
    MetalUtils::draw_gradient(
        &mut g,
        R::new(0, 0, 10, 10),
        true,
        [0.3, 0.],
        [0xff000000, 0xffffffff, 0xff0000ff],
    );
    assert_eq!(g.fills.len(), 10);
    assert_eq!(g.fills[3].0, 0xffffffff);
    let ctx = PaintContext {
        canvas: Dimension::new(12, 12),
        stretching_insets: Insets::uniform(2),
        inverted: false,
    };
    let geom = AbstractRegionPainter::prepare(&ctx, Dimension::new(20, 16), 1.);
    let mut colors = defaults();
    let mut canvas = Canvas {
        geometry: &geom,
        graphics: &mut g,
        defaults: &mut colors,
    };
    ToolTipPainter::paint(&mut canvas, true);
    ArrowButtonPainter::paint(&mut canvas, true);
    SliderTrackPainter::paint(&mut canvas, true);
    TextFieldPainter::border(&mut canvas, true, true, None);
    for state in [
        1, 2, 4, 8, 256, 258, 260, 512, 514, 516, 520, 768, 770, 772, 1024, 1280,
    ] {
        ButtonPainter::paint(&mut canvas, state, None);
        ToggleButtonPainter::paint(&mut canvas, state, Some(0xffabcdef));
        CheckBoxPainter::paint(&mut canvas, state);
        RadioButtonPainter::paint(&mut canvas, state);
        ToolBarButtonPainter::paint(&mut canvas, state);
        ToolBarToggleButtonPainter::paint(&mut canvas, state);
        SliderThumbPainter::paint(&mut canvas, state, true);
        SliderThumbPainter::paint(&mut canvas, state, false);
        CheckBoxMenuItemPainter::check_icon(&mut canvas, state);
        RadioButtonMenuItemPainter::check_icon(&mut canvas, state);
        ScrollBarButtonPainter::foreground(&mut canvas, state);
        ScrollBarThumbPainter::paint(&mut canvas, state);
        TabbedPaneTabPainter::paint(&mut canvas, state);
        TabbedPaneTabAreaPainter::paint(&mut canvas, state);
        for flag in [false, true] {
            TableHeaderRendererPainter::paint(&mut canvas, state, flag);
            ScrollBarTrackPainter::paint(&mut canvas, flag);
            SplitPaneDividerPainter::background(&mut canvas, flag);
            SplitPaneDividerPainter::foreground(&mut canvas, flag);
            TreePainter::leaf(&mut canvas);
            TreePainter::folder(&mut canvas, flag);
            TreePainter::handle(&mut canvas, flag, state & 512 != 0);
            ProgressBarPainter::background(&mut canvas, flag);
            ProgressBarPainter::foreground(&mut canvas, flag, state & 512 != 0, state & 2 != 0);
        }
    }
    for state in [1, 2, 4, 8, 256, 258, 260, 512, 768] {
        SpinnerNextButtonPainter::background(&mut canvas, state);
        SpinnerNextButtonPainter::foreground(&mut canvas, state);
        SpinnerPreviousButtonPainter::background(&mut canvas, state);
        SpinnerPreviousButtonPainter::foreground(&mut canvas, state);
        SpinnerPanelSpinnerFormattedTextFieldPainter::paint(&mut canvas, state);
        ComboBoxTextFieldPainter::paint(&mut canvas, state);
        ComboBoxArrowButtonPainter::foreground(&mut canvas, state);
        for flag in [false, true] {
            ComboBoxArrowButtonPainter::background(&mut canvas, state, flag);
            ComboBoxPainter::paint(&mut canvas, state, flag, None);
            TextAreaPainter::background(&mut canvas, state, flag, None);
            TextAreaPainter::border(&mut canvas, state, flag, Some(0xff221133));
            InternalFramePainter::paint(&mut canvas, flag);
            InternalFrameTitlePaneCloseButtonPainter::paint(&mut canvas, state, flag);
            InternalFrameTitlePaneIconifyButtonPainter::paint(&mut canvas, state, flag);
            InternalFrameTitlePaneMenuButtonPainter::paint(&mut canvas, state, flag);
            for max in [false, true] {
                InternalFrameTitlePaneMaximizeButtonPainter::paint(&mut canvas, state, flag, max)
            }
        }
    }
    DesktopPanePainter::paint(&mut canvas);
    FileChooserPainter::background(&mut canvas);
    use FileChooserIcon::*;
    for icon in [
        File,
        Directory,
        UpFolder,
        NewFolder,
        HardDrive,
        FloppyDrive,
        HomeFolder,
        DetailsView,
        ListView,
    ] {
        FileChooserPainter::icon(&mut canvas, icon)
    }
    for icon in [
        MessageIcon::Information,
        MessageIcon::Error,
        MessageIcon::Question,
        MessageIcon::Warning,
    ] {
        OptionPanePainter::icon(&mut canvas, icon)
    }
    assert_eq!(g.rects[6], [0., 2., 20., 12.]);
    assert_eq!(g.paths[1].len(), 12);
    assert_eq!(g.rects[4], [2., 2., 16., 12.]);
    assert_eq!(g.paths[0].len(), 4);
    let painter = SynthPainterImpl::default();
    let mut component = unjw_swing::controls::JComponent::default();
    let mut count = 0;
    for line in include_str!("../resources/nimbus-defaults.txt").lines() {
        let Some((key, spec)) = line.split_once("\tpaint ") else {
            continue;
        };
        let (prefix, rest) = key.split_once('[').unwrap();
        let (states, property) = rest.split_once("].").unwrap();
        let fields: Vec<_> = spec.split_whitespace().collect();
        let width = fields[5].parse().unwrap();
        let height = fields[6].parse().unwrap();
        let area = R::new(11, 19, width, height);
        component.put_client_property("Nimbus.State".into(), Some(states.to_owned()));
        g.fills.clear();
        assert!(
            painter.paint_region(
                &component,
                prefix,
                property,
                &State::default(),
                &mut g,
                area
            ),
            "{key}"
        );
        for (_, r) in &g.fills {
            assert!(
                r.x >= area.x
                    && r.y >= area.y
                    && r.x + r.width <= area.x + width
                    && r.y + r.height <= area.y + height,
                "{key} {r:?}"
            );
        }
        if prefix == "CheckBox" || prefix == "Button" {
            assert!(!g.fills.is_empty(), "{key}");
        }
        count += 1;
    }
    assert_eq!(count, 327);
    use unjw_swing::{
        Theme,
        controls::JButton,
        defaults::{UIManager, Value},
        plaf::{ButtonContext, ButtonKind},
        utilities::FontMetrics,
    };
    struct Mono;
    impl FontMetrics for Mono {
        fn html_image(&self, _base: Option<&str>, src: &str) -> Option<(usize, Dimension)> {
            (src == "icon.png").then_some((7, Dimension::new(12, 24)))
        }
        fn width(&self, t: &str) -> i32 {
            t.len() as i32 * 7
        }
        fn height(&self) -> i32 {
            14
        }
        fn ascent(&self) -> i32 {
            10
        }
        fn icon_size(&self, _: usize) -> Dimension {
            Dimension::new(16, 16)
        }
    }
    {
        use unjw_swing::plaf::basic::BasicColorChooserUI;
        let ui = BasicColorChooserUI::default();
        let mut c = JColorChooser::default();
        c.component.bounds = R::new(0, 0, 420, 180);
        ui.install_ui(&mut c);
        let mut preview = Recorder::default();
        ui.paint_with_metrics(&mut preview, &c, &Mono);
        assert_eq!(preview.labels.len(), 3);
        let old = c.color();
        c.set_color(0xff345678);
        let mut next = Recorder::default();
        ui.paint_with_metrics(&mut next, &c, &Mono);
        assert_eq!(next.fills[1].0, old);
        assert_eq!(next.fills[2].0, c.color());
        assert_eq!(next.labels[0].1, c.color());
        assert_eq!(next.fills[1].1.y, 180 - 3 * (14 + 5));
        c.component.right_to_left = true;
        let mut mirrored = Recorder::default();
        ui.paint_with_metrics(&mut mirrored, &c, &Mono);
        assert!(mirrored.fills[1].1.x < next.fills[1].1.x);
    }
    {
        use unjw_swing::{
            controls::{Alignment, JLabel},
            plaf::{ComponentUI, basic::BasicLabelUI},
            utilities::layout_compound_label,
        };
        let mut label=JLabel::new(Some("<html><head><style>b {color:red}</style></head><body><b>one</b> two<br><u>OK</u></body></html>".into()),None,Alignment::Leading);
        label.component.bounds = R::new(0, 0, 22, 60);
        let ui = BasicLabelUI { metrics: &Mono };
        assert_eq!(ui.preferred_size(&label), Some(Dimension::new(49, 28)));
        assert_eq!(
            layout_compound_label(&label, &Mono, label.component.bounds, None)
                .text_bounds
                .height,
            42
        );
        assert_eq!(
            label
                .component
                .client_property::<String>("AccessibleName")
                .map(String::as_str),
            Some("one two\nOK")
        );
        use unjw_swing::accessible::{AccessibleText, TextPart};
        let view = label.accessible_text().unwrap();
        assert_eq!(
            view.text_sequence(TextPart::Word, 5, 0).unwrap().text,
            [116, 119, 111]
        );
        assert_eq!(view.character_count(), 10);
        {
            use unjw_swing::{
                controls::{JPanel, JSeparator, Orientation},
                plaf::basic::{BasicPanelUI, BasicToolTipUI},
            };
            let mut panel = JPanel::new(false);
            panel.component.set_opaque(false);
            BasicPanelUI.install_ui(&mut panel);
            assert!(!panel.component.opaque && !panel.component.double_buffered);
            let mut tip = panel.component.create_tool_tip(11);
            assert_eq!(tip.owner, Some(11));
            let tip_ui = BasicToolTipUI { metrics: &Mono };
            tip_ui.install_ui(&mut tip);
            tip.set_tip_text(Some(
                "<html><font color='blue'>hi</font><br>ok</html>".into(),
            ));
            assert_eq!(tip_ui.preferred_size(&tip), Some(Dimension::new(20, 28)));
            let mut canvas = Recorder::default();
            tip.component.bounds = R::new(0, 0, 20, 28);
            tip_ui.paint(&mut canvas, &tip);
            assert_eq!(canvas.labels[0], ("hi".into(), 0xff0000ff));
            assert_eq!(canvas.labels[1].0, "ok");
            tip.set_tip_text(None);
            assert_eq!(tip_ui.preferred_size(&tip), Some(Dimension::default()));
            let mut separator = JSeparator::new(Orientation::Vertical);
            let calls = Rc::new(std::cell::Cell::new(0));
            let count = calls.clone();
            separator.component.changes.add(move |e| {
                assert_eq!(e.name, "orientation");
                count.set(count.get() + 1)
            });
            separator.set_orientation(Orientation::Horizontal);
            separator.set_orientation(Orientation::Horizontal);
            assert_eq!(calls.get(), 1);
        }
        let mut record = Recorder::default();
        ui.paint(&mut record, &label);
        assert_eq!(record.labels[0], ("one".into(), 0xffff0000));
        assert_eq!(record.labels[2].0, "OK");
        assert_eq!(record.fills.len(), 1);
        label.set_text(Some("<html><img src='icon.png' width='10'>X</html>".into()));
        assert_eq!(ui.preferred_size(&label), Some(Dimension::new(17, 20)));
        ui.paint(&mut record, &label);
        assert_eq!(record.images, [(7, R::new(0, 20, 10, 20))]);
        label.set_text(Some("<html><pre>a  b</pre></html>".into()));
        assert_eq!(ui.preferred_size(&label), Some(Dimension::new(28, 14)));
        use unjw_swing::{DefaultTableModel, plaf::basic::BasicTableUI, table_view::JTable};
        let mut model = DefaultTableModel::new(1, 1);
        model.set_value_at(Some("<html><font color='blue'>cell</font></html>"), 0, 0);
        let mut table = JTable::new(model);
        table.component.bounds = R::new(0, 0, 120, 30);
        let ui_table = BasicTableUI::default();
        ui_table.paint_with_metrics(&mut record, &table, &Mono);
        assert_eq!(record.labels.last().unwrap(), &("cell".into(), 0xff0000ff));
        ui_table.paint(&mut record, &table);
        assert_eq!(record.labels.last().unwrap().0, "cell");
        use unjw_swing::{plaf::basic::BasicTableHeaderUI, table_view::JTableHeader};
        table.columns.columns[0].header_value = Some("<html>First<br>Next</html>".into());
        let header = JTableHeader::default();
        let header_ui = BasicTableHeaderUI {
            table: &table,
            metrics: &Mono,
        };
        assert_eq!(header_ui.preferred_size(&header).unwrap().height, 32);

        label.set_text(Some("plain".into()));
        assert!(
            label
                .component
                .client_property::<String>("AccessibleName")
                .is_none()
        );
        assert_eq!(ui.preferred_size(&label), Some(Dimension::new(35, 14)));
    }
    {
        use unjw_swing::{
            plaf::basic::{BasicOptionPaneUI, InputKind},
            windows::{JDialog, JOptionPane, PaneValue},
        };
        let dialog = || JDialog::new(None, "Title".into(), true, Rc::new(1), Rc::new(2), true);
        let ui = BasicOptionPaneUI {
            metrics: &Mono,
            minimum: Dimension::new(240, 90),
            yes: "Yes",
            no: "No",
            ok: "OK",
            cancel: "Cancel",
            max_characters: 50,
        };
        let mut pane = JOptionPane::new("Pick".to_string());
        pane.component.bounds = R::new(0, 0, 360, 300);
        pane.set_selection_values(Some(vec!["Blue".into(), "Gold".into()]));
        let result = pane.show_input_dialog(dialog(), |p, d| {
            assert!(d.window.is_visible() && d.modal && !d.resizable);
            assert_eq!(ui.input_kind(p), Some(InputKind::ComboBox));
            assert_eq!(p.pending_input.as_deref(), Some("Blue"));
            assert!(p.select_input(1));
            unjw_swing::plaf::OptionPaneUI::select_initial_value(&ui, p);
            assert_eq!(p.pending_input.as_deref(), Some("Gold"));
            assert!(ui.key_pressed(p, 10));
        });
        assert_eq!(result.as_deref(), Some("Gold"));
        pane.set_selection_values(Some((0..20).map(|n| n.to_string()).collect()));
        pane.component.right_to_left = true;
        let result = pane.show_input_dialog(dialog(), |p, _| {
            assert_eq!(ui.input_kind(p), Some(InputKind::List));
            assert!(p.pending_input.is_none());
            p.select_input(18);
            let buttons = ui.button_bounds(p);
            assert!(buttons[0].x > buttons[1].x);
            assert!(ui.activate_at(p, buttons[1].x + 1, buttons[1].y + 1));
        });
        assert_eq!(result, None);
        assert_eq!(pane.value, PaneValue::Standard(2));
        let result = pane.show_input_dialog(dialog(), |p, _| {
            assert!(ui.key_pressed(p, 35));
            assert_eq!(p.selected_input_index(), Some(19));
            let r = ui.input_bounds(p).unwrap();
            assert!(ui.click_input(p, r.x + 1, r.y + 1, 2));
        });
        assert_eq!(result.as_deref(), Some("10"));
        pane.set_selection_values(Some(vec!["red".into(), "red".into()]));
        pane.show_input_dialog(dialog(), |p, _| {
            assert!(ui.key_pressed(p, 40));
            assert_eq!(p.selected_input_index(), Some(1));
            assert!(ui.key_pressed(p, 10));
        });
        assert_eq!(
            pane.show_text_input_dialog(dialog(), |_, _| Some(0)),
            Some(String::new())
        );
        pane.initial_selection_value = Some("name".into());
        assert_eq!(
            pane.show_text_input_dialog(dialog(), |_, field| {
                assert_eq!(field.columns, 20);
                assert_eq!(field.text.caret.selection(), 0..4);
                field.text.set_text(&[65, 66]);
                Some(0)
            })
            .as_deref(),
            Some("AB")
        );
        assert_eq!(pane.show_text_input_dialog(dialog(), |_, _| Some(1)), None);
        assert_eq!(
            pane.show_option_dialog(dialog(), |p, _| {
                ui.key_pressed(p, 27);
            }),
            -1
        );
    }
    let mut button = JButton::new(Some("Apply".into())).button;
    button.label.component.bounds = R::new(0, 0, 104, 33);
    let mut manager = UIManager::default();
    let metal = manager.installed_ui();
    assert!(
        metal
            .with_button(&button, &Mono, Default::default(), |ui| ui
                .preferred_size(&button))
            .is_some()
    );
    manager.set_look_and_feel(Theme::Nimbus);
    manager.put(
        "Button[Enabled].textForeground",
        Some(Value::Color(0xff123456)),
    );
    let nimbus = manager.installed_ui();
    for (ui, width) in [(&metal, 16), (&nimbus, 20)] {
        let mut spinner = JSpinner::new(SpinnerListModel::new(vec!["Alpha", "Beta"]).unwrap());
        spinner.install_list_editor();
        assert_eq!(
            spinner
                .text_editor
                .as_ref()
                .unwrap()
                .field
                .text
                .component
                .name
                .as_deref(),
            Some("Spinner.formattedTextField")
        );
        spinner.component.bounds = R::new(0, 0, 110, 29);
        let mut delegate = ui.spinner_ui(&spinner, &Mono);
        delegate.disable_on_boundary = true;
        delegate.focused = true;
        assert_eq!(delegate.arrow_width, width);
        assert_eq!(delegate.preferred_size(&spinner).unwrap().height % 2, 0);
        for rtl in [true, false] {
            spinner.component.right_to_left = rtl;
            let [editor, next, prev] = delegate.layout(&spinner);
            assert_eq!(next.x, if rtl { 0 } else { 110 - width });
            assert_eq!(editor.x, if rtl { width } else { 0 });
            assert_eq!((next.height, prev.height), (15, 14));
            assert!(!delegate.press_at(&spinner, prev.x + 1, prev.y + 1, 0));
            assert!(delegate.press_at(&spinner, next.x + 1, 1, 0));
            let mut g = Recorder::default();
            delegate.update(&mut g, &spinner);
            assert!(g.labels.iter().any(|(s, _)| s == "Alpha"));
            assert!(
                g.fills
                    .iter()
                    .any(|(_, r)| r.x >= next.x && r.x < next.x + width)
            );
            delegate.drag_to(&spinner, editor.x + 1, 3, 50);
            assert!(!delegate.tick(&mut spinner, 400));
            assert!(!delegate.release_at(&mut spinner, editor.x + 1, 3));
        }
        spinner.set_enabled(false);
        assert!(!delegate.press_at(&spinner, 109, 1, 0));
        let mut g = Recorder::default();
        delegate.update(&mut g, &spinner);
        assert!(!g.fills.is_empty());
    }
    {
        use unjw_swing::{
            choice::JComboBox,
            text::{components::JTextField, view::Metrics},
        };
        impl Metrics for Mono {
            fn width(&self, s: &[u16]) -> i32 {
                s.len() as i32 * 7
            }
            fn height(&self) -> i32 {
                14
            }
            fn ascent(&self) -> i32 {
                10
            }
        }
        let mut combo = JComboBox::new(vec![Rc::new("April")]);
        combo.component.bounds = R::new(0, 0, 120, 26);
        for ui in [&metal, &nimbus] {
            for editable in [false, true] {
                combo.editable = editable;
                combo.component.right_to_left = editable;
                let mut g = Recorder::default();
                ui.with_combo_box(&combo, &Mono, Default::default(), |delegate| {
                    assert_eq!(delegate.is_focus_traversable(&combo), !editable);
                    assert!(delegate.preferred_size(&combo).unwrap().width > 35);
                    delegate.update(&mut g, &combo);
                });
                assert!(!g.fills.is_empty());
                assert_eq!(
                    g.labels.iter().any(|(label, _)| label == "April"),
                    !editable
                );
            }
        }
        use unjw_swing::{cells::ListCellRenderer, controls::JLabel};
        struct MonthRenderer(JLabel);
        impl ListCellRenderer<&str> for MonthRenderer {
            fn render(&mut self, value: &&str, index: usize, _: bool, _: bool) -> &JLabel {
                assert_eq!(index, usize::MAX);
                self.0.set_text(Some(format!("[{value}]")));
                self.0.component.set_preferred_size(Some(Dimension::new(
                    if *value == "September" { 110 } else { 60 },
                    18,
                )));
                &self.0
            }
        }
        combo.set_editable(false);
        combo.component.right_to_left = false;
        combo.set_renderer(Some(Rc::new(RefCell::new(
            MonthRenderer(JLabel::default()),
        ))));
        combo.set_prototype_display_value(Some(Rc::new("September")));
        for ui in [&metal, &nimbus] {
            let mut g = Recorder::default();
            ui.with_combo_box(&combo, &Mono, Default::default(), |delegate| {
                assert!(delegate.preferred_size(&combo).unwrap().width > 110);
                delegate.update(&mut g, &combo);
            });
            assert!(g.labels.iter().any(|(label, _)| label == "[April]"));
        }
        let mut field = JTextField::new(&[65, 66], 3);
        field.text.component.bounds = R::new(0, 0, 80, 25);
        field.text.focus_gained();
        let mut g = Recorder::default();
        nimbus.paint_text(&field, &Mono, false, &mut g);
        assert!(g.fills.len() > 1);
        assert_eq!(
            metal.text_ui(&field, &Mono, 1, 2).selected_text_color,
            OCEAN_THEME.black
        );
    }
    {
        use unjw_swing::menu::{JCheckBoxMenuItem, JMenu, JPopupMenu};
        let check = JCheckBoxMenuItem::new("Wrap".into(), true);
        let popup = JPopupMenu::default();
        popup.add(check.0.clone());
        popup.add(Rc::new(JMenu::new("More".into())));
        let columns = nimbus.menu_columns(&popup, &Mono, &|_| String::new());
        assert_eq!((columns.check, columns.arrow), (9, 9));
        check.0.bounds.set(R::new(0, 0, 140, 32));
        check.0.set_armed(true);
        let mut rec = Recorder::default();
        nimbus.paint_menu_row(
            &mut rec,
            check.0.as_ref(),
            columns,
            &Mono,
            &|_| String::new(),
            false,
        );
        assert!(!rec.fills.is_empty());
        assert_eq!(rec.labels.last().unwrap(), &("Wrap".into(), 0xffffffff));
    }

    {
        use unjw_swing::{
            choice::{JTabbedPane, Page},
            panes::Point,
            plaf::TabContext,
        };
        let mut tabs = JTabbedPane::<()>::default();
        tabs.component.bounds = R::new(0, 0, 184, 80);
        for name in ["One", "Two"] {
            tabs.add_tab(Page::new(name.into(), None))
        }
        let paint = |rollover| {
            let mut rec = Recorder::default();
            nimbus.with_tabs(
                &tabs,
                &Mono,
                TabContext {
                    rollover,
                    ..Default::default()
                },
                |ui| {
                    let b = ui.tab_bounds(&tabs, 1);
                    assert_eq!(
                        ui.tab_for_coordinate(
                            &tabs,
                            Point {
                                x: b.x + 1,
                                y: b.y + 1
                            }
                        ),
                        Some(1)
                    );
                    ui.paint(&mut rec, &tabs);
                },
            );
            assert_eq!(rec.labels.last().unwrap().0, "One");
            assert!(!rec.fills.is_empty());
            rec.fills
        };
        assert_ne!(paint(None), paint(Some(1)));
    }

    g.fills.clear();
    nimbus.paint_button(&button, &Mono, Default::default(), &mut g);
    assert_eq!(g.labels.last().unwrap(), &("Apply".to_owned(), 0xff123456));
    let normal = std::mem::take(&mut g.fills);
    assert!(!normal.is_empty());
    button.model.borrow_mut().set_armed(true);
    button.model.borrow_mut().set_pressed(true, 0, 0);
    nimbus.paint_button(&button, &Mono, Default::default(), &mut g);
    assert!(!g.fills.is_empty());
    assert_ne!(normal, g.fills);
    for kind in [ButtonKind::Check, ButtonKind::Radio, ButtonKind::Toggle] {
        g.fills.clear();
        nimbus.paint_button(
            &button,
            &Mono,
            ButtonContext {
                kind,
                ..Default::default()
            },
            &mut g,
        );
        assert!(!g.fills.is_empty());
    }
    use unjw_swing::controls::JProgressBar;
    let mut progress = JProgressBar::default();
    progress.component.bounds = R::new(0, 0, 150, 19);
    progress.set_value(100);
    for indeterminate in [false, true] {
        progress.indeterminate = indeterminate;
        g.fills.clear();
        nimbus.with_progress_bar(&progress, 13, |ui| {
            assert_eq!(ui.preferred_size(&progress), Some(Dimension::new(150, 19)));
            ui.paint(&mut g, &progress);
        });
        assert!(!g.fills.is_empty());
    }
    let original = colors.get_color("nimbusBlueGrey").unwrap();
    colors.put("nimbusBase", Some(Value::Color(0xff994411)));
    assert_ne!(colors.get_color("nimbusBlueGrey"), Some(original));
    assert_eq!(colors.get_int("ProgressBar.tileWidth"), 27);
}
#[test]
fn nimbus_extended_states() {
    use unjw_swing::{
        controls::JComponent,
        defaults::{UIDefaults, Value},
        plaf::{
            nimbus::{NimbusStyle, State},
            synth::SynthConstants,
        },
    };
    let mut d = UIDefaults::default();
    d.put(
        "ProgressBar.States",
        Some(Value::Text("Enabled,Disabled,Finished".into())),
    );
    d.put("ProgressBar[Enabled+Finished].color", Some(Value::Color(4)));
    d.put("ProgressBar[Disabled].color", Some(Value::Color(5)));
    let style = NimbusStyle::new("ProgressBar", &mut d);
    let state = State {
        synth: SynthConstants::ENABLED,
        progress: Some(1.),
        ..Default::default()
    };
    let mut component = JComponent::default();
    assert_eq!(
        style.get(style.extended_state(&component, &state), "color"),
        Some(&Value::Color(4))
    );
    component.put_client_property("Nimbus.State".into(), Some("Disabled".to_string()));
    assert_eq!(
        style.get(style.extended_state(&component, &state), "color"),
        Some(&Value::Color(5))
    );
}
#[test]
fn range_and_choice_delegates() {
    use unjw_swing::{
        Rectangle,
        choice::*,
        controls::*,
        panes::{Dimension, Point},
        plaf::{ListUI, TabbedPaneUI, basic::*},
        utilities::FontMetrics,
    };
    let mut slider = JSlider::default();
    let ui = BasicSliderUI {
        track: Rectangle::new(10, 0, 100, 10),
        ..Default::default()
    };
    assert_eq!(ui.position_for_value(&slider, 100), 109);
    slider.component.right_to_left = true;
    assert_eq!(ui.value_for_position(&slider, 10), 100);
    let mut bar = JScrollBar::default();
    bar.component.bounds = Rectangle::new(0, 0, 16, 132);
    let ui = BasicScrollBarUI::default();
    assert_eq!(ui.layout(&bar).thumb.height, 10);
    ui.drag(&mut bar, 106);
    assert_eq!(bar.value(), 90);
    struct Metrics;
    impl FontMetrics for Metrics {
        fn width(&self, text: &str) -> i32 {
            text.len() as i32 * 5
        }
        fn height(&self) -> i32 {
            10
        }
        fn ascent(&self) -> i32 {
            8
        }
        fn icon_size(&self, _: usize) -> Dimension {
            Dimension::new(10, 12)
        }
    }
    let mut list = JList::new(vec![1, 2, 3, 4, 5]);
    list.layout_orientation = ListOrientation::HorizontalWrap;
    list.visible_row_count = 2;
    list.fixed_cell_width = 10;
    list.fixed_cell_height = 12;
    list.component.bounds = Rectangle::new(0, 0, 30, 24);
    let ui = BasicListUI {
        metrics: &Metrics,
        selection_foreground: 0,
        selection_background: 1,
    };
    assert_eq!(ui.location_to_index(&list, Point { x: 15, y: 14 }), Some(4));
    assert!(list.set_drop_mode(unjw_swing::choice::DropMode::OnOrInsert));
    let on = list.drop_location_for_point(&ui, Point { x: 15, y: 14 });
    assert_eq!((on.index, on.insert), (Some(4), false));
    let below = list.drop_location_for_point(&ui, Point { x: 15, y: 28 });
    assert_eq!((below.index, below.insert), (Some(5), true));
    use unjw_swing::panes::Scrollable;
    let view = list.viewport(&ui, Dimension::new(10, 24), Some(12));
    let r = Rectangle::new(20, 0, 10, 24);
    assert_eq!(view.first_visible_index(r), Some(2));
    assert_eq!(view.last_visible_index(r), Some(2));
    assert_eq!(view.block_increment(r, Orientation::Vertical, 1), 12);
    let r = Rectangle::new(13, 4, 15, 20);
    assert_eq!(view.unit_increment(r, Orientation::Vertical, 1), 8);
    assert_eq!(view.unit_increment(r, Orientation::Horizontal, -1), 3);
    list.set_selected_index(3);
    list.insert_items(1, vec![10, 11]);
    assert_eq!(list.selected_index(), Some(5));
    list.remove_items(0, 2);
    assert_eq!(list.selected_index(), Some(2));
    assert_eq!(list.selected_value(), Some(&4));
    list.set_selected_index(0);
    let list_bounds = list.component.bounds;
    ui.perform_action(&mut list, "selectNextColumnExtendSelection", list_bounds);
    assert_eq!(list.selected_indices(), [0, 1]);
    ui.perform_action(&mut list, "selectNextRowChangeLead", list_bounds);
    assert_eq!(list.selection.lead(), Some(3));
    assert_eq!(list.selected_indices(), [0, 1]);
    ui.perform_action(&mut list, "addToSelection", list_bounds);
    assert_eq!(list.selected_indices(), [0, 1, 3]);
    assert_eq!(list.selection.anchor(), Some(0));
    use unjw_swing::{DefaultMutableTreeNode as Node, DefaultTreeModel, tree_view::JTree};
    let root = Node::new(0, true);
    root.add(Node::new(1, false)).unwrap();
    let mut tree = JTree::new(DefaultTreeModel::new(root));
    tree.visible_row_count = 2;
    tree.row_height = 0;
    let tree_ui = BasicTreeUI::new(&Metrics);
    {
        use unjw_swing::plaf::{ComponentUI, TreeUI};
        let html = "<html>one<br>two</html>";
        let list = JList::new(vec![html, "next"]);
        assert_eq!(ui.preferred_size(&list).unwrap().height, 34);
        assert_eq!(ui.location_to_index(&list, Point { x: 1, y: 21 }), Some(0));
        assert_eq!(ui.location_to_index(&list, Point { x: 1, y: 22 }), Some(1));
        let root = Node::new(html, true);
        root.add(Node::new("next", false)).unwrap();
        let mut tree = JTree::new(DefaultTreeModel::new(root));
        tree.row_height = 0;
        let second = tree.path_for_row(1).unwrap();
        assert_eq!(tree_ui.path_bounds(&tree, &second).unwrap().y, 22);
        let hit = tree_ui
            .closest_path_for_location(&tree, Point { x: 1, y: 22 })
            .unwrap();
        assert_eq!(tree.row_for_path(&hit), 1);
    }
    let view = tree.viewport(&tree_ui, Dimension::new(100, 24));
    assert_eq!(view.preferred_scrollable_viewport_size().height, 24);
    assert_eq!(view.unit_increment(r, Orientation::Vertical, -1), 4);
    assert_eq!(view.unit_increment(r, Orientation::Vertical, 1), 8);
    assert_eq!(view.block_increment(r, Orientation::Horizontal, 1), 15);
    tree_ui.perform_action(&mut tree, "selectFirst", r);
    tree_ui.perform_action(&mut tree, "selectChildChangeLead", r);
    assert_eq!(tree.selection_rows(), [0]);
    assert_eq!(
        tree.row_for_path(tree.lead_selection_path.as_ref().unwrap()),
        1
    );
    tree_ui.perform_action(&mut tree, "extendTo", r);
    assert_eq!(tree.selection_rows(), [0, 1]);
    tree_ui.perform_action(&mut tree, "selectParent", r);
    assert_eq!(tree.selection_rows(), [0]);
    tree_ui.perform_action(&mut tree, "selectParent", r);
    assert_eq!(tree.row_count(), 1);
    tree_ui.perform_action(&mut tree, "selectChild", r);
    assert_eq!(tree.row_count(), 2);
    let mut tabs = JTabbedPane::<usize>::default();
    for label in ["abc", "def", "ghi"] {
        tabs.add_tab(Page::new(label.into(), None))
    }
    tabs.component.bounds = Rectangle::new(0, 0, 37, 75);
    let ui = BasicTabbedPaneUI {
        metrics: &Metrics,
        tab_insets: Default::default(),
        area_insets: Default::default(),
        text_icon_gap: 4,
        selected_color: 0,
        scroll_offset: 0,
    };
    assert_eq!(ui.tab_run_count(&tabs), 2);
    assert_eq!(ui.tab_for_coordinate(&tabs, Point { x: 1, y: 13 }), Some(2));
    let mut focus = TabFocus::default();
    assert_eq!(
        ui.perform_action(&mut tabs, &mut focus, "navigateDown", false),
        Some(TabAction::Reveal(2))
    );
    assert_eq!(tabs.model.selected_index(), 0);
    ui.perform_action(&mut tabs, &mut focus, "selectTabWithFocus", false);
    assert_eq!(tabs.model.selected_index(), 2);
    tabs.set_enabled_at(0, false);
    ui.perform_action(&mut tabs, &mut focus, "navigateNext", true);
    assert_eq!(tabs.model.selected_index(), 1);
    let tag = Rc::new(1);
    assert!(tabs.set_tab_component_at(1, Some(tag.clone())));
    assert!(tabs.set_tab_component_at(2, Some(tag)));
    assert!(tabs.tabs()[1].tab_component.is_none());
}
#[test]
fn table_header_and_selection() {
    use unjw_swing::{DefaultTableModel, Rectangle, table_view::*};
    let mut table = JTable::new(DefaultTableModel::<i32>::new(4, 3));
    table.change_selection(1, 0, false, false);
    table.change_selection(3, 1, false, true);
    assert!(table.is_cell_selected(2, 0));
    assert!(!table.is_cell_selected(0, 0));
    let mut header = JTableHeader::default();
    header.component.bounds = Rectangle::new(0, 0, 225, 22);
    table.left_to_right = false;
    assert_eq!(header.header_rect(&table, 0).x, 150);
    assert_eq!(header.column_at_point(&table, 224), Some(0));
    assert!(header.drag(&mut table, 0, -90));
    assert_eq!(header.dragged_column, Some(1));
    assert_eq!(header.dragged_distance, -15);
    header.release();
    assert!(header.resize(&mut table, 1, 42));
    assert_eq!(header.header_rect(&table, 1).width, 42);
    assert_eq!(
        header.perform_action(&mut table, "moveColumnLeft"),
        Some(HeaderAction::Reveal(header.header_rect(&table, 1)))
    );
    let model = table.convert_column_index_to_model(1).unwrap();
    header.perform_action(&mut table, "toggleSortOrder");
    assert_eq!(table.sorter.sort_keys()[0].column, model);
    header.perform_action(&mut table, "resizeLeft");
    assert_eq!(header.header_rect(&table, 1).width, 76);
}
#[test]
fn split_and_scroll_delegates() {
    use unjw_swing::{Rectangle, panes::*, plaf::basic::*};
    let mut split = JSplitPane::<usize>::default();
    split.divider_size = 10;
    split.set_resize_weight(0.5);
    let ui = BasicSplitPaneUI {
        preferred: [Dimension::new(30, 20); 2],
        minimum: [Dimension::new(20, 10); 2],
        ..Default::default()
    };
    ui.resize(&mut split, Dimension::new(110, 40));
    assert_eq!(split.divider_location(), 50);
    ui.drag(&mut split, 99, false);
    assert_eq!(split.divider_location(), 50);
    ui.drag(&mut split, 99, true);
    assert_eq!(split.divider_location(), 80);
    let mut scroll = JScrollPane::default();
    scroll.layout(
        Rectangle::new(0, 0, 100, 100),
        Dimension::new(80, 200),
        None,
        Dimension::new(10, 10),
    );
    let ui = BasicScrollPaneUI {
        viewport_border: None,
    };
    assert!(ui.wheel(&mut scroll, 1, false, false, 3));
    assert_eq!(scroll.viewport.view_position().y, 3);
    use unjw_swing::{DefaultTableModel, table_view::JTable};
    let mut table = JTable::new(DefaultTableModel::<i32>::new(20, 1));
    table.set_row_height_at(1, 30);
    table.set_row_height_at(2, 25);
    scroll.layout(
        Rectangle::new(0, 0, 100, 100),
        Dimension::new(75, table.total_height()),
        Some(&table),
        Dimension::new(10, 10),
    );
    assert!(ui.wheel_with_view(&mut scroll, Some(&table), 1, false, false, 3));
    assert_eq!(scroll.viewport.view_position().y, 71);
    assert!(ui.wheel_with_view(&mut scroll, Some(&table), -1, false, false, 2));
    assert_eq!(scroll.viewport.view_position().y, 16);
    assert!(ui.wheel_with_view(&mut scroll, Some(&table), 1, false, false, 100));
    assert_eq!(scroll.viewport.view_position().y, 103);
    scroll.component.disabled = true;
    assert!(!ui.wheel_with_view(&mut scroll, Some(&table), 1, false, true, 1));
}
#[test]
fn directory_and_chooser() {
    use std::{
        io,
        path::{Path, PathBuf},
    };
    use unjw_swing::{
        filechooser::*,
        plaf::{FileChooserUI, basic::BasicFileChooserUI},
    };
    #[derive(Clone)]
    struct Fs;
    impl FileSystemView for Fs {
        fn roots(&self) -> Vec<PathBuf> {
            vec!["/".into()]
        }
        fn home_directory(&self) -> PathBuf {
            "/".into()
        }
        fn exists(&self, path: &Path) -> bool {
            path != Path::new("/new.txt")
                && !path.to_string_lossy().contains('*')
                && !path.ends_with("新規フォルダ.1")
                && !path.ends_with("Neuer Ordner (2)")
        }
        fn is_directory(&self, p: &Path) -> bool {
            p == Path::new("/") || p == Path::new("/dir")
        }
        fn is_hidden_file(&self, _: &Path) -> bool {
            false
        }
        fn files(&self, _: &Path, _: bool) -> io::Result<Vec<PathBuf>> {
            Ok(vec![
                "/b.TXT".into(),
                "/dir".into(),
                "/a.txt".into(),
                "/other".into(),
            ])
        }
        fn create_new_folder(&self, _: &Path) -> io::Result<PathBuf> {
            Ok("/dir".into())
        }
        fn link_location(&self, _: &Path) -> io::Result<Option<PathBuf>> {
            Ok(None)
        }
    }
    {
        use unjw_swing::Theme;
        let absent = Path::new("/new.txt");
        assert_eq!(Fs.parent_directory(absent), None);
        assert!(Fs.is_parent(Path::new("/"), absent));
        assert_eq!(Fs.chooser_combo_box_files(), Fs.roots());
        assert_eq!(Fs.chooser_shortcut_panel_files(), [Fs.home_directory()]);
        for (kind, locale, name) in [
            (FileSystemKind::Unix, "ja", "新規フォルダ.1"),
            (FileSystemKind::Windows, "de", "Neuer Ordner (2)"),
        ] {
            let path = Path::new("/dir").join(name);
            let created = kind
                .create_folder(&Fs, Path::new("/dir"), Theme::Metal, locale, |p| {
                    assert_eq!(p, path);
                    Ok(())
                })
                .unwrap();
            assert_eq!(created, path);
        }
        let error = FileSystemKind::Generic
            .create_folder(
                &Fs,
                Path::new("/dir"),
                Theme::Metal,
                "en",
                |_| unreachable!(),
            )
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    }
    {
        use unjw_swing::dispatch::EventQueue;
        let queue = EventQueue::default();
        let chooser = Rc::new(RefCell::new(JFileChooser::new(Fs)));
        let ui = Rc::new(BasicFileChooserUI::default());
        let states = Rc::new(RefCell::new(Vec::new()));
        let observed = states.clone();
        ui.model
            .borrow()
            .busy
            .add(move |b| observed.borrow_mut().push(*b));
        let mut tasks = Vec::new();
        ui.rescan_async(&chooser, &queue, |job| tasks.push(job));
        ui.rescan_async(&chooser, &queue, |job| tasks.push(job));
        std::thread::spawn(tasks.remove(0)).join().unwrap();
        assert_eq!(queue.dispatch_pending(10), 1);
        assert!(ui.model.borrow().is_busy());
        assert!(ui.model.borrow().entries().is_empty());
        std::thread::spawn(tasks.remove(0)).join().unwrap();
        assert_eq!(queue.dispatch_pending(10), 1);
        assert_eq!(ui.model.borrow().entries().len(), 4);
        assert_eq!(states.borrow().as_slice(), &[true, false]);
        ui.rescan_async(&chooser, &queue, drop);
        queue.dispatch_pending(10);
        assert!(!ui.model.borrow().is_busy());
        assert_eq!(ui.model.borrow().error, Some(io::ErrorKind::Interrupted));
        ui.rescan_async(&chooser, &queue, |job| tasks.push(job));
        ui.model.borrow_mut().invalidate_file_cache();
        tasks.pop().unwrap()();
        queue.dispatch_pending(10);
        assert_eq!(ui.model.borrow().error, Some(io::ErrorKind::Interrupted));
    }
    {
        use unjw_swing::windows::JDialog;
        let window = || JDialog::new(None, String::new(), false, Rc::new(1), Rc::new(2), true);
        let ui = BasicFileChooserUI::default();
        let mut chooser = JFileChooser::new(Fs);
        let events = Rc::new(RefCell::new(vec![]));
        let sink = events.clone();
        chooser.actions.add(move |r| sink.borrow_mut().push(*r));
        let answer = chooser.show_dialog(window(), &ui, Some("Run".into()), |c| {
            let dialog = c.dialog().unwrap();
            assert!(dialog.modal && dialog.window.is_visible());
            assert_eq!(dialog.title, "Run");
            assert_eq!(
                c.show_dialog(window(), &ui, None, |_| unreachable!()),
                DialogResult::Error
            );
            c.approve_selection();
            assert!(!c.dialog().unwrap().window.is_visible());
        });
        assert_eq!(answer, DialogResult::Approve);
        assert!(chooser.dialog().is_none());
        assert_eq!(
            chooser.show_save_dialog(window(), &ui, |c| c.window_closing()),
            DialogResult::Cancel
        );
        assert_eq!(chooser.approve_button_text, None);
        assert_eq!(
            chooser.show_open_dialog(window(), &ui, |c| c.cancel_selection()),
            DialogResult::Cancel
        );
        assert_eq!(
            *events.borrow(),
            vec![DialogResult::Approve, DialogResult::Cancel]
        );
    }
    {
        use unjw_swing::plaf::ComponentUI;
        let mut c = JFileChooser::new(Fs);
        let ui = BasicFileChooserUI::default();
        c.set_accessory(Some(38));
        assert_eq!(c.accessory(), Some(38));
        c.set_approve_button_mnemonic_char(u16::from(b'g'));
        assert_eq!(c.approve_button_mnemonic, 71);
        assert_eq!(c.set_drag_enabled(true, true), Err(HeadlessException));
        assert!(!c.drag_enabled());
        c.set_drag_enabled(true, false).unwrap();
        assert!(c.drag_enabled());
        ui.install_ui(&mut c);
        c.set_selected_file(Some("/a.txt".into()));
        let index = ui.model.borrow().index_of(Path::new("/a.txt")).unwrap();
        assert_eq!(ui.visible_index.get(), Some(index));
        c.set_multi_selection_enabled(true);
        c.set_selected_files(vec!["/dir".into(), "/b.TXT".into()]);
        assert_eq!(ui.visible_index.get(), Some(index));
        ui.uninstall_ui(&mut c);
        c.ensure_file_is_visible(Path::new("/a.txt"));
        assert_eq!(ui.visible_index.get(), None);
        let raw = |text: &str| text.encode_utf16().collect::<Vec<_>>();
        let extensions = [raw("TXt"), raw("İ"), vec![0xd800]];
        assert!(FileNameExtensionFilter::accepts_name(
            &raw("a.txt"),
            &extensions
        ));
        assert!(FileNameExtensionFilter::accepts_name(
            &raw("a.i\u{307}"),
            &extensions
        ));
        assert!(!FileNameExtensionFilter::accepts_name(
            &raw(".txt"),
            &extensions
        ));
        assert!(FileNameExtensionFilter::accepts_name(
            &[65, 46, 0xd800],
            &extensions
        ));
        assert!(!FileNameExtensionFilter::accepts_name(
            &[65, 46, 0xdc00],
            &extensions
        ));
    }
    {
        let mut c = JFileChooser::new(Fs);
        let ui = BasicFileChooserUI::default();
        let all = ui.accept_all_file_filter(&c);
        assert!(Rc::ptr_eq(&all, c.file_filter().unwrap()));
        let text: Rc<dyn FileFilter> =
            Rc::new(FileNameExtensionFilter::new(None, vec!["txt".into()]).unwrap());
        c.add_choosable_file_filter(text.clone());
        c.set_multi_selection_enabled(true);
        c.set_selected_files(vec!["/x.png".into(), "/a.txt".into()]);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let events = changes.clone();
        c.changes.add(move |event| events.borrow_mut().push(*event));
        c.set_accept_all_file_filter_used(false);
        assert_eq!(c.selected_files(), &[PathBuf::from("/a.txt")]);
        assert_eq!(
            *changes.borrow(),
            [
                "SelectedFileChangedProperty",
                "SelectedFilesChangedProperty",
                "fileFilterChanged",
                "ChoosableFileFilterChangedProperty",
                "acceptAllFileFilterUsedChanged"
            ]
        );
        c.set_accept_all_file_filter_used(true);
        assert!(Rc::ptr_eq(&text, c.file_filter().unwrap()));
        c.remove_choosable_file_filter(&text);
        assert!(Rc::ptr_eq(&all, c.file_filter().unwrap()));
        c.add_choosable_file_filter(text);
        c.reset_choosable_file_filters();
        assert_eq!(c.choosable_file_filters().len(), 1);
        assert!(Rc::ptr_eq(&all, c.file_filter().unwrap()));
    }
    {
        use unjw_swing::plaf::ComponentUI;
        struct Custom;
        impl FileView for Custom {
            fn name(&self, p: &Path) -> Option<String> {
                Some(p.file_stem()?.to_string_lossy().into_owned())
            }
            fn type_description(&self, _: &Path) -> Option<String> {
                Some("Custom".into())
            }
        }
        let mut c = JFileChooser::new(Fs);
        let ui = BasicFileChooserUI::default();
        let path = Path::new("/a.txt");
        ui.install_ui(&mut c);
        ui.view.icons.borrow_mut().insert(path.into(), 7);
        c.set_file_view(Some(Rc::new(Custom)));
        assert_eq!(c.name(path), "a");
        assert_eq!(c.description(path), "a.txt");
        assert_eq!(c.icon(path), Some(7));
        assert_eq!(c.type_description(path), "Custom");
        assert!(!ui.approve(&mut c, "A*.txt"));
        assert_eq!(
            ui.model.borrow().entries(),
            &[PathBuf::from("/dir"), "/a.txt".into()]
        );
        assert!(!ui.approve(&mut c, ""));
        assert!(Rc::ptr_eq(
            c.file_filter().unwrap(),
            c.accept_all_file_filter()
        ));
        c.set_selection_mode(FileSelectionMode::FilesAndDirectories);
        assert!(!ui.approve_with_shortcut(&mut c, "dir", true));
        assert_eq!(c.current_directory(), Some(Path::new("/dir")));
        ui.uninstall_ui(&mut c);
        assert!(c.icon(path).is_none());
    }
    let mut c = JFileChooser::new(Fs);
    let ui = BasicFileChooserUI::default();
    c.set_file_filter(Some(Rc::new(
        FileNameExtensionFilter::new(None, vec!["txt".into()]).unwrap(),
    )));
    ui.rescan_current_directory(&mut c);
    assert_eq!(
        ui.model.borrow().entries(),
        &[PathBuf::from("/dir"), "/a.txt".into(), "/b.TXT".into()]
    );
    c.multi_selection_enabled = true;
    assert!(ui.approve(&mut c, "\"b.TXT\" \"a.txt\""));
    assert_eq!(c.selected_files().len(), 2);
    let mut pane = unjw_swing::internal::FilePane::default();
    pane.select(&ui, &mut c, &[0, 1, 2]);
    assert_eq!(
        c.selected_files(),
        &[PathBuf::from("/a.txt"), PathBuf::from("/b.TXT")]
    );
    pane.editing = c.selected_file().map(Path::to_owned);
    assert!(
        pane.rename(&ui, &mut c, "new.txt", |old, new| {
            assert_eq!(old, Path::new("/a.txt"));
            assert_eq!(new, Path::new("/new.txt"));
            Ok(())
        })
        .unwrap()
    );
    assert_eq!(c.selected_files(), &[PathBuf::from("/new.txt")]);
    let panel = unjw_swing::plaf::metal::MetalFileChooserUI::default();
    c.set_current_directory(Some("/dir".into()));
    assert_eq!(
        panel.directory_choices(&c),
        vec![("/".into(), 0), ("/dir".into(), 1)]
    );
    assert!(panel.choose_directory(&mut c, 0));
    assert_eq!(c.current_directory(), Some(Path::new("/")));
}
#[test]
fn popup_and_text_dispatch() {
    use unjw_swing::{
        Rectangle,
        menu::*,
        plaf::{Bias, TextUI, basic::*},
        text::{components::JPasswordField, view::Metrics},
    };
    let popup = Rc::new(JPopupMenu::default());
    let mut manager = MenuSelectionManager::default();
    let disabled = Rc::new(JMenuItem::new("disabled".into()));
    disabled.button.model.borrow_mut().set_enabled(false);
    popup.add(disabled);
    popup.add_separator();
    let enabled = Rc::new(JMenuItem::new("active".into()));
    popup.add(enabled.clone());
    assert!(BasicPopupMenuUI::select_next(&mut manager, &popup, true));
    assert!(enabled.is_armed());
    BasicPopupMenuUI::cancel(&mut manager, &popup);
    assert!(!enabled.is_armed());
    struct Mono;
    impl Metrics for Mono {
        fn width(&self, units: &[u16]) -> i32 {
            units.len() as i32 * 5
        }
        fn height(&self) -> i32 {
            12
        }
        fn ascent(&self) -> i32 {
            8
        }
    }
    let mut field = JPasswordField::new(&[65, 0xd83d, 0xde00], 10);
    field.field.text.component.bounds = Rectangle::new(0, 0, 80, 20);
    let ui = BasicPasswordFieldUI::new(&Mono, 1, 2);
    assert_eq!(&*field.display_text(), &[42, 42, 42]);
    assert_eq!(
        ui.next_visual_position_from(&field, 1, Bias::Forward, 3)
            .unwrap()
            .0,
        3
    );
    assert_eq!(ui.model_to_view(&field, 3, Bias::Forward).unwrap().x, 15);
}
#[test]
fn editor_pane_content_and_fragment() {
    use unjw_swing::text::editor::JEditorPane;
    let mut pane = JEditorPane::default();
    pane.set_page("local:test#b", |_| {
        Ok::<_, ()>((
            "text/html; charset=UTF-8".into(),
            "<head><title>title</title></head><body><p>1</p><a name='b'>2</a></body>".into(),
        ))
    })
    .unwrap();
    assert_eq!(pane.charset.as_deref(), Some("UTF-8"));
    assert_eq!(pane.text.caret.dot(), 2);
    assert_eq!(pane.text.text(), [49, 10, 50]);
    pane.set_page("local:test#b", |_| Err(())).unwrap();
    pane.set_content_type("text/plain");
    pane.set_text("a\r\nb").unwrap();
    assert_eq!(pane.write().unwrap(), b"a\r\nb");
}
#[test]
fn editor_and_index_moves() {
    use unjw_swing::{DefaultListSelectionModel, ListSelectionModel, cells::*, choice::JComboBox};
    let mut editor =
        DefaultCellEditor::new(EditorComponent::Combo(JComboBox::new(vec![Rc::new(4)])));
    editor.set_value(CellValue::Item(Some(Rc::new(8))));
    assert_eq!(editor.cell_editor_value(), CellValue::Item(None));
    assert!(!editor.should_select_cell(true));
    let mut s = DefaultListSelectionModel::default();
    s.set_interval(2, 4);
    s.insert_index_interval(3, 2, true);
    assert_eq!(s.selected_indices(), [2, 3, 4, 5, 6]);
    s.remove_index_interval(2, 4);
    assert_eq!(s.selected_indices(), [2, 3]);
    assert_eq!(s.lead(), Some(3));
}

#[test]
fn tree_layout_cache() {
    use unjw_swing::{DefaultMutableTreeNode as N, DefaultTreeModel, Rectangle, tree_view::*};
    let root = N::new("root", true);
    let a = N::new("a", true);
    let b = N::new("b", false);
    root.add(a.clone()).unwrap();
    a.add(b.clone()).unwrap();
    let mut tree = JTree::new(DefaultTreeModel::new(root.clone()));
    tree.row_height = 0;
    let h = Rc::new(Cell::new(7));
    let height = h.clone();
    let measure: NodeDimensions<_> = Rc::new(move |_, _, depth, _| {
        Rectangle::new(depth as i32 * 10, 0, 20, height.get() + depth as i32)
    });
    let mut cache = VariableHeightLayoutCache::new(&tree, measure.clone());
    assert_eq!(cache.preferred_height(), 15);
    assert!(cache.set_expanded_state(&mut tree, &a.path(), true));
    assert_eq!(cache.visible_child_count(&root.path()), 2);
    assert_eq!(cache.bounds(&b.path()).unwrap().y, 15);
    h.set(9);
    cache.invalidate_path_bounds(&a.path());
    assert_eq!(cache.bounds(&b.path()).unwrap().y, 17);
    assert_eq!(
        *cache
            .path_closest_to(0, 16)
            .unwrap()
            .last()
            .unwrap()
            .user_object(),
        "a"
    );
    assert_eq!(
        cache.preferred_width(Some(Rectangle::new(0, 0, 100, 17))),
        30
    );
    tree.row_height = 14;
    tree.root_visible = false;
    let mut fixed = FixedHeightLayoutCache::new(&tree, measure);
    assert_eq!(fixed.preferred_height(), 28);
    assert_eq!(fixed.visible_child_count(&root.path()), 2);
    assert!(fixed.set_expanded_state(&mut tree, &a.path(), false));
    assert_eq!(fixed.row_for_path(&b.path()), -1);
    assert_eq!(fixed.preferred_height(), 14);
}

#[test]
fn document_positions_and_iterator() {
    use unjw_swing::text::{PlainDocument, document::*, styled::DefaultStyledDocument};
    let mut doc = PlainDocument::default();
    let first = doc.start_position();
    let end = doc.end_position();
    doc.insert(0, &[97, 98, 10, 99]).unwrap();
    let p = doc.create_position(2);
    assert_eq!((first.offset(), end.offset()), (0, 5));
    doc.remove(1, 2).unwrap();
    assert_eq!(p.offset(), 1);
    assert!(doc.undo());
    assert_eq!(p.offset(), 2);
    assert_eq!(doc.get_text(3..5).unwrap(), [99, 10]);
    let mut styled = DefaultStyledDocument::default();
    styled
        .replace(0..0, doc.text(), &Default::default())
        .unwrap();
    let root = styled.default_root_element();
    let mut it = ElementIterator::new(&root);
    assert_eq!(it.next().unwrap().name, "section");
    assert_eq!(it.next().unwrap().range, 0..3);
    assert_eq!(it.next().unwrap().name, "content");
    assert_eq!(it.previous().unwrap().name, "paragraph");
    assert_eq!(it.depth(), 2);
    assert_eq!(it.count(), 2);
}
#[test]
fn tree_edit_delay() {
    use unjw_swing::{
        DefaultMutableTreeNode, DefaultTreeModel, Rectangle,
        cells::{CellEditor, CellValue},
        tree_view::*,
    };
    let root = DefaultMutableTreeNode::new("test", true);
    let mut tree = JTree::new(DefaultTreeModel::new(root.clone()));
    tree.editable = true;
    tree.set_selection_rows(&[0]);
    let mut e = DefaultTreeCellEditor::default();
    e.offset = 12;
    let mut click = TreeClick {
        left: true,
        count: 1,
        x: 10,
        rtl: false,
        time: 5,
        bounds: Rectangle::new(0, 0, 70, 16),
    };
    assert!(!e.click(&tree, &root, &click));
    assert!(!e.expire(&mut tree, 1500));
    click.x = 24;
    assert!(!e.click(&tree, &root, &click));
    assert!(!e.expire(&mut tree, 1204));
    assert!(e.expire(&mut tree, 1205));
    assert_eq!(
        e.cell_editor_value(),
        CellValue::Text("test".encode_utf16().collect())
    );
}
#[test]
fn formatter_fields_and_bounds() {
    use unjw_swing::text::formatter::*;
    struct Integer;
    impl Format<i32> for Integer {
        fn parse(&self, text: &[u16]) -> Result<i32, ParseException> {
            String::from_utf16_lossy(text)
                .parse()
                .map_err(|_| ParseException(0))
        }
        fn format(&self, v: &i32) -> Result<FormattedValue, ParseException> {
            let units: Vec<_> = v.to_string().encode_utf16().collect();
            let mut fields = vec![(0..units.len(), FormatField::Hour1)];
            if *v < 0 {
                fields.push((0..1, FormatField::Sign))
            }
            Ok(FormattedValue { units, fields })
        }
    }
    let mut spinner = JSpinner::new(SpinnerNumberModel::new(3, Some(0), Some(7), 1).unwrap());
    spinner.install_number_editor(Rc::new(Integer));
    spinner.set_maximum(Some(9));
    let field = spinner.text_editor.as_mut().unwrap();
    field.edit(&[56]);
    spinner.commit_editor().unwrap();
    assert_eq!(*spinner.value(), 8);
    spinner.set_minimum(Some(6));
    spinner.text_editor.as_mut().unwrap().edit(&[53]);
    assert!(spinner.commit_editor().is_err());
    spinner.set_step_size(2);
    assert_eq!(spinner.display_text(), "8");
    assert_eq!(spinner.previous_value(), Some(6));
    let mut n = NumberFormatter::new(Rc::new(Integer));
    n.international.base.allows_invalid = false;
    assert_eq!(n.toggle_sign(&[49], 0, false).unwrap(), [45, 49]);
    assert!(n.is_legal_insert_text(&[0x0662]));
    assert!(!n.is_legal_insert_text(&[0x00b2]));
    n.international.maximum = Some(7);
    assert!(n.string_to_value(&[56]).is_err());
    let mut date = DateFormatter::new(Rc::new(Integer), |v, f, d| {
        assert_eq!(f, 10);
        Some(v + d)
    });
    date.international.maximum = Some(12);
    assert_eq!(date.adjust_value(&11, 0, 1), Ok(12));
    assert!(date.adjust_value(&12, 0, 1).is_err());
}
#[test]
fn writer_wrap_and_keymap() {
    use unjw_swing::text::{components::Keymap, document::AbstractWriter};
    let mut w = AbstractWriter::new(0..10);
    w.max_line_length = 6;
    w.incr_indent();
    w.write(&"abc de\nf".encode_utf16().collect::<Vec<_>>());
    assert_eq!(String::from_utf16_lossy(w.output()), "abc \n  de\n  f");
    let k = KeyStroke::typed(97, 0);
    let action = Rc::new("a");
    let mut parent = Keymap::new(None, None);
    parent.add_action_for_key_stroke(k.clone(), action.clone());
    let mut child = Keymap::new(None, Some(Rc::new(parent)));
    assert_eq!(child.key_strokes_for_action(&action), [k.clone()]);
    child.add_action_for_key_stroke(k.clone(), Rc::new("b"));
    assert!(child.key_strokes_for_action(&action).is_empty());
    child.remove_bindings();
    assert_eq!(child.action(&k), Some(action));
}

#[test]
fn paragraph_flow_breaks() {
    use unjw_swing::{
        Rectangle,
        plaf::Bias,
        text::{style::*, view::*},
    };
    struct Mono;
    impl Metrics for Mono {
        fn width(&self, t: &[u16]) -> i32 {
            5 * t.len() as i32
        }
        fn height(&self) -> i32 {
            10
        }
        fn ascent(&self) -> i32 {
            8
        }
    }
    let mut a = SimpleAttributeSet::default();
    a.add_attribute(StyleConstants::FirstLineIndent, Value::Float(5.));
    let units = [65, 32, 66, 67, 68, 69];
    let para = ParagraphView::new(&units, &Mono, a);
    assert_eq!(para.next_tab_stop(72, 0), 144);
    let flow = para.layout(20);
    assert_eq!(flow.rows.composite.children.len(), 2);
    let bounds = Rectangle::new(0, 0, 20, 20);
    assert_eq!(
        flow.rows.model_to_view(0, bounds, Bias::Forward).unwrap().x,
        5
    );
    assert_eq!(
        flow.rows.model_to_view(2, bounds, Bias::Forward).unwrap().y,
        10
    );
    assert_eq!(
        flow.rows
            .model_to_view(2, bounds, Bias::Backward)
            .unwrap()
            .y,
        0
    );
    let mut emoji = FlowView::new(1);
    emoji.layout(GlyphView::new(&[0xd83d, 0xde00, 65], &Mono));
    assert_eq!(emoji.rows.composite.children[0].range, 0..2);
}

#[test]
fn chooser_diagram_and_swatch() {
    use unjw_swing::{Rectangle, panes::Dimension, text::formatter::AbstractFormatter};
    let mut model = DefaultColorSelectionModel::new(0x7f112233);
    let mut chooser = ColorChooserPanel::new(ColorModel::Rgb, model.selected_color(), "RGB".into());
    chooser.edit_hex(&mut model, 0xff00ff);
    assert_eq!(model.selected_color(), 0x7fff00ff);
    chooser.set_color_transparency_selection_enabled(false, &mut model);
    assert_eq!(model.selected_color(), 0xffff00ff);
    let mut diagram = DiagramComponent::new(true, Rectangle::new(5, 5, 2, 2));
    assert_eq!(
        diagram.render(&chooser.panel),
        [0xffff00ff, 0xffffffff, 0xffff0000, 0xffffff00]
    );
    diagram.mouse_dragged(&mut chooser.panel, 6, 6);
    assert_eq!(chooser.panel.color(), 0xffffff00);
    let mut swatches =
        DefaultSwatchChooserPanel::new(Dimension::new(8, 8), Dimension::new(9, 9), 0, false);
    // In right-to-left mode column zero is at the right edge.
    swatches.main.move_selection(1, 0);
    assert_eq!(swatches.main.selected, 0);
    swatches.main.move_selection(-1, 0);
    assert_eq!(swatches.main.selected, 1);
    swatches.choose(&mut model, false);
    assert_eq!(swatches.recent.select_at(40, 0), Some(0xffccffff));
    let fmt = ValueFormatter {
        length: 6,
        hex: true,
    };
    assert_eq!(fmt.replace("00FF00", 0..2, "ab").as_deref(), Some("ABFF00"));
    assert_eq!(
        String::from_utf16_lossy(&fmt.value_to_string(Some(&-1)).unwrap()),
        "FFFFFF"
    );
}

#[test]
fn layer_event_masks_and_toolbar_docking() {
    use unjw_swing::{
        Rectangle,
        controls::{JPanel, JToolBar, Orientation},
        layer::*,
        panes::{Dimension, Point},
        plaf::basic::{BasicPanelUI, BasicToolBarUI, Dock},
    };
    let calls = Rc::new(Cell::new(0));
    let layer = |consume| {
        let mut l = JLayer::new(Some(JPanel::default()), Rc::new(BasicPanelUI));
        let n = calls.clone();
        l.set_ui(Rc::new(LayerUI {
            handler: Some(Rc::new(move |e, _| {
                n.set(n.get() + 1);
                e.consumed = consume
            })),
            ..Default::default()
        }));
        l.displayable = true;
        l.set_layer_event_mask(16);
        l
    };
    let inner = layer(true);
    let outer = layer(false);
    let mut event = LayerEvent {
        id: 503,
        source: 1,
        consumed: false,
    };
    LayerEventController::dispatch(&[&inner, &outer], &mut event);
    assert_eq!(calls.get(), 0);
    event.id = 501;
    LayerEventController::dispatch(&[&inner, &outer], &mut event);
    assert_eq!(calls.get(), 1);
    let mut c = JToolBar::default();
    c.component.bounds = Rectangle::new(0, 0, 110, 18);
    c.add_separator(3, None);
    let mut ui = BasicToolBarUI::default();
    ui.blocked.push(Dock::North);
    ui.drag_to(
        &c,
        Dimension::new(200, 200),
        Point { x: 199, y: 2 },
        Point::default(),
    );
    assert_eq!(ui.docking, Some(Dock::East));
    ui.float_at(&mut c);
    assert_eq!(c.orientation, Orientation::Vertical);
    assert_eq!(c.separators[&3].0, Orientation::Horizontal);
}

#[test]
fn hierarchy_and_scrolling() {
    use unjw_swing::{Rectangle, managers::*, panes::Point, utilities::*};
    let mut tree = SwingUtilities::default();
    tree.nodes.insert(
        1,
        ComponentNode {
            children: vec![2],
            bounds: Rectangle::new(100, 50, 100, 100),
            kind: ContainerKind::Window,
            ..Default::default()
        },
    );
    tree.nodes.insert(
        2,
        ComponentNode {
            parent: Some(1),
            bounds: Rectangle::new(5, 7, 30, 30),
            ..Default::default()
        },
    );
    let origin = tree.screen_origin(2);
    assert_eq!(origin, Some(Point { x: 105, y: 57 }));
    assert_eq!(tree.deepest_component_at(1, Point { x: 9, y: 9 }), Some(2));
    let mut notify = AncestorNotifier::new(2, &tree);
    let count = Rc::new(Cell::new(0));
    let sink = count.clone();
    notify.changes.add(move |_| sink.set(sink.get() + 1));
    tree.nodes.get_mut(&2).unwrap().hidden = true;
    notify.hierarchy_changed(&tree, 2, Some(1));
    assert_eq!(count.get(), 1);
    let mut scroll = Autoscroller::default();
    scroll.process_mouse_dragged(
        0,
        DragEvent {
            source: 2,
            when: 0,
            modifiers: 0,
            point: Point { x: 32, y: 6 },
            screen: Point { x: 137, y: 63 },
            click_count: 0,
            popup_trigger: false,
        },
        tree.local_bounds(2).unwrap(),
        origin,
    );
    assert!(scroll.tick(99, origin).is_none());
    assert_eq!(
        scroll
            .tick(100, Some(Point { x: 102, y: 57 }))
            .unwrap()
            .point
            .x,
        35
    );
    let mut focus = LegacyGlueFocusTraversalPolicy::default();
    focus.set_next_focusable_component(1, 2);
    focus.set_next_focusable_component(2, 1);
    assert_eq!(focus.traverse(1, false, |_| false, Some), None);
}

#[test]
fn printing_and_laf() {
    use unjw_swing::{
        DefaultTableModel, Rectangle, Theme, defaults::UIManager, panes::Dimension, printing::*,
        table_view::JTable,
    };
    let mut table = JTable::new(DefaultTableModel::<i32>::new(3, 2));
    table.left_to_right = false;
    table.set_row_height(20);
    let format = PageFormat {
        area: Rectangle::new(0, 0, 100, 50),
        ..Default::default()
    };
    let p = TablePrintable::new(&table, PrintMode::Normal, format, 10).unwrap();
    assert_eq!(p.number_of_pages(), 4);
    assert_eq!(p.pages[0].clip, Rectangle::new(75, 0, 75, 40));
    assert_eq!(p.pages[3].clip, Rectangle::new(0, 40, 75, 20));
    let fit = TablePrintable::new(&table, PrintMode::FitWidth, format, 10).unwrap();
    assert_eq!(fit.number_of_pages(), 1);
    let text = TextComponentPrintable::new(
        Dimension::new(100, 20),
        [
            Rectangle::new(0, 0, 1, 31),
            Rectangle::new(0, 2, 1, 9),
            Rectangle::new(0, 31, 1, 12),
        ],
    )
    .unwrap();
    assert_eq!(text.pages, [0..20, 20..31, 31..43]);
    let mut m = UIManager::default();
    assert_eq!(
        m.defaults.tables[0].get_string("ButtonUI").unwrap(),
        "javax.swing.plaf.metal.MetalButtonUI"
    );
    m.set_look_and_feel_class(Theme::Nimbus.class()).unwrap();
    assert_eq!(
        m.defaults.tables[0]
            .get_string("ToolBarSeparatorUI")
            .unwrap(),
        "javax.swing.plaf.synth.SynthSeparatorUI"
    );
    assert!(m.set_look_and_feel_class("nonexistent").is_err());
}

#[test]
fn basic_press_html_transfer() {
    use unjw_swing::{
        Rectangle, controls::AbstractButton, panes::Point, plaf::basic::*, transfer::Transferable,
    };
    let mut b = AbstractButton::new(None, true, false);
    b.multi_click_threshold = 100;
    b.label.component.bounds = Rectangle::new(0, 0, 30, 40);
    let mut l = BasicButtonListener::default();
    assert!(l.mouse_pressed(&b, Point::default(), true, 10, 0));
    l.mouse_released(&b, true, 15, 0);
    assert!(b.is_selected());
    assert!(!l.mouse_pressed(&b, Point::default(), true, 20, 0));
    l.mouse_released(&b, true, 22, 0);
    assert!(b.is_selected());
    let c = &mut b.label.component;
    BasicHTML::update_renderer(c, "<HTML><b>test</b></HTML>");
    assert_eq!(
        c.client_property::<String>("AccessibleName")
            .map(String::as_str),
        Some("test")
    );
    c.put_client_property("AccessibleName".into(), Some("fixed".to_string()));
    BasicHTML::update_renderer(c, "plain");
    assert_eq!(
        c.client_property::<String>("AccessibleName").unwrap(),
        "fixed"
    );
    let data = BasicTransferable::new(Some("x".into()), Some("<b>x</b>".into()));
    assert_eq!(data.flavors().len(), 8);
    assert_eq!(
        data.data(&data.flavors()[4]).unwrap(),
        TransferData::Reader(vec![120])
    );
}

#[test]
fn basic_styled_geometry_and_repeat() {
    use unjw_swing::{
        Rectangle,
        panes::Dimension,
        plaf::{Bias, ComponentUI, TextUI, basic::*},
        text::{editor::JTextPane, view::Metrics},
        utilities::FontMetrics,
    };
    struct Mono;
    impl Metrics for Mono {
        fn width(&self, t: &[u16]) -> i32 {
            t.len() as i32 * 5
        }
        fn height(&self) -> i32 {
            10
        }
        fn ascent(&self) -> i32 {
            8
        }
    }
    impl FontMetrics for Mono {
        fn width(&self, t: &str) -> i32 {
            t.len() as i32 * 5
        }
        fn height(&self) -> i32 {
            10
        }
        fn ascent(&self) -> i32 {
            8
        }
        fn icon_size(&self, _: usize) -> Dimension {
            Dimension::new(10, 10)
        }
    }
    use unjw_swing::{
        panes::Scrollable,
        text::components::{JTextArea, JTextField},
    };
    let ui = BasicTextUI::new(&Mono, 1, 2);
    {
        use unjw_swing::{
            panes::Point,
            text::{
                BadLocation,
                components::{Caret, NavigationFilter},
            },
        };
        let mut c = JTextArea::new(&"one two".encode_utf16().collect::<Vec<_>>(), 1, 10);
        let bounds = Rectangle::new(0, 0, 55, 15);
        c.text.component.bounds = bounds;
        let mut mouse = CaretMouseHandler::default();
        let e = CaretMouseEvent {
            at: Point { x: 25, y: 3 },
            clicks: 2,
            ..Default::default()
        };
        mouse.press(&ui, &mut c, e).unwrap();
        mouse.click(&ui, &mut c, e).unwrap();
        assert_eq!(c.text.caret.selection(), 4..7);
        assert!(c.text.is_focus_owner());
        let at = Point { x: 5, y: 3 };
        mouse
            .press(
                &ui,
                &mut c,
                CaretMouseEvent {
                    at,
                    consumed: true,
                    ..e
                },
            )
            .unwrap();
        assert_eq!(c.text.caret.selection(), 4..7);
        mouse
            .release(&ui, &mut c, CaretMouseEvent { at, ..e })
            .unwrap();
        mouse.drag(&ui, &mut c, e).unwrap();
        assert_eq!(c.text.caret.selection(), 1..5);
        use unjw_swing::text::formatter::{
            DefaultFormatterFactory, JFormattedTextField, MaskFormatter,
        };
        let mask = MaskFormatter::new(&[35, 35, 45, 35, 35]);
        let mut formatted = JFormattedTextField::new(
            DefaultFormatterFactory::new(Rc::new(mask)),
            Some(vec![49, 50, 45, 51, 52]),
        );
        formatted.field.text.set_caret_position(1).unwrap();
        ui.perform_action(&mut formatted, "caret-forward", &[], bounds)
            .unwrap();
        assert_eq!(formatted.field.text.caret.dot(), 3);
        ui.perform_action(&mut formatted, "selection-backward", &[], bounds)
            .unwrap();
        assert_eq!(formatted.field.text.caret.selection(), 1..3);
        use unjw_swing::accessible::AccessibleEditableText;
        assert!(!formatted.insert_text_at_index(0, &[65]).unwrap());
        assert!(formatted.insert_text_at_index(0, &[57]).unwrap());
        assert_eq!(formatted.field.text.text(), &[57, 50, 45, 51, 52]);
        assert_eq!(
            formatted.insert_text_at_index(6, &[49]),
            Err(BadLocation(6))
        );
        struct Limit;
        impl NavigationFilter for Limit {
            fn set_dot(&self, b: &mut dyn Caret, len: usize, dot: i32) -> Result<(), BadLocation> {
                b.set_dot(len, dot.max(2))
            }
            fn move_dot(&self, b: &mut dyn Caret, len: usize, dot: i32) -> Result<(), BadLocation> {
                b.move_dot(len, dot.min(4))
            }
            fn next_visual_position(
                &self,
                pos: i32,
                bias: Bias,
                d: i32,
                ui: &dyn Fn(i32, Bias, i32) -> Option<(i32, Bias)>,
            ) -> Option<(i32, Bias)> {
                ui(pos + 1, bias, d)
            }
        }
        c.text.navigation_filter = Some(std::rc::Rc::new(Limit));
        c.text.set_caret_position(0).unwrap();
        assert_eq!(c.text.caret.dot(), 2);
        ui.perform_action(&mut c, "caret-forward", &[], bounds)
            .unwrap();
        assert_eq!(c.text.caret.dot(), 4);
        c.text.select_all();
        assert_eq!(c.text.caret.selection(), 2..4);
        assert!(c.text.set_caret_position(-1).is_err());
    }
    let mut field = JTextField::new(&[97; 10], 2);
    field.text.component.bounds = Rectangle::new(0, 0, 21, 12);
    ui.layout_field(&mut field);
    field.scroll_rect_to_visible(Rectangle::new(28, 0, 2, 8));
    assert_eq!(field.scroll_offset(), 10);
    field.scroll_rect_to_visible(Rectangle::new(-3, 0, 1, 8));
    assert_eq!(field.scroll_offset(), 7);
    let mut area = JTextArea::new(&[97; 12], 3, 4);
    assert_eq!(ui.preferred_size(&area), Some(Dimension::new(61, 30)));
    area.line_wrap = true;
    let view = area.viewport(
        Dimension::new(61, 30),
        Dimension::new(23, 23),
        Dimension::new(5, 10),
    );
    assert_eq!(
        view.preferred_scrollable_viewport_size(),
        Dimension::new(20, 30)
    );
    assert!(view.tracks_viewport_width());
    assert!(!view.tracks_viewport_height());
    use unjw_swing::text::components::JPasswordField;
    let content: Vec<_> = "one two\n😀!".encode_utf16().collect();
    let mut area = JTextArea::new(&content, 0, 0);
    let r = Rectangle::new(0, 0, 100, 50);
    area.text.component.bounds = r;
    area.text.set_caret_position(0).unwrap();
    ui.perform_action(&mut area, "selection-next-word", &[], r)
        .unwrap();
    assert_eq!(area.text.selected_text(), Some(&content[..4]));
    ui.perform_action(&mut area, "delete-next", &[], r).unwrap();
    ui.perform_action(&mut area, "caret-next-word", &[], r)
        .unwrap();
    assert_eq!(area.text.caret.dot(), 3);
    ui.perform_action(&mut area, "delete-next-word", &[], r)
        .unwrap();
    ui.perform_action(&mut area, "delete-next", &[], r).unwrap();
    assert_eq!(String::from_utf16(area.text.text()).unwrap(), "two!");
    let mut secret = JPasswordField::new(&content, 0);
    let before_cut = secret.password();
    secret.field.text.select_all();
    assert_eq!(
        ui.perform_action(&mut secret, "cut-to-clipboard", &[], r)
            .unwrap(),
        TextActionResult::Unavailable
    );
    assert_eq!(secret.password(), before_cut);
    let mut text = JTextPane::default();
    text.component.bounds = Rectangle::new(0, 0, 21, 60);
    text.replace_selection(&[65, 32, 66, 67, 68, 69]).unwrap();
    let ui = BasicTextPaneUI(BasicTextUI::new(&Mono, 1, 2));
    assert_eq!(ui.preferred_size(&text).unwrap().height, 20);
    assert_eq!(ui.model_to_view(&text, 2, Bias::Forward).unwrap().y, 10);
    let mut s = JSpinner::new(SpinnerNumberModel::default());
    let mut ui = BasicSpinnerUI::new(&Mono);
    ui.pressed(true, 100);
    assert!(!ui.tick(&mut s, 399));
    assert!(ui.tick(&mut s, 400));
    assert!(ui.tick(&mut s, 460));
    ui.released();
    assert!(!ui.tick(&mut s, 520));
    assert_eq!(*s.value(), 2);
    s.component.bounds = unjw_swing::Rectangle::new(0, 0, 100, 21);
    assert!(ui.press_at(&s, 99, 10, 600));
    ui.drag_to(&s, 99, 11, 610);
    assert!(!ui.tick(&mut s, 900));
    ui.drag_to(&s, 99, 1, 910);
    assert!(!ui.tick(&mut s, 1209));
    assert!(ui.tick(&mut s, 1210));
    ui.focus_lost();
    assert!(!ui.release_at(&mut s, 99, 1));
    s.set_right_to_left(true);
    assert!(ui.press_at(&s, 1, 11, 1300));
    assert!(ui.release_at(&mut s, 1, 11));
    assert_eq!(*s.value(), 2);
}
#[test]
fn dense_slider_ticks_and_synth_padding() {
    use unjw_swing::{
        Rectangle,
        controls::{JProgressBar, JSlider, Orientation},
        defaults::Value,
        plaf::{
            basic::{BasicProgressBarUI, BasicSliderUI},
            synth::*,
        },
    };
    let slider = JSlider::new(Orientation::Horizontal, i32::MIN, i32::MAX, 0).unwrap();
    let ui = BasicSliderUI {
        track: Rectangle::new(0, 0, 20, 16),
        ..Default::default()
    };
    assert_eq!(ui.tick_positions(&slider, 1), (0..20).collect::<Vec<_>>());
    struct Painter;
    impl SynthPainter for Painter {
        fn paint(&self, _: &SynthContext<'_>, _: PaintPart, _: &mut dyn Graphics, _: Rectangle) {
            unreachable!()
        }
    }
    let mut style = SynthStyle::default();
    style
        .defaults
        .insert("ProgressBar.progressPadding".into(), Value::Integer(2));
    let ui = SynthProgressBarUI::new(BasicProgressBarUI::default(), &style, &Painter);
    let mut c = JProgressBar::default();
    c.component.bounds = Rectangle::new(0, 0, 104, 12);
    c.component.right_to_left = true;
    c.set_value(25);
    assert_eq!(ui.foreground_area(&c), Rectangle::new(77, 2, 25, 8));
}

#[test]
fn synth_style_document_and_metal_drag() {
    use unjw_swing::{
        Rectangle,
        controls::JComponent,
        panes::{Dimension, Point},
        plaf::{metal::WindowDrag, synth::*},
    };
    struct Resources;
    impl SynthResources for Resources {
        fn pattern(&self, key: &str) -> Result<Matcher, String> {
            let k = key.to_owned();
            Ok(std::rc::Rc::new(move |v| v == k))
        }
        fn image(&self, path: &str) -> Result<(usize, Dimension), String> {
            assert_eq!(path, "icons/a&b.png");
            Ok((5, Dimension::new(10, 10)))
        }
        fn draw(&self, _: &mut dyn Graphics, _: usize, _: Rectangle, _: Rectangle) {
            unreachable!()
        }
    }
    let xml = r##"<synth>
 <color id="text" value="#312abc"/>
 <style id="base"><opaque/><insets top="1" left="4"/>
 <state value="ENABLED"><color type="TEXT_FOREGROUND FOREGROUND" idref="text"/></state>
 <property key="gap" type="integer" value="7"/>
 </style>
 <style id="buttons" clone="base">
 <state value="PRESSED AND FOCUSED"><color type="BACKGROUND" value="#ef002244"/></state>
 <imagePainter path="icons/a&amp;b.png" sourceInsets="1 2 3 4" method="buttonBackground" stretch="false"/>
 </style>
 <bind style="buttons" type="region" key="Button"/>
 <inputMap id="keys"><bindKey key="SPACE" action="press"/></inputMap>
 </synth>"##;
    let laf = SynthLookAndFeel::load(xml, &Resources).unwrap();
    let s = laf.style(&JComponent::default(), &Region::new("Button"));
    assert!(s.opaque);
    assert_eq!(s.insets.left, 4);
    assert_eq!(s.get_int(1, "gap", 0), 7);
    assert_eq!(
        s.color_for_state(1, ColorType::TextForeground),
        Some(0xff312abc)
    );
    assert_eq!(
        s.color_for_state(260, ColorType::Background),
        Some(0xef002244)
    );
    assert_eq!(laf.input_maps["keys"]["SPACE"], "press");
    assert_eq!(laf.painters[0].destination.bottom, 3);
    assert!(!laf.painters[0].stretch);
    assert!(SynthLookAndFeel::load("<synth><style></synth>", &Resources).is_err());
    let r = WindowDrag::Resize(-1, 1).bounds(
        Rectangle::new(10, 0, 100, 80),
        Point { x: 85, y: 12 },
        Dimension::new(45, 40),
    );
    assert_eq!(r, Rectangle::new(65, 0, 45, 92))
}

#[test]
fn text_zones_deferred_layout_and_breaks() {
    use unjw_swing::{
        Rectangle,
        panes::Dimension,
        plaf::Bias,
        text::{
            components::Segment,
            view::{ChildView, IconView, View, WhitespaceBasedBreakIterator},
            zones::{AsyncBoxView, LayoutQueue, ZoneView},
        },
    };
    let units: Vec<_> = "!a  b\u{a0}c\u{3000}d".encode_utf16().collect();
    let mut breaks = WhitespaceBasedBreakIterator::default();
    breaks.set_text(&Segment::new(&units, 1, 8).unwrap());
    assert_eq!(breaks.first(), 1);
    assert_eq!(breaks.following(2), Some(4));
    assert_eq!(breaks.following(4), Some(8));
    assert_eq!(breaks.preceding(8), Some(4));
    assert_eq!(breaks.previous(), Some(1));
    assert_eq!(breaks.previous(), None);
    let make = || IconView {
        size: Dimension::new(20, 10),
        icon: 0,
    };
    let mut zones = ZoneView::new(|_| std::rc::Rc::new(make()));
    zones.set_maximum_zone_size(6);
    assert!(zones.set_max_zones_loaded(2));
    zones
        .partition(&[3, 6, 9, 22, 25], Dimension::new(20, 10))
        .unwrap();
    assert_eq!(
        zones.ranges().collect::<Vec<_>>(),
        [0..6, 6..9, 9..22, 22..25]
    );
    for pos in [0, 6, 9] {
        zones
            .model_to_view(pos, Rectangle::new(0, 0, 20, 50), Bias::Forward)
            .unwrap();
    }
    assert!(!zones.is_loaded(0) && zones.is_loaded(1) && zones.is_loaded(2));
    let q = LayoutQueue::default();
    let layout = AsyncBoxView::new(true);
    layout.estimated.set(Some(Dimension::new(100, 80)));
    layout.replace(0..0, vec![ChildView::new(0..1, Box::new(make()))], &q);
    layout.replace(
        0..1,
        vec![
            ChildView::new(0..1, Box::new(make())),
            ChildView::new(1..2, Box::new(make())),
        ],
        &q,
    );
    assert_eq!(layout.preferred_size().height, 80);
    q.drain();
    assert_eq!(layout.preferred_size(), Dimension::new(20, 20));
}

#[test]
fn html_frames_and_spanning_table() {
    use unjw_swing::{
        Rectangle,
        panes::Dimension,
        text::{
            grid::{TableCell, TableView},
            html::{HTML, views::FrameSetView},
            view::{ChildView, IconView, View},
        },
    };
    assert!(HTML::tag("textarea").is_some());
    assert_eq!(HTML::attribute_key("colspan"), Some("colspan"));
    let frames = FrameSetView::new("40px,25%,2*,*", 4, false).unwrap();
    assert_eq!(frames.spans(440), [40, 100, 200, 100]);
    let cell = |start, w, h, row_span, column_span| TableCell {
        child: ChildView::new(
            start..start + 1,
            Box::new(IconView {
                icon: 0,
                size: Dimension::new(w, h),
            }),
        ),
        row_span,
        column_span,
    };
    let table = TableView {
        rows: vec![
            vec![cell(0, 10, 20, 2, 1), cell(1, 40, 10, 1, 2)],
            vec![cell(2, 20, 10, 1, 1), cell(3, 20, 10, 1, 1)],
        ],
    };
    assert_eq!(table.preferred_size(), Dimension::new(50, 20));
    assert_eq!(
        table.allocations(Rectangle::new(1, 2, 50, 20)),
        [
            Rectangle::new(1, 2, 10, 20),
            Rectangle::new(11, 2, 40, 10),
            Rectangle::new(11, 12, 20, 10),
            Rectangle::new(31, 12, 20, 10)
        ]
    );
}

#[test]
fn rtf_tab_alignment_and_leaders() {
    use unjw_swing::text::{rtf::RTFEditorKit, style::*};
    let source =
        br"{\rtf1\ansi\paperw12240\margl720\landscape\pard\tqr\tldot\tx1440\tqdec\tlul\tx2160\tb2880\widctlpar\caps name\tab 42}";
    let original = RTFEditorKit::read(source).unwrap();
    let saved = RTFEditorKit::write(&original).unwrap();
    let roundtrip = RTFEditorKit::read(&saved).unwrap();
    for doc in [&original, &roundtrip] {
        let p = &doc.paragraph_element(0).attributes;
        assert_eq!(
            doc.document_attributes
                .spacing(StyleConstants::Custom("paperw".into())),
            612.
        );
        assert_eq!(
            doc.document_attributes
                .spacing(StyleConstants::Custom("margl".into())),
            36.
        );
        assert!(
            doc.document_attributes
                .flag(StyleConstants::Custom("landscape".into()))
        );
        let Some(Value::Tabs(tabs)) = p.get_attribute(&StyleConstants::TabSet) else {
            panic!("tab stops missing")
        };
        assert_eq!(tabs.0.len(), 3);
        assert_eq!(tabs.0[0].position, 72.);
        assert_eq!(tabs.0[0].alignment, TabStop::ALIGN_RIGHT);
        assert_eq!(tabs.0[0].leader, TabStop::LEAD_DOTS);
        assert_eq!(tabs.0[1].alignment, TabStop::ALIGN_DECIMAL);
        assert_eq!(tabs.0[1].leader, TabStop::LEAD_UNDERLINE);
        assert_eq!(tabs.0[2].alignment, TabStop::ALIGN_BAR);
        assert!(
            doc.character_element(0)
                .attributes
                .flag(StyleConstants::Custom("caps".into()))
        );
        assert!(p.flag(StyleConstants::Custom("widowctrl".into())));
    }
}
#[test]
fn html_meta_charset_and_image() {
    use unjw_swing::panes::Dimension;
    use unjw_swing::text::{
        html::{
            parser::DocumentParser,
            views::{ImageView, ListView},
        },
        view::View,
    };
    let mut nodes = vec![];
    let err = DocumentParser::parse("<meta http-equiv=charset content=UTF-8>", &mut nodes, false)
        .unwrap_err();
    assert_eq!(err.char_set_spec, "UTF-8");
    assert!(err.key_equals_char_set);
    let mut image =
        ImageView::new([("width".into(), "75".into()), ("hspace".into(), "3".into())].into());
    image.update(Some(1), Some(Dimension::new(150, 80)));
    assert_eq!(image.preferred_size(), Dimension::new(81, 40));
    assert_eq!(ListView::number(27, "A"), "AA");
    assert_eq!(ListView::number(44, "lower-roman"), "xliv");
}

#[test]
fn nimbus_platform_bindings_and_accessible_table() {
    use unjw_swing::{
        action::KeyStroke, defaults::UIDefaults, plaf::nimbus::NimbusLookAndFeel, text::html::*,
    };
    for os in ["Windows 10", "Linux"] {
        let mut d = UIDefaults::default();
        NimbusLookAndFeel::install_keybindings(&mut d, os);
        let map = d.input_map("TextField.focusInputMap").unwrap();
        assert_eq!(
            map.get(&KeyStroke::parse("ctrl C").unwrap()).as_deref(),
            Some("copy-to-clipboard")
        );
        assert_eq!(d.get_boolean("OptionPane.isYesLast"), os == "Linux");
    }
    let doc = HTMLEditorKit::read(
        "<body><img alt='logo'><table><tr><th rowspan=2>a</th><td>b</td></tr><tr><td>c</td></tr></table></body>",
    );
    let accessible = AccessibleHTML { document: &doc };
    assert!(
        accessible
            .elements()
            .any(|e| e.role == AccessibleRole::Icon && e.text == "logo")
    );
    let index = doc.elements("table").next().unwrap().0;
    let table = accessible.table(index).unwrap();
    assert_eq!((table.rows, table.columns), (2, 2));
    assert!(table.at(1, 0).unwrap().header);
    assert!(!table.at(1, 1).unwrap().header);
}

#[test]
fn mixed_direction_and_html_output() {
    use unjw_swing::{
        Rectangle,
        panes::Dimension,
        plaf::Bias,
        text::{
            html::MinimalHTMLWriter,
            style::*,
            styled::DefaultStyledDocument,
            view::{IconView, TextLayoutStrategy, View},
        },
    };
    assert_eq!(
        TextLayoutStrategy::visual_order(&[0, 1, 2, 2, 1, 0]),
        [0, 4, 2, 3, 1, 5]
    );
    let row = TextLayoutStrategy::layout_row(&[97, 98, 99], &[1, 2, 1], |_, _| {
        Box::new(IconView {
            icon: 0,
            size: Dimension::new(10, 10),
        })
    });
    let area = Rectangle::new(0, 0, 30, 10);
    assert_eq!(row.model_to_view(0, area, Bias::Forward).unwrap().x, 20);
    let mut doc = DefaultStyledDocument::default();
    let mut attrs = SimpleAttributeSet::default();
    attrs.add_attribute(StyleConstants::Bold, Value::Bool(true));
    doc.insert_string(0, &[60, 38, 62], &attrs).unwrap();
    assert!(
        MinimalHTMLWriter::write(&doc, 0..3)
            .unwrap()
            .contains("<b>&lt;&amp;&gt;</b>")
    );
}

#[test]
fn menu_column_widths_and_mirroring() {
    use unjw_swing::{Rectangle, internal::MenuItemLayoutHelper};
    let mut cols = MenuItemLayoutHelper {
        check: 8,
        icon: 16,
        text: 24,
        ..Default::default()
    };
    cols.include(MenuItemLayoutHelper {
        accelerator: 35,
        arrow: 7,
        text: 40,
        ..Default::default()
    });
    let w = cols.preferred_width(4, 3);
    let r = Rectangle::new(6, 10, w, 20);
    let ltr = cols.layout(r, 4, 3, false);
    let rtl = cols.layout(r, 4, 3, true);
    assert_eq!(ltr[2].width, 40);
    for (a, b) in ltr.into_iter().zip(rtl) {
        assert_eq!(a.width, b.width);
        assert_eq!(a.x + b.x + a.width, 2 * r.x + w);
    }
    assert_eq!(
        cols.layout(Rectangle::new(0, 0, 24, 20), 4, 3, true)[2].width,
        0
    );
}

#[test]
fn shared_swing_helpers() {
    use std::cell::Cell;
    use unjw_swing::{Rectangle, internal::*, panes::Point};
    let pending = AccumulativeRunnable::default();
    let count = Cell::new(0);
    pending.add([1, 2], || count.set(count.get() + 1));
    pending.add([3], || panic!());
    pending.run(|v| {
        assert_eq!(v, [1, 2, 3]);
        pending.add([4], || count.set(count.get() + 1))
    });
    pending.run(|v| assert_eq!(v, [4]));
    assert_eq!(count.get(), 2);
    let cache = CachedPainter::new(2);
    let rect = Rectangle::new(3, 5, 30, 20);
    let mut rendered = vec![];
    for key in [1, 2, 1, 3, 2] {
        cache.paint(
            1,
            key,
            rect,
            |_, _| {
                rendered.push(key);
                key
            },
            |i, _| assert_eq!(*i, key),
        );
    }
    assert_eq!(rendered, [1, 2, 3, 2]);
    assert_eq!(
        SwingUtilities2::lies_in_horizontal(rect, Point { x: 6, y: 6 }, false, true),
        Section::Trailing
    );
    assert_eq!(
        SwingUtilities2::lies_in_vertical(rect, Point { x: 6, y: 15 }, true),
        Section::Middle
    );
}

#[test]
fn group_automatic_gaps_follow_visible_neighbors() {
    use unjw_swing::{
        LayoutChild,
        group_layout::{Group::*, *},
        panes::Dimension,
    };
    let row = vec![Component(1), Component(2), Component(3)];
    let mut l = GroupLayout::new(
        Sequential(row.clone()),
        Group::parallel(Alignment::Leading, row),
    );
    for id in 1..=3 {
        l.children
            .insert(id, LayoutChild::rigid_area(Dimension::new(10, 8)));
    }
    l.auto_create_gaps = true;
    l.auto_create_container_gaps = true;
    let preferred = |l: &GroupLayout| l.sizes(Insets::default()).unwrap()[1];
    assert_eq!(preferred(&l), Dimension::new(54, 20));
    l.children.get_mut(&2).unwrap().visible = false;
    let d = preferred(&l);
    assert_eq!(d, Dimension::new(38, 20));
    let r = l.layout(d, Insets::default(), false).unwrap();
    assert_eq!((r[&1].x, r[&3].x), (22, 6));
    l.horizontal = Sequential(vec![
        Component(1),
        Group::fixed_gap(10),
        Component(2),
        Component(3),
    ]);
    assert_eq!(preferred(&l).width, 42);
    l.component_visibility.insert(2, false);
    assert_eq!(preferred(&l).width, 58);
}

#[test]
fn component_keyboard_binding_precedence() {
    use Condition::*;
    use unjw_swing::{
        action::{Action, KeyStroke},
        bindings::*,
        controls::JComponent,
        managers::KeyboardManager,
    };
    #[derive(Default)]
    struct Recorder(RefCell<Vec<KeyboardActionEvent>>);
    impl Action<KeyboardActionEvent> for Recorder {
        fn is_enabled(&self) -> bool {
            true
        }
        fn action_performed(&self, e: &KeyboardActionEvent) {
            self.0.borrow_mut().push(e.clone())
        }
    }
    let log = Rc::new(Recorder::default());
    let action = |name: &str| KeyboardAction {
        command: Some(name.into()),
        listener: log.clone(),
    };
    let mut components: [JComponent; 4] = Default::default();
    let mut manager = KeyboardManager::default();
    let key = KeyStroke::pressed(65, 0, false);
    let extended = KeyStroke::pressed(97, 0, false);
    let mut shadow = JComponent::default();
    shadow.register_keyboard_action(key.clone(), InFocusedWindow, action("window"));
    shadow
        .input_map(Focused)
        .put(key.clone(), Some("no-action".into()));
    assert_eq!(shadow.registered_key_strokes(), [key.clone(), key.clone()]);
    assert_eq!(shadow.condition_for_key_stroke(&key), Some(Focused));
    assert!(shadow.action_for_key_stroke(&key).is_none());
    shadow.input_map(Focused).clear();
    assert_eq!(
        shadow
            .action_for_key_stroke(&key)
            .unwrap()
            .command
            .as_deref(),
        Some("window")
    );
    components[0].register_keyboard_action(key.clone(), Focused, action("focused"));
    components[0].register_keyboard_action(extended.clone(), Focused, action("extended"));
    components[1].register_keyboard_action(
        key.clone(),
        AncestorOfFocusedComponent,
        action("ancestor"),
    );
    for (index, window) in [(2, 1), (3, 9)] {
        components[index].register_keyboard_action(key.clone(), InFocusedWindow, action("window"));
        manager.update_window_bindings(window, index, Some(&components[index]));
    }
    use unjw_swing::utilities::{ComponentNode, ContainerKind, SwingUtilities};
    let mut tree = SwingUtilities::default();
    for (id, parent, kind) in [
        (0, Some(1), ContainerKind::Component),
        (1, Some(9), ContainerKind::InternalFrame),
        (2, Some(1), ContainerKind::Component),
        (3, Some(9), ContainerKind::Component),
        (9, None, ContainerKind::Window),
    ] {
        tree.nodes.insert(
            id,
            ComponentNode {
                parent,
                kind,
                ..Default::default()
            },
        );
    }
    let fire = |manager: &KeyboardManager, components: &[JComponent; 4]| {
        tree.process_key_bindings(manager, 0, &key, Some(&extended), 42, |i| components.get(i))
    };
    assert!(fire(&manager, &components));
    components[0].unregister_keyboard_action(&extended);
    assert_eq!(components[0].registered_key_strokes(), [key.clone()]);
    assert!(fire(&manager, &components));
    components[0].reset_keyboard_actions();
    assert!(fire(&manager, &components));
    components[1].disabled = true;
    assert!(fire(&manager, &components));
    manager.update_window_bindings(1, 2, None);
    assert!(fire(&manager, &components));
    assert_eq!(
        log.0
            .borrow()
            .iter()
            .map(|e| (e.source, e.command.clone().unwrap()))
            .collect::<Vec<_>>(),
        [
            (0, "extended".into()),
            (0, "focused".into()),
            (1, "ancestor".into()),
            (2, "window".into()),
            (3, "window".into())
        ]
    );
}

#[test]
fn clipped_component_painting_and_scrolling() {
    use unjw_swing::{
        Rectangle as R,
        utilities::{ComponentNode, ContainerKind::*, SwingUtilities},
    };
    let mut tree = SwingUtilities::default();
    for (id, parent, children, bounds, kind) in [
        (0, None, vec![1, 2], R::new(200, 200, 90, 60), Viewport),
        (1, Some(0), vec![3], R::new(-5, -10, 100, 80), Component),
        (2, Some(0), vec![], R::new(0, 0, 100, 50), Component),
        (3, Some(1), vec![], R::new(3, 6, 40, 40), Component),
    ] {
        tree.nodes.insert(
            id,
            ComponentNode {
                parent,
                children,
                bounds,
                kind,
                ..Default::default()
            },
        );
    }
    assert_eq!(tree.compute_visible_rect(3), Some(R::new(2, 4, 38, 36)));
    let mut painted = vec![];
    let clip = R::new(0, 0, 10, 12);
    tree.paint_tree(
        0,
        clip,
        |_| false,
        |id, origin, local| painted.push((id, origin.x, origin.y, local)),
    );
    assert_eq!(
        painted.iter().map(|e| e.0).collect::<Vec<_>>(),
        [0, 2, 1, 3]
    );
    assert_eq!(painted[3], (3, -2, -4, R::new(2, 4, 10, 12)));
    painted.clear();
    tree.paint_tree(
        0,
        clip,
        |id| id == 1,
        |id, origin, local| painted.push((id, origin.x, origin.y, local)),
    );
    assert_eq!(painted.iter().map(|e| e.0).collect::<Vec<_>>(), [1, 3]);
    assert!(tree.scroll_rect_to_visible(3, clip, |id, r| id == 0 && r == R::new(-2, -4, 10, 12)));
    tree.nodes.get_mut(&1).unwrap().kind = CellRendererPane;
    assert!(!tree.scroll_rect_to_visible(3, clip, |_, _| panic!()));
}

#[test]
fn radio_group_tracks_clicks_and_detachment() {
    use unjw_swing::controls::{ButtonGroup, JRadioButton};
    let a = JRadioButton::new(None, true).0;
    let b = JRadioButton::new(None, true).0;
    let mut group = ButtonGroup::default();
    group.add(&a);
    group.add(&b);
    assert!(group.is_selected(&a) && a.is_selected() && !b.is_selected());
    b.do_click(4, 0);
    assert!(group.is_selected(&b) && b.is_selected() && !a.is_selected());
    b.do_click(5, 0);
    b.set_selected(false);
    assert!(b.is_selected());
    group.clear_selection();
    assert!(!b.is_selected() && group.selection().is_none());
    group.set_selected(&a, true);
    group.remove(&a);
    assert!(a.is_selected() && group.selection().is_none());
    a.do_click(6, 0);
    assert!(!a.is_selected());
    drop(group);
    b.do_click(7, 0);
    b.do_click(8, 0);
    assert!(!b.is_selected());
}

#[test]
fn button_model_replacement_and_action_commands() {
    use unjw_swing::{ButtonEvent, DefaultButtonModel, controls::JButton};
    let mut button = JButton::new(Some("First".into())).button;
    let events = Rc::new(RefCell::new(vec![]));
    let log = events.clone();
    button.events.add(move |e| {
        if let ButtonEvent::Action { command, .. } = e {
            log.borrow_mut().push(command.clone())
        }
    });
    button.do_click(1, 0);
    let previous = button.model.clone();
    let next = Rc::new(RefCell::new(DefaultButtonModel::default()));
    next.borrow_mut().set_mnemonic('N' as i32);
    button.set_model(next.clone());
    button.set_text(Some("Next".into()));
    assert_eq!(button.label.displayed_mnemonic_index, Some(0));
    previous.borrow_mut().set_armed(true);
    previous.borrow_mut().set_pressed(true, 2, 0);
    previous.borrow_mut().set_pressed(false, 2, 0);
    button.do_click(3, 0);
    next.borrow_mut().action_command = Some("run".into());
    button.do_click(4, 0);
    button.set_enabled(false);
    button.do_click(5, 0);
    assert_eq!(
        *events.borrow(),
        [
            Some("First".into()),
            Some("Next".into()),
            Some("run".into())
        ]
    );
}

#[test]
fn toggle_action_updates_and_disconnect() {
    use unjw_swing::{bindings::ButtonActionBinding, controls::JToggleButton};
    let button = Rc::new(RefCell::new(JToggleButton::new(None, false).0));
    let action = Rc::new(RefCell::new(AbstractAction::new(
        Some("Name".into()),
        Some(5),
    )));
    {
        let mut a = action.borrow_mut();
        a.put_value(SELECTED_KEY, Some(ActionValue::Bool(true)));
        a.put_value(LARGE_ICON_KEY, Some(ActionValue::Object(9)));
        a.put_value(MNEMONIC_KEY, Some(ActionValue::Integer('A' as i32)));
    }
    let called = Rc::new(Cell::new(0));
    let count = called.clone();
    let binding =
        ButtonActionBinding::install(&button, &action, move |_| count.set(count.get() + 1));
    assert_eq!(button.borrow().label.icon, Some(9));
    assert_eq!(button.borrow().label.displayed_mnemonic_index, Some(1));
    assert!(button.borrow().is_selected());
    button.borrow().do_click(1, 0);
    assert_eq!(called.get(), 1);
    assert_eq!(
        action.borrow().value(SELECTED_KEY),
        Some(ActionValue::Bool(false))
    );
    action.borrow_mut().put_value(LARGE_ICON_KEY, None);
    assert_eq!(button.borrow().label.icon, Some(5));
    action
        .borrow_mut()
        .put_value(SELECTED_KEY, Some(ActionValue::Bool(true)));
    assert!(button.borrow().is_selected());
    action.borrow_mut().set_enabled(false);
    assert!(button.borrow().label.component.disabled);
    drop(binding);
    action.borrow_mut().set_enabled(true);
    assert!(button.borrow().label.component.disabled);
}

#[test]
fn component_requests_update_layout_paint_and_tooltips() {
    use unjw_swing::{Rectangle, controls::JComponent, managers::*, panes::Point};
    let bounds = Rectangle::new(0, 0, 100, 22);
    let mut c = JComponent {
        bounds,
        ..Default::default()
    };
    let queue = ComponentQueue::default();
    let id = queue.attach(1, &c);
    let mut paint = RepaintManager::default();
    let mut tips = ToolTipManager::default();
    let nodes = [(
        1,
        PaintNode {
            parent: None,
            bounds,
            visible: true,
            validate_root: true,
        },
    )]
    .into();
    let names = Rc::new(RefCell::new(vec![]));
    let log = names.clone();
    c.changes
        .add(move |e| log.borrow_mut().push(e.name.clone()));
    c.set_opaque(false);
    c.install_opaque(true);
    assert!(!c.opaque);
    c.set_border(Some(Rc::new(EmptyBorder(Insets::uniform(4)))));
    c.set_tool_tip_text(Some("Open".into()));
    queue.drain(&nodes, &mut paint, &mut tips);
    assert_eq!(*names.borrow(), ["border", "ToolTipText"]);
    let mut validated = vec![];
    paint.validate_invalid_components(|id| validated.push(id));
    assert_eq!(validated, [1]);
    assert_eq!(paint.dirty_region(1), bounds);
    tips.pointer_moved(0, 1, &c, Point::default());
    tips.advance(800);
    assert_eq!(tips.visible().unwrap().text, "Open");
    c.set_tool_tip_text(None);
    c.set_border(Some(Rc::new(EmptyBorder(Insets::uniform(4)))));
    queue.drain(&nodes, &mut paint, &mut tips);
    assert!(tips.visible().is_none());
    paint.validate_invalid_components(|_| panic!());
    c.requests.remove(&id);
}

#[test]
fn styled_history_restores_runs_paragraphs_and_marks() {
    use unjw_swing::text::{
        style::*,
        styled::{DefaultStyledDocument, Update},
    };
    let mut d = DefaultStyledDocument::default();
    let plain = SimpleAttributeSet::default();
    let mut bold = plain.clone();
    bold.add_attribute(StyleConstants::Bold, Value::Bool(true));
    d.insert_string(0, &"a\nbc\nd\ne".encode_utf16().collect::<Vec<_>>(), &plain)
        .unwrap();
    let p = d.create_position(3);
    d.set_character_attributes(2..4, &bold, true);
    d.set_paragraph_attributes(5..6, &bold, false);
    let events = Rc::new(RefCell::new(vec![]));
    let log = events.clone();
    d.events.add(move |e| log.borrow_mut().push(e.clone()));
    d.remove(1..6).unwrap();
    assert_eq!(p.offset(), 1);
    assert!(d.undo());
    assert_eq!(
        *events.borrow(),
        [Update::Remove(1..6), Update::Insert(1..6)]
    );
    assert_eq!(p.offset(), 3);
    assert_eq!(d.paragraphs()[3].range, 7..9);
    assert!(d.character_element(2).attributes.font().bold);
    assert!(d.paragraph_element(5).attributes.font().bold);
    assert!(d.undo());
    assert!(!d.paragraph_element(5).attributes.font().bold);
    assert!(d.undo());
    assert!(!d.character_element(2).attributes.font().bold);
    assert!(d.undo());
    assert_eq!(d.length(), 0);
    for _ in 0..4 {
        assert!(d.redo())
    }
    assert_eq!(d.get_text(0..3).unwrap(), [97, 10, 101]);
    assert_eq!(d.paragraphs()[1].range, 2..4);
    assert!(d.undo());
    d.insert_string(3, &[10, 10], &plain).unwrap();
    assert!(!d.redo());
    assert!(d.undo());
    assert_eq!(d.character_element(2).range, 2..4);
}

#[test]
fn rich_editor_replacement_preserves_markup_and_formatting() {
    use unjw_swing::text::{editor::JEditorPane, rtf::RTFEditorKit};
    let mut pane = JEditorPane::default();
    pane.set_content_type("text/html");
    pane.set_text(
        "<html><head><title>Keep</title></head><body><p><b>abc</b> def</p><p>ghi</p></body></html>",
    )
    .unwrap();
    pane.text.select(1, 3);
    pane.replace_selection(&[38, 60]).unwrap();
    assert_eq!(String::from_utf16_lossy(pane.text.text()), "a&< def\nghi");
    let output = String::from_utf8(pane.write().unwrap()).unwrap();
    assert!(output.contains("<title>Keep</title>"));
    assert!(output.contains("<b>a&amp;&lt;</b>"));
    pane.text.select(7, 8);
    pane.replace_selection(&[]).unwrap();
    assert_eq!(String::from_utf16_lossy(pane.text.text()), "a&< defghi");
    pane.set_content_type("text/rtf");
    pane.read_rtf(br"{\rtf1\ansi\b Hello\b0 !}").unwrap();
    pane.text.select(1, 5);
    pane.replace_selection(&[105]).unwrap();
    let result = RTFEditorKit::read(&pane.write().unwrap()).unwrap();
    assert_eq!(result.get_text(0..3).unwrap(), [72, 105, 33]);
    assert!(result.character_element(1).attributes.font().bold);
}

#[test]
fn styled_edits_preserve_element_boundaries() {
    use unjw_swing::text::{style::*, styled::DefaultStyledDocument};
    let mut doc = DefaultStyledDocument::default();
    doc.set_history_limit(None);
    let mut expected = vec![];
    let mut history = vec![];
    let mut seed = 1234u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize
    };
    for _ in 0..250 {
        history.push(expected.clone());
        let mut attrs = SimpleAttributeSet::default();
        attrs.add_attribute(StyleConstants::Bold, Value::Bool(next() % 2 == 0));
        let offset = next() % (expected.len() + 1);
        if offset == expected.len() || next() % 2 == 0 {
            let data = if next() % 3 == 0 {
                vec![97, 10, 98, 10]
            } else {
                vec![99]
            };
            doc.insert_string(offset, &data, &attrs).unwrap();
            expected.splice(offset..offset, data);
        } else {
            let end = offset + 1 + next() % (expected.len() - offset);
            match next() % 3 {
                0 => doc.set_character_attributes(offset..end, &attrs, true),
                1 => doc.set_paragraph_attributes(offset..end, &attrs, false),
                _ => {
                    doc.remove(offset..end).unwrap();
                    expected.drain(offset..end);
                }
            }
        }
        doc.validate_structure().unwrap();
    }
    for old in history.into_iter().rev() {
        assert!(doc.undo());
        doc.validate_structure().unwrap();
        assert_eq!(doc.get_text(0..doc.length()).unwrap(), old);
    }
    while doc.redo() {
        doc.validate_structure().unwrap()
    }
    assert_eq!(doc.get_text(0..doc.length()).unwrap(), expected);
}

#[test]
fn nimbus_component_overrides_and_metal_theme_installation() {
    use unjw_swing::{
        controls::{JComponent, JPanel},
        defaults::{UIDefaults, UIManager, Value},
        plaf::{
            InstalledUI,
            basic::BasicPanelUI,
            metal::{DEFAULT_METAL_THEME, MetalLookAndFeel},
            nimbus::{self, NimbusStyle, State},
            synth::{ColorType, SynthConstants as S},
        },
    };
    let mut manager = UIManager::default();
    manager
        .install_look_and_feel(&MetalLookAndFeel {
            current_theme: DEFAULT_METAL_THEME,
        })
        .unwrap();
    assert!(matches!(
        manager.installed_ui(),
        InstalledUI::Metal(DEFAULT_METAL_THEME)
    ));
    let mut d = nimbus::defaults();
    let mut local = UIDefaults::default();
    local.put(
        "Button[Enabled].textForeground",
        Some(Value::Color(0xff113355)),
    );
    let mut c = JComponent::default();
    c.put_client_property("Nimbus.Overrides".into(), Some(local));
    let style = NimbusStyle::for_component("Button", &c, &mut d);
    assert!(style.get(S::ENABLED, "backgroundPainter").is_some());
    let active = State {
        synth: S::ENABLED,
        ..Default::default()
    };
    let synth = style.synth_style(&c, &active);
    assert_eq!(
        synth.color_for_state(S::ENABLED, ColorType::Foreground),
        Some(0xff113355)
    );
    c.put_client_property("Nimbus.Overrides.InheritDefaults".into(), Some(false));
    let isolated = NimbusStyle::for_component("Button", &c, &mut d);
    assert!(isolated.get(S::ENABLED, "backgroundPainter").is_none());
    assert_ne!(
        d.get_color("Button[Enabled].textForeground"),
        Some(0xff113355)
    );
    assert!(
        NimbusStyle::new("Button", &mut d)
            .get(S::ENABLED, "backgroundPainter")
            .is_some()
    );
    manager.set_look_and_feel(unjw_swing::Theme::Nimbus);
    let mut panel = JPanel::default();
    panel.component.bounds = unjw_swing::Rectangle::new(0, 0, 32, 18);
    manager.installed_ui().with_component(
        &panel,
        |_| BasicPanelUI,
        || BasicPanelUI,
        active,
        |ui| assert!(ui.contains(&panel, 7, 12)),
    );
}

#[test]
fn accessible_names_actions_and_values() {
    use unjw_swing::{accessible::*, choice::JList, controls::*, text::components::JPasswordField};
    let mut label = JLabel::new(Some("Name".into()), None, Alignment::Leading);
    label.set_displayed_mnemonic(78);
    let mut fields: [JComponent; 2] = Default::default();
    for id in 0..2 {
        label.set_label_for(5, Some(id), |i, apply| apply(&mut fields[i]));
    }
    assert_eq!(fields[0].accessible_context().labeled_by, None);
    let mut ctx = fields[1].accessible_context();
    ctx.inherit_label(|i| {
        assert_eq!(i, 5);
        Some(label.accessible_context())
    });
    assert_eq!(ctx.name.as_deref(), Some("Name"));
    assert_eq!(ctx.key_binding.unwrap().key_code, 78);
    let mut b = JCheckBox::new(None, false);
    assert!(b.do_action(0, 1));
    assert!(b.accessible_context().states.contains(&State::Checked));
    let mut slider = JSlider::default();
    slider.do_action(0, 0);
    assert_eq!(slider.value_range().value, 51);
    let mut list = JList::new(vec![1, 2, 3]);
    list.select_all();
    list.select_child(1, false);
    assert_eq!(list.selected_children(), [0, 2]);
    assert!(
        list.accessible_item(2, ToString::to_string)
            .unwrap()
            .states
            .contains(&State::Selected)
    );
    let password = JPasswordField::new(&[65, 66, 67], 3);
    assert_eq!(password.text_range(1..3), Some(vec![password.echo_char; 2]));
}

#[test]
fn accessible_view_indices_and_tree_expansion() {
    use unjw_swing::{
        DefaultMutableTreeNode as TreeNode, DefaultTableModel, DefaultTreeModel,
        accessible::*,
        choice::{JTabbedPane, Page},
        table_view::JTable,
        tree_view::JTree,
    };
    let mut table = JTable::new(DefaultTableModel::<i32>::new(3, 2));
    table.set_value_at(Some(42), 1, 0);
    table.columns.move_column(0, 1);
    table.select_child(3, true);
    assert_eq!(table.selected_children(), [2, 3]);
    let cell = table
        .accessible_cell(1, 1, |v| v.unwrap().to_string())
        .unwrap();
    assert_eq!(cell.name.as_deref(), Some("42"));
    assert!(cell.states.contains(&State::Selected));
    assert_eq!(table.accessible_coordinates(6), None);
    let root = TreeNode::new("root", true);
    root.add(TreeNode::new("leaf", false)).unwrap();
    let mut tree = JTree::new(DefaultTreeModel::new(root.clone()));
    tree.root_visible = false;
    assert_eq!(
        *tree.accessible_child(None, 0).unwrap().user_object(),
        "leaf"
    );
    assert!(tree.toggle_accessible_node(&root));
    assert!(
        tree.accessible_node(&root, ToString::to_string)
            .states
            .contains(&State::Collapsed)
    );
    let mut tabs = JTabbedPane::<usize>::default();
    tabs.add_tab(Page::new("one".into(), None));
    tabs.add_tab(Page::new("two".into(), None));
    tabs.select_child(1, true);
    assert_eq!(tabs.accessible_context().name.as_deref(), Some("two"));
    assert!(
        tabs.accessible_tab(1)
            .unwrap()
            .states
            .contains(&State::Selected)
    );
}

#[test]
fn drop_targets_in_table_and_expanded_tree() {
    use unjw_swing::{
        DefaultMutableTreeNode as Node, DefaultTableModel, DefaultTreeModel, Rectangle,
        choice::DropMode::*, panes::Point, table_view::JTable, tree_view::JTree,
    };
    let mut table = JTable::new(DefaultTableModel::<i32>::new(3, 2));
    table.component.bounds = Rectangle::new(0, 0, 150, 48);
    let at = table.drop_location_for_point(Point { x: 34, y: 8 }, OnOrInsert, None);
    assert_eq!(
        (at.row, at.column, at.insert_row, at.insert_column),
        (Some(0), Some(0), false, false)
    );
    let edge = table.drop_location_for_point(Point { x: 74, y: 15 }, Insert, None);
    assert_eq!(
        (edge.row, edge.column, edge.insert_row, edge.insert_column),
        (Some(1), Some(1), true, true)
    );
    table.left_to_right = false;
    let after = table.drop_location_for_point(Point { x: 76, y: 50 }, OnOrInsert, None);
    assert_eq!((after.row, after.column), (Some(3), Some(1)));
    let root = Node::new(0, true);
    let parent = Node::new(1, true);
    let leaf = Node::new(2, false);
    root.add(parent.clone()).unwrap();
    root.add(Node::new(3, false)).unwrap();
    parent.add(leaf.clone()).unwrap();
    let mut tree = JTree::new(DefaultTreeModel::new(root));
    tree.expand(&parent);
    let row = Some((2, Rectangle::new(20, 30, 80, 15)));
    let on = tree.drop_location_for_point(Point { x: 40, y: 37 }, OnOrInsert, row);
    assert!(Rc::ptr_eq(on.target.as_ref().unwrap(), &leaf));
    let end = tree.drop_location_for_point(Point { x: 40, y: 44 }, Insert, row);
    assert!(Rc::ptr_eq(end.target.as_ref().unwrap(), &parent));
    assert_eq!(end.child_index, Some(1));
}

#[test]
fn drag_preview_restores_selection_and_expands_after_delay() {
    use unjw_swing::{
        DefaultMutableTreeNode as Node, DefaultTreeModel, choice::JList, panes::Point, transfer::*,
        tree_view::JTree,
    };
    let mut list = JList::new(vec![0, 1, 2, 3, 4]);
    list.set_selected_indices(&[1, 3]);
    let before = (
        list.selected_indices(),
        list.selection.anchor(),
        list.selection.lead(),
    );
    let mut saved = None;
    let target = |index| {
        Some(ListDropLocation {
            index,
            point: Point::default(),
            insert: false,
        })
    };
    list.set_drop_location(target(Some(2)), &mut saved, false);
    assert_eq!(list.selected_indices(), [2]);
    list.set_drop_location(target(None), &mut saved, false);
    assert!(list.selected_indices().is_empty());
    list.set_drop_location(None, &mut saved, false);
    assert_eq!(
        (
            list.selected_indices(),
            list.selection.anchor(),
            list.selection.lead()
        ),
        before
    );
    list.set_drop_location(target(Some(4)), &mut saved, false);
    list.set_drop_location(None, &mut saved, true);
    assert_eq!(list.selected_indices(), [4]);
    let root = Node::new(0, true);
    let parent = Node::new(1, true);
    parent.add(Node::new(2, false)).unwrap();
    root.add(parent.clone()).unwrap();
    let mut tree = JTree::new(DefaultTreeModel::new(root));
    let mut drag = TreeDropState::default();
    drag.hover(&tree, Some(1), 5);
    drag.hover(&tree, Some(1), 2004);
    assert!(!drag.advance(&mut tree, 2004));
    assert!(drag.advance(&mut tree, 2005));
    use unjw_swing::choice::DropMode::UseSelection;
    tree.set_selection_rows(&[0, 2]);
    tree.anchor_selection_path = tree.path_for_row(0);
    let target = TreeDropLocation {
        point: Point::default(),
        target: Some(parent.clone()),
        child_index: None,
    };
    tree.set_drop_location(UseSelection, Some(target), &mut drag, false);
    assert_eq!(tree.selection_rows(), [1]);
    tree.set_drop_location(UseSelection, None, &mut drag, false);
    assert_eq!(tree.selection_rows(), [0, 2]);
    assert_eq!(
        tree.row_for_path(tree.anchor_selection_path.as_ref().unwrap()),
        0
    );
    assert_eq!(
        tree.row_for_path(tree.lead_selection_path.as_ref().unwrap()),
        2
    );
    assert!(tree.is_expanded(&parent));
}

#[test]
fn dispatch_queue_cross_thread_wait_and_shutdown() {
    use std::{thread, time::Duration};
    use unjw_swing::dispatch::*;
    let queue = EventQueue::default();
    let poster = queue.poster();
    assert!(poster.is_event_dispatch_thread());
    assert_eq!(
        poster.invoke_and_wait(|_| 1),
        Err(InvocationError::DispatchThread)
    );
    let local = Rc::new(Cell::new(0));
    let value = local.clone();
    queue.invoke_later(move |ctx| ctx.put(5, value));
    let submit = poster.clone();
    let worker = thread::spawn(move || {
        assert!(!submit.is_event_dispatch_thread());
        submit
            .invoke_later(|ctx| ctx.get::<Cell<i32>>(5).unwrap().set(42))
            .unwrap();
        submit.invoke_and_wait(|ctx| ctx.get::<Cell<i32>>(5).unwrap().get())
    });
    for _ in 0..3 {
        assert!(queue.dispatch_next(Duration::from_secs(5)))
    }
    assert_eq!(worker.join().unwrap(), Ok(42));
    assert_eq!(local.get(), 42);
    drop(queue);
    assert_eq!(poster.invoke_later(|_| {}), Err(InvocationError::Closed));
}

#[test]
fn worker_and_timer_delivery_on_dispatch_thread() {
    use unjw_swing::{
        dispatch::*,
        timer::{Timer, TimerQueue},
        worker::*,
    };
    let queue = EventQueue::default();
    let worker = SwingWorker::<usize, i32>::default();
    let log = Rc::new(RefCell::new(Vec::<WorkerEvent<i32>>::new()));
    queue.context.put(7, log.clone());
    let owner = std::thread::current().id();
    worker.dispatch_on(queue.poster(), move |ctx, event| {
        assert_eq!(std::thread::current().id(), owner);
        ctx.get::<RefCell<Vec<WorkerEvent<i32>>>>(7)
            .unwrap()
            .borrow_mut()
            .push(event);
    });
    let task = worker.clone();
    std::thread::spawn(move || {
        task.run(|w| {
            w.publish(vec![1]);
            w.set_progress(12);
            w.publish(vec![2]);
            w.set_progress(100);
            Ok(3)
        })
    })
    .join()
    .unwrap();
    assert!(log.borrow().is_empty());
    assert_eq!(queue.dispatch_pending(10), 1);
    assert_eq!(
        &*log.borrow(),
        &[
            WorkerEvent::State(StateValue::Pending, StateValue::Started),
            WorkerEvent::Process(vec![1, 2]),
            WorkerEvent::Progress(0, 100),
            WorkerEvent::Done,
            WorkerEvent::State(StateValue::Started, StateValue::Done)
        ]
    );
    let timer = Rc::new(Timer::new(8));
    let timers = Rc::new(RefCell::new(TimerQueue::default()));
    let stop = timers.clone();
    let weak = Rc::downgrade(&timer);
    timer.listeners.add(move |e| {
        assert_eq!(e.when, 80);
        weak.upgrade().unwrap().stop(&mut stop.borrow_mut());
    });
    timer.start(&mut timers.borrow_mut(), 0);
    timers.borrow_mut().expire(8);
    timers.borrow_mut().post_pending(&queue, 80);
    assert_eq!(queue.dispatch_pending(1), 1);
    assert!(!timer.is_running());
}

#[test]
fn sorted_table_keeps_selection_and_row_heights_in_model_order() {
    use unjw_swing::{DefaultTableModel, table_view::*};
    let mut model = DefaultTableModel::<i32>::new(3, 1);
    for (row, value) in [3, 1, 2].into_iter().enumerate() {
        model.set_value_at(Some(value), row, 0)
    }
    let mut table = JTable::new(model);
    table.change_selection(0, 0, false, false);
    table.set_row_height_at(0, 35);
    table.toggle_sort_order(0);
    assert_eq!(table.rows.lead(), Some(2));
    assert_eq!(table.row_height_at(2), 35);
    table.set_row_filter(Some(Rc::new(|_, row| row != 0)));
    assert!(table.rows.selected().is_empty());
    assert_eq!(table.total_height(), 32);
    table.set_row_filter(None);
    assert_eq!(table.rows.lead(), Some(2));
    assert_eq!(table.total_height(), 67);
    table.sorter.sorts_on_updates = true;
    table.set_value_at(Some(0), 2, 0);
    assert_eq!(table.rows.lead(), Some(0));
    assert_eq!(table.row_height_at(0), 35);
    table.set_row_filter(Some(Rc::new(|_, row| row != 0)));
    table.change_selection(0, 0, false, false);
    table.set_row_filter(None);
    assert_eq!(table.rows.lead(), Some(1));
    assert_eq!(table.rows.selected().len(), 1);
}

#[test]
fn editing_tracks_model_and_obeys_cell_edges() {
    use unjw_swing::{DefaultTableModel, Rectangle, cells::*, table_view::*};
    let mut model = DefaultTableModel::new(2, 2);
    model.set_value_at(Some(9), 0, 0);
    model.set_value_at(Some(3), 1, 0);
    let mut t = JTable::new(model);
    t.component.bounds = Rectangle::new(0, 0, 200, 100);
    t.component
        .set_border(Some(Rc::new(EmptyBorder(Insets::uniform(3)))));
    t.left_to_right = false;
    assert_eq!(t.cell_rect(0, 0, true), Rectangle::new(122, 3, 75, 16));
    assert_eq!(t.cell_bounds(-1, -1, false), Rectangle::new(200, 0, 0, 0));
    assert_eq!(t.cell_rect(2, 0, false), Rectangle::new(122, 100, 75, 0));
    assert_eq!(t.column_at_point(196, 200), Some(0));
    assert_eq!(t.row_at_point(2), None);
    let editor = Rc::new(RefCell::new(DefaultCellEditor::<i32>::new(
        EditorComponent::Text(Default::default()),
    )));
    let begin = |t: &mut JTable<i32>, x, clicks| {
        t.edit_cell_at(
            0,
            0,
            Some(CellPress { x, y: 4, clicks }),
            editor.clone(),
            |v| CellValue::Item(v.copied().map(Rc::new)),
            |v| match v {
                CellValue::Text(s) => String::from_utf16(&s).unwrap().parse().ok(),
                _ => None,
            },
        )
    };
    assert!(!begin(&mut t, 196, 2));
    assert!(!begin(&mut t, 150, 1));
    assert!(begin(&mut t, 150, 2));
    t.toggle_sort_order(0);
    assert_eq!(t.editing_cell(), Some((1, 0)));
    editor.borrow_mut().set_value(CellValue::Text(vec![49]));
    t.sorter.sorts_on_updates = true;
    assert!(t.stop_cell_editing());
    assert_eq!(t.value_at(0, 0), Some(&1));
    assert!(begin(&mut t, 150, 2));
    editor.borrow_mut().set_value(CellValue::Text(vec![55]));
    t.set_row_filter(Some(Rc::new(|_, r| r != 0)));
    assert_eq!(t.editing_cell(), None);
    t.set_row_filter(None);
    assert!(t.stop_cell_editing());
    assert_eq!(t.value_at(0, 0), Some(&1));
}

#[test]
fn table_model_edits_remap_filtered_rows_and_reset_columns() {
    use unjw_swing::{DefaultTableModel, table_view::*};
    let mut t = JTable::new(DefaultTableModel::new(0, 1));
    for n in [12, 10, 2] {
        t.insert_row(t.row_count(), vec![Some(n)]);
    }
    t.set_row_height_at(1, 27);
    t.change_selection(1, 0, false, false);
    t.insert_row(0, vec![Some(14)]);
    assert_eq!(t.rows.lead(), Some(2));
    assert_eq!(t.row_height_at(2), 27);
    t.toggle_sort_order(0);
    t.set_row_filter(Some(Rc::new(|model, r| model.value_at(r, 0) != Some(&10))));
    t.remove_row(1);
    t.insert_row(0, vec![Some(0)]);
    t.set_row_filter(None);
    assert_eq!(t.rows.lead(), Some(2));
    assert_eq!(t.value_at(2, 0), Some(&10));
    assert_eq!(t.row_height_at(2), 27);
    t.remove_row(2);
    assert!(t.rows.selected().is_empty());
    assert_eq!(t.total_height(), 48);
    t.set_columns(vec![None, Some("Next".into())]);
    assert_eq!(t.column_count(), 2);
    assert_eq!(t.columns.columns[1].header_value.as_deref(), Some("Next"));
    assert!(t.sorter.sort_keys().is_empty());
    assert_eq!(t.value_at(1, 0), Some(&14));
}

#[test]
fn scroll_headers_follow_one_axis_and_corners_mirror() {
    use unjw_swing::{Rectangle as R, panes::*, plaf::basic::BasicScrollPaneUI};
    for ltr in [true, false] {
        let mut pane = JScrollPane::default();
        pane.left_to_right = ltr;
        let mut row = JViewport::default();
        row.set_view_size(Dimension::new(20, 500));
        let mut col = JViewport::default();
        col.set_view_size(Dimension::new(300, 12));
        pane.row_header = Some(row);
        pane.column_header = Some(col);
        pane.viewport_border = Insets::uniform(2);
        let layout = pane.layout(
            R::new(0, 0, 150, 100),
            Dimension::new(300, 500),
            None,
            Dimension::new(10, 8),
        );
        let (left, right) = if ltr { (20, 10) } else { (10, 20) };
        assert_eq!(layout.viewport, R::new(left + 2, 14, 116, 76));
        assert_eq!(layout.viewport_border, R::new(left, 12, 120, 80));
        assert_eq!(layout.upper_left, R::new(0, 0, left, 12));
        assert_eq!(layout.lower_right, R::new(150 - right, 92, right, 8));
        assert_eq!(layout.horizontal, Some(R::new(left, 92, 120, 8)));
        pane.horizontal.set_value(20);
        pane.vertical.set_value(80);
        BasicScrollPaneUI {
            viewport_border: None,
        }
        .sync_viewport_with_scroll_bars(&mut pane);
        assert_eq!(
            pane.row_header.unwrap().view_position(),
            Point { x: 0, y: 80 }
        );
        assert_eq!(
            pane.column_header.unwrap().view_position(),
            Point {
                x: if ltr { 20 } else { 164 },
                y: 0
            }
        );
    }
}

#[test]
fn table_navigation_cycles_disjoint_cells_and_preserves_lead() {
    use unjw_swing::{DefaultTableModel, Rectangle, plaf::basic::BasicTableUI, table_view::JTable};
    let mut table = JTable::new(DefaultTableModel::<i32>::new(5, 4));
    let ui = BasicTableUI::default();
    table.columns.selection_allowed = true;
    table.change_selection(0, 0, false, false);
    table.change_selection(3, 2, true, false);
    let r = Rectangle::new(0, 0, 150, 32);
    for (row, col) in [(0, 0), (0, 2), (3, 0), (3, 2)] {
        ui.perform_action(&mut table, "selectNextColumnCell", r);
        assert_eq!(
            (table.rows.lead(), table.columns.selection.lead()),
            (Some(row), Some(col))
        );
        assert_eq!(table.rows.selected().len(), 2);
    }
    ui.perform_action(&mut table, "selectPreviousRowCell", r);
    assert_eq!(
        (table.rows.lead(), table.columns.selection.lead()),
        (Some(0), Some(2))
    );
    ui.perform_action(&mut table, "scrollDownChangeSelection", r);
    assert_eq!(table.rows.lead(), Some(2));
    ui.perform_action(&mut table, "selectAll", r);
    assert_eq!(table.rows.lead(), Some(2));
    assert_eq!(table.rows.selected().len(), 5);
}

#[test]
fn metal_table_keys_inherit_directional_overrides_below_local_input() {
    use unjw_swing::{
        DefaultTableModel, Rectangle, bindings::Condition::AncestorOfFocusedComponent as Scope,
        defaults::UIManager, plaf::basic::BasicTableUI, table_view::JTable,
    };
    let mut table = JTable::new(DefaultTableModel::<i32>::new(3, 3));
    let mut manager = UIManager::default();
    let ui = BasicTableUI::default();
    table.change_selection(0, 1, false, false);
    let right = KeyStroke::parse("RIGHT").unwrap();
    let down = KeyStroke::parse("shift DOWN").unwrap();
    let local = KeyStroke::parse("HOME").unwrap();
    table
        .component
        .input_map(Scope)
        .put(local.clone(), Some("custom".into()));
    for rtl in [false, true] {
        table.component.right_to_left = rtl;
        table.left_to_right = !rtl;
        manager.install_input_map(&mut table.component, Scope, "Table.ancestorInputMap");
        let action = table.component.ui_command(&right, Scope).unwrap();
        ui.perform_action(&mut table, &action, Rectangle::default());
        assert_eq!(
            table.columns.selection.lead(),
            Some(if rtl { 1 } else { 2 })
        );
        assert_eq!(
            table.component.ui_command(&down, Scope).as_deref(),
            Some("selectNextRowExtendSelection")
        );
        assert_eq!(
            table.component.ui_command(&local, Scope).as_deref(),
            Some("custom")
        );
    }
}

#[test]
fn caret_tracks_document_events_and_respects_update_policy() {
    use unjw_swing::text::components::*;
    let mut c = JTextComponent::default();
    c.document.insert(0, &[65; 5]).unwrap();
    assert_eq!(c.caret.dot(), 5);
    c.select(1, 4);
    c.document.insert(2, &[66, 67]).unwrap();
    assert_eq!(c.caret.selection(), 1..6);
    c.edit_document(false, |d| d.insert(0, &[69])).unwrap();
    assert_eq!(c.caret.selection(), 1..6);
    c.caret.set_update_policy(UpdatePolicy::AlwaysUpdate);
    c.edit_document(false, |d| d.remove(0, 3)).unwrap();
    assert_eq!(c.caret.selection(), 0..3);
    assert!(c.document.undo());
    assert_eq!(c.caret.selection(), 3..3);
    assert!(c.document.redo());
    assert_eq!(c.caret.selection(), 0..0);
    c.caret.set_update_policy(UpdatePolicy::NeverUpdate);
    c.document.insert(0, &[65]).unwrap();
    assert_eq!(c.caret.dot(), 0);
    c.select_all();
    c.document.remove(0, 5).unwrap();
    assert_eq!(c.caret.selection(), 0..1);
}

#[test]
fn formatted_edits_preserve_literals_and_reject_invalid_text() {
    use unjw_swing::text::formatter::*;
    let units = |s: &str| s.encode_utf16().collect::<Vec<_>>();
    let mut mask = MaskFormatter::new(&units("##-##"));
    mask.base.commits_on_valid_edit = true;
    let old = units("12-34");
    assert!(mask.filter_edit(&old, 0..0, &units("x")).is_err());
    assert_eq!(
        mask.filter_edit(&old, 1..1, &units("98")).unwrap().text,
        units("19-84")
    );
    mask.base.overwrite_mode = false;
    let mut f = JFormattedTextField::new(
        DefaultFormatterFactory::new(Rc::new(mask)),
        Some(old.clone()),
    );
    f.field.text.select(1, 1);
    assert!(!f.replace_selection(&units("x")));
    assert_eq!(f.field.text.text(), old);
    assert!(f.replace_selection(&units("9")));
    assert_eq!(f.value(), Some(&units("19-23")));
    assert_eq!(f.field.text.caret.dot(), 3);
    f.field.text.select(1, 2);
    assert!(f.replace_selection(&[]));
    assert_eq!(f.field.text.text(), units("12-3 "));
    assert!(!f.edit_valid());
}

#[test]
fn shared_button_action_may_disable_and_rename_its_source() {
    use unjw_swing::{
        bindings::ButtonActionBinding,
        controls::{AbstractButton, JButton},
    };
    let button = Rc::new(RefCell::new(JButton::new(None).button));
    let action = Rc::new(RefCell::new(AbstractAction::<usize>::new(
        Some("Start".into()),
        None,
    )));
    let shared = action.clone();
    let _binding = ButtonActionBinding::install(&button, &action, move |_| {
        let mut a = shared.borrow_mut();
        a.set_enabled(false);
        a.put_value(NAME, Some(ActionValue::Text("Done".into())));
    });
    AbstractButton::click_shared(&button, 1, 0);
    assert_eq!(button.borrow().label.text.as_deref(), Some("Done"));
    assert!(button.borrow().label.component.disabled);
    let state = button.borrow().model.borrow().state();
    assert!(!state.armed && !state.pressed && !state.enabled);
}

#[test]
fn arrow_navigation_skips_hidden_and_disabled_radios() {
    use unjw_swing::controls::{ButtonGroup, JRadioButton};
    let mut group = ButtonGroup::default();
    let mut radios: Vec<_> = (0..4)
        .map(|i| JRadioButton::new(Some(i.to_string()), i == 0).0)
        .collect();
    radios[1].set_enabled(false);
    for b in &radios {
        group.add(b)
    }
    let mut focused = None;
    let actions = Rc::new(Cell::new(0));
    let log = actions.clone();
    radios[3].events.add(move |event| {
        if matches!(event, unjw_swing::ButtonEvent::Action { .. }) {
            log.set(log.get() + 1)
        }
    });
    assert_eq!(
        group.navigate(
            &radios[0],
            true,
            |i| i != 2,
            |_| true,
            |i| focused = Some(i),
            0,
            0
        ),
        Some(3)
    );
    assert_eq!(actions.get(), 1);
    assert_eq!(focused, Some(3));
    assert!(radios[3].is_selected());
    assert!(!radios[0].is_selected());
    assert_eq!(
        group.navigate(&radios[3], true, |_| true, |_| true, |_| {}, 0, 0),
        Some(0)
    );
    assert!(radios[0].is_selected());
}

#[test]
fn menu_navigation_descends_cancels_and_activates() {
    use unjw_swing::{ButtonEvent, menu::*, plaf::basic::MenuNavigation};
    let root = Rc::new(JMenu::new("File".into()));
    let other = Rc::new(JMenu::new("Edit".into()));
    let mut bar = JMenuBar::default();
    bar.add(root.clone());
    bar.add(other.clone());
    let mut disabled = JMenuItem::new("New".into());
    disabled.button.set_enabled(false);
    root.add(Rc::new(disabled));
    root.add_separator();
    let recent = Rc::new(JMenu::new("Recent".into()));
    let entry = Rc::new(JMenuItem::new("a".into()));
    let invoked = Rc::new(Cell::new(0));
    let calls = invoked.clone();
    entry.button.events.add(move |e| {
        if let ButtonEvent::Action { when, .. } = e {
            calls.set(*when)
        }
    });
    recent.add(entry.clone());
    root.add(recent.clone());
    let mut manager = MenuSelectionManager::default();
    manager.set_selected_path(&[Rc::new(bar), root.clone()]);
    let ui = MenuNavigation::default();
    let press =
        |manager: &mut MenuSelectionManager, key| assert!(ui.perform_action(manager, key, 123, 0));
    press(&mut manager, "selectNext");
    assert!(recent.item.button.is_selected());
    assert_eq!(root.popup.selection.borrow().selected_index(), 2);
    press(&mut manager, "selectChild");
    assert!(entry.is_armed());
    press(&mut manager, "cancel");
    assert!(!recent.popup.showing());
    assert!(root.popup.showing());
    press(&mut manager, "selectChild");
    press(&mut manager, "return");
    assert_eq!(invoked.get(), 123);
    assert!(manager.selected_path().is_empty());
}

#[test]
fn menu_mnemonics_cycle_and_consume_followup_typing() {
    use unjw_swing::{menu::*, plaf::basic::MenuKeyListener};
    let mut manager = MenuSelectionManager::default();
    let root = Rc::new(JPopupMenu::default());
    let mut keys = MenuKeyListener::default();
    let item = |name: &str| {
        let mut item = JMenuItem::new(name.into());
        item.button.set_mnemonic(name.as_bytes()[0] as i32);
        Rc::new(item)
    };
    let a = item("Open");
    let b = item("Other");
    root.add(a.clone());
    root.add(b.clone());
    let mut child = JMenu::new("Recent".into());
    child.item.button.set_mnemonic(82);
    let entry = item("File");
    child.add(entry.clone());
    root.add(Rc::new(child));
    manager.set_selected_path(&[root]);
    assert!(keys.pressed(&mut manager, 'o', 0, 0));
    assert!(a.is_armed());
    assert!(keys.pressed(&mut manager, 'O', 0, 0));
    assert!(b.is_armed());
    assert!(keys.pressed(&mut manager, 'r', 0, 0));
    assert!(!entry.is_armed());
    assert!(keys.typed(&mut manager));
    assert!(entry.is_armed());
    assert!(keys.pressed(&mut manager, 'f', 0, 0));
    assert!(manager.selected_path().is_empty());
    assert!(keys.typed(&mut manager));
    assert!(!keys.typed(&mut manager));
}

#[test]
fn spinner_accessible_editor_tracks_completion_and_replacement() {
    use unjw_swing::accessible::{Accessible, AccessibleEditableText, AccessibleText};
    let mut spinner = JSpinner::new(SpinnerListModel::new(vec!["Alpha", "Beta"]).unwrap());
    spinner.set_enabled(false);
    spinner.install_list_editor();
    assert!(!spinner.replace_text(0, 5, &[66]).unwrap());
    assert_eq!(spinner.character_count(), 5);
    spinner.set_enabled(true);
    assert!(spinner.replace_text(0, 5, &[66]).unwrap());
    assert_eq!(spinner.selection(), 1..4);
    assert_eq!(spinner.text_range(1..4), Some(vec![101, 116, 97]));
    spinner.commit_editor().unwrap();
    assert_eq!(*spinner.value(), "Beta");
    spinner.set_editor(42);
    assert_eq!(spinner.accessible_context().children, vec![42]);
    assert_eq!(spinner.character_count(), 0);
    assert!(!spinner.paste_text(0, &[65]).unwrap());
}

#[test]
fn spinner_completes_list_and_commits_before_stepping() {
    use unjw_swing::plaf::basic::BasicSpinnerUI;
    let mut spinner = JSpinner::new(SpinnerListModel::new(vec!["Alpha", "Beta", "Bravo"]).unwrap());
    spinner.install_list_editor();
    let field = spinner.text_editor.as_mut().unwrap();
    field.field.text.select_all();
    assert!(field.replace_selection(&[66]));
    assert_eq!(field.field.text.caret.selection(), 1..4);
    assert_eq!(String::from_utf16(field.field.text.text()).unwrap(), "Beta");
    assert!(BasicSpinnerUI::step(&mut spinner, true));
    assert_eq!(spinner.value(), &"Bravo");
    let field = spinner.text_editor.as_mut().unwrap();
    assert_eq!(
        String::from_utf16(field.field.text.text()).unwrap(),
        "Bravo"
    );
    field.field.text.select_all();
    field.replace_selection(&[90]);
    assert!(!BasicSpinnerUI::step(&mut spinner, false));
    assert_eq!(spinner.value(), &"Bravo");
    assert_eq!(spinner.display_text(), "Z");
    spinner.set_enabled(false);
    spinner.set_tool_tip_text(Some("Pick".into()));
    spinner.set_model(SpinnerListModel::new(vec!["Red", "Green"]).unwrap());
    assert_eq!(spinner.display_text(), "Red");
    let inner = &spinner.text_editor.as_ref().unwrap().field.text.component;
    assert!(inner.disabled);
    assert_eq!(inner.tooltip.as_deref(), Some("Pick"));
    spinner.set_enabled(true);
    assert!(spinner.step_editor(true));
    assert_eq!(spinner.display_text(), "Green");
    let refresh = Rc::new(Cell::new(0));
    let events = refresh.clone();
    spinner
        .text_editor
        .as_ref()
        .unwrap()
        .changes
        .add(move |_| events.set(events.get() + 1));
    spinner.set_list(vec!["Blue", "White"]).unwrap();
    assert_eq!(spinner.display_text(), "Blue");
    assert_eq!(refresh.get(), 1);
    let field = spinner.text_editor.as_mut().unwrap();
    field.field.text.select_all();
    assert!(field.replace_selection(&[87]));
    assert_eq!(spinner.display_text(), "White");
    spinner.set_list(vec!["Blue", "White"]).unwrap();
    assert_eq!(spinner.display_text(), "White");
    assert_eq!(spinner.set_list(vec![]), Err(SpinnerError::EmptyList));
    spinner.commit_editor().unwrap();
    assert_eq!(spinner.value(), &"White");
    spinner.set_editor(42);
    spinner.set_model(SpinnerListModel::new(vec!["X", "Y"]).unwrap());
    assert_eq!(spinner.editor, Some(42));
    assert!(spinner.text_editor.is_none());
}

#[test]
fn spinner_numeric_wrapper_order_and_change_events() {
    let mut n = SpinnerNumberModel::new(0.0f64, None, None, 1.0).unwrap();
    let changes = Rc::new(Cell::new(0));
    let count = changes.clone();
    n.model()
        .add_change_listener(move || count.set(count.get() + 1));
    n.set_value(-0.0).unwrap();
    assert_eq!(changes.get(), 1);
    n.set_value(f64::NAN).unwrap();
    n.set_value(-f64::NAN).unwrap();
    assert_eq!(changes.get(), 2);
    n.set_maximum(Some(f64::INFINITY));
    assert!(n.next_value().is_none());
    assert!(SpinnerNumberModel::new(-0.0f32, Some(0.0), None, 1.0).is_err());
}

#[test]
fn date_spinner_steps_selected_calendar_field_and_reselects_it() {
    use unjw_swing::text::formatter::*;
    struct Time;
    impl Format<i32> for Time {
        fn parse(&self, text: &[u16]) -> Result<i32, ParseException> {
            let s = String::from_utf16_lossy(text);
            let (hour, minute) = s.split_once(':').ok_or(ParseException(0))?;
            Ok(hour.parse::<i32>().map_err(|_| ParseException(0))? * 60
                + minute.parse::<i32>().map_err(|_| ParseException(3))?)
        }
        fn format(&self, v: &i32) -> Result<FormattedValue, ParseException> {
            Ok(FormattedValue {
                units: format!("{:02}:{:02}", v / 60, v % 60)
                    .encode_utf16()
                    .collect(),
                fields: vec![
                    (0..2, FormatField::Calendar(11)),
                    (3..5, FormatField::Calendar(12)),
                ],
            })
        }
    }
    let model = SpinnerDateModel::new(120, Some(0), Some(600), 12, |value: &i32, field, amount| {
        *value + if field == 11 { 60 * amount } else { amount }
    })
    .unwrap();
    let mut spinner = JSpinner::new(model);
    spinner.install_date_editor(Rc::new(Time));
    spinner
        .text_editor
        .as_mut()
        .unwrap()
        .field
        .text
        .select(0, 2);
    assert!(spinner.step_editor(true));
    assert_eq!(*spinner.value(), 180);
    assert_eq!(
        spinner
            .text_editor
            .as_ref()
            .unwrap()
            .field
            .text
            .caret
            .selection(),
        0..2
    );
    spinner
        .text_editor
        .as_mut()
        .unwrap()
        .field
        .text
        .select(4, 4);
    assert!(spinner.step_editor(false));
    assert_eq!(*spinner.value(), 179);
    assert_eq!(
        spinner
            .text_editor
            .as_ref()
            .unwrap()
            .field
            .text
            .caret
            .selection(),
        3..5
    );
    spinner.set_start(Some(179));
    spinner.set_end(Some(180));
    assert_eq!(spinner.previous_value(), None);
    assert_eq!(spinner.next_value(), Some(180));
    spinner.set_calendar_field(11).unwrap();
    assert_eq!(spinner.next_value(), None);
    assert_eq!(
        spinner.set_calendar_field(15),
        Err(SpinnerError::InvalidCalendarField)
    );
}

#[test]
fn verifier_guards_recursive_requests_and_restores_owner() {
    use unjw_swing::{controls::JComponent, internal::SwingContext};
    let context = Rc::new(SwingContext::default());
    let mut owner = JComponent::default();
    let mut target = JComponent::default();
    let calls = Rc::new(Cell::new(0));
    owner.set_input_verifier(Some(Rc::new({
        let context = context.clone();
        let calls = calls.clone();
        move |source: &JComponent| {
            calls.set(calls.get() + 1);
            assert!(context.request_focus(Some(source), &JComponent::default(), || true));
            false
        }
    })));
    for _ in 0..2 {
        assert!(!context.request_focus(Some(&owner), &target, || panic!()));
    }
    target.set_verify_input_when_focus_target(false);
    assert!(context.request_focus(Some(&owner), &target, || true));
    assert!(context.request_focus(Some(&owner), &owner, || true));
    assert_eq!(calls.get(), 2);
}
#[test]
fn focused_child_routes_unhandled_arrows_to_table() {
    use unjw_swing::{
        DefaultTableModel, Rectangle,
        bindings::Condition::*,
        defaults::UIManager,
        managers::KeyboardManager,
        plaf::basic::BasicTableUI,
        table_view::JTable,
        utilities::{ComponentNode, ContainerKind, SwingUtilities},
    };
    let mut tree = SwingUtilities::default();
    for id in 0..3 {
        tree.nodes.insert(
            id,
            ComponentNode {
                parent: (id < 2).then_some(id + 1),
                kind: if id == 2 {
                    ContainerKind::Window
                } else {
                    ContainerKind::Component
                },
                ..Default::default()
            },
        );
    }
    let mut table = JTable::new(DefaultTableModel::<i32>::new(3, 3));
    table.change_selection(0, 0, false, false);
    UIManager::default().install_input_map(
        &mut table.component,
        AncestorOfFocusedComponent,
        "Table.ancestorInputMap",
    );
    let key = KeyStroke::parse("DOWN").unwrap();
    let ui = BasicTableUI::default();
    assert!(tree.dispatch_key_bindings(
        &KeyboardManager::default(),
        0,
        &key,
        None,
        |id, scope, key| {
            id == 1
                && table
                    .component
                    .resolve_key_binding(key, scope)
                    .is_some_and(|binding| {
                        binding.invoke(id, key, 42, |name| {
                            ui.perform_action(&mut table, name, Rectangle::new(0, 0, 200, 90))
                                .is_some()
                        })
                    })
        }
    ));
    assert_eq!(table.rows.lead(), Some(1));
}

#[test]
fn text_focus_blink_highlight_and_document_swap() {
    use unjw_swing::{
        Rectangle,
        text::components::{Caret, JTextComponent},
    };
    let mut c = JTextComponent::default();
    c.set_text(&[1, 2, 3, 4]);
    c.add_highlight(1..3, None).unwrap();
    c.caret.set_blink_rate(500);
    c.focus_gained();
    c.blink();
    assert!(c.caret.is_active() && !c.caret.is_visible());
    c.document.insert(1, &[5]).unwrap();
    assert_eq!(c.highlighter.highlights()[0].range(), 2..4);
    c.select(0, 2);
    assert!(c.caret.is_visible());
    c.set_editable(false);
    c.blink();
    assert!(c.caret.is_visible());
    c.focus_lost(true, true, false);
    assert!(c.caret.selection_visible && !c.caret.is_active());
    c.focus_gained();
    c.set_enabled(false);
    assert!(!c.caret.selection_visible && !c.caret.is_active());
    c.component
        .put_client_property("caretWidth".into(), Some(4));
    c.component
        .put_client_property("caretAspectRatio".into(), Some(0.2f32));
    assert_eq!(
        c.caret
            .paint_bounds(&c.component, Rectangle::new(10, 0, 1, 10)),
        Rectangle::new(9, 0, 3, 10)
    );
    c.set_document(Default::default());
    assert!(c.highlighter.highlights().is_empty());
}

#[test]
fn table_renderer_follows_column_and_suppresses_selection_in_print() {
    use unjw_swing::{
        DefaultTableModel, cells::TableCellRenderer, controls::JLabel, table_view::JTable,
    };
    struct Render(&'static str);
    impl TableCellRenderer<i32> for Render {
        fn render_cell(
            &self,
            _: &JTable<i32>,
            v: Option<&i32>,
            selected: bool,
            focused: bool,
            row: usize,
            col: usize,
        ) -> JLabel {
            JLabel {
                text: Some(format!(
                    "{}:{}:{selected}:{focused}:{row}:{col}",
                    self.0,
                    v.unwrap()
                )),
                ..Default::default()
            }
        }
    }
    let mut model = DefaultTableModel::new(1, 2);
    model.set_value_at(Some(4), 0, 0);
    model.set_value_at(Some(8), 0, 1);
    let mut t = JTable::new(model);
    t.default_renderer = Some(Rc::new(Render("table")));
    t.columns.columns[1].set_cell_renderer(Some(Rc::new(Render("col"))));
    t.columns.move_column(1, 0);
    t.change_selection(0, 0, false, false);
    let text = |col, print| {
        t.prepare_renderer(t.cell_renderer(col).unwrap(), 0, col, true, print)
            .text
            .unwrap()
    };
    assert_eq!(text(0, false), "col:8:true:true:0:0");
    assert_eq!(text(0, true), "col:8:false:false:0:0");
    assert_eq!(text(1, false), "table:4:true:false:0:1");
}

#[test]
fn installed_data_colors_follow_nimbus_and_per_table_overrides() {
    use unjw_swing::{
        DefaultMutableTreeNode as Node, DefaultTableModel, DefaultTreeModel, Theme,
        choice::JList,
        defaults::{UIDefaults, UIManager, Value},
        panes::Dimension,
        table_view::JTable,
        tree_view::JTree,
        utilities::FontMetrics,
    };
    struct Metrics;
    impl FontMetrics for Metrics {
        fn width(&self, t: &str) -> i32 {
            t.len() as i32 * 6
        }
        fn height(&self) -> i32 {
            12
        }
        fn ascent(&self) -> i32 {
            9
        }
        fn icon_size(&self, _: usize) -> Dimension {
            Dimension::new(16, 16)
        }
    }
    let mut table = JTable::new(DefaultTableModel::<i32>::new(2, 2));
    let mut manager = UIManager::default();
    assert!(
        manager
            .installed_ui()
            .table_ui(&table, false)
            .horizontal_lines
    );
    manager.set_look_and_feel(Theme::Nimbus);
    let nimbus = manager.installed_ui();
    let ui = nimbus.table_ui(&table, true);
    assert!(!ui.horizontal_lines && !ui.vertical_lines);
    assert_eq!(ui.renderer.alternate, Some(0xfff2f2f2));
    let list = JList::new(vec![1, 2]);
    let tree = JTree::new(DefaultTreeModel::new(Node::new(1, true)));
    let tree_ui = nimbus.tree_ui(&tree, &Metrics);
    assert_eq!(
        (tree_ui.left_child_indent, tree_ui.right_child_indent),
        (12, 4)
    );
    assert_eq!(tree_ui.renderer.selection_background, 0xff39698a);
    assert_eq!(
        nimbus.list_ui(&list, &Metrics).selection_background,
        ui.renderer.selection_background
    );
    let mut local = UIDefaults::default();
    local.put(
        "Table[Enabled+Selected].textBackground",
        Some(Value::Color(0xff883322)),
    );
    table
        .component
        .put_client_property("Nimbus.Overrides".into(), Some(local));
    assert_eq!(
        nimbus.table_ui(&table, true).renderer.selection_background,
        0xff883322
    );
}

#[test]
fn menu_drag_cancels_pending_submenu_and_releases_once() {
    use unjw_swing::{ButtonEvent, Rectangle, menu::*};
    let mut bar = JMenuBar::default();
    let file = Rc::new(JMenu::new("File".into()));
    bar.add(file.clone());
    let bar = Rc::new(bar);
    let sub = Rc::new(JMenu::new("Recent".into()));
    sub.item.bounds.set(Rectangle::new(0, 20, 50, 20));
    let other = Rc::new(JMenuItem::new("Close".into()));
    other.bounds.set(Rectangle::new(0, 40, 50, 20));
    file.add(sub.clone());
    file.add_separator();
    file.add(other.clone());
    let leaf = Rc::new(JMenuItem::new("a".into()));
    leaf.bounds.set(Rectangle::new(50, 20, 50, 20));
    let hits = Rc::new(Cell::new(0));
    let counter = hits.clone();
    leaf.button.events.add(move |e| {
        if matches!(e, ButtonEvent::Action { .. }) {
            counter.set(counter.get() + 1)
        }
    });
    sub.add(leaf.clone());
    let mut m = MenuSelectionManager::default();
    let event = |x, y, when, kind| Mouse {
        x,
        y,
        when,
        kind,
        modifiers: 0,
    };
    assert!(m.press_menu(&bar, 0));
    assert!(m.process_mouse_event(event(5, 22, 10, MouseKind::Dragged)));
    assert_eq!(m.popup_deadline(), Some(210));
    assert!(m.process_mouse_event(event(5, 45, 20, MouseKind::Dragged)));
    assert!(!m.post_submenu(230));
    assert_eq!(file.popup.selection.borrow().selected_index(), 2);
    assert!(m.process_mouse_event(event(5, 22, 250, MouseKind::Dragged)));
    assert!(m.process_mouse_event(event(6, 23, 300, MouseKind::Dragged)));
    assert!(!m.post_submenu(449));
    assert!(m.post_submenu(450));
    assert!(sub.popup.showing());
    assert!(m.process_mouse_event(event(55, 22, 460, MouseKind::Dragged)));
    assert!(leaf.is_armed());
    assert!(m.process_mouse_event(event(55, 22, 470, MouseKind::Released)));
    assert_eq!(hits.get(), 1);
    assert!(!file.popup.showing() && !sub.popup.showing());
    assert!(m.selected_path().is_empty());
}

#[test]
fn default_button_tracks_focus_and_enter_does_not_repeat_on_release() {
    use unjw_swing::{
        Theme, defaults::UIManager, desktop::JRootPane, managers::KeyboardManager,
        plaf::basic::BasicRootPaneUI,
    };
    let mut defaults = UIManager::default();
    let mut keyboard = KeyboardManager::default();
    let ui = BasicRootPaneUI;
    let mut root = JRootPane::new(Rc::new(0), Rc::new(1));
    let initial = Rc::new(2);
    let focus = Rc::new(3);
    root.set_default_button(Some(initial.clone()));
    root.button_focus_changed(&focus, true, true, &mut defaults);
    assert_eq!(root.default_button, Some(focus.clone()));
    ui.update_bindings(&mut root, &mut defaults, &mut keyboard, 42, 7);
    let mut clicked = vec![];
    for key in [
        "ENTER",
        "released ENTER",
        "ctrl ENTER",
        "ctrl released ENTER",
    ] {
        let stroke = KeyStroke::parse(key).unwrap();
        assert!(
            keyboard.dispatch_key_bindings(42, &[], &stroke, None, |id, scope, key| {
                assert_eq!(id, 7);
                let name = root.component.ui_command(key, scope).unwrap();
                ui.perform_action(&root, &name, |_| true, |button| clicked.push(*button))
            })
        )
    }
    assert_eq!(clicked, [3, 3]);
    root.button_focus_changed(&focus, false, true, &mut defaults);
    defaults.set_look_and_feel(Theme::Nimbus);
    root.button_focus_changed(&focus, true, true, &mut defaults);
    assert_eq!(root.default_button, Some(initial));
    root.set_default_button(None);
    ui.update_bindings(&mut root, &mut defaults, &mut keyboard, 42, 7);
    assert!(!keyboard.dispatch_key_bindings(
        42,
        &[],
        &KeyStroke::parse("ENTER").unwrap(),
        None,
        |_, _, _| true
    ));
}

#[test]
fn combo_popup_defers_navigation_and_supports_timed_prefix_search() {
    use unjw_swing::{
        choice::{ComboEvent, JComboBox, PopupState::*},
        plaf::basic::ComboNavigation,
    };
    let mut c = JComboBox::new(
        ["apple", "plum", "pear", "peach", "lime"]
            .map(Rc::new)
            .to_vec(),
    );
    let events = Rc::new(RefCell::new(vec![]));
    let log = events.clone();
    c.events.add(move |event| {
        if let ComboEvent::Popup(state) = event {
            log.borrow_mut().push(*state)
        }
    });
    c.maximum_row_count = 2;
    let mut ui = ComboNavigation {
        no_action_on_navigation: true,
        ..Default::default()
    };
    for action in ["selectNext", "pageDownPassThrough", "selectNext"] {
        assert!(ui.perform_action(&mut c, action, || false));
    }
    assert_eq!((c.popup_index(), c.selected_index()), (Some(3), Some(0)));
    assert!(ui.perform_action(&mut c, "hidePopup", || false));
    assert_eq!(events.borrow().as_slice(), [Visible, Canceled, Invisible]);
    assert_eq!(c.selected_index(), Some(0));
    for action in ["togglePopup", "endPassThrough", "enterPressed"] {
        assert!(ui.perform_action(&mut c, action, || false));
    }
    assert_eq!(c.selected_index(), Some(4));
    for (ch, t, i) in [
        ('p', 100, 1),
        ('e', 300, 2),
        ('a', 500, 2),
        ('c', 600, 3),
        ('p', 2000, 1),
        ('p', 2100, 2),
    ] {
        assert!(ui.typed(&mut c, ch, t, 1000));
        assert_eq!(c.selected_index(), Some(i));
    }
}

#[test]
fn tree_editor_commits_in_place_and_cancels_on_collapse() {
    use unjw_swing::{
        DefaultMutableTreeNode as Node, DefaultTreeModel, TreeModelEvent,
        cells::CellValue,
        tree_view::{DefaultTreeCellEditor, JTree},
    };
    let root = Node::new("root".to_owned(), true);
    let leaf = Node::new("leaf".to_owned(), false);
    root.add(leaf.clone()).unwrap();
    let snapshot = leaf.shallow_clone();
    let mut tree = JTree::new(DefaultTreeModel::new(root.clone()));
    tree.editable = true;
    let changes = Rc::new(Cell::new(0));
    let log = changes.clone();
    tree.model.events.add(move |e| {
        if let TreeModelEvent::Changed(_) = e {
            log.set(log.get() + 1)
        }
    });
    let editor = Rc::new(RefCell::new(DefaultTreeCellEditor::<String>::default()));
    let read = |value| match value {
        CellValue::Text(v) => String::from_utf16_lossy(&v),
        _ => unreachable!(),
    };
    for (text, cancel) in [("first", false), ("second", true)] {
        assert!(tree.edit_path_with(&leaf.path(), editor.clone(), read));
        editor
            .borrow_mut()
            .editor
            .set_value(CellValue::Text(text.encode_utf16().collect()));
        if cancel {
            tree.collapse(&root);
        } else {
            assert!(tree.stop_editing());
            assert!(tree.selection.is_selected(&leaf));
        }
        assert!(tree.editing_path.is_none());
    }
    assert_eq!(leaf.user_object().as_str(), "first");
    assert_eq!(snapshot.user_object().as_str(), "leaf");
    assert_eq!(changes.get(), 1);
}

#[test]
fn dynamic_tree_children_load_on_expansion_and_prune_stale_paths() {
    use unjw_swing::{DynamicUtilTreeNode as D, tree_view::JTree};
    let mut tree = JTree::from_children(
        "root",
        vec![
            D::branch("A", vec![D::leaf("a"), D::branch("B", vec![D::leaf("b")])]),
            D::leaf("c"),
        ],
    );
    assert_eq!(tree.row_count(), 2);
    let a = tree.model.root.child(0).unwrap();
    assert!(!a.children_loaded());
    assert!(!tree.model.is_leaf(&a));
    assert!(!a.children_loaded());
    tree.expand(&a);
    assert_eq!(tree.row_count(), 4);
    let b = a.child(1).unwrap();
    assert!(!b.children_loaded());
    tree.expand(&b);
    tree.set_selection_rows(&[3]);
    assert_eq!(tree.selection_rows(), vec![3]);
    tree.reload_node(&a);
    assert!(tree.is_expanded(&a));
    assert!(!tree.has_been_expanded(&b));
    assert!(tree.selection_rows().is_empty());
    tree.expand(&b);
    tree.set_selection_rows(&[3]);
    tree.remove_node(&a).unwrap();
    assert!(!tree.has_been_expanded(&b));
    assert_eq!(tree.row_count(), 1);
    assert_eq!(tree.selection.selection_count(), 0);
}

#[test]
fn list_drag_preserves_selection_until_release_and_tree_clicks_extend() {
    use unjw_swing::{
        DefaultMutableTreeNode as Node, DefaultTreeModel, Rectangle,
        choice::JList,
        panes::{Dimension, Point},
        plaf::{TreeUI, basic::*},
        tree_view::JTree,
        utilities::FontMetrics,
    };
    struct Mono;
    impl FontMetrics for Mono {
        fn width(&self, t: &str) -> i32 {
            6 * t.len() as i32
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
    let mut list = JList::new(vec!["apple", "pear", "peach"]);
    list.component.bounds = Rectangle::new(0, 0, 120, 70);
    let ui = BasicListUI {
        metrics: &Mono,
        selection_background: 0,
        selection_foreground: 0,
    };
    let mut mouse = ListMouseHandler::default();
    list.set_selected_indices(&[0, 1]);
    let p = Point { x: 5, y: 14 };
    let plain = SelectionGesture::default();
    mouse.press(&ui, &mut list, p, plain, Some((1, 4)));
    let mut exported = vec![];
    mouse.drag(
        &ui,
        &mut list,
        Point { x: 11, y: 14 },
        plain,
        1,
        |l, _, _| exported = l.selected_indices(),
    );
    mouse.release(&mut list);
    assert_eq!(exported, [0, 1]);
    assert_eq!(list.selected_indices(), [0, 1]);
    mouse.press(&ui, &mut list, p, plain, Some((1, 4)));
    mouse.release(&mut list);
    assert_eq!(list.selected_indices(), [1]);
    ui.type_ahead(&mut list, &mut TypeAhead::default(), 'p', 1, 500);
    assert_eq!(list.selected_index(), Some(2));
    let root = Node::new("root", true);
    for item in list.model.items() {
        root.add(Node::new(*item, false)).unwrap()
    }
    let mut tree = JTree::new(DefaultTreeModel::new(root));
    tree.component.bounds = list.component.bounds;
    let ui = BasicTreeUI::new(&Mono);
    for (i, m) in [
        (1, plain),
        (
            3,
            SelectionGesture {
                extend: true,
                toggle: false,
            },
        ),
    ] {
        let rect = ui
            .path_bounds(&tree, &tree.path_for_row(i).unwrap())
            .unwrap();
        assert!(ui.press(
            &mut tree,
            Point {
                x: rect.x + 2,
                y: rect.y + 3
            },
            1,
            m
        ))
    }
    assert_eq!(tree.selection_rows(), [1, 2, 3]);
}

#[test]
fn split_pane_keyboard_resizing_and_nested_focus() {
    use unjw_swing::{
        Rectangle,
        managers::{DefaultFocusManager, FocusCandidate},
        panes::{Dimension, JSplitPane},
        plaf::basic::{BasicSplitPaneUI, SplitFocus},
        utilities::{ComponentNode, SwingUtilities},
    };
    let mut tree = SwingUtilities::default();
    let mut candidates = vec![];
    for (id, parent) in [
        (0, None),
        (1, Some(0)),
        (2, Some(1)),
        (3, Some(2)),
        (4, Some(2)),
        (5, Some(1)),
        (6, Some(0)),
    ] {
        tree.nodes.insert(
            id,
            ComponentNode {
                parent,
                ..Default::default()
            },
        );
        candidates.push(FocusCandidate {
            id,
            path: vec![(id, Rectangle::new(id as i32 * 20, 0, 10, 10), 0)],
            visible: true,
            enabled: true,
            focusable: id > 0,
        })
    }
    let mut pane = JSplitPane::<usize>::default();
    pane.size = Dimension::new(100, 100);
    pane.set_divider_location(40);
    let mut focus = SplitFocus {
        tree: &tree,
        policy: &DefaultFocusManager::default(),
        candidates: &candidates,
        owner: Some(3),
        splits: &[(1, [Some(2), Some(5)]), (2, [Some(3), Some(4)])]
            .into_iter()
            .collect(),
    };
    assert_eq!(focus.target(2, "toggleFocus"), Some(4));
    focus.owner = Some(4);
    assert_eq!(focus.target(2, "toggleFocus"), Some(5));
    focus.owner = Some(5);
    assert_eq!(focus.target(1, "toggleFocus"), Some(3));
    assert_eq!(focus.target(1, "focusOutForward"), Some(6));
    focus.owner = Some(2);
    assert_eq!(focus.target(2, "startResize"), Some(1));
    assert!(BasicSplitPaneUI::default().perform_action(
        &mut pane,
        2,
        "negativeIncrement",
        &focus,
        |_| false
    ));
    assert_eq!(pane.divider_location(), 37);
}

#[test]
fn desktop_keyboard_respects_frame_focus_and_minimum_size() {
    use unjw_swing::{
        Rectangle,
        desktop::*,
        panes::Dimension,
        plaf::basic::{BasicDesktopPaneUI, DesktopAction::*, DesktopKeyboard},
    };
    let mut desktop = JDesktopPane::default();
    desktop.size = Dimension::new(180, 130);
    let mut f = JInternalFrame::default();
    f.show();
    f.resizable = true;
    f.bounds = Rectangle::new(20, 10, 100, 80);
    let frame = Rc::new(RefCell::new(f));
    desktop.add_frame(frame.clone(), 0);
    desktop.activate(&frame).unwrap();
    let mut handler = DesktopKeyboard::default();
    handler.min_on_screen = Insets::uniform(8);
    let mut key = |name, focused| {
        handler
            .perform_action(
                &BasicDesktopPaneUI::default(),
                &mut desktop,
                name,
                Some(7),
                focused,
                Dimension::new(95, 50),
            )
            .unwrap()
    };
    assert_eq!(key("resize", false), FocusFrame);
    assert_eq!(key("left", false), Ignored);
    assert_eq!(key("shrinkRight", true), Handled);
    assert_eq!(frame.borrow().bounds, Rectangle::new(25, 10, 95, 80));
    key("up", true);
    assert_eq!(frame.borrow().bounds, Rectangle::new(25, 0, 95, 90));
    assert_eq!(key("escape", true), ReturnFocus(7));
    assert_eq!(key("right", true), Ignored);
    key("move", false);
    for _ in 0..20 {
        key("right", true);
    }
    assert_eq!(frame.borrow().bounds.x, 172);
}

#[test]
fn range_track_repeats_until_thumb_reaches_pointer() {
    use unjw_swing::{Rectangle, controls::*, panes::Point, plaf::basic::*};
    let ui = BasicSliderUI {
        track: Rectangle::new(0, 0, 100, 10),
        ..Default::default()
    };
    let mut slider = JSlider::default();
    let mut mouse = RangeGesture::default();
    assert!(mouse.press_slider(&ui, &mut slider, Point { x: 77, y: 4 }, 10, true));
    assert_eq!(slider.value(), 60);
    assert!(slider.model.state().adjusting);
    assert!(!mouse.tick_slider(&ui, &mut slider, 309));
    assert!(mouse.tick_slider(&ui, &mut slider, 310));
    assert!(mouse.tick_slider(&ui, &mut slider, 410));
    assert_eq!(slider.value(), 80);
    assert_eq!(mouse.deadline(), None);
    mouse.release_slider(&mut slider);
    assert!(!slider.model.state().adjusting);
    let ui = BasicScrollBarUI::default();
    let mut bar = JScrollBar::new(Orientation::Horizontal, 0, 10, 0, 100).unwrap();
    bar.component.right_to_left = true;
    bar.component.bounds = Rectangle::new(0, 0, 132, 16);
    assert!(mouse.press_scroll_bar(&ui, &mut bar, Point { x: 4, y: 8 }, 0, false));
    assert!(mouse.tick_scroll_bar(&ui, &mut bar, 300));
    assert_eq!(mouse.deadline(), Some(360));
    assert_eq!(bar.value(), 2);
    mouse.release_scroll_bar(&mut bar);
    assert!(mouse.press_scroll_bar(&ui, &mut bar, Point { x: 66, y: 8 }, 500, true));
    assert_eq!(bar.value(), 45);
    mouse.drag_scroll_bar(&ui, &mut bar, Point { x: 0, y: 8 });
    assert_eq!(bar.value(), 90);
    mouse.release_scroll_bar(&mut bar);
    assert!(!bar.model.state().adjusting);
}

#[test]
fn internal_option_dialog_dispatches_nested_events_and_restores_desktop() {
    use unjw_swing::{
        Rectangle,
        desktop::*,
        dispatch::EventQueue,
        panes::Dimension,
        utilities::{ComponentNode, SwingUtilities},
        windows::*,
    };
    let mut tree = SwingUtilities::default();
    for (id, parent) in [
        (1, None),
        (2, Some(1)),
        (3, Some(1)),
        (4, Some(3)),
        (5, None),
    ] {
        tree.nodes.insert(
            id,
            ComponentNode {
                parent,
                ..Default::default()
            },
        );
    }
    let tree = Rc::new(tree);
    let mut desktop = JDesktopPane::default();
    desktop.size = Dimension::new(800, 600);
    let old = Rc::new(RefCell::new(JInternalFrame::default()));
    old.borrow_mut().show();
    desktop.add_frame(old.clone(), 0);
    desktop.activate(&old).unwrap();
    let mut pane = JOptionPane::new("Confirm");
    pane.option_type = OptionType::YesNo;
    pane.set_selection_values(Some(vec!["one", "two"]));
    pane.select_input(1);
    let frame = pane.create_internal_frame(
        "Title".into(),
        &mut desktop,
        Dimension::new(120, 80),
        Some(Rectangle::new(0, 0, 50, 50)),
        Rectangle::new(100, 200, 300, 300),
    );
    assert_eq!(frame.borrow().bounds, Rectangle::new(100, 200, 120, 80));
    let desktop = Rc::new(RefCell::new(desktop));
    let pane = Rc::new(RefCell::new(pane));
    let queue = Rc::new(EventQueue::default());
    queue.invoke_later({
        let q = Rc::downgrade(&queue);
        let pane = pane.clone();
        let tree = tree.clone();
        move |_| {
            let q = q.upgrade().unwrap();
            assert!(!q.accepts_input(&tree, 2));
            assert!(q.accepts_input(&tree, 4));
            assert!(q.accepts_input(&tree, 5));
            q.invoke_later(move |_| {
                assert_eq!(pane.borrow().pending_input, Some("one"));
                pane.borrow_mut().choose(1, None);
            });
        }
    });
    assert_eq!(
        JOptionPane::show_modal_internal_dialog(&pane, &desktop, &frame, &queue, 1, 3),
        1
    );
    assert!(queue.accepts_input(&tree, 2));
    assert!(frame.borrow().is_closed());
    assert!(Rc::ptr_eq(desktop.borrow().selected_frame().unwrap(), &old));
}

#[test]
fn event_queue_waits_for_timer_and_accepts_callback_restart() {
    use std::time::Duration;
    use unjw_swing::{dispatch::EventQueue, timer::Timer};
    let q = Rc::new(EventQueue::default());
    let timer = Rc::new(Timer::new(1));
    timer.set_repeats(false);
    let count = Rc::new(Cell::new(0));
    timer.listeners.add({
        let weak = Rc::downgrade(&timer);
        let q = Rc::downgrade(&q);
        let count = count.clone();
        move |event| {
            assert!(event.when > 0);
            count.set(count.get() + 1);
            if count.get() == 1 {
                q.upgrade().unwrap().restart_timer(&weak.upgrade().unwrap())
            }
        }
    });
    q.start_timer(&timer);
    for _ in 0..2 {
        assert!(q.dispatch_next(Duration::from_secs(2)))
    }
    assert_eq!(count.get(), 2);
    assert_eq!(q.timer_wait(), None);
    assert!(!timer.is_running());
}

#[test]
fn window_mnemonic_release_requires_press_even_after_alt_is_released() {
    use unjw_swing::{
        ButtonEvent,
        controls::JButton,
        defaults::UIManager,
        dispatch::EventQueue,
        managers::KeyboardManager,
        plaf::{ButtonKind, basic::BasicButtonListener},
        utilities::{ComponentNode, ContainerKind, SwingUtilities},
    };
    let q = EventQueue::default();
    let mut tree = SwingUtilities::default();
    tree.nodes.insert(
        0,
        ComponentNode {
            kind: ContainerKind::Window,
            ..Default::default()
        },
    );
    for id in [1, 2] {
        tree.nodes.insert(
            id,
            ComponentNode {
                parent: Some(0),
                ..Default::default()
            },
        );
    }
    let b = Rc::new(RefCell::new(JButton::new(Some("OK".into())).button));
    b.borrow_mut().set_mnemonic(79);
    let ui = BasicButtonListener::default();
    let mut manager = KeyboardManager::default();
    ui.install_keyboard_actions(
        &mut b.borrow_mut(),
        ButtonKind::Push,
        &mut UIManager::default(),
        0,
        2,
        &mut manager,
    );
    let count = Rc::new(Cell::new(0));
    let fired = count.clone();
    b.borrow().events.add(move |e| {
        if matches!(e, ButtonEvent::Action { .. }) {
            fired.set(fired.get() + 1)
        }
    });
    let key = |stroke| {
        q.dispatch_key_event(&tree, &manager, 1, &stroke, None, |id, scope, key| {
            if id != 2 {
                return false;
            }
            let command = b.borrow().label.component.ui_command(key, scope);
            command.is_some_and(|name| ui.perform_action(&b, &name, 5, key.modifiers, || {}))
        })
    };
    assert!(!key(KeyStroke::pressed(79, 0, true)));
    assert!(key(KeyStroke::pressed(79, 512, false)));
    assert!(key(KeyStroke::parse("alt O").unwrap()));
    assert!(key(KeyStroke::pressed(79, 0, true)));
    assert!(!key(KeyStroke::pressed(79, 0, true)));
    assert_eq!(count.get(), 1);
    assert!(
        q.context
            .should_process_key(&KeyStroke::parse("released PRINTSCREEN").unwrap())
    );
}

#[test]
fn command_properties_are_shared_by_combo_and_field() {
    use unjw_swing::{
        bindings::CommandActionBinding,
        choice::{ComboEvent, JComboBox},
        text::components::JTextField,
    };
    let action = Rc::new(RefCell::new(AbstractAction::<usize>::default()));
    let field = Rc::new(RefCell::new(JTextField::default()));
    let combo = Rc::new(RefCell::new(JComboBox::new(vec![Rc::new(0), Rc::new(1)])));
    let calls = Rc::new(RefCell::new(vec![]));
    let push = calls.clone();
    let source = action.clone();
    let _text = CommandActionBinding::install(&field, &action, move |cmd| {
        push.borrow_mut().push(String::from_utf16_lossy(cmd));
        source.borrow_mut().set_enabled(false);
    });
    let push = calls.clone();
    let _combo = CommandActionBinding::install(&combo, &action, move |event| {
        if let ComboEvent::Action(Some(command)) = event {
            push.borrow_mut().push(command.clone())
        }
    });
    action
        .borrow_mut()
        .put_value(ACTION_COMMAND_KEY, Some(ActionValue::Text("go".into())));
    action
        .borrow_mut()
        .put_value(SHORT_DESCRIPTION, Some(ActionValue::Text("Help".into())));
    assert!(JComboBox::select_shared(&combo, Some(1)));
    JTextField::post_action_shared(&field);
    assert_eq!(calls.borrow().as_slice(), ["go", "go"]);
    assert!(combo.borrow().component.disabled);
    assert!(!field.borrow().text.enabled);
    assert_eq!(
        field.borrow().text.component.tooltip.as_deref(),
        Some("Help")
    );
}

#[test]
fn styled_caret_tracks_edits_history_and_document_replacement() {
    use unjw_swing::text::editor::JTextPane;
    let mut pane = JTextPane::default();
    pane.document
        .insert_string(0, &[65, 66, 67], &Default::default())
        .unwrap();
    assert_eq!(pane.caret.dot(), 3);
    pane.select(1, 3);
    pane.document
        .insert_string(0, &[68], &Default::default())
        .unwrap();
    assert_eq!(pane.caret.selection(), 2..4);
    pane.document.remove(1..3).unwrap();
    assert_eq!(pane.caret.selection(), 1..2);
    assert!(pane.document.undo());
    assert_eq!(pane.caret.selection(), 3..3);
    assert!(pane.document.redo());
    assert_eq!(pane.caret.selection(), 1..1);
    let mut detached = pane.set_document(Default::default());
    detached
        .insert_string(0, &[65], &Default::default())
        .unwrap();
    assert_eq!(pane.caret.dot(), 0);
    pane.document
        .insert_string(0, &[70], &Default::default())
        .unwrap();
    assert_eq!(pane.caret.dot(), 1);
}

#[test]
fn editor_clipboard_preserves_selected_markup_and_falls_back_to_plain_text() {
    use unjw_swing::text::{
        editor::{EditorDocument, JEditorPane},
        style::StyleConstants,
    };
    let mut src = JEditorPane::default();
    src.set_content_type("text/html");
    src.set_text("<html><body>one <b>two</b> three</body></html>")
        .unwrap();
    src.text.select(4, 7);
    let selection = src.copy_selection().unwrap().unwrap();
    let mut dest = JEditorPane::default();
    assert!(dest.paste_transfer(&selection).unwrap());
    assert_eq!(dest.write().unwrap(), b"two");
    dest.set_content_type("text/html");
    dest.set_text("<p>az</p>").unwrap();
    dest.text.set_caret_position(1).unwrap();
    assert!(dest.paste_transfer(&selection).unwrap());
    assert_eq!(String::from_utf16_lossy(dest.text.text()), "atwoz");
    assert!(
        String::from_utf8(dest.write().unwrap())
            .unwrap()
            .contains("a<b>two</b>z")
    );
    assert_eq!(dest.text.caret.dot(), 4);
    src.read_rtf(br"{\rtf1 A{\b bold}Z}").unwrap();
    src.text.select(1, 5);
    let selection = src.cut_selection().unwrap().unwrap();
    assert_eq!(String::from_utf16_lossy(src.text.text()), "AZ");
    dest.set_content_type("text/rtf");
    assert!(dest.paste_transfer(&selection).unwrap());
    assert_eq!(String::from_utf16_lossy(dest.text.text()), "bold");
    let EditorDocument::Rtf(doc) = dest.document() else {
        panic!()
    };
    assert!(
        doc.character_element(2)
            .attributes
            .flag(StyleConstants::Bold)
    );
    dest.text.set_editable(false);
    assert!(!dest.paste_transfer(&selection).unwrap());
}

#[test]
fn styled_icon_transfer_also_offers_a_plain_space() {
    use unjw_swing::text::{
        editor::{JEditorPane, JTextPane},
        style::{AttributeSet, StyleConstants, Value},
    };
    let mut src = JTextPane::default();
    src.insert_icon(73).unwrap();
    src.select(0, 1);
    let transfer = src.cut_selection().unwrap().unwrap();
    assert_eq!(src.document.length(), 0);
    let mut styled = JTextPane::default();
    assert!(styled.paste_transfer(&transfer).unwrap());
    assert!(matches!(
        styled
            .document
            .character_element(0)
            .attributes
            .get_attribute(&StyleConstants::Icon),
        Some(Value::Object(73))
    ));
    let mut plain = JEditorPane::default();
    assert!(plain.paste_transfer(&transfer).unwrap());
    assert_eq!(plain.text.text(), &[32]);
}

#[test]
fn reparenting_notifies_visible_descendants_and_damages_both_containers() {
    use unjw_swing::{
        Rectangle,
        event::AncestorKind::*,
        managers::ComponentHierarchy,
        utilities::{ComponentNode, ContainerKind},
    };
    let mut h = ComponentHierarchy::default();
    for id in 1..=4 {
        h.tree.nodes.insert(
            id,
            ComponentNode {
                kind: if id <= 2 {
                    ContainerKind::Window
                } else {
                    ContainerKind::Component
                },
                bounds: Rectangle::new(0, 0, 20, 10),
                ..Default::default()
            },
        );
    }
    assert!(h.attach(4, 3, 0));
    let events = Rc::new(RefCell::new(Vec::new()));
    let log = events.clone();
    h.ancestor_listeners(4).unwrap().add(move |e| {
        log.borrow_mut()
            .push((e.kind, e.ancestor, e.ancestor_parent))
    });
    assert!(h.attach(3, 1, 0));
    assert!(!h.attach(3, 4, 0));
    assert!(h.set_bounds(3, Rectangle::new(5, 3, 20, 10)));
    assert!(h.attach(3, 2, 0));
    assert_eq!(h.repaint.dirty_region(1), Rectangle::new(0, 0, 25, 13));
    assert_eq!(h.repaint.dirty_region(2), Rectangle::new(5, 3, 20, 10));
    assert!(h.set_visible(3, false));
    assert!(h.detach(3));
    assert!(h.attach(3, 1, 0));
    assert!(h.set_visible(3, true));
    assert_eq!(
        *events.borrow(),
        vec![
            (Added, 3, Some(1)),
            (Moved, 3, Some(1)),
            (Removed, 3, Some(1)),
            (Added, 3, Some(2)),
            (Removed, 3, Some(2)),
            (Added, 3, Some(1))
        ]
    );
}

#[test]
fn editor_async_page_supersedes_previous_request_and_keeps_content_on_failure() {
    use unjw_swing::{dispatch::EventQueue, text::editor::JEditorPane};
    let q = EventQueue::default();
    let pane = Rc::new(RefCell::new(JEditorPane::default()));
    let mut pending = Vec::new();
    JEditorPane::set_page_async(
        &pane,
        "local:old".into(),
        &q,
        |job| pending.push(job),
        |_, _| panic!("cancelled request reached loader"),
        |result| assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::Interrupted),
    );
    JEditorPane::set_page_async(
        &pane,
        "local:new#a".into(),
        &q,
        |job| pending.push(job),
        |path, _| {
            assert_eq!(path, "local:new");
            Ok(("text/html".into(), "<p>hi<a name='a'>there</a></p>".into()))
        },
        |result| result.unwrap(),
    );
    assert!(pane.borrow().loading_page());
    for task in pending.into_iter().rev() {
        std::thread::spawn(task).join().unwrap()
    }
    assert_eq!(q.dispatch_pending(10), 2);
    assert_eq!(pane.borrow().text.caret.dot(), 2);
    assert!(!pane.borrow().loading_page());
    JEditorPane::set_page_async(
        &pane,
        "local:missing".into(),
        &q,
        |job| job(),
        |_, _| Err(std::io::ErrorKind::NotFound.into()),
        |result| assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::NotFound),
    );
    q.dispatch_pending(10);
    assert_eq!(pane.borrow().page.as_deref(), Some("local:new#a"));
    assert_eq!(
        String::from_utf16_lossy(pane.borrow().text.text()),
        "hithere"
    );
    JEditorPane::set_page_async(
        &pane,
        "local:new".into(),
        &q,
        |_| panic!("same resource"),
        |_, _| unreachable!(),
        |result| result.unwrap(),
    );
}

#[test]
fn nested_event_dispatch_waits_for_other_timers_while_coalescing() {
    use std::time::Duration;
    use unjw_swing::{dispatch::EventQueue, timer::Timer};
    let queue = Rc::new(EventQueue::default());
    let repeat = Rc::new(Timer::new(0));
    let once = Rc::new(Timer::new(1));
    once.set_repeats(false);
    let count = Rc::new(Cell::new(0));
    let sink = count.clone();
    once.listeners.add(move |_| sink.set(sink.get() + 1));
    let weak = Rc::downgrade(&queue);
    repeat.listeners.add(move |_| {
        let q = weak.upgrade().unwrap();
        assert_eq!(q.timer_wait(), None);
        q.start_timer(&once);
        assert!(q.dispatch_next(Duration::from_secs(2)));
    });
    queue.start_timer(&repeat);
    assert!(queue.dispatch_next(Duration::ZERO));
    assert_eq!(queue.timer_wait(), Some(Duration::ZERO));
    assert_eq!(count.get(), 1);
    queue.stop_timer(&repeat);
}

#[test]
fn application_size_overrides_installed_ui_and_falls_back_to_container() {
    use unjw_swing::{
        LayoutChild, border::Graphics, controls::JComponent, panes::Dimension, plaf::ComponentUI,
    };
    struct UI;
    impl ComponentUI<JComponent> for UI {
        fn paint(&self, _: &mut dyn Graphics, _: &JComponent) {}
        fn preferred_size(&self, _: &JComponent) -> Option<Dimension> {
            Some(Dimension::new(50, 25))
        }
        fn maximum_size(&self, _: &JComponent) -> Option<Dimension> {
            None
        }
    }
    let mut c = JComponent::default();
    c.set_alignment_x(-1.);
    c.set_alignment_y(2.);
    c.set_preferred_size(Some(Dimension::new(40, 20)));
    c.set_minimum_size(Some(Dimension::new(12, 10)));
    let shape = || LayoutChild::rigid_area(Dimension::new(300, 200));
    let child = c.layout_child(&c, &UI, shape());
    assert_eq!(
        (child.x.minimum, child.x.preferred, child.x.maximum),
        (12, 40, 300)
    );
    assert_eq!((child.x.alignment, child.y.alignment), (0., 1.));
    c.set_preferred_size(None);
    assert_eq!(c.layout_child(&c, &UI, shape()).x.preferred, 50);
}

#[test]
fn immediate_paint_composites_overlapping_siblings_in_window_coordinates() {
    use unjw_swing::{
        Rectangle as R,
        utilities::{ComponentNode, ContainerKind, SwingUtilities},
    };
    let mut tree = SwingUtilities::default();
    tree.nodes.insert(
        0,
        ComponentNode {
            kind: ContainerKind::Window,
            children: vec![1, 2],
            bounds: R::new(200, 300, 80, 60),
            ..Default::default()
        },
    );
    for (id, x) in [(1, 20), (2, 10)] {
        tree.nodes.insert(
            id,
            ComponentNode {
                parent: Some(0),
                bounds: R::new(x, 5, 20, 20),
                ..Default::default()
            },
        );
    }
    let mut painted = vec![];
    assert!(tree.paint_immediately(
        2,
        R::new(0, 0, 20, 20),
        |_| true,
        |_| false,
        |id, point, r| painted.push((id, point.x, r))
    ));
    assert_eq!(
        painted,
        vec![(2, 10, R::new(0, 0, 20, 20)), (1, 20, R::new(0, 0, 10, 20))]
    );
    assert!(!tree.paint_immediately(
        2,
        R::new(12, 0, 3, 3),
        |_| true,
        |_| false,
        |_, _, _| panic!()
    ));
    painted.clear();
    assert!(tree.paint_immediately(
        2,
        R::new(0, 0, 5, 10),
        |_| true,
        |_| false,
        |id, p, r| painted.push((id, p.x, r))
    ));
    assert_eq!(painted, vec![(2, 10, R::new(0, 0, 5, 10))]);
}

#[test]
fn label_property_order_and_mnemonic_offsets() {
    use unjw_swing::controls::JLabel;
    let mut label = JLabel::default();
    let log = Rc::new(RefCell::new(vec![]));
    let observed = log.clone();
    label
        .component
        .changes
        .add(move |change| observed.borrow_mut().push(change.name.clone()));
    label.set_text(Some("🗂école".into()));
    label.set_displayed_mnemonic('É' as i32);
    assert_eq!(label.displayed_mnemonic_index, Some(2));
    label.set_text(Some("École".into()));
    assert_eq!(label.displayed_mnemonic_index, Some(0));
    label.set_displayed_mnemonic('c' as i32);
    assert_eq!(label.displayed_mnemonic_index, None);
    assert!(!label.set_displayed_mnemonic_index(Some(5)));
    assert_eq!(
        log.borrow().as_slice(),
        [
            "text",
            "displayedMnemonic",
            "displayedMnemonicIndex",
            "text",
            "displayedMnemonicIndex",
            "displayedMnemonic",
            "displayedMnemonicIndex"
        ]
    );
}

#[test]
fn accessible_text_sequences_observe_utf16_and_mask_whole_passwords() {
    use unjw_swing::{
        accessible::{AccessibleText, TextPart::*},
        text::components::{JPasswordField, JTextArea},
    };
    let text = "ab cd. One!\nlast".encode_utf16().collect::<Vec<_>>();
    let area = JTextArea::new(&text, 0, 0);
    assert_eq!(area.text_sequence(Word, 3, 0).unwrap().text, &text[3..5]);
    assert_eq!(area.text_sequence(Word, 3, -1).unwrap().text, &text[2..3]);
    assert_eq!(
        area.text_sequence(Sentence, 0, 1).unwrap().text,
        &text[7..11]
    );
    assert_eq!(area.text_sequence(Line, 1, 1).unwrap().text, &text[12..]);
    assert_eq!(
        area.text_sequence(Character, text.len(), -1).unwrap().text,
        &text[15..]
    );
    assert!(area.text_sequence(Character, text.len(), 0).is_none());
    let password = JPasswordField::new(&text, 0);
    for part in [Word, Sentence, Line, AttributeRun] {
        assert!(password.text_sequence(part, 4, 1).is_none());
        let whole = password.text_sequence(part, 4, 0).unwrap();
        assert_eq!((whole.start_index, whole.end_index), (0, text.len() - 1));
        assert_eq!(whole.text, vec![password.echo_char; text.len()]);
    }
}

#[test]
fn accessible_editing_uses_text_control_filters_and_styled_runs() {
    use unjw_swing::{
        accessible::{AccessibleEditableText, AccessibleText, TextPart},
        text::{
            components::{JPasswordField, JTextField},
            editor::JTextPane,
            style::*,
        },
    };
    let mut field = JTextField::new(&[65, 66, 67], 0);
    field.text.set_caret_position(0).unwrap();
    let (start, end) = (3, 1);
    assert_eq!(field.text_range(start..end), Some(vec![66, 67]));
    assert_eq!(field.text_range(2..2), None);
    assert!(field.delete_text(3, 1).unwrap());
    assert_eq!(field.text.caret.dot(), 0);
    assert!(field.paste_text(1, &[68, 69]).unwrap());
    assert_eq!(field.cut_text(0, 2).unwrap(), Some(vec![65, 68]));
    assert_eq!(field.text.text(), &[69]);
    field.text.set_editable(false);
    assert!(!field.delete_text(0, 1).unwrap());
    assert!(field.insert_text_at_index(0, &[88]).unwrap());
    assert_eq!(field.text.text(), &[88, 69]);
    let mut password = JPasswordField::new(&[65, 66], 0);
    assert_eq!(password.cut_text(0, 2).unwrap(), None);
    assert_eq!(password.character_count(), 2);
    let mut pane = JTextPane::default();
    pane.paste_text(0, &[65, 66, 67]).unwrap();
    let mut bold = SimpleAttributeSet::default();
    bold.add_attribute(StyleConstants::Bold, Value::Bool(true));
    pane.set_attributes(1..2, &bold);
    assert_eq!(
        pane.text_sequence(TextPart::AttributeRun, 1, 0)
            .unwrap()
            .text,
        vec![66]
    );
    assert_eq!(
        pane.text_sequence(TextPart::AttributeRun, 1, -1)
            .unwrap()
            .text,
        vec![65]
    );
}

#[test]
fn accessible_selections_are_scoped_to_immediate_children() {
    use unjw_swing::{
        DynamicUtilTreeNode, accessible::AccessibleSelection, choice::JComboBox, tree_view::JTree,
    };
    let mut combo = JComboBox::new(vec![Rc::new("a"), Rc::new("b")]);
    combo.select_child(1, true);
    combo.select_child(0, false);
    assert_eq!(combo.selected_children(), vec![1]);
    combo.select_child(1, false);
    combo.select_all();
    assert!(combo.selected_children().is_empty());
    let mut tree = JTree::from_children(
        "root",
        vec![
            DynamicUtilTreeNode::leaf("a"),
            DynamicUtilTreeNode::leaf("b"),
        ],
    );
    tree.root_visible = true;
    tree.select_all();
    let root = tree.model.root.clone();
    let mut selection = tree.accessible_selection_for(&root);
    selection.select_all();
    assert_eq!(selection.selected_children(), vec![0, 1]);
    selection.clear_selection();
    assert_eq!(tree.selected_children(), vec![0]);
    assert_eq!(tree.selection_rows(), vec![0]);
    AccessibleSelection::clear_selection(&mut tree);
    assert!(tree.selection_rows().is_empty());
}

#[test]
fn chooser_uses_persistent_swatches_and_the_selected_diagram_axis() {
    use unjw_swing::{
        Rectangle,
        plaf::{ComponentUI, basic::BasicColorChooserUI},
    };
    let mut ui = BasicColorChooserUI::default();
    let mut chooser = JColorChooser::default();
    chooser.component.bounds = Rectangle::new(0, 0, 404, 152);
    ui.install_ui(&mut chooser);
    assert!(ui.press(&mut chooser, 14, 3));
    let first = chooser.color();
    assert!(ui.swatch_key(&mut chooser, false, 35));
    assert_eq!(chooser.color(), first);
    assert!(ui.swatch_key(&mut chooser, false, 32));
    assert!(ui.swatch_key(&mut chooser, true, 39));
    assert!(ui.swatch_key(&mut chooser, true, 32));
    assert_eq!(chooser.color(), first);
    assert!(ui.press(&mut chooser, 14, 3));
    chooser.set_color(first ^ 0xffffff);
    assert!(ui.press(&mut chooser, 351, 4));
    assert_eq!(chooser.color(), first);
    chooser.component.right_to_left = true;
    chooser.set_color(first ^ 0xffffff);
    assert!(ui.press(&mut chooser, 52, 4));
    assert_eq!(chooser.color(), first);
    chooser.component.right_to_left = false;
    ui.selected = 3;
    assert!(ui.select_axis(&chooser, 2));
    assert!(ui.press(&mut chooser, 0, 97));
    assert!(ui.press(&mut chooser, 400, 0));
    assert_eq!(chooser.color(), 0xff0000ff);
    chooser.component.set_enabled(false);
    assert!(!ui.press(&mut chooser, 0, 0));
    ui.uninstall_ui(&mut chooser);
}

#[test]
fn color_dialog_captures_each_show_and_only_accepts_on_ok() {
    use unjw_swing::{desktop::WindowDecorationStyle, windows::JDialog};
    let window = || JDialog::new(Some(5), "Color".into(), false, Rc::new(1), Rc::new(2), true);
    let mut dialog = JColorChooser::default().create_dialog(window(), Rc::new(3));
    assert_eq!(
        dialog.dialog.window.root.decoration_style,
        WindowDecorationStyle::ColorChooserDialog
    );
    dialog.chooser.set_color(0xff123456);
    dialog.show();
    dialog.chooser.set_color(0xffabcdef);
    dialog.perform(ColorDialogAction::Reset);
    assert_eq!(dialog.chooser.color(), 0xff123456);
    assert!(dialog.key_pressed(27));
    assert_eq!(dialog.result, None);
    dialog.chooser.set_color(0xff010203);
    dialog.show();
    dialog.chooser.set_color(0xffabcdef);
    dialog.perform(ColorDialogAction::Reset);
    assert!(dialog.key_pressed(10));
    assert_eq!(dialog.result, Some(0xff010203));
    let result = JColorChooser::show_dialog(
        Some(0x33123456),
        false,
        window(),
        Rc::new(3),
        |dialog, ui| {
            assert!(dialog.dialog.modal);
            assert!(
                ui.panels
                    .borrow()
                    .iter()
                    .all(|p| !p.panel.transparency_enabled)
            );
            dialog.perform(ColorDialogAction::Ok);
        },
    );
    assert_eq!(result, Some(0xff0f3455));
}

#[test]
fn editor_reads_binary_clipboard_flavors() {
    use unjw_swing::{
        plaf::basic::TransferData,
        text::editor::JEditorPane,
        transfer::{TransferError, Transferable},
    };
    struct Bytes(String, Vec<u8>);
    impl Transferable for Bytes {
        type Value = TransferData;
        fn flavors(&self) -> &[String] {
            std::slice::from_ref(&self.0)
        }
        fn data(&self, _: &str) -> Result<TransferData, TransferError> {
            Ok(TransferData::InputStream(self.1.clone()))
        }
    }
    let mut pane = JEditorPane::default();
    let text = Bytes(
        "text/plain;class=java.io.InputStream".into(),
        vec![255, 254, 0x42, 0x30, 0x44, 0x30],
    );
    assert!(pane.paste_transfer(&text).unwrap());
    assert_eq!(pane.text.text(), &[0x3042, 0x3044]);
    pane.set_content_type("text/rtf");
    pane.set_text(r"{\rtf1\ansi XY}").unwrap();
    pane.text.select(0, 1);
    let rtf = Bytes(
        "text/rtf;class=java.io.InputStream".into(),
        b"{\\rtf1\\ansi caf\xe9}".to_vec(),
    );
    assert!(pane.paste_transfer(&rtf).unwrap());
    assert_eq!(String::from_utf16_lossy(pane.text.text()), "caféY");
    assert_eq!(pane.text.caret.dot(), 4);
}

#[test]
fn button_icon_precedence_and_rollover() {
    use unjw_swing::controls::{AbstractButton, ButtonIconStyle::*};
    let mut button = AbstractButton::new(None, true, false);
    button.label.set_icon(Some(1));
    button.set_selected_icon(Some(2));
    button.set_rollover_icon(Some(3));
    assert!(button.rollover_enabled);
    button.model.borrow_mut().set_rollover(true);
    assert_eq!(button.state_icon(Push), Some(3));
    button.model.borrow_mut().set_armed(true);
    button.model.borrow_mut().set_pressed(true, 0, 0);
    assert_eq!(button.state_icon(Push), Some(1));
    assert_eq!(button.state_icon(Toggle), Some(2));
    assert_eq!(button.state_icon(Synth), Some(2));
    button.set_pressed_icon(Some(4));
    assert_eq!(button.state_icon(Toggle), Some(4));
    button.model.borrow_mut().set_pressed(false, 0, 0);
    assert_eq!(button.state_icon(Push), Some(2));
    button.set_rollover_selected_icon(Some(5));
    assert_eq!(button.state_icon(Toggle), Some(5));
    button.set_disabled_selected_icon(Some(6));
    button.set_enabled(false);
    assert_eq!(button.state_icon(Synth), Some(6));
    button.set_enabled(true);
    assert_eq!(button.state_icon(Push), Some(2));
}

#[test]
fn button_mouse_callbacks_can_change_the_source() {
    use unjw_swing::{
        ButtonEvent, Rectangle, controls::AbstractButton, panes::Point,
        plaf::basic::BasicButtonListener,
    };
    let button = Rc::new(RefCell::new(AbstractButton::new(
        Some("A".into()),
        true,
        false,
    )));
    button.borrow_mut().label.component.bounds = Rectangle::new(0, 0, 32, 20);
    let weak = Rc::downgrade(&button);
    button.borrow().events.add(move |event| {
        let Some(button) = weak.upgrade() else { return };
        let _ = button.borrow().is_selected();
        if let ButtonEvent::Action { command, .. } = event {
            assert_eq!(command.as_deref(), Some("A"));
            button.borrow_mut().set_text(Some("B".into()));
        }
    });
    let mut listener = BasicButtonListener::default();
    let focused = std::cell::Cell::new(false);
    assert!(
        listener.mouse_pressed_shared(&button, Point::default(), true, 4, 0, || {
            focused.set(true);
            button.borrow_mut().set_pressed_icon(Some(7));
        })
    );
    assert!(focused.get());
    listener.mouse_released_shared(&button, true, 5, 0);
    assert!(button.borrow().is_selected());
    assert_eq!(button.borrow().action_command().as_deref(), Some("B"));
}

#[test]
fn html_form_activation_query_and_deferred_submission() {
    use unjw_swing::{
        dispatch::EventQueue,
        panes::Point,
        text::html::{HTMLEditorKit, forms::*},
    };
    let doc = HTMLEditorKit::read(
        "<form action='send?old#top'><input type=image name=''><input type=text maxlength=2 name=x value=long><input type=password name=p><input type=radio name=r value=a checked><input type=radio name=r value=b checked><input type=file name=upload value=unused><input type=reset></form>",
    );
    let mut view = FormView::new(&doc, 0).unwrap();
    let ids: Vec<_> = view.controls.iter().map(|c| c.index).collect();
    assert_eq!(view.activate(ids[1], None), Some(FormAction::FocusNext));
    assert_eq!(view.submit(ids[2], None).data, "x=&p=&r=b");
    assert!(view.set_text(ids[1], "😀".into()));
    assert!(!view.set_text(ids[1], "😀!".into()));
    assert_eq!(view.activate(ids[3], None), Some(FormAction::Toggle));
    let Some(FormAction::Submit(event)) = view.activate(ids[0], Some(Point { x: 10, y: 3 })) else {
        panic!()
    };
    assert_eq!(event.data, "x=%F0%9F%98%80&p=&r=a&x=10&y=3");
    let dest = event.destination(Some("https://example.test/"), |base, path| {
        Some(format!("{}{path}", base?))
    });
    assert_eq!(
        dest.as_deref(),
        Some("https://example.test/send?x=%F0%9F%98%80&p=&r=a&x=10&y=3#top")
    );
    let queue = EventQueue::default();
    let received = Rc::new(RefCell::new(None));
    let out = received.clone();
    event.dispatch(
        &queue,
        true,
        true,
        dest,
        move |e, _| {
            out.replace(Some(e));
        },
        |_, _| panic!(),
    );
    assert!(received.borrow().is_none());
    queue.dispatch_pending(1);
    assert!(received.borrow().is_some());
    assert_eq!(view.activate(ids[6], None), Some(FormAction::Reset));
    assert_eq!(view.submit(ids[2], None).data, "x=&p=&r=b");
}

#[test]
fn frame_targets_replace_the_innermost_frameset_and_support_history() {
    use unjw_swing::text::html::{HTMLEditorKit, HTMLWriter, views::HTMLFrameHyperlinkEvent};
    let mut doc = HTMLEditorKit::read(
        "<frameset><frame name=left src=a><frameset><frame name=first src=b><frame name=last src=c></frameset></frameset>",
    );
    let source = doc.elements("frame").nth(1).unwrap().0;
    let before = HTMLWriter::write(&doc);
    let mut event = HTMLFrameHyperlinkEvent {
        source_element: source,
        target: "left".into(),
        url: "new".into(),
        description: String::new(),
    };
    assert!(doc.process_html_frame_hyperlink_event(&event));
    assert_eq!(doc.elements("frame").next().unwrap().1["src"], "new");
    event.target = "_self".into();
    assert!(doc.process_html_frame_hyperlink_event(&event));
    assert_eq!(doc.elements("frame").nth(1).unwrap().1["src"], "new");
    event.target = "_parent".into();
    assert!(doc.process_html_frame_hyperlink_event(&event));
    assert_eq!(doc.elements("frame").count(), 2);
    assert_eq!(doc.elements("frameset").count(), 1);
    for _ in 0..3 {
        assert!(doc.undo())
    }
    assert_eq!(HTMLWriter::write(&doc), before);
    for _ in 0..3 {
        assert!(doc.redo())
    }
    assert_eq!(doc.elements("frame").count(), 2);
}
#[test]
fn html_text_edits_rebuild_offsets_after_undo() {
    use unjw_swing::text::editor::JEditorPane;
    let mut pane = JEditorPane::default();
    pane.set_content_type("text/html");
    pane.set_text("<pre>abc</pre>").unwrap();
    pane.text.select(1, 2);
    pane.replace_selection(&[88, 10, 89]).unwrap();
    assert_eq!(String::from_utf16_lossy(pane.text.text()), "aX\nYc");
    assert!(pane.undo_html());
    assert_eq!(String::from_utf16_lossy(pane.text.text()), "abc");
    assert!(pane.redo_html());
    pane.text.select(1, 4);
    pane.replace_selection(&[66]).unwrap();
    assert_eq!(String::from_utf16_lossy(pane.text.text()), "aBc");
    assert!(!pane.redo_html());
}

#[test]
fn html_links_follow_utf16_bias_and_image_maps() {
    use unjw_swing::{
        event::HyperlinkEventType::*,
        panes::{Dimension, Point},
        plaf::Bias,
        text::editor::{JEditorPane, LinkController, LinkHit},
    };
    let mut pane = JEditorPane::default();
    pane.set_content_type("text/html");
    pane.set_text("<html><head><base target='right'></head><body>😀<a href='a'>abc</a> <a href='b'>two</a><img usemap='#regions'><map name='regions'><area shape='rect' coords='0,0,8,8' href='map'></map></body></html>").unwrap();
    let mut controller = LinkController::default();
    let links = pane.links().to_vec();
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].span, 2..5);
    assert_eq!(links[0].target, "right");
    let seen = Rc::new(RefCell::new(vec![]));
    let events = seen.clone();
    pane.hyperlinks
        .add(move |e| events.borrow_mut().push(e.kind));
    fn resolve(_: Option<&str>, path: &str) -> Option<String> {
        Some(path.into())
    }
    assert!(!controller.activate(&pane, LinkHit::new(3), None, resolve));
    pane.text.set_editable(false);
    pane.text.set_caret_position(0).unwrap();
    assert_eq!(pane.focus_link(true), Some(links[0].clone()));
    assert!(controller.mouse_moved(&pane, Some(LinkHit::new(2)), 1, resolve));
    let hit = LinkHit {
        position: 5,
        bias: Bias::Backward,
        image: None,
    };
    assert!(controller.mouse_moved(&pane, Some(hit), 2, resolve));
    assert!(controller.activate(&pane, hit, Some(3), resolve));
    assert!(controller.mouse_moved(&pane, Some(LinkHit::new(links[1].span.start)), 4, resolve));
    assert!(!controller.mouse_moved(&pane, None, 5, resolve));
    assert_eq!(
        *seen.borrow(),
        [Entered, Activated, Exited, Entered, Exited]
    );
    let image = LinkHit {
        position: links[1].span.end,
        bias: Bias::Forward,
        image: Some((Point { x: 3, y: 5 }, Dimension::new(10, 10))),
    };
    assert_eq!(pane.link_at(image).unwrap().href, "map");
    use unjw_swing::accessible::AccessibleHypertext;
    assert_eq!(pane.link_count(), 2);
    assert_eq!(pane.link_index(0), None);
    assert_eq!(pane.link_index(3), Some(0));
    let link = pane.link(1).unwrap();
    assert_eq!(String::from_utf16_lossy(link.anchor()), "two");
    assert!(!link.activate(0, 1, resolve));
    assert!(link.activate(0, 0, resolve));
    pane.set_text("no links").unwrap();
    assert_eq!(pane.link_count(), 0);
}

#[test]
fn css_compound_values_and_inheritance() {
    use unjw_swing::text::html::{css::*, *};
    let doc = HTMLEditorKit::read("<div><span id=x>child</span></div>");
    let mut css = StyleSheet::default();
    css.add_rule(r#"div{font:italic small-caps bold 12pt/15pt "A B", serif;color:green;margin:5px}
    #x{background:rgb(10, 20, 30) url('some path') no-repeat center top; border:solid thin red;border-left: 4px dotted rgb(1, 2, 3)}"#);
    let attrs = css.for_element(&doc, doc.element("x").unwrap()).unwrap();
    assert_eq!(attrs["color"], "green");
    assert_eq!(attrs["font-family"], "\"A B\", serif");
    assert_eq!(attrs["font-weight"], "bold");
    assert_eq!(attrs["font-style"], "italic");
    assert_eq!(attrs["line-height"], "15pt");
    assert!(!attrs.contains_key("margin-top"));
    assert_eq!(attrs["background-image"], "url('some path')");
    assert_eq!(attrs["background-color"], "rgb(10, 20, 30)");
    assert_eq!(attrs["background-position"], "center top");
    assert_eq!(attrs["border-left-color"], "rgb(1, 2, 3)");
    assert_eq!(attrs["border-right-width"], "thin");
    assert_eq!(attrs["border-left-width"], "4px");
}

#[test]
fn html_embedded_and_linked_sheets_load_in_document_order() {
    use unjw_swing::text::html::{HTMLEditorKit, css::StyleSheet};
    let doc = HTMLEditorKit::read(
        "<html><head><base href='sheet/'><link rel='stylesheet' href='first.css'><style media='print'>p{color:red}</style><style type='text/css'>p{color:blue}</style></head><body><p id='p'>text</p></body></html>",
    );
    let mut sheet = StyleSheet::default();
    sheet.load_document(&doc, |base, name| {
        assert_eq!(base, Some("sheet/"));
        assert_eq!(name, "first.css");
        Some("p {color:green; font-size:14pt}".into())
    });
    let style = sheet.for_element(&doc, doc.element("p").unwrap()).unwrap();
    assert_eq!(style["color"], "blue");
    assert_eq!(style["font-size"], "14pt");
    assert_eq!(sheet.point_size("+1"), Some(18));
    sheet.add_rule("BASE_SIZE 28");
    assert_eq!(sheet.point_size("4"), Some(28));
    sheet.set_base_font_size("-2");
    assert_eq!(sheet.point_size("+1"), Some(24));
    sheet.add_rule("BASE_SIZE_DISABLE");
    assert_eq!(sheet.point_size("0"), Some(8));
    assert_eq!(StyleSheet::index_of_size(12.1), 4);
}

#[test]
fn event_descriptions_preserve_nullable_tree_fields() {
    use unjw_swing::event::{ListDataEvent, ListDataKind, ListSelectionEvent, TreeModelEvent};
    let list = ListDataEvent::new("source", ListDataKind::IntervalAdded, 8, 1);
    assert_eq!(
        list.to_string(),
        "javax.swing.event.ListDataEvent[type=1,index0=1,index1=8]"
    );
    let selection = ListSelectionEvent {
        source: "s",
        first_index: 2,
        last_index: 4,
        value_is_adjusting: true,
    };
    assert_eq!(
        selection.to_string(),
        "javax.swing.event.ListSelectionEvent[ source=s firstIndex= 2 lastIndex= 4 isAdjusting= true ]"
    );
    let mut tree = TreeModelEvent::<_, _, &str>::structure("s", Some("root"));
    assert_eq!(tree.describe("Event", 4), "Event 4 path root indices [ ]");
    tree.children = Some(vec!["a", "b"]);
    tree.child_indices = Some(vec![3, 5]);
    assert_eq!(
        tree.describe("Event", 4),
        "Event 4 path root indices [ 3 5 ] children [ a b ]"
    );
}

#[test]
fn button_margin_and_label_position_updates() {
    use unjw_swing::{
        border::Insets,
        controls::{AbstractButton, Alignment::*},
    };
    let mut b = AbstractButton::new(None, false, false);
    let log = Rc::new(RefCell::new(vec![]));
    let events = log.clone();
    b.label
        .component
        .changes
        .add(move |e| events.borrow_mut().push(e.name.clone()));
    assert!(!b.label.set_vertical_alignment(Left));
    assert!(!b.label.set_horizontal_text_position(Top));
    assert!(b.label.set_horizontal_alignment(Trailing));
    assert!(b.label.set_vertical_text_position(Top));
    b.install_margin(Insets::uniform(2));
    b.set_margin(Some(Insets::uniform(9)));
    b.set_margin(None);
    assert_eq!(b.margin, Insets::uniform(2));
    b.set_border_painted(false);
    b.set_border_painted(false);
    b.set_content_area_filled(false);
    b.set_focus_painted(false, true);
    assert!(b.set_multi_click_threshold(100));
    assert!(!b.set_multi_click_threshold(-1));
    assert_eq!(b.multi_click_threshold, 100);
    assert_eq!(
        log.borrow().as_slice(),
        [
            "horizontalAlignment",
            "verticalTextPosition",
            "margin",
            "margin",
            "margin",
            "borderPainted",
            "contentAreaFilled",
            "focusPainted"
        ]
    );
}

#[test]
fn html_base_tracks_relative_replacements_and_history() {
    use unjw_swing::text::html::{HTMLEditorKit, Insertion};
    let mut d = HTMLEditorKit::read(
        "<html><head><base id='root' href='../images/'></head><body>Text</body></html>",
    );
    d.set_document_url(Some(
        "https://example.org/docs/index.html?original#text".into(),
    ));
    assert_eq!(d.base.as_deref(), Some("https://example.org/images/"));
    let root = d.element("root").unwrap();
    assert!(d.insert_html(
        root,
        Insertion::Outer,
        "<base href='//assets.example.org/css/'>"
    ));
    assert_eq!(d.base.as_deref(), Some("https://assets.example.org/css/"));
    assert!(d.undo());
    assert_eq!(d.base.as_deref(), Some("https://example.org/images/"));
    assert!(d.redo());
    assert_eq!(d.base.as_deref(), Some("https://assets.example.org/css/"));
    assert!(d.insert_html(root, Insertion::Outer, ""));
    assert_eq!(
        d.base.as_deref(),
        Some("https://example.org/docs/index.html?original#text")
    );
}

#[test]
fn spinner_callbacks_and_numeric_narrowing() {
    use unjw_swing::spinner::{NumberStep, check_number_bounds, list_transition};
    assert_eq!(list_transition(0, 0, 3, 0), (-1, 0));
    assert_eq!(list_transition(1, 2, 3, 0), (-1, 0));
    assert_eq!(list_transition(2, 2, 3, -1), (2, -1));
    assert_eq!(list_transition(2, 2, 3, 2), (2, 0));
    assert_eq!(list_transition(3, 2, 3, 0), (0, 1));
    assert_eq!(list_transition(3, 2, 3, 1), (2, 0));
    assert_eq!(
        NumberStep::integral(0, 127, 1, true),
        NumberStep::Byte(-128)
    );
    assert_eq!(
        NumberStep::integral(3, i64::MIN, 1, false),
        NumberStep::Long(i64::MAX)
    );
    assert_eq!(
        NumberStep::floating(true, 3.5, 0.5, true),
        NumberStep::Float(4.0)
    );
    let mut calls = vec![];
    assert!(
        !check_number_bounds(Some(0), Some(4), false, |n| {
            calls.push(n);
            Ok::<_, ()>(n - 5)
        })
        .unwrap()
    );
    assert_eq!(calls, [4]);
    assert_eq!(
        check_number_bounds(Some(0), Some(4), true, |n| Err::<i32, _>(n)),
        Err(0)
    );
}

#[test]
fn multiplexing_observes_vector_changes_and_keeps_first_result() {
    use unjw_swing::plaf::multi::dispatch_live;
    let mut entries = vec![10, 11];
    let mut seen = Vec::new();
    let value = dispatch_live(
        &mut entries,
        true,
        |v| Ok::<_, usize>(v.len() as i32),
        |v, i| {
            if i == 0 {
                v.push(12)
            }
            seen.push(i);
            v.get(i as usize).copied().ok_or(i as usize)
        },
    );
    assert_eq!(value, Ok(Some(10)));
    assert_eq!(seen, [0, 1, 2]);
    entries.clear();
    for returns in [true, false] {
        let result = dispatch_live(
            &mut entries,
            returns,
            |v| Ok(v.len() as i32),
            |_, i| Err::<(), _>(i),
        );
        assert_eq!(result, if returns { Err(0) } else { Ok(None) });
    }
}

#[test]
fn multiplexing_defaults_share_the_correct_delegate_types() {
    use unjw_swing::{defaults::LookAndFeel, plaf::multi::MultiLookAndFeel};
    let mut d = MultiLookAndFeel.defaults();
    assert!(MultiLookAndFeel.is_supported());
    assert_eq!(d.keys().count(), 43);
    let classes = MultiLookAndFeel::UI_IDS
        .iter()
        .map(|name| d.get_string(name).unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(classes.len(), 30);
    for (name, ty) in [
        ("CheckBoxUI", "Button"),
        ("RadioButtonMenuItemUI", "MenuItem"),
        ("ToolBarSeparatorUI", "Separator"),
        ("FormattedTextFieldUI", "Text"),
        ("SpinnerUI", "Spinner"),
    ] {
        assert_eq!(
            d.get_string(name),
            Some(format!("javax.swing.plaf.multi.Multi{ty}UI"))
        );
    }
    assert_eq!(d.get_string("UnknownUI"), None);
}

#[test]
fn popup_menu_fits_screen_and_reuses_hidden_popup() {
    use unjw_swing::{
        Rectangle,
        managers::PopupFactory,
        menu::JPopupMenu,
        panes::{Dimension, Point},
    };
    let menu = JPopupMenu::default();
    menu.set_popup_size(Dimension::new(50, 30));
    let screen = Rectangle::new(-200, 20, 200, 150);
    let factory = Rc::new(RefCell::new(PopupFactory::default()));
    menu.attach_popup_factory(factory, 12, screen, false);
    menu.show(Some((7, Point { x: -30, y: 150 })), Point { x: 5, y: 5 });
    assert_eq!(menu.invoker(), Some(7));
    assert_eq!(menu.bounds.get(), Rectangle::new(-50, 140, 50, 30));
    let id = menu.popup_id().unwrap();
    menu.set_popup_size(Dimension::new(10, 10));
    assert_eq!(menu.bounds.get(), Rectangle::new(-25, 155, 10, 10));
    menu.cancel();
    assert!(menu.popup_id().is_none());
    menu.show(
        Some((
            7,
            Point {
                x: i32::MIN,
                y: i32::MAX,
            },
        )),
        Point { x: -5, y: 5 },
    );
    assert_eq!(menu.bounds.get(), Rectangle::new(-200, 160, 10, 10));
    assert_eq!(menu.popup_id(), Some(id));
    menu.set_popup_size(Dimension::new(500, 300));
    assert_eq!(menu.bounds.get(), Rectangle::new(-200, 20, 500, 300));
}

#[test]
fn popup_menu_selection_counts_separators_and_compares_identity() {
    use unjw_swing::{menu::*, plaf::basic::BasicPopupMenuUI};
    let popup = JPopupMenu::default();
    let first: Element = Rc::new(JMenuItem::new("Item".into()));
    let second: Element = Rc::new(JMenuItem::new("Item".into()));
    popup.add(first.clone());
    popup.add_separator();
    popup.add(second.clone());
    popup.set_selected(Some(&second));
    assert_eq!(popup.selection.borrow().selected_index(), 2);
    popup.remove(2);
    popup.set_selected(Some(&second));
    assert_eq!(popup.selection.borrow().selected_index(), -1);
    assert!(popup.border_painted() && popup.light_weight_popup_enabled());
    popup.set_border_painted(false);
    popup.set_light_weight_popup_enabled(false);
    assert!(!popup.border_painted() && !popup.light_weight_popup_enabled());
    assert_eq!(BasicPopupMenuUI::popup_trigger(501, 4), 0);
    assert_eq!(BasicPopupMenuUI::popup_trigger(502, 4), 1);
}

#[test]
fn component_popup_inheritance_stops_at_windows_and_non_inheriting_controls() {
    use unjw_swing::{
        controls::JComponent,
        menu::JPopupMenu,
        utilities::{ComponentNode, ContainerKind, SwingUtilities},
    };
    let mut tree = SwingUtilities::default();
    for id in 1..=4 {
        tree.nodes.insert(
            id,
            ComponentNode {
                parent: (id > 1).then_some(id - 1),
                ..Default::default()
            },
        );
    }
    let mut parent = JComponent::default();
    let mut middle = JComponent::default();
    let mut child = JComponent::default();
    let menu = Rc::new(JPopupMenu::default());
    let log = Rc::new(RefCell::new(Vec::new()));
    let events = log.clone();
    parent
        .changes
        .add(move |e| events.borrow_mut().push(e.name.clone()));
    parent.set_component_popup_menu(Some(menu.clone()));
    parent.set_component_popup_menu(Some(menu.clone()));
    assert_eq!(*log.borrow(), ["componentPopupMenu"]);
    child.set_inherits_popup_menu(true);
    assert!(
        tree.component_popup_menu(4, |i| match i {
            1 => Some(&parent),
            2 => Some(&middle),
            4 => Some(&child),
            _ => None,
        })
        .is_none()
    );
    middle.set_inherits_popup_menu(true);
    let lookup = |i| match i {
        1 => Some(&parent),
        2 => Some(&middle),
        4 => Some(&child),
        _ => None,
    };
    assert!(Rc::ptr_eq(
        &tree.component_popup_menu(4, lookup).unwrap(),
        &menu
    ));
    tree.nodes.get_mut(&3).unwrap().kind = ContainerKind::Window;
    assert!(tree.component_popup_menu(4, lookup).is_none());
    child.set_component_popup_menu(Some(menu.clone()));
    assert!(tree.component_popup_menu(4, |_| Some(&child)).is_some());
}

#[test]
fn delegates_see_the_current_ui_during_reinstallation_and_failure() {
    use unjw_swing::plaf::replace_ui;
    let mut state = (Some(1), Vec::new());
    let swap = |state: &mut (Option<i32>, Vec<i32>), new, stop| {
        replace_ui(
            state,
            state.0,
            new,
            |state, old| {
                assert_eq!(state.0, Some(old));
                state.1.push(-old);
                if stop { Err("uninstall") } else { Ok(()) }
            },
            |state, next| {
                state.0 = next;
                Ok(())
            },
            |state, new| {
                assert_eq!(state.0, Some(new));
                state.1.push(new);
                if new == 3 { Err("install") } else { Ok(()) }
            },
        )
    };
    swap(&mut state, Some(1), false).unwrap();
    assert_eq!(state.1, [-1, 1]);
    assert_eq!(swap(&mut state, Some(2), true), Err("uninstall"));
    assert_eq!(state.0, Some(1));
    assert_eq!(swap(&mut state, Some(3), false), Err("install"));
    assert_eq!(state.0, Some(3));
    swap(&mut state, None, false).unwrap();
    assert_eq!(state.0, None);
    assert_eq!(state.1, [-1, 1, -1, -1, 3, -3]);
}

#[test]
fn reformatting_the_same_value_preserves_selection() {
    use unjw_swing::text::formatter::*;
    let new_factory = || DefaultFormatterFactory::new(Rc::new(DefaultFormatter::default()));
    let mut field = JFormattedTextField::new(new_factory(), Some(vec![97, 98, 99]));
    field.field.text.select(1, 3);
    field.focus_changed(true);
    field.set_formatter_factory(new_factory());
    field.focus_changed(false);
    assert_eq!(field.field.text.caret.selection(), 1..3);
    assert_eq!(
        choose_formatter(true, || panic!(), |i| Ok::<_, ()>(Some(i))),
        Ok(Some(3))
    );
    let mut reads = vec![];
    let result = choose_formatter(
        true,
        || Ok(true),
        |i| {
            reads.push(i);
            Ok::<_, ()>(if i == 0 { Some(i) } else { None })
        },
    );
    assert_eq!(result, Ok(Some(0)));
    assert_eq!(reads, [3, 2, 0]);
}

#[test]
fn formatter_bounds_are_inclusive_and_short_circuit() {
    use unjw_swing::text::formatter::check_formatter_bounds;
    assert_eq!(
        check_formatter_bounds(|lower| {
            assert!(lower);
            Ok::<_, ()>(Some(1))
        }),
        Ok(false)
    );
    assert_eq!(check_formatter_bounds(|_| Ok::<_, ()>(Some(0))), Ok(true));
    assert_eq!(
        check_formatter_bounds(|lower| if lower { Ok(None) } else { Err("upper bound") }),
        Err("upper bound")
    );
    assert_eq!(
        check_formatter_bounds(|lower| Ok::<_, ()>((!lower).then_some(-1))),
        Ok(false)
    );
}

#[test]
fn text_document_replacement_preserves_explicit_settings() {
    use unjw_swing::text::{
        PlainDocument,
        components::{JTextArea, JTextField},
    };
    let mut area = JTextArea::default();
    let mut doc = PlainDocument::default();
    doc.tab_size = Some(3);
    area.set_document(doc);
    assert_eq!(area.tab_size, 3);
    area.set_tab_size(4);
    let old = area.set_document(PlainDocument::default());
    assert_eq!(old.tab_size, Some(4));
    assert_eq!(area.text.document.tab_size, Some(4));
    let mut field = JTextField::default();
    field.set_document(PlainDocument::default());
    field.text.set_text(&[65, 10, 66]);
    assert_eq!(field.text.text(), &[65, 32, 66]);
}

#[test]
fn range_control_constructor_and_percentage_arithmetic() {
    use unjw_swing::controls::{progress_fraction, range_initial};
    assert_eq!(range_initial(1, 2, -7, 20, 0, 0), (0, -7, 20, -7));
    assert_eq!(range_initial(0, 2, -7, 20, 0, 0), (0, -7, 20, 6));
    assert_eq!(range_initial(0, 2, 1, i32::MAX, 0, 0).3, i32::MIN / 2);
    assert_eq!(progress_fraction(50, 10, 20, 10), 0.25);
    assert!(progress_fraction(5, 5, 5, 5).is_nan());
    assert_eq!(progress_fraction(i32::MAX, i32::MIN, 2, 1), -1.0);
}

#[test]
fn slider_repaint_requests_follow_tick_visibility() {
    use std::{cell::RefCell, rc::Rc};
    use unjw_swing::controls::{ComponentRequest, JScrollBar, JSlider};
    let mut slider = JSlider::default();
    let events = Rc::new(RefCell::new(vec![]));
    let seen = events.clone();
    slider
        .component
        .requests
        .add(move |r| seen.borrow_mut().push(*r));
    slider.set_minor_tick_spacing(3);
    slider.set_snap_to_ticks(true);
    assert!(events.borrow().is_empty());
    slider.set_paint_ticks(true);
    slider.set_paint_ticks(true);
    slider.set_minor_tick_spacing(4);
    slider.set_inverted(true);
    assert_eq!(events.borrow().len(), 4);
    assert_eq!(events.borrow()[0], ComponentRequest::Revalidate);
    slider.set_extent(60);
    assert_eq!(slider.extent(), 50);
    let mut scroll = JScrollBar::default();
    assert!(scroll.component.request_focus_disabled);
    scroll.set_unit_increment(3);
    scroll.set_block_increment(12);
    assert_eq!((scroll.unit_increment, scroll.block_increment), (3, 12));
}

#[test]
fn border_contours_and_wrapping_insets() {
    use unjw_swing::{
        Rectangle,
        border::{BorderFactory, Insets},
    };
    let line = BorderFactory::line(0xffff0000, 5, true);
    assert_eq!(
        line.contours(Rectangle::new(2, 4, 28, 24)),
        [
            [2.0, 4.0, 28.0, 24.0, 5.0, 5.0],
            [7.0, 9.0, 18.0, 14.0, 1.0, 1.0]
        ]
    );
    assert_eq!(
        Insets::uniform(i32::MAX) + Insets::uniform(1),
        Insets::uniform(i32::MIN)
    );
    assert_eq!(
        Insets::uniform(1).interior(Rectangle::new(i32::MAX, 0, i32::MIN, 0)),
        Rectangle::new(i32::MIN, 1, i32::MAX - 1, -2)
    );
}

#[test]
fn matte_tiles_share_one_grid_across_all_edges() {
    use unjw_swing::{
        Rectangle,
        border::{Insets, matte_edges, tile_origins},
    };
    let edges = matte_edges(
        Rectangle::new(0, 0, 20, 17),
        Insets {
            top: 4,
            left: 3,
            bottom: 4,
            right: 3,
        },
    );
    for edge in edges {
        for (x, y) in tile_origins(edge, 3, 4) {
            assert_eq!((x + edge.x) % 3, 0);
            assert_eq!((y + edge.y) % 4, 0);
        }
        assert_eq!(tile_origins(edge, 0, 4).next(), None);
    }
}

#[test]
fn event_text_preserves_utf16_and_dynamic_class_name() {
    use unjw_swing::event::EventDescription;
    let source = [0xd800];
    let units = EventDescription::Selection {
        source: &source,
        first: 0,
        last: 3,
        adjusting: false,
    }
    .describe(&[65]);
    assert_eq!(units[0], 65);
    assert!(units.contains(&0xd800));
}

#[test]
fn lowered_soft_and_standard_bevels_start_with_different_shadows() {
    use unjw_swing::{
        Rectangle,
        border::{Relief, relief_lines},
    };
    let bounds = Rectangle::new(2, 3, 22, 18);
    let regular = relief_lines(Relief::Bevel, false, bounds);
    let soft = relief_lines(Relief::Soft, false, bounds);
    assert_eq!(regular[0], (3, 2, 3, 2, 20));
    assert_eq!(soft[0], (2, 2, 3, 22, 3));
    assert_eq!(soft[3], (3, 4, 4, 22, 4));
    let etched = relief_lines(Relief::Etched, false, bounds);
    assert_eq!(etched[0].0, 0);
    assert_eq!(etched[4].0, 1);
}

#[test]
fn title_measurement_and_stroke_geometry() {
    use unjw_swing::border::{BorderFactory, Insets, TitlePosition, dash_pattern, stroke_bounds};
    let mut edge = BorderFactory::titled(
        Box::new(BorderFactory::empty(Insets::uniform(6))),
        "name".into(),
        0,
        (36, 12),
    );
    assert_eq!(edge.minimum_size().width, 56);
    assert_eq!(edge.baseline(50, 9), 9);
    edge.position = TitlePosition::from_default("above_bottom");
    assert_eq!(edge.baseline(50, 9), 39);
    edge.position = TitlePosition::BelowBottom;
    assert_eq!(edge.baseline(50, 9), 47);
    edge.title.clear();
    assert_eq!(edge.baseline(50, 9), -1);
    assert_eq!(stroke_bounds(2, 4, 30, 16, 3.0), (3.5, 5.5, 27., 13.));
    assert_eq!(dash_pattern(3., 4., 2., 1), (0, 9., 9., 6., 1, 1));
    assert_eq!(dash_pattern(0., 0., -3., 0).0, 1);
}

#[test]
fn nimbus_lowered_border_slices() {
    use unjw_swing::{Rectangle, plaf::nimbus::LoweredBorder};
    let border = LoweredBorder {
        background: 0xff00ff00,
    };
    let shadow = border.shadow_pixels();
    assert_eq!(shadow.len(), 900);
    assert!(
        shadow
            .chunks_exact(30)
            .take(10)
            .any(|row| row[15] >> 24 != 0)
    );
    assert_eq!(shadow[15 * 30 + 15] >> 24, 0);
    let mut sections = vec![];
    LoweredBorder::sections(Rectangle::new(3, 5, 70, 30), |src, dst| {
        sections.push((src, dst))
    });
    assert_eq!(sections.len(), 9);
    assert!(sections.contains(&(Rectangle::new(10, 0, 10, 10), Rectangle::new(13, 5, 50, 10))));
    assert!(sections.contains(&(
        Rectangle::new(20, 20, 10, 10),
        Rectangle::new(63, 25, 10, 10)
    )));
}

#[test]
fn image_icon_tracking_and_accessibility() {
    use unjw_swing::{
        accessible::{Accessible, AccessibleIcon, Role},
        graphics::{ImageIcon, ImageSource, ImageTracker, LoadedImage},
        panes::Dimension,
    };
    struct Tracking {
        events: Vec<&'static str>,
        fail: bool,
    }
    impl ImageTracker for Tracking {
        type Error = &'static str;
        fn add(&mut self) -> Result<(), Self::Error> {
            self.events.push("add");
            Ok(())
        }
        fn wait(&mut self) -> Result<(), Self::Error> {
            self.events.push("wait");
            if self.fail {
                Err("interrupted")
            } else {
                Ok(())
            }
        }
        fn status(&mut self) -> Result<i32, Self::Error> {
            self.events.push("status");
            Ok(8)
        }
        fn remove(&mut self) -> Result<(), Self::Error> {
            self.events.push("remove");
            Ok(())
        }
        fn size(&mut self) -> Result<Dimension, Self::Error> {
            self.events.push("size");
            Ok(Dimension::new(8, 6))
        }
    }
    let mut host = Tracking {
        events: vec![],
        fail: false,
    };
    let (status, size) = ImageIcon::track(&mut host).unwrap();
    assert_eq!(host.events, ["add", "wait", "status", "remove", "size"]);
    let mut icon = ImageIcon::load(ImageSource::Image(23), None, |_| LoadedImage {
        image: 23,
        size,
        status,
        comment: Some("icon".into()),
    });
    assert_eq!(icon.accessible_context().role, Role::Icon);
    assert_eq!(icon.icon_description(), Some("icon"));
    icon.set_icon_description(Some("renamed".into()));
    assert_eq!(icon.description.as_deref(), Some("renamed"));
    assert_eq!(icon.icon_size(), Dimension::new(8, 6));
    host.fail = true;
    host.events.clear();
    assert_eq!(ImageIcon::track(&mut host), Err("interrupted"));
    assert_eq!(host.events, ["add", "wait", "remove"]);
}

#[test]
fn directory_visibility_checks_interruption_before_hiding() {
    use unjw_swing::filechooser::DirectoryEntries;
    struct View {
        left: i32,
        seen: Vec<i32>,
    }
    impl DirectoryEntries for View {
        type File = i32;
        type Error = ();
        fn interrupted(&mut self) -> Result<bool, ()> {
            self.left -= 1;
            Ok(self.left < 0)
        }
        fn hidden(&mut self, f: &i32) -> Result<bool, ()> {
            self.seen.push(*f);
            Ok(*f == 1)
        }
    }
    let mut view = View {
        left: 3,
        seen: vec![],
    };
    assert_eq!(view.visible_files(0..6, true).unwrap(), [0, 2]);
    assert_eq!(view.seen, [0, 1, 2]);
    view.left = 2;
    assert_eq!(view.visible_files(0..6, false).unwrap(), [0, 1]);
    assert_eq!(view.seen, [0, 1, 2]);
}

#[test]
fn chooser_panels_follow_selection_and_model_replacement() {
    use unjw_swing::plaf::{ComponentUI, basic::BasicColorChooserUI};
    let ui = BasicColorChooserUI::default();
    let mut chooser = JColorChooser::default();
    ui.install_ui(&mut chooser);
    let check = |expected| assert!(ui.panels.borrow().iter().all(|p| p.hex_value == expected));
    chooser.model.set_selected_color(0xff402080);
    check(0x402080);
    chooser.set_selection_model(DefaultColorSelectionModel::new(0xff123456));
    check(0x123456);
    chooser.set_color(0xff804010);
    check(0x804010);
    chooser.set_chooser_panels(vec![ChooserPanel::Model(ColorModel::Hsl)]);
    assert_eq!(ui.panels.borrow().len(), 1);
    assert_eq!(ui.panels.borrow()[0].panel.model, ColorModel::Hsl);
    check(0x804010);
    chooser.add_chooser_panel(ChooserPanel::Model(ColorModel::Cmyk));
    assert_eq!(ui.panels.borrow().len(), 2);
    chooser.remove_chooser_panel(ChooserPanel::Model(ColorModel::Hsl));
    assert_eq!(ui.panels.borrow().len(), 1);
    ui.uninstall_ui(&mut chooser);
    chooser.set_color(0xff00ffff);
    chooser.set_chooser_panels(ColorChooserComponentFactory::default_chooser_panels());
    assert!(ui.panels.borrow().is_empty());
}

#[test]
fn color_panel_names_and_mnemonics() {
    use unjw_swing::Theme;
    let labels: Vec<_> = ColorChooserComponentFactory::default_chooser_panels()
        .into_iter()
        .map(|p| p.label(Theme::Metal, "en").unwrap())
        .collect();
    assert_eq!(
        labels.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
        ["Swatches", "HSV", "HSL", "RGB", "CMYK"]
    );
    assert_eq!(labels[3].mnemonic, 71);
    assert_eq!(labels[3].displayed_mnemonic_index, 1);
    assert_eq!(
        ChooserPanel::Swatches
            .label(Theme::Nimbus, "ja")
            .unwrap()
            .name,
        "サンプル(S)"
    );
    assert!(
        !ColorChooserComponentFactory::preview_panel(Theme::Metal, "ja")
            .sample_text
            .is_empty()
    );
}

#[test]
fn color_diagram_cursor_inverts_pixels_and_clips_at_edges() {
    use unjw_swing::Rectangle;
    let panel = ColorPanel::new(ColorModel::Rgb, 0xff0000ff);
    let mut diagram = DiagramComponent::new(true, Rectangle::new(3, 7, 3, 3));
    let pixels = diagram.render(&panel).to_vec();
    let marked = diagram.render_with_cursor(&panel);
    for i in 0..9 {
        let mask = if (i < 3) ^ (i % 3 == 0) { 0xffffff } else { 0 };
        assert_eq!(marked[i], pixels[i] ^ mask);
    }
    diagram.enabled = false;
    assert_eq!(diagram.render_with_cursor(&panel), pixels);
    diagram.diagram = false;
    diagram.enabled = true;
    let pixels = diagram.render(&panel).to_vec();
    for (i, &pixel) in diagram.render_with_cursor(&panel).iter().enumerate() {
        assert_eq!(pixel, pixels[i] ^ if i >= 6 { 0xffffff } else { 0 });
    }
}

#[test]
fn gray_filter_keeps_opacity_and_uses_java_integer_overflow() {
    let samples = [
        0, 0xff000000, 0xffffffff, 0x40ff0000, 0xff00ff00, 0xff0000ff,
    ];
    assert_eq!(
        GrayFilter::create_disabled_image(&samples),
        [
            0x00808080, 0xff808080, 0xffaaaaaa, 0x408c8c8c, 0xff999999, 0xff848484
        ]
    );
    let filter = GrayFilter {
        brighter: false,
        percent: i32::MIN,
    };
    assert_eq!(filter.filter_rgb(0x40ff0000), 0x40000000);
}

#[test]
fn chooser_values_accept_java_digits_and_utf16_offsets() {
    use unjw_swing::text::formatter::AbstractFormatter;
    let fmt = ValueFormatter {
        length: 6,
        hex: true,
    };
    let parse = |s: &str| fmt.string_to_value(&s.encode_utf16().collect::<Vec<_>>());
    assert_eq!(
        fmt.replace("０１２３４５", 2..4, "ａｆ").as_deref(),
        Some("０１ＡＦ４５")
    );
    assert_eq!(parse("０１ＡＦ٤۵").unwrap(), 0x1af45);
    assert_eq!(parse("-80000000").unwrap(), i32::MIN);
    assert!(parse("80000000").is_err());
    assert!(fmt.replace("00", 0..2, "Ｇ").is_none());
    let decimal = ValueFormatter {
        length: 3,
        hex: false,
    };
    assert!(decimal.replace("", 0..0, "Ａ").is_none());
    assert_eq!(decimal.replace("", 0..0, "१२३").as_deref(), Some("१२३"));
}

#[test]
fn chooser_channel_edits_refresh_other_models() {
    use unjw_swing::plaf::{ComponentUI, basic::BasicColorChooserUI};
    let mut chooser = JColorChooser::new(DefaultColorSelectionModel::new(0x40112233));
    let mut ui = BasicColorChooserUI::default();
    ui.install_ui(&mut chooser);
    assert!(!ui.edit_hex(&mut chooser, "aabbcc"));
    ui.selected = 3;
    assert!(!ui.edit_hex(&mut chooser, "1234567"));
    assert!(!ui.edit_hex(&mut chooser, "xyz"));
    assert!(ui.edit_hex(&mut chooser, "ａｂ１２ef"));
    assert_eq!(chooser.color(), 0x40ab12ef);
    assert!(ui.edit_channel(&mut chooser, 1, 255));
    assert_eq!(chooser.color(), 0x40abffef);
    assert!(ui.panels.borrow().iter().all(|p| p.hex_value == 0xabffef));
    ui.set_transparency_enabled(&mut chooser, false);
    assert!(!ui.edit_channel(&mut chooser, 3, 0));
    chooser.component.set_enabled(false);
    assert!(!ui.edit_channel(&mut chooser, 0, 0));
    assert!(!ui.edit_hex(&mut chooser, "000000"));
}

#[test]
fn component_size_calls_only_the_required_hooks() {
    use unjw_swing::component_size;
    for (explicit, ui, expected, calls) in [
        (true, Ok(Some(12)), Ok(Some(7)), "c"),
        (false, Ok(Some(12)), Ok(Some(12)), "u"),
        (false, Ok(None), Ok(Some(7)), "uc"),
        (false, Err("invalid"), Err("invalid"), "u"),
    ] {
        let mut log = String::new();
        let size = component_size(
            &mut log,
            explicit,
            |log| {
                log.push('u');
                ui
            },
            |log| {
                log.push('c');
                Ok(Some(7))
            },
        );
        assert_eq!(size, expected);
        assert_eq!(log, calls);
    }
}

#[test]
fn visible_rectangle_is_clipped_in_each_ancestor_space() {
    use unjw_swing::Rectangle as R;
    let root = R::new(30, 40, 70, 50);
    let child = R::new(-10, 8, 100, 55);
    let leaf = R::new(2, -3, 23, 44);
    assert_eq!(R::visible_in_hierarchy(&[]), None);
    assert_eq!(R::visible_in_hierarchy(&[root]), Some(R::new(0, 0, 70, 50)));
    assert_eq!(
        R::visible_in_hierarchy(&[leaf, child, root]),
        Some(R::new(8, 3, 15, 41))
    );
    let outside = R::new(110, 50, 23, 44);
    assert_eq!(
        R::visible_in_hierarchy(&[outside, child, root]),
        Some(R::default())
    );
    let component = unjw_swing::controls::JComponent {
        bounds: outside,
        ..Default::default()
    };
    assert_eq!(component.visible_rect(root), R::default());
}

#[test]
fn cloned_action_keeps_registered_support_and_owns_its_values() {
    use unjw_swing::action::{AbstractAction, ActionValue, NAME};
    let mut action = AbstractAction::<usize>::default();
    action.set_enabled(false);
    assert_eq!(action.property_keys(), None);
    action.put_value(NAME, Some(ActionValue::Text("run".into())));
    let log = Rc::new(RefCell::new(vec![]));
    let events = log.clone();
    let listener = action
        .changes
        .add(move |e| events.borrow_mut().push(e.name.clone()));
    let mut copy = action.clone();
    copy.put_value(NAME, None);
    assert_eq!(copy.property_keys(), Some(vec![]));
    assert_eq!(action.value(NAME), Some(ActionValue::Text("run".into())));
    action.changes.remove(&listener);
    copy.set_enabled(true);
    assert!(!action.is_enabled());
    assert_eq!(&*log.borrow(), &[NAME]);
}

#[test]
fn mirrored_swatch_tooltips_do_not_change_selection() {
    use unjw_swing::panes::Dimension;
    let cell = Dimension::new(10, 10);
    let mut swatches = DefaultSwatchChooserPanel::new(cell, cell, 0xff123456, false);
    let main = &mut swatches.main;
    main.colors[30] = 0xffabcdef;
    assert_eq!(main.tool_tip_text(0, 0).as_deref(), Some("171, 205, 239"));
    assert_eq!(main.selected, 0);
    assert_eq!(main.select_at(0, 0), Some(0xffabcdef));
    main.move_selection(1, 0);
    assert_eq!(main.selected, 29);
    assert_eq!(
        swatches.recent.tool_tip_text(1, 1).as_deref(),
        Some("18, 52, 86")
    );
}

#[test]
fn component_paint_releases_graphics_after_an_overridden_stage_fails() {
    use unjw_swing::{
        Rectangle,
        graphics::{ComponentPaint, paint_component_tree},
        panes::Dimension,
    };
    #[derive(Default)]
    struct Paint {
        log: String,
        fail: bool,
        clip: bool,
    }
    impl ComponentPaint for Paint {
        type Surface = u8;
        type Error = ();
        fn component_graphics(&mut self, s: u8) -> Result<u8, ()> {
            self.log.push('g');
            Ok(s)
        }
        fn create(&mut self, s: u8) -> Result<u8, ()> {
            self.log.push('c');
            Ok(s + 1)
        }
        fn has_clip(&mut self, _: u8) -> Result<bool, ()> {
            Ok(self.clip)
        }
        fn set_clip(&mut self, s: u8, r: Rectangle) -> Result<(), ()> {
            assert_eq!(s, 1);
            assert_eq!(r, Rectangle::new(0, 0, 20, 15));
            self.log.push('s');
            Ok(())
        }
        fn paint_component(&mut self, _: u8) -> Result<(), ()> {
            self.log.push('p');
            Ok(())
        }
        fn paint_border(&mut self, _: u8) -> Result<(), ()> {
            self.log.push('b');
            if self.fail { Err(()) } else { Ok(()) }
        }
        fn paint_children(&mut self, _: u8) -> Result<(), ()> {
            self.log.push('k');
            Ok(())
        }
        fn dispose(&mut self, s: u8) -> Result<(), ()> {
            assert_eq!(s, 1);
            self.log.push('d');
            Ok(())
        }
    }
    let mut paint = Paint::default();
    paint_component_tree(&mut paint, 0, Dimension::new(0, 10)).unwrap();
    assert!(paint.log.is_empty());
    let size = Dimension::new(20, 15);
    paint_component_tree(&mut paint, 0, size).unwrap();
    assert_eq!(paint.log, "gcspbkd");
    paint.log.clear();
    paint.clip = true;
    paint.fail = true;
    assert!(paint_component_tree(&mut paint, 0, size).is_err());
    assert_eq!(paint.log, "gcpbd");
}

#[test]
fn property_listeners_keep_registration_order_when_queued() {
    use unjw_swing::event::SwingPropertyChangeSupport;
    let support = SwingPropertyChangeSupport::new(true);
    let log = Rc::new(RefCell::new(Vec::new()));
    for i in 0..3 {
        let log = log.clone();
        support
            .listeners
            .add(move |event| log.borrow_mut().push((i, *event)));
    }
    let mut queued = None;
    support.fire_property_change(1, false, |f| queued = Some(f));
    assert!(log.borrow().is_empty());
    queued.unwrap()();
    support.fire_property_change(2, true, |_| unreachable!());
    assert_eq!(
        *log.borrow(),
        [(0, 1), (1, 1), (2, 1), (0, 2), (1, 2), (2, 2)]
    );
}

#[test]
fn key_strokes_distinguish_typed_and_released_events() {
    assert_eq!(
        KeyStroke::for_event(400, 120, 0, 1),
        KeyStroke::parse("shift typed x")
    );
    assert_eq!(
        KeyStroke::for_event(402, 99, 67, 128),
        KeyStroke::parse("control released C")
    );
    assert_eq!(
        KeyStroke::for_event(401, 99, 67, 128),
        KeyStroke::parse("ctrl C")
    );
    assert_eq!(KeyStroke::for_event(403, 99, 67, 0), None);
    assert_eq!(
        KeyStroke::parse("button3  pressed A").unwrap().modifiers,
        4096
    );
    for invalid in [
        "typed pressed A",
        "RETURN",
        "released ctrl X",
        "ctrl c",
        "F00",
        "F01",
        "F25",
        "typed 😀",
    ] {
        assert_eq!(KeyStroke::parse(invalid), None);
    }
}

#[test]
fn keyboard_delivery_keeps_null_for_registered_listeners() {
    use unjw_swing::bindings::{ActionDelivery, notify_action};
    #[derive(Default)]
    struct Delivery {
        accepted: bool,
        wrapped: bool,
        calls: Vec<Option<char>>,
        updates: usize,
    }
    impl ActionDelivery for Delivery {
        type Error = ();
        type Command = char;
        fn accepts_sender(&mut self) -> Result<bool, ()> {
            Ok(self.accepted)
        }
        fn command(&mut self) -> Result<Option<char>, ()> {
            Ok(None)
        }
        fn is_standin(&self) -> bool {
            self.wrapped
        }
        fn character_command(&mut self) -> Result<Option<char>, ()> {
            Ok(Some('a'))
        }
        fn perform(&mut self, c: Option<char>) -> Result<(), ()> {
            self.calls.push(c);
            Ok(())
        }
        fn update_toggle_source(&mut self) -> Result<(), ()> {
            self.updates += 1;
            assert_eq!(self.calls.len(), self.updates);
            Ok(())
        }
    }
    let mut d = Delivery::default();
    assert!(!notify_action(&mut d).unwrap());
    d.accepted = true;
    assert!(notify_action(&mut d).unwrap());
    d.wrapped = true;
    assert!(notify_action(&mut d).unwrap());
    assert_eq!(d.calls, [Some('a'), None]);
    assert_eq!(d.updates, 2);
}

#[test]
fn keyboard_ui_maps_preserve_application_parents() {
    let mut local = ActionMap::<String, i32>::default();
    let user = Rc::new(RefCell::new(ActionMap::default()));
    let plain = Rc::new(RefCell::new(ActionMap::default()));
    let resource = Rc::new(RefCell::new(ActionMap::ui_resource()));
    local.set_parent(Some(user.clone()));
    local.replace_ui_parent(Some(plain.clone()));
    assert!(Rc::ptr_eq(&local.ui_parent().unwrap(), &plain));
    assert!(Rc::ptr_eq(&local.parent().unwrap(), &user));
    user.borrow_mut().set_parent(Some(plain.clone()));
    assert!(local.ui_parent().is_none());
    plain.borrow_mut().set_parent(Some(resource.clone()));
    assert!(Rc::ptr_eq(&local.ui_parent().unwrap(), &resource));
    local.replace_ui_parent(None);
    assert!(plain.borrow().parent().is_none());
    assert!(Rc::ptr_eq(&user.borrow().parent().unwrap(), &plain));
}

#[test]
fn keyboard_route_follows_the_parent_after_each_callback() {
    use Condition::*;
    use unjw_swing::bindings::{Condition, KeyRoute, route_key};
    #[derive(Default)]
    struct Route {
        path: Vec<(usize, Condition)>,
        parent: usize,
    }
    impl KeyRoute for Route {
        type Node = usize;
        type Error = ();
        fn is_swing(&mut self, node: usize) -> Result<bool, ()> {
            Ok(node != 0)
        }
        fn parent(&mut self, node: usize) -> Result<Option<usize>, ()> {
            Ok(match node {
                0 => Some(1),
                1 => Some(self.parent),
                _ => None,
            })
        }
        fn dispatch(&mut self, node: usize, condition: Condition) -> Result<bool, ()> {
            self.path.push((node, condition));
            if node == 1 && condition == AncestorOfFocusedComponent {
                self.parent = 3;
            }
            Ok(node == 3)
        }
    }
    let mut route = Route {
        parent: 2,
        ..Default::default()
    };
    assert!(route_key(&mut route, Some(0)).unwrap());
    assert_eq!(
        route.path,
        [
            (1, Focused),
            (1, AncestorOfFocusedComponent),
            (3, AncestorOfFocusedComponent)
        ]
    );
}

#[test]
fn ancestor_notifier_resubscribes_only_above_the_hidden_node() {
    use unjw_swing::event::AncestorKind;
    use unjw_swing::managers::{AncestorChange::*, AncestorHost, AncestorNotifier};
    struct Tree(Vec<(u8, bool)>);
    impl AncestorHost for Tree {
        type Node = u8;
        type Error = ();
        fn same(&mut self, a: u8, b: u8) -> Result<bool, ()> {
            Ok(a == b)
        }
        fn parent(&mut self, c: u8) -> Result<Option<u8>, ()> {
            Ok((c < 3).then_some(c + 1))
        }
        fn visible(&mut self, _: u8) -> Result<bool, ()> {
            Ok(true)
        }
        fn window(&mut self, c: u8) -> Result<bool, ()> {
            Ok(c == 3)
        }
        fn listen(&mut self, c: u8, on: bool) -> Result<(), ()> {
            self.0.push((c, on));
            Ok(())
        }
    }
    let mut tree = Tree(vec![]);
    let (stop, event) = AncestorNotifier::observe(&mut tree, Install, 1, None, None).unwrap();
    assert_eq!((stop, event), (None, None));
    assert_eq!(tree.0, [(1, true), (2, true), (3, true)]);
    tree.0.clear();
    let (stop, event) = AncestorNotifier::observe(&mut tree, Hide, 2, Some(3), stop).unwrap();
    assert_eq!((stop, event), (Some(2), Some(AncestorKind::Removed)));
    assert_eq!(tree.0, [(3, false)]);
    let (stop, event) = AncestorNotifier::observe(&mut tree, Show, 1, Some(2), stop).unwrap();
    assert_eq!((stop, event), (Some(2), None));
    let (stop, event) = AncestorNotifier::observe(&mut tree, Show, 2, Some(3), stop).unwrap();
    assert_eq!((stop, event), (None, Some(AncestorKind::Added)));
    assert_eq!(tree.0, [(3, false), (3, true)]);
}

#[test]
fn renderer_disposes_the_child_graphics_on_paint_failure() {
    use unjw_swing::{
        Rectangle,
        cells::{CellRendererPane, RendererHost},
    };
    struct Paint(Vec<&'static str>);
    impl RendererHost for Paint {
        type Graphics = u8;
        type Error = &'static str;
        fn attach(&mut self) -> Result<(), Self::Error> {
            self.0.push("attach");
            Ok(())
        }
        fn set_bounds(&mut self, _: Rectangle) -> Result<(), Self::Error> {
            self.0.push("bounds");
            Ok(())
        }
        fn validate(&mut self) -> Result<(), Self::Error> {
            self.0.push("validate");
            Ok(())
        }
        fn buffered(&mut self) -> Result<bool, Self::Error> {
            Ok(true)
        }
        fn set_buffered(&mut self, on: bool) -> Result<(), Self::Error> {
            self.0.push(if on { "on" } else { "off" });
            Ok(())
        }
        fn create(&mut self, _: Rectangle) -> Result<u8, Self::Error> {
            Ok(7)
        }
        fn paint(&mut self, g: u8) -> Result<(), Self::Error> {
            assert_eq!(g, 7);
            Err("paint")
        }
        fn dispose(&mut self, g: u8) -> Result<(), Self::Error> {
            assert_eq!(g, 7);
            self.0.push("dispose");
            Ok(())
        }
    }
    let mut paint = Paint(vec![]);
    assert_eq!(
        CellRendererPane::render(&mut paint, Rectangle::new(1, 2, 3, 4), true),
        Err("paint")
    );
    assert_eq!(paint.0, ["attach", "bounds", "validate", "off", "dispose"]);
}

#[test]
fn button_margin_tracks_ui_value_across_application_overrides() {
    use unjw_swing::controls::change_button_margin;
    #[derive(Default)]
    struct Button {
        margin: Option<i32>,
        default: Option<i32>,
        notifications: Vec<(Option<i32>, Option<i32>)>,
        paints: usize,
    }
    let mut b = Button::default();
    for (value, ui) in [
        (Some(14), true),
        (Some(4), false),
        (Some(4), false),
        (None, false),
        (Some(6), true),
        (None, false),
    ] {
        let old = b.margin;
        let default = b.default;
        change_button_margin(
            &mut b,
            old,
            old.is_some() && old == default,
            value,
            ui,
            default,
            |b, cached, margin| {
                b.default = cached;
                b.margin = margin;
                Ok::<_, ()>(())
            },
            |b, old, next| {
                assert_eq!(b.margin, next);
                b.notifications.push((old, next));
                Ok(())
            },
            |_, a, b| Ok(Some(a) == b),
            |b| {
                b.paints += 1;
                Ok(())
            },
        )
        .unwrap();
    }
    assert_eq!(b.paints, 4);
    assert_eq!(b.notifications[3], (Some(4), Some(14)));
    assert_eq!(b.default, Some(6));
    assert_eq!(b.margin, b.default);
}

#[test]
fn label_placement_validates_before_assignment() {
    use unjw_swing::controls::LabelPlacementProperty::*;
    let update = |property: unjw_swing::controls::LabelPlacementProperty, new| {
        let mut calls = vec![];
        let result = property.update(
            &mut calls,
            0,
            new,
            |c, v| {
                c.push("check");
                if v < 0 { Err(()) } else { Ok(v) }
            },
            |c, _| {
                c.push("assign");
                Ok(())
            },
            |c, _, _| {
                c.push("notify");
                Ok(())
            },
            |c| {
                c.push("validate");
                Ok(())
            },
            |c| {
                c.push("paint");
                Ok(())
            },
        );
        (result, calls)
    };
    assert_eq!(update(Alignment, -1), (Err(()), vec!["check"]));
    assert_eq!(update(VerticalText, 0), (Ok(()), vec![]));
    assert_eq!(
        update(HorizontalText, 0).1,
        ["check", "assign", "notify", "validate", "paint"]
    );
    assert_eq!(update(Gap, -1).1, ["assign", "notify", "validate", "paint"]);
}

#[test]
fn button_action_selection_only_updates_existing_changed_values() {
    use unjw_swing::bindings::sync_action_selection;
    for (old, expected) in [(None, None), (Some(true), None), (Some(false), Some(true))] {
        let mut update = None;
        sync_action_selection(
            &mut update,
            |_| Ok::<_, ()>(old),
            |_| Ok(true),
            |_, value| Ok(value),
            |target, value| {
                *target = Some(value);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(update, expected);
    }
}

#[test]
fn button_action_properties_apply_in_order_and_keep_large_icon() {
    use unjw_swing::bindings::ButtonActionProperties;
    #[derive(Default)]
    struct Button {
        hidden: bool,
        calls: Vec<(String, Option<i32>)>,
    }
    impl ButtonActionProperties for Button {
        type Object = i32;
        type Error = ();
        fn get(&mut self, key: &str) -> Result<Option<i32>, ()> {
            Ok(match key {
                NAME => Some(1),
                SMALL_ICON => Some(2),
                LARGE_ICON_KEY => Some(3),
                SELECTED_KEY => Some(1),
                DISPLAYED_MNEMONIC_INDEX_KEY => Some(9),
                _ => None,
            })
        }
        fn integer(&mut self, n: i32) -> Result<i32, ()> {
            Ok(n)
        }
        fn boolean(&mut self, n: i32) -> Result<bool, ()> {
            Ok(n != 0)
        }
        fn hidden(&mut self) -> Result<bool, ()> {
            Ok(self.hidden)
        }
        fn enabled(&mut self) -> Result<bool, ()> {
            Ok(true)
        }
        fn text_length(&mut self) -> Result<i32, ()> {
            Ok(4)
        }
        fn set_number(&mut self, key: &str, n: i32) -> Result<(), ()> {
            self.set_object(key, Some(n))
        }
        fn set_object(&mut self, key: &str, n: Option<i32>) -> Result<(), ()> {
            self.calls.push((key.into(), n));
            Ok(())
        }
    }
    let mut b = Button::default();
    b.configure(None, true, true).unwrap();
    let values: Vec<_> = b.calls.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    assert_eq!(
        values,
        [
            (MNEMONIC_KEY, Some(0)),
            (NAME, Some(1)),
            (SHORT_DESCRIPTION, None),
            (SMALL_ICON, Some(3)),
            (ACTION_COMMAND_KEY, None),
            ("enabled", Some(1)),
            (SELECTED_KEY, Some(1)),
            (DISPLAYED_MNEMONIC_INDEX_KEY, Some(-1))
        ]
    );
    b.calls.clear();
    b.hidden = true;
    b.configure(Some(NAME), true, true).unwrap();
    b.configure(Some(SMALL_ICON), true, true).unwrap();
    b.configure(Some(SELECTED_KEY), false, true).unwrap();
    assert!(b.calls.is_empty());
    b.text_from_action(false).unwrap();
    assert_eq!(b.calls, [(NAME.to_string(), None)]);
}

#[test]
fn hidden_box_child_skips_size_queries_but_overlay_measures_it() {
    use unjw_swing::{layout_child, panes::Dimension};
    for overlay in [false, true] {
        let mut reads = Vec::new();
        let child = layout_child(
            &mut reads,
            0,
            overlay,
            |_, _| Ok::<_, ()>(false),
            |r, _, i| {
                r.push(i);
                Ok(Dimension::new(10 + i as i32, 20))
            },
            |_, _, vertical| Ok(if vertical { 0.25 } else { 0.75 }),
        )
        .unwrap();
        assert_eq!(child.x.preferred, if overlay { 11 } else { 0 });
        assert_eq!(child.y.alignment, 0.25);
        assert_eq!(reads, if overlay { vec![0, 1, 2] } else { vec![] });
    }
}

#[test]
fn observed_button_image_uses_normal_fallback_when_pressed_icon_missing() {
    use unjw_swing::controls::ButtonIcon;
    let mut requested = Vec::new();
    let icon = ButtonIcon::observed(
        &mut requested,
        |_| Ok::<_, ()>(true),
        |_| panic!("selection query"),
        |_| Ok(true),
        |_| Ok(true),
        |_| panic!("rollover query"),
        |v, kind| {
            v.push(kind);
            Ok((kind == ButtonIcon::Normal).then_some(42))
        },
    )
    .unwrap();
    assert_eq!(icon, Some(42));
    assert!(requested == [ButtonIcon::Pressed, ButtonIcon::Normal]);
}

#[test]
fn layered_child_position_excludes_the_moved_child() {
    use unjw_swing::panes::LayeredChildren;
    struct Pane(Vec<i32>);
    impl LayeredChildren for Pane {
        type Node = usize;
        type Error = ();
        fn count(&mut self) -> Result<i32, ()> {
            Ok(self.0.len() as i32)
        }
        fn child(&mut self, i: i32) -> Result<usize, ()> {
            Ok(i as usize)
        }
        fn layer(&mut self, v: usize) -> Result<i32, ()> {
            Ok(self.0[v])
        }
        fn explicit_layer(&mut self, v: usize) -> Result<Option<i32>, ()> {
            Ok(Some(self.0[v]))
        }
        fn same(&mut self, a: usize, b: usize) -> Result<bool, ()> {
            Ok(a == b)
        }
    }
    let mut p = Pane(vec![300, 200, 200, 200, 0]);
    assert_eq!(p.insert_index(Some(1), 200, -1), Ok(3));
    assert_eq!(p.insert_index(Some(3), 200, 0), Ok(1));
    assert_eq!(p.insert_index(None, 200, 100), Ok(4));
    assert_eq!(p.members(200), Ok(vec![1, 2, 3]));
    assert_eq!(p.position(3), Ok(2));
    assert_eq!(p.position(6), Ok(-1));
    assert_eq!(p.optimized(), Ok(false));
    assert_eq!(Pane(vec![-30000]).optimized(), Ok(true));
}

#[test]
fn root_layout_accounts_for_menu_and_asymmetric_border() {
    use unjw_swing::{Rectangle, desktop::RootLayout, panes::Dimension};
    let insets = Insets {
        top: 1,
        left: 2,
        bottom: 3,
        right: 4,
    };
    let size = Dimension::new(100, 80);
    let layout = RootLayout::arrange(size, insets, 12);
    assert_eq!(layout.glass, Rectangle::new(2, 1, 94, 76));
    assert_eq!(layout.layered, layout.glass);
    assert_eq!(layout.content, Rectangle::new(0, 12, 94, 64));
    assert_eq!(
        RootLayout::content_size(Dimension::new(80, 40), Dimension::new(50, 12), insets),
        Dimension::new(86, 56)
    );
}

#[test]
fn spring_constraints_history_and_baseline() {
    use unjw_swing::spring::{Edge::*, History, height_from_baseline};
    let mut h = History::default();
    assert!(!h.push(West, true));
    assert!(!h.push(Width, true));
    assert!(!h.push(North, true));
    assert!(h.push(East, true));
    assert_eq!(h.edges(West), &[Some(Width), Some(East)]);
    assert!(h.push(Width, true));
    assert_eq!(h.edges(West), &[Some(East), Some(Width)]);
    assert!(h.push(East, false));
    assert_eq!(h.edges(West), &[Some(Width), None]);
    assert_eq!(h.edges(North), &[Some(North), None]);
    assert_eq!(height_from_baseline(17, 14, 20, 1), 23);
    assert_eq!(height_from_baseline(17, 14, 20, 2), 29);
    assert_eq!(height_from_baseline(17, 14, 20, 0), UNSET);
}

#[test]
fn viewport_clips_before_filling_and_preserves_unvalidated_moves() {
    use unjw_swing::panes::{Dimension as D, JViewport, Point, ViewportLayout};
    let extent = D::new(80, 60);
    let child = D::new(30, 40);
    let start = Point { x: 10, y: 20 };
    assert_eq!(
        ViewportLayout::geometry(start, extent, extent, child, None, true),
        (Point::default(), extent)
    );
    assert_eq!(
        ViewportLayout::geometry(start, extent, extent, child, Some((false, true)), false),
        (Point { x: -50, y: 0 }, D::new(30, 60))
    );
    let target = unjw_swing::Rectangle::new(90, -30, 20, 20);
    assert_eq!(
        JViewport::visible_position(start, extent, extent, child, target, false, true),
        Point { x: 40, y: -10 }
    );
    assert_eq!(
        JViewport::visible_position(start, extent, extent, child, target, true, true),
        Point::default()
    );
}

#[test]
fn scrolling_headers_and_interdependent_bars() {
    use unjw_swing::panes::{
        Dimension as D, ScrollBarPolicy, ScrollPaneConstants as K,
        scroll::{Measures, Part},
    };
    use unjw_swing::{Rectangle as R, border::Insets};
    let mut m = Measures {
        row: Some(D::new(10, 20)),
        column: Some(D::new(30, 5)),
        view: D::new(85, 105),
        viewport: D::new(90, 95),
        vertical: Some(D::new(8, 40)),
        horizontal: Some(D::new(50, 7)),
        ..Default::default()
    };
    assert_eq!(m.size(Insets::uniform(0), false), D::new(108, 100));
    assert_eq!(m.size(Insets::uniform(0), true), D::new(108, 107));
    let outer = R::new(2, 3, 100, 100);
    let layout = m.place(outer, false);
    assert_eq!(layout.viewport, R::new(10, 8, 82, 88));
    assert_eq!(layout.upper_left, R::new(2, 3, 8, 5));
    assert_eq!(layout.lower_right, R::new(92, 96, 10, 7));
    assert_eq!(
        Part::resolve(K::LOWER_LEADING_CORNER, Some(false)),
        Some(Part::LowerRight)
    );
    assert_eq!(Part::resolve(K::UPPER_TRAILING_CORNER, None), None);
    m.vertical_policy = ScrollBarPolicy::Never;
    let layout = m.place(outer, true);
    assert_eq!(layout.viewport, R::new(12, 8, 90, 95));
    assert!(layout.horizontal.is_none());
}

#[test]
fn scroll_sync_preserves_positions_before_and_after_layout() {
    use unjw_swing::panes::scroll::ScrollSync;
    let mut sync = ScrollSync::default();
    assert_eq!(sync.horizontal_position(false, 15, 120, 0, 120), 105);
    assert!(sync.value_set);
    assert_eq!(sync.horizontal_value(false, 15, 120, 35, 105), (15, 105));
    assert!(!sync.value_set);
    assert_eq!(sync.horizontal_value(false, 15, 120, 25, 50), (35, 50));
    assert_eq!(sync.horizontal_value(false, 0, 20, 30, 0), (0, -10));
    assert_eq!(sync.horizontal_position(true, 22, 120, 40, 0), 22);
    assert_eq!(ScrollSync::vertical_value(-5, 6, 25), 0);
    assert_eq!(ScrollSync::vertical_value(23, 6, 25), 19);
}

#[test]
fn tab_tooltips_suppress_pane_fallback_and_register_once() {
    use unjw_swing::{
        Rectangle,
        choice::{JTabbedPane, Page, tabs::layout::TabBounds},
        controls::ComponentRequest,
    };
    let mut pane = JTabbedPane::<()>::default();
    pane.component.set_tool_tip_text(Some("pane".into()));
    let registered = std::rc::Rc::new(std::cell::Cell::new(0));
    let count = registered.clone();
    pane.component.requests.add(move |event| {
        if matches!(event, ComponentRequest::RegisterToolTip(true)) {
            count.set(count.get() + 1);
        }
    });
    let mut first = Page::new("a".into(), None);
    first.tip = Some("first".into());
    pane.add_tab(first);
    pane.add_tab(Page::new("b".into(), None));
    let layout = TabBounds {
        tabs: vec![Rectangle::new(0, 0, 3, 4), Rectangle::new(3, 0, 3, 4)],
        ..Default::default()
    };
    assert_eq!(pane.tool_tip_text(Some(&layout), 2, 2), Some("first"));
    assert_eq!(pane.tool_tip_text(Some(&layout), 3, 2), None);
    assert_eq!(pane.tool_tip_text(Some(&layout), 6, 2), Some("pane"));
    assert_eq!(pane.tool_tip_text(None, 0, 0), Some("pane"));
    pane.set_tool_tip_text_at(1, Some("second".into()));
    pane.remove_tab_at(0);
    assert_eq!(pane.tool_tip_text(Some(&layout), 0, 2), Some("second"));
    assert_eq!(registered.get(), 1);
}

#[test]
fn toolbar_orientation_and_actions() {
    use unjw_swing::{
        controls::{Alignment, JToolBar, Orientation::*},
        panes::Dimension,
    };
    let mut bar = JToolBar::new(Some("tools".into()), Horizontal);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let events = changes.clone();
    bar.component
        .changes
        .add(move |change| events.borrow_mut().push(change.name.clone()));
    bar.add_separator(3, Some(Dimension::new(4, 9)));
    bar.set_orientation(Vertical);
    bar.set_orientation(Vertical);
    assert_eq!(bar.separators[&3], (Horizontal, Some(Dimension::new(9, 4))));
    bar.set_border_painted(false);
    bar.set_floatable(false);
    bar.set_rollover(true);
    assert!(bar.is_rollover());
    assert_eq!(
        &*changes.borrow(),
        &[
            "orientation",
            "borderPainted",
            "floatable",
            "JToolBar.isRollover"
        ]
    );
    let a = Rc::new(RefCell::new(AbstractAction::new(
        Some("run".into()),
        Some(42),
    )));
    let b = bar.add_action(7, &a, |_| {});
    assert!(!b.default_capable);
    assert!(b.button.borrow().hide_action_text);
    assert_eq!(
        b.button.borrow().label.vertical_text_position,
        Alignment::Bottom
    );
    assert_eq!(
        b.button.borrow().label.horizontal_text_position,
        Alignment::Center
    );
    let detached = b.button.clone();
    a.borrow_mut().set_enabled(false);
    assert!(detached.borrow().label.component.disabled);
    bar.remove(7);
    a.borrow_mut().set_enabled(true);
    assert!(detached.borrow().label.component.disabled);
    assert_eq!(bar.component_at_index(1), None);
}

#[test]
fn default_editor_component_actions_finish_editing() {
    use unjw_swing::{
        cells::*,
        choice::JComboBox,
        controls::{Editing, JCheckBox},
    };
    let mut editors = [
        DefaultCellEditor::new(EditorComponent::Text(Default::default())),
        DefaultCellEditor::new(EditorComponent::Check(JCheckBox::new(None, false))),
        DefaultCellEditor::new(EditorComponent::Combo(JComboBox::new(vec![
            Rc::new(7),
            Rc::new(9),
        ]))),
    ];
    for editor in &mut editors {
        let log = Rc::new(RefCell::new(Vec::new()));
        let events = log.clone();
        editor
            .base
            .listeners
            .add(move |e| events.borrow_mut().push(*e));
        match &mut editor.editor {
            EditorComponent::Text(t) => t.post_action_event(),
            EditorComponent::Check(c) => {
                assert!(!c.button.label.component.is_request_focus_enabled());
                c.button.do_click(42, 0);
            }
            EditorComponent::Combo(c) => {
                assert!(c.set_selected_index(Some(1)));
            }
        }
        editor.cancel_cell_editing();
        assert_eq!(*log.borrow(), [Editing::Stopped, Editing::Canceled]);
    }
}

#[test]
fn tree_example_has_independent_categories_and_expanded_root() {
    let tree = unjw_swing::tree_view::JTree::<String>::default();
    let root = &tree.model.root;
    assert_eq!(root.user_object().as_str(), "JTree");
    assert_eq!(tree.row_count(), 4);
    assert_eq!(root.child_count(), 3);
    for (i, (category, last)) in [
        ("colors", "yellow"),
        ("sports", "hockey"),
        ("food", "bananas"),
    ]
    .into_iter()
    .enumerate()
    {
        let branch = root.child(i).unwrap();
        assert_eq!(branch.user_object().as_str(), category);
        assert_eq!(branch.child_count(), 4);
        assert_eq!(branch.child(3).unwrap().user_object().as_str(), last);
    }
}
#[test]
fn table_rebuild_removes_first_and_propagates_insertion_failure() {
    let columns = std::cell::RefCell::new(vec![3, 1]);
    let result = unjw_swing::table_view::rebuild_columns(
        || {
            let mut columns = columns.borrow_mut();
            if columns.is_empty() {
                return Ok(false);
            }
            columns.remove(0);
            Ok(true)
        },
        || Ok(4),
        |index| {
            if index == 2 {
                return Err(index);
            }
            columns.borrow_mut().push(index);
            Ok(())
        },
    );
    assert_eq!(result, Err(2));
    assert_eq!(*columns.borrow(), [0, 1]);
}
