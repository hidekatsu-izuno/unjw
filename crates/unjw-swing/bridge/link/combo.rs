//! Bridge the component to guest models, UI delegates and event listeners.
use super::*;
use unjw_swing::api::{
    combo::*,
    component::{COMPONENT, POPUP_MENU},
    jlist, laf,
    list::COMBO,
    scroll,
    text::INPUT,
};
const EMPTY: BlockType = BlockType::Empty;
const STR: &str = "java/lang/String";
const READ_TEXT: &str = "()Ljava/lang/String;";
const WRITE_TEXT: &str = "(Ljava/lang/String;)V";
const CHANGE: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const LISTEN: &str = "(Ljavax/swing/event/ListDataListener;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    let next = l.signature(d)?.params.len() as u32 + 1;
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!(
                    $t,
                    EDITOR
                        | MODEL
                        | MUTABLE
                        | MANAGER
                        | POPUP_API
                        | "java/awt/event/ActionListener"
                ),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $k, $d)?),
            ])
        };
    }
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("combo dependency")?;
 c.extend([l.new_object(ty),LocalTee($n),$($v,)*Call(ctor)]);
 }};}
    macro_rules! parent {
        ($t:expr) => {{
            let id = l.classes.load($t)?;
            let ctor = l
                .construct(class, &method($t, "<init>", "()V"), id, class)?
                .context("combo base")?;
            c.extend([LocalGet(0), Call(ctor)]);
        }};
    }
    if owner == ANCESTOR_HANDLER {
        if key == "<init>" {
            put!("comboBox", BOX_TYPE, LocalGet(1));
        } else {
            if key == "ancestorMoved" {
                c.extend([
                    LocalGet(1),
                    call!("javax/swing/event/AncestorEvent", "getSource", GET),
                ]);
                get!("comboBox", BOX_TYPE);
                c.extend([RefEq, If(EMPTY), Return, End]);
            }
            get!("comboBox", BOX_TYPE);
            c.push(call!(BOX, "hidePopup", "()V"));
        }
    } else if owner == HANDLER {
        if key == "<init>" {
            put!("popup", POPUP_OWNER, LocalGet(1));
        } else {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("popup", POPUP_OWNER);
            c.push(LocalSet(2));
            let popup = l.classes.load(POPUP)?;
            for (name, ty, n) in [("comboBox", BOX_TYPE, 3), ("list", jlist::LTYPE, 4)] {
                field(popup, slot(l, class, m, POPUP, name, ty)?, 2, &mut c);
                c.push(LocalSet(n));
            }
            let mouse = "java/awt/event/MouseEvent";
            match key {
                "itemStateChanged" => {
                    c.extend([
                        LocalGet(1),
                        call!("java/awt/event/ItemEvent", "getStateChange", "()I"),
                        I32Const(1),
                        I32Eq,
                        If(EMPTY),
                        LocalGet(4),
                        LocalGet(3),
                        call!(BOX, "getSelectedIndex", "()I"),
                        call!(jlist::WIDGET, "setSelectedIndex", "(I)V"),
                        Else,
                        LocalGet(4),
                        call!(jlist::WIDGET, "clearSelection", "()V"),
                        End,
                    ]);
                }
                "propertyChange" => {
                    let event = "java/beans/PropertyChangeEvent";
                    c.extend([
                        LocalGet(1),
                        call!(event, "getPropertyName", READ_TEXT),
                        LocalSet(5),
                    ]);
                    for name in [
                        "model",
                        "renderer",
                        "lightWeightPopupEnabled",
                        "componentOrientation",
                    ] {
                        c.extend([
                            lit!(name),
                            LocalGet(5),
                            call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                            If(EMPTY),
                        ]);
                        match name {
                            "model" => c.extend([
                                LocalGet(4),
                                LocalGet(3),
                                call!(BOX, "getModel", "()Ljavax/swing/ComboBoxModel;"),
                                call!(jlist::WIDGET, "setModel", "(Ljavax/swing/ListModel;)V"),
                            ]),
                            "renderer" => c.extend([
                                LocalGet(4),
                                LocalGet(3),
                                call!(BOX, "getRenderer", "()Ljavax/swing/ListCellRenderer;"),
                                call!(
                                    jlist::WIDGET,
                                    "setCellRenderer",
                                    "(Ljavax/swing/ListCellRenderer;)V"
                                ),
                            ]),
                            "componentOrientation" => {
                                for n in [4, 2, 0] {
                                    if n == 0 {
                                        field(
                                            popup,
                                            slot(
                                                l,
                                                class,
                                                m,
                                                POPUP,
                                                "scroller",
                                                scroll::PANE_TYPE,
                                            )?,
                                            2,
                                            &mut c,
                                        );
                                    } else {
                                        c.push(LocalGet(n));
                                    }
                                    c.extend([
                                        LocalGet(1),
                                        call!(event, "getNewValue", GET),
                                        call!(
                                            COMPONENT,
                                            "setComponentOrientation",
                                            "(Ljava/awt/ComponentOrientation;)V"
                                        ),
                                    ]);
                                }
                            }
                            _ => c.extend([
                                LocalGet(2),
                                LocalGet(3),
                                call!(BOX, "isLightWeightPopupEnabled", "()Z"),
                                call!(POPUP_MENU, "setLightWeightPopupEnabled", "(Z)V"),
                            ]),
                        }
                        if matches!(name, "model" | "renderer") {
                            c.extend([
                                LocalGet(2),
                                call!(POPUP_MENU, "isVisible", "()Z"),
                                If(EMPTY),
                                LocalGet(2),
                                call!(POPUP, "hide", "()V"),
                                End,
                            ]);
                        }
                        c.extend([Return, End]);
                    }
                }
                "mousePressed" => {
                    c.extend([
                        LocalGet(1),
                        call!(mouse, "getSource", GET),
                        LocalGet(4),
                        RefEq,
                        If(EMPTY),
                        Return,
                        End,
                        LocalGet(1),
                        Call(l.call(
                            class,
                            &method(
                                "javax/swing/SwingUtilities",
                                "isLeftMouseButton",
                                "(Ljava/awt/event/MouseEvent;)Z",
                            ),
                            false,
                        )?),
                        LocalGet(3),
                        call!(BOX, "isEnabled", "()Z"),
                        I32And,
                        LocalGet(3),
                        call!(BOX, "isShowing", "()Z"),
                        I32And,
                        If(EMPTY),
                        LocalGet(3),
                        LocalGet(3),
                        call!(BOX, "isPopupVisible", "()Z"),
                        I32Eqz,
                        call!(BOX, "setPopupVisible", "(Z)V"),
                        End,
                    ]);
                }
                "mouseReleased" => {
                    c.extend([
                        LocalGet(1),
                        call!(mouse, "getSource", GET),
                        LocalGet(4),
                        RefEq,
                        If(EMPTY),
                        LocalGet(3),
                        LocalGet(4),
                        LocalGet(4),
                        call!(jlist::WIDGET, "getModel", jlist::READ_MODEL),
                        Call(
                            l.virtual_call(
                                class,
                                &method(jlist::MODEL_API, "getSize", "()I"),
                                true,
                            )?
                            .0,
                        ),
                        I32Const(0),
                        I32GtS,
                        RefFunc(vf!(jlist::WIDGET, "getSelectedIndex", "()I")),
                        RefFunc(vf!(jlist::WIDGET, "getSelectedValue", GET)),
                        RefFunc(vf!(BOX, "setPopupVisible", "(Z)V")),
                        RefFunc(vf!(BOX, "getItemCount", "()I")),
                        RefFunc(vf!(BOX, "getItemAt", AT)),
                        RefFunc(l.call(
                            class,
                            &method(
                                "java/util/Objects",
                                "equals",
                                "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                            ),
                            false,
                        )?),
                        RefFunc(vf!(BOX, "getSelectedIndex", "()I")),
                        RefFunc(vf!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;")),
                        RefFunc(vf!(EDITOR, "setItem", PUT)),
                        RefFunc(vf!(BOX, "setSelectedIndex", "(I)V")),
                        Call(l.import(Import::SwingComboFinish)),
                        LocalGet(3),
                        call!(BOX, "isEditable", "()Z"),
                        If(EMPTY),
                        LocalGet(3),
                        call!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                        LocalTee(5),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(3),
                        LocalGet(5),
                        LocalGet(3),
                        call!(BOX, "getSelectedItem", GET),
                        call!(
                            BOX,
                            "configureEditor",
                            "(Ljavax/swing/ComboBoxEditor;Ljava/lang/Object;)V"
                        ),
                        End,
                        End,
                        End,
                    ]);
                }
                "mouseMoved" | "mouseDragged" => {
                    c.extend([
                        LocalGet(1),
                        call!(mouse, "getSource", GET),
                        LocalGet(4),
                        RefEq,
                        If(EMPTY),
                        LocalGet(4),
                        LocalGet(4),
                        LocalGet(1),
                        call!(mouse, "getPoint", "()Ljava/awt/Point;"),
                        call!(jlist::WIDGET, "locationToIndex", "(Ljava/awt/Point;)I"),
                        call!(jlist::WIDGET, "setSelectedIndex", "(I)V"),
                        End,
                    ]);
                }
                "mouseClicked" | "mouseEntered" | "mouseExited" => {}
                _ => bail!("unsupported popup listener {m:?}"),
            }
        }
    } else if owner == POPUP {
        macro_rules! combo {
            () => {
                get!("comboBox", BOX_TYPE)
            };
        }
        macro_rules! list {
            () => {
                get!("list", jlist::LTYPE)
            };
        }
        macro_rules! scroll {
            () => {
                get!("scroller", scroll::PANE_TYPE)
            };
        }
        match key {
            "<init>" => {
                parent!(POPUP_MENU);
                locals.push(PAYLOAD);
                init!(HANDLER, HANDLER_CTOR, 2, LocalGet(0));
                put!("handler", HANDLER_TYPE, LocalGet(2));
                put!("comboBox", BOX_TYPE, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    lit!("ComboPopup.popup"),
                    call!(COMPONENT, "setName", WRITE_TEXT),
                    LocalGet(0),
                    LocalGet(1),
                    call!(BOX, "isLightWeightPopupEnabled", "()Z"),
                    call!(POPUP_MENU, "setLightWeightPopupEnabled", "(Z)V"),
                ]);
                for (k, field, ty, name) in [
                    ("List", "list", jlist::LTYPE, "ComboBox.list"),
                    (
                        "Scroller",
                        "scroller",
                        scroll::PANE_TYPE,
                        "ComboBox.scrollPane",
                    ),
                ] {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(0),
                        call!(POPUP, &format!("create{k}"), &format!("(){ty}")),
                        store(class, slot(l, class, m, owner, field, ty)?),
                    ]);
                    get!(field, ty);
                    c.extend([
                        lit!(name),
                        call!(COMPONENT, "setName", WRITE_TEXT),
                        LocalGet(0),
                        call!(POPUP, &format!("configure{k}"), "()V"),
                    ]);
                }
                c.extend([LocalGet(0), call!(POPUP, "configurePopup", "()V")]);
                for (kind, desc) in POPUP_LISTENERS {
                    c.extend([
                        LocalGet(1),
                        LocalGet(2),
                        call!(BOX, &format!("add{kind}Listener"), desc),
                    ]);
                }
                for kind in ["Mouse", "MouseMotion"] {
                    list!();
                    c.extend([
                        LocalGet(2),
                        call!(
                            jlist::WIDGET,
                            &format!("add{kind}Listener"),
                            &format!("(Ljava/awt/event/{kind}Listener;)V")
                        ),
                    ]);
                }
            }
            "createList" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                combo!();
                c.extend([
                    call!(BOX, "getModel", "()Ljavax/swing/ComboBoxModel;"),
                    LocalSet(1),
                ]);
                init!(jlist::WIDGET, "(Ljavax/swing/ListModel;)V", 2, LocalGet(1));
                c.push(LocalGet(2));
            }
            "createScroller" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                list!();
                c.push(LocalSet(1));
                init!(
                    scroll::PANE,
                    "(Ljava/awt/Component;II)V",
                    2,
                    LocalGet(1),
                    I32Const(20),
                    I32Const(31)
                );
                c.push(LocalGet(2));
            }
            "getList" => list!(),
            "configureList" => {
                list!();
                combo!();
                c.extend([
                    call!(BOX, "getRenderer", "()Ljavax/swing/ListCellRenderer;"),
                    call!(
                        jlist::WIDGET,
                        "setCellRenderer",
                        "(Ljavax/swing/ListCellRenderer;)V"
                    ),
                ]);
                list!();
                c.extend([
                    I32Const(0),
                    call!(jlist::WIDGET, "setSelectionMode", "(I)V"),
                ]);
                list!();
                c.extend([I32Const(0), call!(COMPONENT, "setFocusable", "(Z)V")]);
                list!();
                combo!();
                c.extend([
                    call!(BOX, "getSelectedIndex", "()I"),
                    call!(jlist::WIDGET, "setSelectedIndex", "(I)V"),
                ]);
            }
            "configureScroller" => {
                scroll!();
                c.extend([I32Const(0), call!(COMPONENT, "setFocusable", "(Z)V")]);
                scroll!();
                c.extend([
                    RefNull(NULL_REF),
                    call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                ]);
            }
            "configurePopup" => {
                for (k, v) in [
                    ("setBorderPainted", 1),
                    ("setOpaque", 0),
                    ("setDoubleBuffered", 1),
                    ("setFocusable", 0),
                ] {
                    c.extend([LocalGet(0), I32Const(v), call!(POPUP_MENU, k, "(Z)V")]);
                }
                c.push(LocalGet(0));
                scroll!();
                c.extend([
                    call!(
                        "java/awt/Container",
                        "add",
                        "(Ljava/awt/Component;)Ljava/awt/Component;"
                    ),
                    Drop,
                ]);
            }
            "show" => {
                combo!();
                c.push(call!(BOX, "firePopupMenuWillBecomeVisible", "()V"));
                list!();
                combo!();
                c.extend([
                    call!(BOX, "getSelectedIndex", "()I"),
                    call!(jlist::WIDGET, "setSelectedIndex", "(I)V"),
                    LocalGet(0),
                ]);
                combo!();
                c.push(I32Const(0));
                combo!();
                c.extend([
                    call!(BOX, "getHeight", "()I"),
                    call!(POPUP_MENU, "show", "(Ljava/awt/Component;II)V"),
                ]);
            }
            "hide" => {
                c.extend([
                    LocalGet(0),
                    call!(POPUP_MENU, "isVisible", "()Z"),
                    If(EMPTY),
                    LocalGet(0),
                    I32Const(0),
                    call!(POPUP_MENU, "setVisible", "(Z)V"),
                ]);
                combo!();
                c.extend([call!(BOX, "firePopupMenuWillBecomeInvisible", "()V"), End]);
            }
            "isFocusTraversable" => c.push(I32Const(0)),
            "uninstallingUI" => {
                for (kind, desc) in POPUP_LISTENERS {
                    combo!();
                    get!("handler", HANDLER_TYPE);
                    c.push(call!(BOX, &format!("remove{kind}Listener"), desc));
                }
                for kind in ["Mouse", "MouseMotion"] {
                    list!();
                    get!("handler", HANDLER_TYPE);
                    c.push(call!(
                        jlist::WIDGET,
                        &format!("remove{kind}Listener"),
                        &format!("(Ljava/awt/event/{kind}Listener;)V")
                    ));
                }
                locals.push(PAYLOAD);
                init!("javax/swing/DefaultListModel", "()V", 1);
                list!();
                c.extend([
                    LocalGet(1),
                    call!(jlist::WIDGET, "setModel", "(Ljavax/swing/ListModel;)V"),
                ]);
            }
            "createMouseListener" | "createMouseMotionListener" => get!("handler", HANDLER_TYPE),
            "createKeyListener" => c.push(RefNull(NULL_REF)),
            "getMouseListener" | "getMouseMotionListener" | "getKeyListener" => {
                let field_name = format!("{}{}", key[3..4].to_lowercase(), &key[4..]);
                let ty = &d[2..];
                get!(&field_name, ty);
                c.extend([
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    cast(class),
                    LocalGet(0),
                    call!(POPUP, &key.replace("get", "create"), d),
                    store(class, slot(l, class, m, owner, &field_name, ty)?),
                    End,
                ]);
                get!(&field_name, ty);
            }
            _ => bail!("unsupported combo popup method {m:?}"),
        }
    } else if matches!(owner, BASIC | METAL) {
        match key {
            "createPopup" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                get!("comboBox", BOX_TYPE);
                c.push(LocalSet(1));
                init!(POPUP, POPUP_INIT, 2, LocalGet(1));
                c.push(LocalGet(2));
            }
            "getAccessibleChildrenCount" => c.extend([
                LocalGet(1),
                call!(BOX, "isEditable", "()Z"),
                I32Const(1),
                I32Add,
            ]),
            "getAccessibleChild" => {
                locals.push(PAYLOAD);
                c.extend([LocalGet(2), I32Eqz, If(EMPTY)]);
                get!("popup", POPUP_TYPE);
                c.extend([
                    LocalSet(3),
                    Else,
                    LocalGet(2),
                    I32Const(1),
                    I32Eq,
                    LocalGet(1),
                    call!(BOX, "isEditable", "()Z"),
                    I32And,
                    If(EMPTY),
                    LocalGet(1),
                    call!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                    call!(EDITOR, "getEditorComponent", "()Ljava/awt/Component;"),
                    LocalSet(3),
                    End,
                    End,
                ]);
                let ac = "javax/accessibility/Accessible";
                let accessible = l.classes.load(ac)?;
                c.push(LocalGet(3));
                l.type_test(accessible, &mut c);
                c.extend([
                    I32Eqz,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(3),
                    Call(
                        l.virtual_call(
                            class,
                            &method(
                                ac,
                                "getAccessibleContext",
                                "()Ljavax/accessibility/AccessibleContext;",
                            ),
                            true,
                        )?
                        .0,
                    ),
                    LocalGet(1),
                    call!(
                        "javax/accessibility/AccessibleContext",
                        "setAccessibleParent",
                        "(Ljavax/accessibility/Accessible;)V"
                    ),
                    LocalGet(3),
                ]);
            }
            "createEditor" | "createRenderer" => {
                let ty = if key == "createRenderer" {
                    RENDER_RESOURCE
                } else if owner == METAL {
                    METAL_RESOURCE
                } else {
                    BASIC_RESOURCE
                };
                locals.push(PAYLOAD);
                init!(ty, "()V", 1);
                c.push(LocalGet(1));
            }
            "installUI" | "uninstallUI" => {
                let resource = l.classes.load("javax/swing/plaf/UIResource")?;
                locals.push(PAYLOAD);
                for prop in ["Renderer", "Editor"] {
                    let ty = if prop == "Renderer" {
                        "Ljavax/swing/ListCellRenderer;"
                    } else {
                        ED
                    };
                    let read = format!("(){ty}");
                    c.extend([
                        LocalGet(1),
                        call!(BOX, &format!("get{prop}"), &read),
                        LocalTee(2),
                        RefIsNull,
                        Call(l.class_mirror(resource).1),
                        LocalGet(2),
                        call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                        I32Or,
                        If(EMPTY),
                        LocalGet(1),
                    ]);
                    if key == "installUI" {
                        c.extend([LocalGet(0), call!(BASIC, &format!("create{prop}"), &read)]);
                    } else {
                        c.push(RefNull(NULL_REF));
                    }
                    c.extend([call!(BOX, &format!("set{prop}"), &format!("({ty})V")), End]);
                }
                if key == "installUI" {
                    put!("comboBox", BOX_TYPE, LocalGet(1));
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(0),
                        call!(BASIC, "createPopup", READ_POPUP),
                        store(class, slot(l, class, m, BASIC, "popup", POPUP_TYPE)?),
                        LocalGet(0),
                        cast(class),
                    ]);
                    get!("popup", POPUP_TYPE);
                    c.extend([
                        call!(POPUP_API, "getList", "()Ljavax/swing/JList;"),
                        store(class, slot(l, class, m, BASIC, "listBox", jlist::LTYPE)?),
                    ]);
                } else {
                    get!("popup", POPUP_TYPE);
                    c.extend([
                        LocalTee(2),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(2),
                        call!(POPUP_API, "uninstallingUI", "()V"),
                        End,
                    ]);
                    put!("popup", POPUP_TYPE, RefNull(NULL_REF));
                    put!("listBox", jlist::LTYPE, RefNull(NULL_REF));
                    put!("comboBox", BOX_TYPE, RefNull(NULL_REF));
                }
            }
            "isFocusTraversable" => {
                c.extend([LocalGet(1), call!(BOX, "isEditable", "()Z"), I32Eqz])
            }
            "isPopupVisible" | "setPopupVisible" => {
                get!("popup", POPUP_TYPE);
                c.push(call!(POPUP_API, "isVisible", "()Z"));
                if key == "setPopupVisible" {
                    c.extend([LocalGet(2), I32Ne, If(EMPTY), LocalGet(2), If(EMPTY)]);
                    get!("popup", POPUP_TYPE);
                    c.extend([call!(POPUP_API, "show", "()V"), Else]);
                    get!("popup", POPUP_TYPE);
                    c.extend([call!(POPUP_API, "hide", "()V"), End, End]);
                }
            }
            _ => unreachable!(),
        }
    } else if owner == RENDERER {
        return super::list_ui::renderer(l, class, m, c);
    } else if owner == DEFAULT_MANAGER {
        if key == "selectionForKey" {
            c.extend([
                LocalGet(2),
                LocalGet(1),
                LocalGet(2),
                call!(MODEL, "getSelectedItem", GET),
                LocalGet(2),
                call!(MODEL, "getSize", "()I"),
                RefFunc(vf!(MODEL, "getElementAt", AT)),
                RefFunc(vf!("java/lang/Object", "toString", READ_TEXT)),
                RefFunc(vf!(STR, "length", "()I")),
                RefFunc(vf!(STR, "charAt", "(I)C")),
                Call(l.import(Import::SwingComboKey)),
            ]);
        }
    } else if owner != BOX {
        match key {
            "<init>" if owner == BASIC_EDITOR => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(
                        BASIC_EDITOR,
                        "createEditorComponent",
                        "()Ljavax/swing/JTextField;"
                    ),
                    LocalSet(1),
                ]);
                put!("editor", "Ljavax/swing/JTextField;", LocalGet(1));
            }
            "<init>" => parent!(match owner {
                RENDER_RESOURCE => RENDERER,
                METAL_RESOURCE => METAL_EDITOR,
                _ => BASIC_EDITOR,
            }),
            "createEditorComponent" => {
                locals.push(PAYLOAD);
                init!(INPUT, "(I)V", 1, I32Const(9));
                c.push(LocalGet(1));
            }
            "focusGained" | "focusLost" => {}
            _ => {
                get!("editor", "Ljavax/swing/JTextField;");
                match key {
                    "getEditorComponent" => {}
                    "setItem" => {
                        c.extend([
                            LocalGet(1),
                            RefIsNull,
                            If(BlockType::Result(PAYLOAD)),
                            lit!(""),
                            Else,
                        ]);
                        put!("oldValue", OBJ, LocalGet(1));
                        c.extend([
                            LocalGet(1),
                            call!("java/lang/Object", "toString", READ_TEXT),
                            End,
                            call!(INPUT, "setText", WRITE_TEXT),
                        ]);
                    }
                    "getItem" => {
                        locals.push(PAYLOAD);
                        c.extend([call!(INPUT, "getText", READ_TEXT), LocalSet(1)]);
                        get!("oldValue", OBJ);
                        c.extend([RefIsNull, I32Eqz, If(EMPTY), LocalGet(1)]);
                        get!("oldValue", OBJ);
                        c.extend([
                            call!("java/lang/Object", "toString", READ_TEXT),
                            call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                            If(EMPTY),
                        ]);
                        get!("oldValue", OBJ);
                        c.extend([Return, End, End, LocalGet(1)]);
                    }
                    "selectAll" => c.push(call!(INPUT, key, d)),
                    _ => c.extend([LocalGet(1), call!(INPUT, key, d)]),
                }
            }
        }
    } else if let Some(&(prop, name, ty)) = PROPS.iter().find(|(p, _, _)| {
        key.strip_prefix("get")
            .or_else(|| key.strip_prefix("is"))
            .or_else(|| key.strip_prefix("set"))
            == Some(*p)
    }) {
        get!(name, ty);
        if key.starts_with("set") {
            let primitive = matches!(ty, "Z" | "I");
            locals.push(if primitive { ValType::I32 } else { PAYLOAD });
            c.push(LocalSet(2));
            if matches!(prop, "Editor" | "Model") {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(0),
                    if prop == "Model" {
                        call!(MODEL, "removeListDataListener", LISTEN)
                    } else {
                        call!(EDITOR, "removeActionListener", ACT)
                    },
                    End,
                ]);
            }
            put!(name, ty, LocalGet(1));
            if prop == "Editor" {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(0),
                    call!(EDITOR, "addActionListener", ACT),
                    End,
                ]);
            }
            if prop == "Model" {
                locals.extend([PAYLOAD, PAYLOAD]);
                nonnull(1, l, &mut c);
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(MODEL, "addListDataListener", LISTEN),
                ]);
                get!("selectedItemReminder", OBJ);
                c.extend([
                    LocalSet(3),
                    LocalGet(1),
                    call!(MODEL, "getSelectedItem", GET),
                    LocalSet(4),
                ]);
                put!("selectedItemReminder", OBJ, LocalGet(4));
            }
            if !matches!(prop, "KeySelectionManager" | "ActionCommand") {
                let change = if primitive {
                    format!("(Ljava/lang/String;{ty}{ty})V")
                } else {
                    CHANGE.into()
                };
                let property = format!("{}{}", prop[..1].to_ascii_lowercase(), &prop[1..]);
                c.extend([
                    LocalGet(0),
                    lit!(property),
                    LocalGet(2),
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", &change),
                ]);
            }
            if prop == "Model" {
                c.extend([LocalGet(2), RefIsNull, If(EMPTY), Return, End]);
                for (n, state) in [(3, 2), (4, 1)] {
                    get!("dataModel", MD);
                    c.extend([LocalGet(1), RefEq, I32Eqz, If(EMPTY), Return, End]);
                    get!("selectedItemReminder", OBJ);
                    c.extend([LocalGet(4), RefEq, I32Eqz, If(EMPTY), Return, End]);
                    if n == 3 {
                        c.extend([
                            LocalGet(3),
                            LocalGet(4),
                            RefEq,
                            If(EMPTY),
                            Return,
                            End,
                            LocalGet(3),
                            RefIsNull,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(3),
                            LocalGet(4),
                            call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                            If(EMPTY),
                            Return,
                            End,
                            End,
                        ]);
                    }
                    c.extend([
                        LocalGet(n),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(0),
                        LocalGet(n),
                        I32Const(state),
                        call!(BOX, "dispatchItem", "(Ljava/lang/Object;I)V"),
                        End,
                    ]);
                }
            }
            if prop == "Renderer" {
                c.extend([
                    LocalGet(0),
                    call!("java/awt/Component", "invalidate", "()V"),
                ]);
            }
        }
    } else {
        match key {
            "<init>" => {
                parent!(COMPONENT);
                put!("maximumRowCount", "I", I32Const(8));
                put!(
                    "actionCommand",
                    "Ljava/lang/String;",
                    lit!("comboBoxChanged")
                );
                let light = l.call(
                    class,
                    &method(POPUP_MENU, "getDefaultLightWeightPopupEnabled", "()Z"),
                    false,
                )?;
                put!("lightWeightPopupEnabled", "Z", Call(light));
                if d == "()V" || d == "([Ljava/lang/Object;)V" || d == "(Ljava/util/Vector;)V" {
                    locals.push(PAYLOAD);
                    if d == "()V" {
                        init!(COMBO, d, next);
                    } else {
                        init!(COMBO, d, next, LocalGet(1));
                    }
                    c.extend([LocalGet(0), LocalGet(next)]);
                } else {
                    c.extend([LocalGet(0), LocalGet(1)]);
                }
                c.extend([
                    call!(BOX, "setModel", "(Ljavax/swing/ComboBoxModel;)V"),
                    LocalGet(0),
                    call!(BOX, "installAncestorListener", "()V"),
                    LocalGet(0),
                    call!(BOX, "updateUI", "()V"),
                ]);
            }
            "installAncestorListener" => {
                locals.push(PAYLOAD);
                init!(ANCESTOR_HANDLER, ANCESTOR_CTOR, 1, LocalGet(0));
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(
                        COMPONENT,
                        "addAncestorListener",
                        "(Ljavax/swing/event/AncestorListener;)V"
                    ),
                ]);
            }
            "getUIClassID" => c.push(lit!("ComboBoxUI")),
            "getUI" if d == UI_GET => field(
                class,
                slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "ui",
                    "Ljavax/swing/plaf/ComponentUI;",
                )?,
                0,
                &mut c,
            ),
            "getUI" => c.extend([LocalGet(0), call!(BOX, key, UI_GET)]),
            "setUI" => c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(
                        class,
                        &method(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
                        false,
                    )?
                    .0,
                ),
            ]),
            "updateUI" => c.extend([
                LocalGet(0),
                LocalGet(0),
                Call(l.call(class, &method(laf::MANAGER, "getUI", laf::GET_UI), false)?),
                call!(BOX, "setUI", UI_SET),
            ]),
            "setEnabled" => c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(COMPONENT, key, d), false)?.0),
            ]),
            "showPopup" | "hidePopup" => c.extend([
                LocalGet(0),
                I32Const(i32::from(key == "showPopup")),
                call!(BOX, "setPopupVisible", "(Z)V"),
            ]),
            "setPopupVisible" | "isPopupVisible" => {
                c.extend([LocalGet(0), call!(BOX, "getUI", UI_GET), LocalGet(0)]);
                if key == "setPopupVisible" {
                    c.extend([LocalGet(1), call!(UI, key, "(Ljavax/swing/JComboBox;Z)V")]);
                } else {
                    c.push(call!(UI, key, "(Ljavax/swing/JComboBox;)Z"));
                }
            }
            "createDefaultKeySelectionManager" => {
                locals.push(PAYLOAD);
                init!(DEFAULT_MANAGER, "()V", 1);
                c.push(LocalGet(1));
            }
            "selectWithKeyChar" => {
                locals.extend([PAYLOAD, ValType::I32]);
                get!("keySelectionManager", KEY);
                c.extend([
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    call!(
                        BOX,
                        "createDefaultKeySelectionManager",
                        "()Ljavax/swing/JComboBox$KeySelectionManager;"
                    ),
                    LocalSet(2),
                ]);
                put!("keySelectionManager", KEY, LocalGet(2));
                c.push(End);
                get!("keySelectionManager", KEY);
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(BOX, "getModel", "()Ljavax/swing/ComboBoxModel;"),
                    call!(MANAGER, "selectionForKey", SELECT),
                    LocalTee(3),
                    I32Const(-1),
                    I32Ne,
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(0),
                    LocalGet(3),
                    call!(BOX, "setSelectedIndex", "(I)V"),
                    I32Const(1),
                    Else,
                    I32Const(0),
                    End,
                ]);
            }
            "setEditorItem" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                    LocalTee(2),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(0),
                    call!(BOX, "isEditable", "()Z"),
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(1),
                    call!(
                        BOX,
                        "configureEditor",
                        "(Ljavax/swing/ComboBoxEditor;Ljava/lang/Object;)V"
                    ),
                    Else,
                    LocalGet(2),
                    LocalGet(1),
                    call!(EDITOR, "setItem", PUT),
                    End,
                ]);
            }
            "configureEditor" => {
                c.extend([LocalGet(1), LocalGet(2), call!(EDITOR, "setItem", PUT)])
            }
            "getSelectedIndex"
            | "setSelectedItem"
            | "selectedItemChanged"
            | "intervalAdded"
            | "intervalRemoved"
            | "contentsChanged" => {
                let op = match key {
                    "getSelectedIndex" => 0,
                    "setSelectedItem" => 1,
                    "selectedItemChanged" => 2,
                    "intervalAdded" => 3,
                    _ => 4,
                };
                c.extend([
                    I32Const(op),
                    LocalGet(0),
                    if op == 1 {
                        LocalGet(1)
                    } else {
                        RefNull(NULL_REF)
                    },
                ]);
                for (name, ty) in [
                    ("dataModel", MD),
                    ("selectedItemReminder", OBJ),
                    ("selectingItem", "Z"),
                ] {
                    c.push(I32Const(slot(l, class, m, BOX, name, ty)? as i32));
                }
                for (ty, k, desc) in [
                    (MODEL, "getSize", "()I"),
                    (MODEL, "getElementAt", AT),
                    ("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                    (BOX, "isEditable", "()Z"),
                    (BOX, "setEditorItem", PUT),
                    (MODEL, "getSelectedItem", GET),
                    (MODEL, "setSelectedItem", PUT),
                    (BOX, "selectedItemChanged", "()V"),
                    (BOX, "dispatchItem", "(Ljava/lang/Object;I)V"),
                    (BOX, "fireActionEvent", "()V"),
                ] {
                    c.push(RefFunc(vf!(ty, k, desc)));
                }
                c.push(Call(l.import(Import::SwingComboSelection)));
                if op != 0 {
                    c.push(Drop);
                }
            }
            "getSelectedItem" | "getItemCount" | "getItemAt" => {
                get!("dataModel", MD);
                match key {
                    "getItemCount" => c.push(call!(MODEL, "getSize", "()I")),
                    "getItemAt" => c.extend([LocalGet(1), call!(MODEL, "getElementAt", AT)]),
                    _ => c.push(call!(MODEL, key, d)),
                }
            }
            "getSelectedObjects" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                let array = l.classes.load("[Ljava/lang/Object;")?;
                c.extend([
                    LocalGet(0),
                    call!(BOX, "getSelectedItem", GET),
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    l.new_array(array),
                    LocalSet(2),
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    cast(array),
                    I32Const(0),
                    LocalGet(1),
                    ArraySet(array),
                    End,
                    LocalGet(2),
                ]);
            }
            "setSelectedIndex" => {
                locals.push(ValType::I32);
                get!("dataModel", MD);
                c.extend([
                    call!(MODEL, "getSize", "()I"),
                    LocalSet(2),
                    LocalGet(1),
                    I32Const(-1),
                    I32LtS,
                    LocalGet(1),
                    LocalGet(2),
                    I32GeS,
                    I32Or,
                    If(EMPTY),
                ]);
                let msg = lit!("setSelectedIndex: index out of bounds");
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    msg,
                    &mut c,
                );
                c.extend([
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(-1),
                    I32Eq,
                    If(BlockType::Result(PAYLOAD)),
                    RefNull(NULL_REF),
                    Else,
                ]);
                get!("dataModel", MD);
                c.extend([
                    LocalGet(1),
                    call!(MODEL, "getElementAt", AT),
                    End,
                    call!(BOX, "setSelectedItem", PUT),
                ]);
            }
            "addItem" | "removeItem" | "insertItemAt" | "removeItemAt" | "removeAllItems" => {
                let id = l.classes.load(MUTABLE)?;
                c.push(Call(l.class_mirror(id).1));
                get!("dataModel", MD);
                c.extend([
                    call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                    I32Eqz,
                    If(EMPTY),
                ]);
                let msg = lit!("Cannot use this method with a non-Mutable data model.");
                exceptions::throw_new_with_message(
                    l.exception(Builtin::RuntimeException),
                    msg,
                    &mut c,
                );
                c.push(End);
                get!("dataModel", MD);
                if key == "removeAllItems" {
                    locals.extend([PAYLOAD, ValType::I32]);
                    c.extend([
                        LocalTee(1),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(COMBO)?)),
                        If(EMPTY),
                        LocalGet(1),
                        call!(COMBO, "removeAllElements", "()V"),
                        Else,
                        LocalGet(1),
                        call!(MODEL, "getSize", "()I"),
                        LocalSet(2),
                        Block(EMPTY),
                        Loop(EMPTY),
                        LocalGet(2),
                        I32Eqz,
                        BrIf(1),
                        LocalGet(1),
                        LocalGet(1),
                        I32Const(0),
                        call!(MODEL, "getElementAt", AT),
                        call!(MUTABLE, "removeElement", PUT),
                        LocalGet(2),
                        I32Const(1),
                        I32Sub,
                        LocalSet(2),
                        Br(0),
                        End,
                        End,
                        End,
                    ]);
                    put!("selectedItemReminder", OBJ, RefNull(NULL_REF));
                    c.extend([
                        LocalGet(0),
                        call!(BOX, "isEditable", "()Z"),
                        If(EMPTY),
                        LocalGet(0),
                        RefNull(NULL_REF),
                        call!(BOX, "setEditorItem", PUT),
                        End,
                    ]);
                } else {
                    c.push(LocalGet(1));
                    if key == "insertItemAt" {
                        c.push(LocalGet(2));
                    }
                    c.push(call!(MUTABLE, &key.replace("Item", "Element"), d));
                }
            }
            "dispatchItem" => {
                locals.push(PAYLOAD);
                init!(
                    "java/awt/event/ItemEvent",
                    "(Ljava/awt/ItemSelectable;ILjava/lang/Object;I)V",
                    3,
                    LocalGet(0),
                    I32Const(701),
                    LocalGet(1),
                    LocalGet(2)
                );
                c.extend([
                    LocalGet(0),
                    LocalGet(3),
                    call!(BOX, "fireItemStateChanged", "(Ljava/awt/event/ItemEvent;)V"),
                ]);
            }
            "actionPerformed" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    I32Const(0),
                    call!(BOX, "setPopupVisible", "(Z)V"),
                    LocalGet(0),
                    call!(BOX, "getModel", "()Ljavax/swing/ComboBoxModel;"),
                    LocalGet(0),
                    call!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                    call!(EDITOR, "getItem", GET),
                    call!(MODEL, "setSelectedItem", PUT),
                    LocalGet(0),
                    call!(BOX, "getActionCommand", READ_TEXT),
                    LocalSet(2),
                    LocalGet(0),
                    lit!("comboBoxEdited"),
                    call!(BOX, "setActionCommand", WRITE_TEXT),
                    LocalGet(0),
                    call!(BOX, "fireActionEvent", "()V"),
                    LocalGet(0),
                    LocalGet(2),
                    call!(BOX, "setActionCommand", WRITE_TEXT),
                ]);
            }
            "fireActionEvent" => {
                get!("firingActionEvent", "Z");
                c.extend([If(EMPTY), Return, End]);
                put!("firingActionEvent", "Z", I32Const(1));
                locals.push(PAYLOAD);
                init!(
                    "java/awt/event/ActionEvent",
                    "(Ljava/lang/Object;ILjava/lang/String;)V",
                    1,
                    LocalGet(0),
                    I32Const(1001),
                    LocalGet(0),
                    call!(BOX, "getActionCommand", READ_TEXT)
                );
                let reflect = "java/lang/reflect/Array";
                c.extend([
                    LocalGet(0),
                    call!(
                        BOX,
                        "getActionListeners",
                        "()[Ljava/awt/event/ActionListener;"
                    ),
                    LocalGet(1),
                    RefFunc(l.call(
                        class,
                        &method(reflect, "getLength", "(Ljava/lang/Object;)I"),
                        false,
                    )?),
                    RefFunc(l.call(
                        class,
                        &method(reflect, "get", "(Ljava/lang/Object;I)Ljava/lang/Object;"),
                        false,
                    )?),
                    RefFunc(vf!(
                        "java/awt/event/ActionListener",
                        "actionPerformed",
                        "(Ljava/awt/event/ActionEvent;)V"
                    )),
                    Call(l.import(Import::SwingMenuDispatch)),
                ]);
                put!("firingActionEvent", "Z", I32Const(0));
            }
            _ => {
                let (listener, event, create) = if key.contains("Action") {
                    (
                        "java/awt/event/ActionListener",
                        "java/awt/event/ActionEvent",
                        false,
                    )
                } else if key.contains("PopupMenu") {
                    (
                        "javax/swing/event/PopupMenuListener",
                        "javax/swing/event/PopupMenuEvent",
                        true,
                    )
                } else {
                    (
                        "java/awt/event/ItemListener",
                        "java/awt/event/ItemEvent",
                        false,
                    )
                };
                return super::event_dispatch::bind(
                    l, class, m, c, COMPONENT, listener, event, create, None,
                );
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
