//! JRootPane guest references and AWT layout callbacks.
use super::*;
use crate::java::classfile::swing::{
    component::{ABSTRACT_BUTTON, COMPONENT, MENU_ITEM, PANEL, POPUP_MENU, POPUP_SEPARATOR, PUSH},
    laf::{GET_UI, MANAGER},
    layers::LAYERS,
    root::*,
};
const MODEL: &str = "Ljavax/swing/SingleSelectionModel;";
const AWT: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const EMPTY: BlockType = BlockType::Empty;
const PARENT: &str = "()Ljava/awt/Container;";
const GET_DEFAULT: &str = "()Ljavax/swing/JButton;";
const SET_DEFAULT: &str = "(Ljavax/swing/JButton;)V";
const LAYOUT: &str = "(Ljava/awt/LayoutManager;)V";
const UI_SIG: &str = "(Ljavax/swing/plaf/ComponentUI;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    macro_rules! call {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method($ty, $key, $desc), false)?.0)
        };
    }
    macro_rules! direct {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(l.special_call(class, &method($ty, $key, $desc), false)?.0)
        };
    }
    macro_rules! part {
        ($i:expr,$local:expr) => {{
            let (_, name, ty) = PARTS[$i];
            field(
                l.classes.load(ROOT)?,
                slot(l, class, m, ROOT, name, ty)?,
                $local,
                &mut c,
            );
        }};
    }
    macro_rules! refs {
        ($items:expr) => {
            for (ty, name, sig) in $items {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, name, sig), false)?.0,
                ));
            }
        };
    }
    macro_rules! literal {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! ctor {
        ($ty:expr,$desc:expr) => {{
            let id = l.allocate(class, $ty)?;
            let init = l
                .construct(class, &method($ty, "<init>", $desc), id, id)?
                .context("root pane constructor")?;
            (l.new_object(id), Call(init))
        }};
    }
    if owner != crate::java::classfile::swing::UTILITIES {
        nonnull(0, l, &mut c);
    }
    if owner == ROOT_LAYOUT {
        let index = slot(l, class, m, ROOT_LAYOUT, "root", "Ljavax/swing/JRootPane;")?;
        match key {
            "<init>" => c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, index)]),
            "getLayoutAlignmentX" | "getLayoutAlignmentY" => c.push(F32Const(0.0.into())),
            "addLayoutComponent" | "removeLayoutComponent" | "invalidateLayout" => (),
            _ => {
                locals.extend([PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
                field(class, index, 0, &mut c);
                c.extend([
                    LocalTee(2),
                    call!(CONT, "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(3),
                ]);
                let op = match key {
                    "minimumLayoutSize" => 0,
                    "preferredLayoutSize" => 1,
                    "maximumLayoutSize" => 2,
                    _ => 3,
                };
                c.push(I32Const(op));
                for i in [0, 3, 2, 1] {
                    part!(i, 2);
                }
                c.push(LocalGet(1));
                for name in ["top", "left", "bottom", "right"] {
                    field(
                        l.classes.load("java/awt/Insets")?,
                        slot(l, class, m, "java/awt/Insets", name, "I")?,
                        3,
                        &mut c,
                    );
                }
                for name in ["width", "height"] {
                    c.push(I32Const(
                        slot(l, class, m, "java/awt/Dimension", name, "I")? as i32,
                    ));
                }
                let measure = match op {
                    0 => "getMinimumSize",
                    2 => "getMaximumSize",
                    _ => "getPreferredSize",
                };
                refs!([
                    (AWT, "getSize", "()Ljava/awt/Dimension;"),
                    (AWT, measure, "()Ljava/awt/Dimension;"),
                    (AWT, "isVisible", "()Z"),
                    (AWT, "setBounds", "(IIII)V")
                ]);
                c.push(Call(l.import(Import::SwingRootLayout)));
                if op == 3 {
                    c.extend([Drop, Drop]);
                } else {
                    let (new, init) = ctor!("java/awt/Dimension", "(II)V");
                    c.extend([
                        LocalSet(5),
                        LocalSet(4),
                        new,
                        LocalTee(3),
                        LocalGet(4),
                        LocalGet(5),
                        init,
                        LocalGet(3),
                    ]);
                }
            }
        }
    } else if key == "getRootPane" {
        if owner == COMPONENT {
            c.extend([
                LocalGet(0),
                Call(l.call(
                    class,
                    &method(crate::java::classfile::swing::UTILITIES, key, FIND_ROOT),
                    false,
                )?),
            ]);
        } else {
            let rpc = "javax/swing/RootPaneContainer";
            let id = l.classes.load(rpc)?;
            c.push(LocalGet(0));
            l.type_test(id, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(0),
                Call(l.virtual_call(class, &method(rpc, key, GET_ROOT), true)?.0),
                Return,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(0),
                RefIsNull,
                BrIf(1),
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(ROOT)?)),
                BrIf(1),
                LocalGet(0),
                call!(AWT, "getParent", PARENT),
                LocalSet(0),
                Br(0),
                End,
                End,
                LocalGet(0),
            ]);
        }
    } else if owner == PUSH {
        locals.push(PAYLOAD);
        c.extend([
            LocalGet(0),
            Call(l.call(
                class,
                &method(
                    crate::java::classfile::swing::UTILITIES,
                    "getRootPane",
                    FIND_ROOT,
                ),
                false,
            )?),
            LocalTee(1),
            RefIsNull,
            If(BlockType::Result(ValType::I32)),
            I32Const(0),
            Else,
            LocalGet(1),
            call!(ROOT, "getDefaultButton", GET_DEFAULT),
            LocalGet(0),
            RefEq,
            End,
        ]);
        if key == "removeNotify" {
            c.extend([
                If(EMPTY),
                LocalGet(1),
                RefNull(NULL_REF),
                call!(ROOT, "setDefaultButton", SET_DEFAULT),
                End,
                LocalGet(0),
                direct!(
                    crate::java::classfile::swing::component::ABSTRACT_BUTTON,
                    key,
                    desc
                ),
            ]);
        }
    } else {
        let ui = if owner == ROOT {
            "RootPaneUI"
        } else {
            "MenuBarUI"
        };
        match key {
            "<init>" => {
                let id = l.classes.load(COMPONENT)?;
                if let Some(init) = l.construct(class, &method(COMPONENT, key, "()V"), id, class)? {
                    c.extend([LocalGet(0), Call(init)]);
                }
                if owner == ROOT {
                    for i in [2, 1, 0] {
                        let (prop, _, ty) = PARTS[i];
                        c.extend([
                            LocalGet(0),
                            LocalGet(0),
                            call!(ROOT, &format!("create{prop}"), &format!("(){ty}")),
                            call!(ROOT, &format!("set{prop}"), &format!("({ty})V")),
                        ]);
                    }
                    c.extend([
                        LocalGet(0),
                        LocalGet(0),
                        call!(ROOT, "createRootLayout", "()Ljava/awt/LayoutManager;"),
                        call!(CONT, "setLayout", LAYOUT),
                        LocalGet(0),
                        I32Const(1),
                        call!(ROOT, "setDoubleBuffered", "(Z)V"),
                    ]);
                } else {
                    let (new, init) = ctor!(crate::java::classfile::swing::SINGLE, "()V");
                    locals.push(PAYLOAD);
                    let index = slot(l, class, m, MENU, "paintBorder", "Z")?;
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        I32Const(1),
                        store(class, index),
                        LocalGet(0),
                        I32Const(0),
                        call!(AWT, "setFocusTraversalKeysEnabled", "(Z)V"),
                        LocalGet(0),
                        new,
                        LocalTee(1),
                        init,
                        LocalGet(1),
                        call!(
                            MENU,
                            "setSelectionModel",
                            "(Ljavax/swing/SingleSelectionModel;)V"
                        ),
                    ]);
                }
                c.extend([LocalGet(0), call!(owner, "updateUI", "()V")]);
            }
            "updateUI" => c.extend([
                LocalGet(0),
                LocalGet(0),
                Call(l.call(class, &method(MANAGER, "getUI", GET_UI), false)?),
                call!(owner, "setUI", &format!("(Ljavax/swing/plaf/{ui};)V")),
            ]),
            "getUI" => field(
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
            "setUI" => c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(COMPONENT, "setUI", UI_SIG),
            ]),
            "getUIClassID" => c.push(literal!(ui)),
            "getComponentAtIndex" if owner == POPUP_MENU => c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(CONT, "getComponent", "(I)Ljava/awt/Component;"),
            ]),
            "setSelectionModel" if owner == POPUP_MENU => {
                let index = slot(l, class, m, owner, "selectionModel", MODEL)?;
                c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, index)]);
            }
            "getMargin" if owner == POPUP_MENU => {
                let (new, init) = ctor!("java/awt/Insets", "(IIII)V");
                locals.push(PAYLOAD);
                c.extend([
                    new,
                    LocalTee(1),
                    I32Const(0),
                    I32Const(0),
                    I32Const(0),
                    I32Const(0),
                    init,
                    LocalGet(1),
                ]);
            }
            "setPopupSize" if desc == "(II)V" => {
                let (new, init) = ctor!("java/awt/Dimension", "(II)V");
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    new,
                    LocalTee(3),
                    LocalGet(1),
                    LocalGet(2),
                    init,
                    LocalGet(3),
                    call!(owner, key, "(Ljava/awt/Dimension;)V"),
                ]);
            }
            "setPopupSize" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                    LocalSet(2),
                    LocalGet(0),
                    LocalGet(1),
                    call!(COMPONENT, "setPreferredSize", desc),
                ]);
                field(
                    class,
                    slot(l, class, m, POPUP_MENU, "popup", "Ljavax/swing/Popup;")?,
                    0,
                    &mut c,
                );
                c.extend([
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(0),
                    call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                    call!("java/awt/Dimension", "equals", "(Ljava/lang/Object;)Z"),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    direct!(POPUP_MENU, "refreshPopup", "()V"),
                    End,
                    End,
                ]);
            }
            "addSeparator" => {
                let (new, init) = ctor!(POPUP_SEPARATOR, "()V");
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    new,
                    LocalTee(1),
                    init,
                    LocalGet(1),
                    call!(CONT, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                    Drop,
                ]);
            }
            "add" | "insert" if desc.starts_with("(Ljavax/swing/Action;") => {
                let tmp = if key == "add" { 2 } else { 3 };
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(
                        owner,
                        "createActionComponent",
                        "(Ljavax/swing/Action;)Ljavax/swing/JMenuItem;"
                    ),
                    LocalTee(tmp),
                    LocalGet(1),
                    call!(ABSTRACT_BUTTON, "setAction", "(Ljavax/swing/Action;)V"),
                    LocalGet(0),
                    LocalGet(tmp),
                ]);
                if key == "add" {
                    c.extend([
                        call!(
                            owner,
                            key,
                            "(Ljavax/swing/JMenuItem;)Ljavax/swing/JMenuItem;"
                        ),
                        Drop,
                        LocalGet(tmp),
                    ]);
                } else {
                    c.extend([LocalGet(2), call!(owner, key, "(Ljava/awt/Component;I)V")]);
                }
            }
            "add" if desc.starts_with("(Ljava/lang/String;") => {
                let (new, init) = ctor!(MENU_ITEM, "(Ljava/lang/String;)V");
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    new,
                    LocalTee(2),
                    LocalGet(1),
                    init,
                    LocalGet(2),
                    call!(
                        owner,
                        key,
                        "(Ljavax/swing/JMenuItem;)Ljavax/swing/JMenuItem;"
                    ),
                ]);
            }
            "add" => c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(CONT, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                Drop,
                LocalGet(1),
            ]),
            "remove" | "insert" => {
                if key == "remove" {
                    c.extend([LocalGet(1), I32Const(0), I32LtS]);
                } else {
                    c.extend([LocalGet(0), LocalGet(1), LocalGet(2)]);
                    refs!([
                        (CONT, "getComponentCount", "()I"),
                        (CONT, "getComponent", "(I)Ljava/awt/Component;"),
                        (CONT, "remove", "(I)V"),
                        (CONT, "add", "(Ljava/awt/Component;)Ljava/awt/Component;")
                    ]);
                    c.extend([Call(l.import(Import::SwingPopupInsert)), I32Eqz]);
                }
                c.push(If(EMPTY));
                let msg = literal!("index less than zero.");
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    msg,
                    &mut c,
                );
                c.push(End);
                if key == "remove" {
                    c.extend([
                        LocalGet(1),
                        LocalGet(0),
                        call!(CONT, "getComponentCount", "()I"),
                        I32GeS,
                        If(EMPTY),
                    ]);
                    let msg = literal!("index greater than the number of items.");
                    exceptions::throw_new_with_message(
                        l.exception(Builtin::IllegalArgumentException),
                        msg,
                        &mut c,
                    );
                    c.extend([End, LocalGet(0), LocalGet(1), direct!(CONT, key, desc)]);
                }
            }
            "getComponent" => c.push(LocalGet(0)),
            "processKeyEvent" | "processMouseEvent" | "menuSelectionChanged" => (),
            "getHelpMenu" | "setHelpMenu" => {
                let message = format!("{key}() not yet implemented.");
                let msg = literal!(message);
                exceptions::throw_new_with_message(l.exception(Builtin::Error), msg, &mut c);
            }
            "processKeyBinding" => {
                use crate::java::classfile::swing::menu::{GET_MENU, MENU as ELEMENT};
                c.extend((0..5).map(LocalGet));
                c.extend([
                    direct!(COMPONENT, key, desc),
                    If(EMPTY),
                    I32Const(1),
                    Return,
                    End,
                ]);
                c.extend((0..5).map(LocalGet));
                for name in [POPUP_MENU, COMPONENT] {
                    let id = l.classes.load(name)?;
                    c.push(Call(l.class_mirror(id).1));
                }
                for (ty, k, d) in [
                    (ELEMENT, "getComponent", "()Ljava/awt/Component;"),
                    (ELEMENT, "getSubElements", GET_MENU),
                    (AWT, "isVisible", "()Z"),
                    (AWT, "isEnabled", "()Z"),
                    ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                    (COMPONENT, key, desc),
                ] {
                    c.push(RefFunc(
                        l.virtual_call(class, &method(ty, k, d), ty == ELEMENT)?.0,
                    ));
                }
                c.push(Call(l.import(Import::SwingMenuBindings)));
            }
            "getMenuCount" => c.extend([LocalGet(0), call!(CONT, "getComponentCount", "()I")]),
            "getComponentAtIndex" | "getComponentIndex" | "getSubElements" | "getMenu" => {
                let op = match key {
                    "getComponentIndex" => 0,
                    "getComponentAtIndex" => 1,
                    "getMenu" => 2,
                    _ => 3,
                };
                let ty = l.classes.load(if op == 2 {
                    "javax/swing/JMenu"
                } else {
                    crate::java::classfile::swing::menu::MENU
                })?;
                let array = l
                    .classes
                    .load(crate::java::classfile::swing::menu::MENU_PATH)?;
                c.extend([
                    LocalGet(0),
                    I32Const(op),
                    if op == 0 {
                        LocalGet(1)
                    } else {
                        RefNull(NULL_REF)
                    },
                    if op == 1 || op == 2 {
                        LocalGet(1)
                    } else {
                        I32Const(0)
                    },
                    Call(l.class_mirror(ty).1),
                    I32Const(0),
                    l.new_array(array),
                    cast(array),
                ]);
                refs!([
                    (CONT, "getComponentCount", "()I"),
                    (CONT, "getComponent", "(I)Ljava/awt/Component;"),
                    ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z")
                ]);
                c.push(Call(l.import(Import::SwingMenuChildren)));
                if op == 0 {
                    c.push(Drop)
                } else {
                    let tmp = if op == 3 { 1 } else { 2 };
                    locals.push(PAYLOAD);
                    c.extend([LocalSet(tmp), Drop, LocalGet(tmp)]);
                }
            }
            "getSelectionModel" => field(
                class,
                slot(l, class, m, owner, "selectionModel", MODEL)?,
                0,
                &mut c,
            ),
            "setSelectionModel" | "setMargin" => {
                let margin = key == "setMargin";
                let (name, ty) = if margin {
                    ("margin", "Ljava/awt/Insets;")
                } else {
                    ("selectionModel", MODEL)
                };
                let index = slot(l, class, m, owner, name, ty)?;
                c.extend([LocalGet(0), I32Const(index as i32), literal!(name)]);
                field(class, index, 0, &mut c);
                c.extend([LocalGet(1), I32Const(i32::from(margin))]);
                refs!([
                    ("java/awt/Insets", "equals", "(Ljava/lang/Object;)Z"),
                    (
                        COMPONENT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    (COMPONENT, "revalidate", "()V"),
                    (AWT, "repaint", "()V")
                ]);
                c.push(Call(l.import(Import::SwingMenuProperty)));
            }
            "isSelected" | "setSelected" => {
                let set = key == "setSelected";
                if set {
                    c.extend([
                        LocalGet(0),
                        call!(
                            owner,
                            "getSelectionModel",
                            "()Ljavax/swing/SingleSelectionModel;"
                        ),
                        LocalGet(0),
                        LocalGet(1),
                        call!(owner, "getComponentIndex", "(Ljava/awt/Component;)I"),
                    ]);
                } else {
                    field(
                        class,
                        slot(l, class, m, owner, "selectionModel", MODEL)?,
                        0,
                        &mut c,
                    );
                }
                let (name, sig) = if set {
                    ("setSelectedIndex", "(I)V")
                } else {
                    ("isSelected", "()Z")
                };
                c.push(Call(
                    l.virtual_call(
                        class,
                        &method("javax/swing/SingleSelectionModel", name, sig),
                        true,
                    )?
                    .0,
                ));
            }
            "getMargin" => {
                locals.push(PAYLOAD);
                field(
                    class,
                    slot(l, class, m, owner, "margin", "Ljava/awt/Insets;")?,
                    0,
                    &mut c,
                );
                let (new, init) = ctor!("java/awt/Insets", "(IIII)V");
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                    new,
                    LocalTee(1),
                    I32Const(0),
                    I32Const(0),
                    I32Const(0),
                    I32Const(0),
                    init,
                    End,
                    LocalGet(1),
                ]);
            }
            "isBorderPainted" => field(
                class,
                slot(l, class, m, owner, "paintBorder", "Z")?,
                0,
                &mut c,
            ),
            "setBorderPainted" => {
                let index = slot(l, class, m, owner, "paintBorder", "Z")?;
                locals.push(ValType::I32);
                field(class, index, 0, &mut c);
                c.extend([
                    LocalSet(2),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, index),
                    LocalGet(0),
                    literal!("borderPainted"),
                    LocalGet(2),
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
                    LocalGet(2),
                    LocalGet(1),
                    I32Ne,
                    If(EMPTY),
                    LocalGet(0),
                    call!(COMPONENT, "revalidate", "()V"),
                    LocalGet(0),
                    call!(AWT, "repaint", "()V"),
                    End,
                ]);
            }
            "paintBorder" => c.extend([
                LocalGet(0),
                call!(owner, "isBorderPainted", "()Z"),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                direct!(COMPONENT, key, desc),
                End,
            ]),
            "createRootLayout" => {
                let (new, init) = ctor!(ROOT_LAYOUT, "(Ljavax/swing/JRootPane;)V");
                locals.push(PAYLOAD);
                c.extend([new, LocalTee(1), LocalGet(0), init, LocalGet(1)]);
            }
            "createContentPane" | "createGlassPane" | "createLayeredPane" => {
                let (new, init) = ctor!(
                    if key == "createLayeredPane" {
                        LAYERS
                    } else {
                        PANEL
                    },
                    "()V"
                );
                locals.extend([PAYLOAD, PAYLOAD]);
                let suffix = match key {
                    "createGlassPane" => ".glassPane",
                    "createContentPane" => ".contentPane",
                    _ => ".layeredPane",
                };
                c.extend([
                    new,
                    LocalTee(1),
                    init,
                    LocalGet(1),
                    LocalGet(0),
                    call!(AWT, "getName", "()Ljava/lang/String;"),
                    Call(l.call(
                        class,
                        &method(
                            "java/lang/String",
                            "valueOf",
                            "(Ljava/lang/Object;)Ljava/lang/String;",
                        ),
                        false,
                    )?),
                    literal!(suffix),
                    call!(
                        "java/lang/String",
                        "concat",
                        "(Ljava/lang/String;)Ljava/lang/String;"
                    ),
                    call!(AWT, "setName", "(Ljava/lang/String;)V"),
                ]);
                if key == "createGlassPane" {
                    c.extend([
                        LocalGet(1),
                        I32Const(0),
                        call!(COMPONENT, "setVisible", "(Z)V"),
                        LocalGet(1),
                        I32Const(0),
                        call!(COMPONENT, "setOpaque", "(Z)V"),
                    ]);
                } else if key == "createContentPane" {
                    let (new, init) = ctor!("java/awt/BorderLayout", "()V");
                    c.extend([
                        new,
                        LocalTee(2),
                        init,
                        LocalGet(1),
                        LocalGet(2),
                        call!(CONT, "setLayout", LAYOUT),
                    ]);
                }
                c.push(LocalGet(1));
            }
            "isValidateRoot" => c.push(I32Const(1)),
            "isOptimizedDrawingEnabled" => {
                part!(2, 0);
                c.extend([call!(AWT, "isVisible", "()Z"), I32Eqz]);
            }
            "addNotify" | "removeNotify" => c.extend([LocalGet(0), direct!(COMPONENT, key, desc)]),
            "setDoubleBuffered" => {
                c.extend([LocalGet(0), LocalGet(1), direct!(COMPONENT, key, desc)])
            }
            "addImpl" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    direct!(CONT, key, desc),
                ]);
                part!(2, 0);
                c.extend([
                    LocalTee(4),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(4),
                    call!(AWT, "getParent", PARENT),
                    LocalGet(0),
                    RefEq,
                    If(EMPTY),
                    LocalGet(0),
                    I32Const(0),
                    call!(CONT, "getComponent", "(I)Ljava/awt/Component;"),
                    LocalGet(4),
                    RefEq,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(4),
                    I32Const(0),
                    call!(CONT, "add", "(Ljava/awt/Component;I)Ljava/awt/Component;"),
                    Drop,
                    End,
                    End,
                ]);
            }
            "getWindowDecorationStyle" | "setWindowDecorationStyle" => {
                let style = slot(l, class, m, ROOT, "windowDecorationStyle", "I")?;
                if key.starts_with("get") {
                    field(class, style, 0, &mut c);
                } else {
                    c.extend([LocalGet(1), I32Const(8), I32GtU, If(EMPTY)]);
                    let msg = literal!("Invalid decoration style");
                    exceptions::throw_new_with_message(
                        l.exception(Builtin::IllegalArgumentException),
                        msg,
                        &mut c,
                    );
                    c.extend([
                        End,
                        LocalGet(0),
                        literal!("windowDecorationStyle"),
                        LocalGet(0),
                        call!(ROOT, "getWindowDecorationStyle", "()I"),
                        LocalGet(0),
                        cast(class),
                        LocalGet(1),
                        store(class, style),
                        LocalGet(1),
                        call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;II)V"),
                    ]);
                }
            }
            _ => {
                let prop = &key[3..];
                let index = if prop == "JMenuBar" {
                    3
                } else {
                    PARTS
                        .iter()
                        .position(|v| v.0 == prop)
                        .context("root pane field")?
                };
                if key.starts_with("get") {
                    part!(index, 0);
                } else {
                    let (_, name, ty) = PARTS[index];
                    if index < 3 {
                        c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
                        let msg = literal!(format!("{name} cannot be set to null."));
                        let exception = if index == 2 {
                            Builtin::NullPointerException
                        } else {
                            Builtin::Desktop(crate::wasm::bytecode::desktop::Class::IllegalComponentStateException)
                        };
                        exceptions::throw_new_with_message(l.exception(exception), msg, &mut c);
                        c.push(End);
                    }
                    c.push(LocalGet(0));
                    if matches!(index, 0 | 3) {
                        part!(1, 0);
                    } else {
                        c.push(LocalGet(0));
                    }
                    if matches!(index, 0 | 3) {
                        let id = l.classes.load(LAYERS)?;
                        let layer = l
                            .field(
                                class,
                                m,
                                &FieldRef {
                                    class: LAYERS.into(),
                                    name: "FRAME_CONTENT_LAYER".into(),
                                    descriptor: "Ljava/lang/Integer;".into(),
                                },
                                true,
                                false,
                            )?
                            .index;
                        c.extend([Call(l.initialize(id)), GlobalGet(layer)]);
                    } else {
                        c.push(RefNull(NULL_REF));
                    }
                    c.extend([
                        I32Const(slot(l, class, m, ROOT, name, ty)? as i32),
                        literal!(name),
                        I32Const(if prop == "JMenuBar" { 5 } else { index as i32 }),
                        LocalGet(1),
                    ]);
                    refs!([
                        (AWT, "getParent", PARENT),
                        (CONT, "remove", "(Ljava/awt/Component;)V"),
                        (AWT, "isVisible", "()Z"),
                        (AWT, "setVisible", "(Z)V"),
                        (CONT, "add", "(Ljava/awt/Component;I)Ljava/awt/Component;"),
                        (CONT, "add", "(Ljava/awt/Component;Ljava/lang/Object;)V"),
                        (COMPONENT, "updateUI", "()V"),
                        (AWT, "repaint", "()V"),
                        (
                            COMPONENT,
                            "firePropertyChange",
                            "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                        )
                    ]);
                    c.push(Call(l.import(Import::SwingRootReplace)));
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
