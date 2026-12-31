//! Guest menu references and AWT child access for MenuHierarchy.
use super::*;
use crate::java::classfile::swing::{
    component::{ABSTRACT_BUTTON, MENU_ITEM, POPUP_MENU, POPUP_SEPARATOR},
    menu::*,
    root::MENU as BAR,
};
const CONT: &str = "java/awt/Container";
const AWT: &str = "java/awt/Component";
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    let popup = slot(l, class, m, SUBMENU, "popupMenu", POPUP_TYPE)?;
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! literal {
        ($v:expr) => {
            Call(l.string_literal(&$v.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! ensure {
        () => {
            c.extend([LocalGet(0), call!(SUBMENU, "getPopupMenu", GET_POPUP)])
        };
    }
    macro_rules! check {
        ($arg:expr,$msg:expr) => {{
            c.extend([LocalGet($arg), I32Const(0), I32LtS, If(EMPTY)]);
            let msg = literal!($msg);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                msg,
                &mut c,
            );
            c.push(End);
        }};
    }
    match key {
        "<init>" => {
            let id = l.classes.load(MENU_ITEM)?;
            let init = l
                .construct(
                    class,
                    &method(MENU_ITEM, key, "(Ljava/lang/String;)V"),
                    id,
                    class,
                )?
                .context("menu item constructor")?;
            // JMenu explicitly initializes this field to null after JMenuItem's
            // virtual setModel. Only later replacements can detach their listener.
            let listener = slot(l, class, m, SUBMENU, "menuChangeListener", CHANGE_TYPE)?;
            let delay = slot(l, class, m, SUBMENU, "delay", "I")?;
            c.extend([
                LocalGet(0),
                if desc.starts_with("(Ljava/lang/String;") {
                    LocalGet(1)
                } else {
                    literal!("")
                },
                Call(init),
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, listener),
                LocalGet(0),
                cast(class),
                I32Const(200),
                store(class, delay),
            ]);
            if desc == "(Ljavax/swing/Action;)V" {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(ABSTRACT_BUTTON, "setAction", desc),
                ]);
            }
        }
        "setModel" => {
            let idx = slot(l, class, m, SUBMENU, "menuChangeListener", CHANGE_TYPE)?;
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(ABSTRACT_BUTTON, "getModel", "()Ljavax/swing/ButtonModel;"),
                LocalSet(2),
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(MENU_ITEM, key, desc), false)?
                        .0,
                ),
                LocalGet(2),
                RefIsNull,
            ]);
            field(class, idx, 0, &mut c);
            c.extend([RefIsNull, I32Or, I32Eqz, If(EMPTY), LocalGet(2)]);
            field(class, idx, 0, &mut c);
            c.extend([
                Call(
                    l.virtual_call(
                        class,
                        &method(
                            BUTTON_API,
                            "removeChangeListener",
                            "(Ljavax/swing/event/ChangeListener;)V",
                        ),
                        true,
                    )?
                    .0,
                ),
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, idx),
                End,
            ]);
            let id = l.allocate(class, MENU_CHANGE)?;
            let init = l
                .construct(
                    class,
                    &method(MENU_CHANGE, "<init>", "(Ljavax/swing/JMenu;)V"),
                    id,
                    id,
                )?
                .context("menu change listener")?;
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                l.new_object(id),
                LocalTee(3),
                LocalGet(0),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(3),
                store(class, idx),
                LocalGet(1),
                LocalGet(3),
                Call(
                    l.virtual_call(
                        class,
                        &method(
                            BUTTON_API,
                            "addChangeListener",
                            "(Ljavax/swing/event/ChangeListener;)V",
                        ),
                        true,
                    )?
                    .0,
                ),
                End,
            ]);
        }
        "updateUI" => {
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(MENU_ITEM, key, desc), false)?
                        .0,
                ),
            ]);
            field(class, popup, 0, &mut c);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            field(class, popup, 0, &mut c);
            c.extend([call!(POPUP_MENU, key, desc), End]);
        }
        "isSelected" | "setSelected" => {
            locals.push(PAYLOAD);
            let tmp = if key == "setSelected" { 2 } else { 1 };
            c.extend([
                LocalGet(0),
                call!(ABSTRACT_BUTTON, "getModel", "()Ljavax/swing/ButtonModel;"),
                LocalTee(tmp),
                Call(
                    l.virtual_call(class, &method(BUTTON_API, "isSelected", "()Z"), true)?
                        .0,
                ),
            ]);
            if key == "setSelected" {
                c.extend([
                    LocalGet(1),
                    I32Ne,
                    If(EMPTY),
                    LocalGet(tmp),
                    LocalGet(1),
                    Call(
                        l.virtual_call(class, &method(BUTTON_API, key, desc), true)?
                            .0,
                    ),
                    End,
                ]);
            }
        }
        "getUIClassID" => c.push(literal!("MenuUI")),
        "isTearOff" | "setAccelerator" => {
            let msg = literal!(if key == "isTearOff" {
                "boolean isTearOff() {} not yet implemented"
            } else {
                "setAccelerator() is not defined for JMenu.  Use setMnemonic() instead."
            });
            exceptions::throw_new_with_message(l.exception(Builtin::Error), msg, &mut c);
        }
        "getDelay" | "setDelay" => {
            let delay = slot(l, class, m, SUBMENU, "delay", "I")?;
            if key == "getDelay" {
                field(class, delay, 0, &mut c);
            } else {
                check!(1, "Delay must be a positive integer");
                c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, delay)]);
            }
        }
        "getComponent" => c.push(LocalGet(0)),
        "isTopLevelMenu" => c.extend([
            LocalGet(0),
            call!(AWT, "getParent", "()Ljava/awt/Container;"),
            RefTestNonNull(HeapType::Concrete(l.classes.load(BAR)?)),
        ]),
        "createWinListener" => {
            let id = l.allocate(class, WIN_LISTENER)?;
            let init = l
                .construct(class, &method(WIN_LISTENER, "<init>", WIN_INIT), id, id)?
                .context("popup window listener")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(2),
                LocalGet(0),
                LocalGet(1),
                Call(init),
                LocalGet(2),
            ]);
        }
        "attachPopup" => {
            let listener = slot(l, class, m, SUBMENU, "popupListener", WIN_TYPE)?;
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(0),
                LocalGet(1),
                call!(SUBMENU, "createWinListener", WIN_FACTORY),
                store(class, listener),
            ]);
        }
        "setComponentOrientation" | "applyComponentOrientation" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(MENU_ITEM, key, desc), false)?
                        .0,
                ),
            ]);
            field(class, popup, 0, &mut c);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            if key == "applyComponentOrientation" {
                locals.extend([ValType::I32, ValType::I32]);
                c.extend([
                    LocalGet(0),
                    call!(SUBMENU, "getMenuComponentCount", "()I"),
                    LocalSet(2),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(3),
                    LocalGet(2),
                    I32GeS,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(3),
                    call!(SUBMENU, "getMenuComponent", "(I)Ljava/awt/Component;"),
                    LocalGet(1),
                    call!(AWT, key, desc),
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                ]);
            }
            field(class, popup, 0, &mut c);
            c.extend([
                LocalGet(1),
                call!(AWT, "setComponentOrientation", desc),
                End,
            ]);
        }
        "newPopup" => {
            let id = l.allocate(class, POPUP_MENU)?;
            let init = l
                .construct(class, &method(POPUP_MENU, "<init>", "()V"), id, id)?
                .context("menu popup constructor")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(1),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, popup),
                LocalGet(1),
            ]);
        }
        "getPopupMenu" | "isMenuComponent" | "menuSelectionChanged" => {
            c.push(LocalGet(0));
            field(class, popup, 0, &mut c);
            match key {
                "getPopupMenu" => c.extend([I32Const(0), RefNull(NULL_REF)]),
                "isMenuComponent" => c.extend([I32Const(1), LocalGet(1)]),
                _ => c.extend([I32Const(2), LocalGet(1), I32Add, RefNull(NULL_REF)]),
            }
            for ty in [SUBMENU, POPUP_MENU] {
                let id = l.classes.load(ty)?;
                c.push(Call(l.class_mirror(id).1));
            }
            c.push(RefFunc(
                l.special_call(class, &method(SUBMENU, "newPopup", GET_POPUP), false)?
                    .0,
            ));
            c.push(RefFunc(
                l.special_call(
                    class,
                    &method(SUBMENU, "attachPopup", "(Ljavax/swing/JPopupMenu;)V"),
                    false,
                )?
                .0,
            ));
            for (ty, k, d) in [
                (POPUP_MENU, "getInvoker", "()Ljava/awt/Component;"),
                (POPUP_MENU, "setInvoker", "(Ljava/awt/Component;)V"),
                (AWT, "isVisible", "()Z"),
                (ABSTRACT_BUTTON, "setSelected", "(Z)V"),
                ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                (SUBMENU, "getMenuComponents", "()[Ljava/awt/Component;"),
                (SUBMENU, "isMenuComponent", "(Ljava/awt/Component;)Z"),
            ] {
                c.push(RefFunc(l.virtual_call(class, &method(ty, k, d), false)?.0));
            }
            c.push(Call(l.import(Import::SwingMenuHierarchy)));
            if key == "getPopupMenu" {
                locals.push(PAYLOAD);
                c.extend([LocalSet(1), Drop, LocalGet(1)]);
            } else {
                c.push(Drop);
                if key == "menuSelectionChanged" {
                    c.push(Drop)
                }
            }
        }
        "setPopupMenuVisible" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(SUBMENU, "isPopupMenuVisible", "()Z"),
                LocalGet(1),
                I32Eq,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                LocalGet(0),
                call!(AWT, "isEnabled", "()Z"),
                I32Eqz,
                I32And,
                If(EMPTY),
                Return,
                End,
            ]);
            ensure!();
            c.extend([
                LocalSet(2),
                LocalGet(1),
                If(EMPTY),
                LocalGet(0),
                call!(AWT, "isShowing", "()Z"),
                If(EMPTY),
            ]);
            field(
                class,
                slot(
                    l,
                    class,
                    m,
                    SUBMENU,
                    "customMenuLocation",
                    "Ljava/awt/Point;",
                )?,
                0,
                &mut c,
            );
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(SUBMENU, "getPopupMenuOrigin", "()Ljava/awt/Point;"),
                LocalSet(3),
                End,
                LocalGet(2),
                LocalGet(0),
            ]);
            for key in ["x", "y"] {
                field(
                    l.classes.load("java/awt/Point")?,
                    slot(l, class, m, "java/awt/Point", key, "I")?,
                    3,
                    &mut c,
                );
            }
            c.extend([
                call!(POPUP_MENU, "show", "(Ljava/awt/Component;II)V"),
                Return,
                End,
                End,
                LocalGet(2),
                I32Const(0),
                call!(POPUP_MENU, "setVisible", "(Z)V"),
            ]);
        }
        "setMenuLocation" | "getPopupMenuOrigin" => {
            let point = "java/awt/Point";
            let dim = "java/awt/Dimension";
            let id = l.allocate(class, point)?;
            let init = l
                .construct(class, &method(point, "<init>", "(II)V"), id, id)?
                .context("popup origin")?;
            if key == "setMenuLocation" {
                locals.push(PAYLOAD);
                let custom = slot(
                    l,
                    class,
                    m,
                    SUBMENU,
                    "customMenuLocation",
                    "Ljava/awt/Point;",
                )?;
                c.extend([
                    l.new_object(id),
                    LocalTee(3),
                    LocalGet(1),
                    LocalGet(2),
                    Call(init),
                    LocalGet(0),
                    cast(class),
                    LocalGet(3),
                    store(class, custom),
                ]);
                field(class, popup, 0, &mut c);
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(1),
                    LocalGet(2),
                    call!(POPUP_MENU, "setLocation", "(II)V"),
                    End,
                ]);
            } else {
                use crate::java::classfile::swing::laf::{GET_LAF, MANAGER, METAL};
                locals.extend([
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    ValType::I32,
                    ValType::I32,
                ]);
                ensure!();
                c.extend([
                    LocalTee(1),
                    call!(AWT, "getSize", "()Ljava/awt/Dimension;"),
                    LocalSet(2),
                ]);
                field(
                    l.classes.load(dim)?,
                    slot(l, class, m, dim, "width", "I")?,
                    2,
                    &mut c,
                );
                c.extend([
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                    LocalSet(2),
                    End,
                    LocalGet(0),
                    call!(AWT, "getLocationOnScreen", "()Ljava/awt/Point;"),
                    LocalSet(3),
                    Call(l.call(
                        class,
                        &method(
                            "java/awt/Toolkit",
                            "getDefaultToolkit",
                            "()Ljava/awt/Toolkit;",
                        ),
                        false,
                    )?),
                    call!(
                        "java/awt/Toolkit",
                        "getScreenSize",
                        "()Ljava/awt/Dimension;"
                    ),
                    LocalSet(4),
                ]);
                for name in ["x", "y"] {
                    field(id, slot(l, class, m, point, name, "I")?, 3, &mut c);
                }
                for name in ["getWidth", "getHeight"] {
                    c.extend([LocalGet(0), call!(AWT, name, "()I")]);
                }
                for local in [2, 4] {
                    if local == 4 {
                        c.extend([I32Const(0), I32Const(0)]);
                    }
                    for name in ["width", "height"] {
                        field(
                            l.classes.load(dim)?,
                            slot(l, class, m, dim, name, "I")?,
                            local,
                            &mut c,
                        );
                    }
                }
                c.extend([
                    LocalGet(0),
                    call!(AWT, "getParent", "()Ljava/awt/Container;"),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(POPUP_MENU)?)),
                    LocalGet(0),
                    call!(
                        AWT,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                    Call(l.call(class, &method(MANAGER, "getLookAndFeel", GET_LAF), false)?),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(METAL)?)),
                    Call(l.import(Import::SwingPopupOrigin)),
                    LocalSet(6),
                    LocalSet(5),
                    l.new_object(id),
                    LocalTee(1),
                    LocalGet(5),
                    LocalGet(6),
                    Call(init),
                    LocalGet(1),
                ]);
            }
        }
        "isPopupMenuVisible" => {
            ensure!();
            c.push(call!(AWT, "isVisible", "()Z"));
        }
        "getSubElements" => {
            let id = l.classes.load(MENU_PATH)?;
            locals.push(PAYLOAD);
            field(class, popup, 0, &mut c);
            c.extend([
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                l.new_array(id),
                Return,
                End,
                I32Const(1),
                l.new_array(id),
                LocalTee(1),
                cast(id),
                I32Const(0),
            ]);
            field(class, popup, 0, &mut c);
            c.extend([ArraySet(id), LocalGet(1)]);
        }
        "getItemCount" => c.extend([LocalGet(0), call!(SUBMENU, "getMenuComponentCount", "()I")]),
        "getItem" => {
            check!(1, "index less than zero.");
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(SUBMENU, "getMenuComponent", "(I)Ljava/awt/Component;"),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(MENU_ITEM)?)),
                If(EMPTY),
                LocalGet(2),
                Return,
                End,
                RefNull(NULL_REF),
            ]);
        }
        "getMenuComponentCount"
        | "getMenuComponents"
        | "getMenuComponent"
        | "remove"
        | "removeAll" => {
            if key == "remove" && desc == "(I)V" {
                check!(1, "index less than zero.");
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(SUBMENU, "getItemCount", "()I"),
                    I32GtS,
                    If(EMPTY),
                ]);
                let msg = literal!("index greater than the number of items.");
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    msg,
                    &mut c,
                );
                c.push(End);
            }
            field(class, popup, 0, &mut c);
            c.extend([RefIsNull, If(EMPTY)]);
            match key {
                "getMenuComponents" => {
                    let id = l.classes.load("[Ljava/awt/Component;")?;
                    c.extend([I32Const(0), l.new_array(id)]);
                }
                "getMenuComponentCount" => c.push(I32Const(0)),
                "getMenuComponent" => c.push(RefNull(NULL_REF)),
                _ => (),
            }
            c.extend([Return, End]);
            field(class, popup, 0, &mut c);
            if !desc.starts_with("()") {
                c.push(LocalGet(1));
            }
            let sig = if desc == "(Ljavax/swing/JMenuItem;)V" {
                "(Ljava/awt/Component;)V"
            } else {
                desc
            };
            c.push(call!(CONT, &key.replace("Menu", ""), sig));
        }
        "addImpl" => {
            ensure!();
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                call!(CONT, "add", desc),
            ]);
        }
        "addSeparator" | "add" => {
            ensure!();
            let count = l.signature(desc)?.params.len() as u32;
            c.extend((1..=count).map(LocalGet));
            c.push(call!(POPUP_MENU, key, desc));
        }
        "insertSeparator" | "insert" => {
            let sep = key == "insertSeparator";
            let idx = if sep { 1 } else { 2 };
            check!(idx, "index less than zero.");
            ensure!();
            let tmp = idx + 1;
            if desc.starts_with("(Ljavax/swing/JMenuItem;") {
                c.push(LocalGet(1));
            } else {
                let (ty, sig) = if sep {
                    (POPUP_SEPARATOR, "()V")
                } else if desc.starts_with("(Ljava/lang/String;") {
                    (MENU_ITEM, "(Ljava/lang/String;)V")
                } else {
                    (MENU_ITEM, "(Ljavax/swing/Action;)V")
                };
                let id = l.allocate(class, ty)?;
                let init = l
                    .construct(class, &method(ty, "<init>", sig), id, id)?
                    .context("menu insertion")?;
                locals.push(PAYLOAD);
                c.extend([l.new_object(id), LocalTee(tmp)]);
                if !sep {
                    c.push(LocalGet(1));
                }
                c.extend([Call(init), LocalGet(tmp)]);
            }
            c.extend([
                LocalGet(idx),
                call!(POPUP_MENU, "insert", "(Ljava/awt/Component;I)V"),
            ]);
            if desc.ends_with("JMenuItem;") {
                c.push(LocalGet(if desc.starts_with("(Ljavax/swing/JMenuItem;") {
                    1
                } else {
                    tmp
                }));
            }
        }
        _ => bail!("unknown menu method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn changed<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let menu = slot(l, class, m, MENU_CHANGE, "menu", "Ljavax/swing/JMenu;")?;
    if m.name == "<init>" {
        c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, menu)]);
    } else {
        let selected = slot(l, class, m, MENU_CHANGE, "selected", "Z")?;
        locals.push(ValType::I32);
        c.extend([
            LocalGet(1),
            Call(
                l.virtual_call(
                    class,
                    &method(
                        "javax/swing/event/ChangeEvent",
                        "getSource",
                        "()Ljava/lang/Object;",
                    ),
                    false,
                )?
                .0,
            ),
            Call(
                l.virtual_call(class, &method(BUTTON_API, "isSelected", "()Z"), true)?
                    .0,
            ),
            LocalTee(2),
        ]);
        field(class, selected, 0, &mut c);
        c.extend([I32Ne, If(EMPTY), LocalGet(2), If(EMPTY)]);
        field(class, menu, 0, &mut c);
        c.extend([
            Call(
                l.virtual_call(class, &method(SUBMENU, "fireMenuSelected", "()V"), false)?
                    .0,
            ),
            Else,
        ]);
        field(class, menu, 0, &mut c);
        c.extend([
            Call(
                l.virtual_call(class, &method(SUBMENU, "fireMenuDeselected", "()V"), false)?
                    .0,
            ),
            End,
            LocalGet(0),
            cast(class),
            LocalGet(2),
            store(class, selected),
            End,
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn factory<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    use crate::java::classfile::swing::component::{ACTION_RELAY, MAKE_RELAY, SET_ACTION};
    let owner = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    if owner == WIN_LISTENER {
        let menu = slot(l, class, m, owner, "menu", "Ljavax/swing/JMenu;")?;
        if m.name == "<init>" {
            let popup = slot(l, class, m, owner, "popupMenu", POPUP_TYPE)?;
            let adapter = "java/awt/event/WindowAdapter";
            let id = l.classes.load(adapter)?;
            if let Some(init) = l.construct(class, &method(adapter, "<init>", "()V"), id, class)? {
                c.extend([LocalGet(0), Call(init)]);
            }
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, menu),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, popup),
            ]);
        } else {
            field(class, menu, 0, &mut c);
            c.extend([I32Const(0), call!(SUBMENU, "setSelected", "(Z)V")]);
        }
    } else if matches!(owner, ACTION_MENU_ITEM | ACTION_POPUP_ITEM) {
        let parent = if owner == ACTION_MENU_ITEM {
            SUBMENU
        } else {
            POPUP_MENU
        };
        let idx = slot(l, class, m, owner, "owner", &format!("L{parent};"))?;
        if m.name == "<init>" {
            let id = l.classes.load(MENU_ITEM)?;
            let init = l
                .construct(class, &method(MENU_ITEM, "<init>", "()V"), id, class)?
                .context("action menu item")?;
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, idx),
                LocalGet(0),
                Call(init),
            ]);
        } else {
            locals.push(PAYLOAD);
            field(class, idx, 0, &mut c);
            c.extend([
                LocalGet(0),
                call!(parent, "createActionChangeListener", LISTENER_FACTORY),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(
                        class,
                        &method(
                            ABSTRACT_BUTTON,
                            "createActionPropertyChangeListener",
                            MAKE_RELAY,
                        ),
                        false,
                    )?
                    .0,
                ),
                LocalSet(2),
                End,
                LocalGet(2),
            ]);
        }
    } else {
        locals.push(PAYLOAD);
        match m.name.as_str() {
            "createActionChangeListener" => {
                let id = l.allocate(class, ACTION_RELAY)?;
                let button = slot(
                    l,
                    id,
                    m,
                    ACTION_RELAY,
                    "button",
                    "Ljavax/swing/AbstractButton;",
                )?;
                c.extend([
                    l.new_object(id),
                    LocalTee(2),
                    cast(id),
                    LocalGet(1),
                    store(id, button),
                    LocalGet(2),
                ]);
            }
            "createActionComponent" => {
                let ty = if owner == SUBMENU {
                    ACTION_MENU_ITEM
                } else {
                    ACTION_POPUP_ITEM
                };
                let id = l.allocate(class, ty)?;
                let init = l
                    .construct(
                        class,
                        &method(ty, "<init>", &format!("(L{owner};)V")),
                        id,
                        id,
                    )?
                    .context("action menu item factory")?;
                c.extend([
                    l.new_object(id),
                    LocalTee(2),
                    LocalGet(0),
                    Call(init),
                    LocalGet(2),
                ]);
            }
            "add" => c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(owner, "createActionComponent", ACTION_FACTORY),
                LocalTee(2),
                LocalGet(1),
                call!(ABSTRACT_BUTTON, "setAction", SET_ACTION),
                LocalGet(0),
                LocalGet(2),
                call!(
                    owner,
                    "add",
                    "(Ljavax/swing/JMenuItem;)Ljavax/swing/JMenuItem;"
                ),
                Drop,
                LocalGet(2),
            ]),
            _ => bail!("unknown menu factory method {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
