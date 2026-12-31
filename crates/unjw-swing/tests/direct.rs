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
