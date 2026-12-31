//! Callback handles for the popup lifecycle and guest AWT coordinate conversion.
use super::*;
use crate::java::classfile::swing::{
    component::{COMPONENT, POPUP_MENU},
    laf::{POPUP, POPUP_UI},
    menu::{MENU_PATH, MENUS, SET_MENU, SUBMENU},
};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const INVOKER: &str = "()Ljava/awt/Component;";
const VISIBLE: &str = "(Z)V";
const POPUP_REF: &str = "Ljavax/swing/Popup;";
const GET: &str = "()Ljavax/swing/Popup;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if key.ends_with("DefaultLightWeightPopupEnabled") {
        let set = key.starts_with("set");
        let global = l
            .field(
                class,
                m,
                &FieldRef {
                    class: POPUP_MENU.into(),
                    name: "defaultHeavy".into(),
                    descriptor: "Z".into(),
                },
                true,
                set,
            )?
            .index;
        if set {
            c.extend([LocalGet(0), I32Eqz, GlobalSet(global)])
        } else {
            c.extend([GlobalGet(global), I32Eqz])
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    let active = slot(l, class, m, POPUP_MENU, "popup", POPUP_REF)?;
    let x = slot(l, class, m, POPUP_MENU, "desiredLocationX", "I")?;
    let y = slot(l, class, m, POPUP_MENU, "desiredLocationY", "I")?;
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! literal {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! boolean {
        () => {
            Call(l.call(
                class,
                &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                false,
            )?)
        };
    }
    match key {
        "pack" => {
            locals.push(PAYLOAD);
            field(class, active, 0, &mut c);
            c.extend([
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
            ]);
            for (dim, k) in [("width", "getWidth"), ("height", "getHeight")] {
                field(
                    l.classes.load("java/awt/Dimension")?,
                    slot(l, class, m, "java/awt/Dimension", dim, "I")?,
                    1,
                    &mut c,
                );
                c.extend([LocalGet(0), call!(AWT, k, "()I"), I32Eq, If(EMPTY)]);
            }
            c.extend([
                LocalGet(0),
                call!(AWT, "validate", "()V"),
                Return,
                End,
                End,
                End,
                LocalGet(0),
                Call(
                    l.special_call(class, &method(POPUP_MENU, "refreshPopup", "()V"), false)?
                        .0,
                ),
            ]);
        }
        "isVisible" => {
            field(class, active, 0, &mut c);
            c.extend([RefIsNull, I32Eqz]);
        }
        "setVisible" | "refreshPopup" => {
            c.extend([
                LocalGet(0),
                I32Const(active as i32),
                if key == "setVisible" {
                    LocalGet(1)
                } else {
                    I32Const(2)
                },
            ]);
            for (ty, k, d) in [
                (POPUP_MENU, "createPopup", GET),
                (POPUP, "show", "()V"),
                (POPUP, "hide", "()V"),
                (POPUP_MENU, "clearPopupSelection", "()V"),
                (POPUP_MENU, "popupPath", VISIBLE),
                (POPUP_MENU, "firePopupMenuWillBecomeVisible", "()V"),
                (POPUP_MENU, "firePopupMenuWillBecomeInvisible", "()V"),
                (POPUP_MENU, "firePopupMenuCanceled", "()V"),
                (POPUP_MENU, "takeCanceled", "()Z"),
                (POPUP_MENU, "notifyVisible", VISIBLE),
            ] {
                let callback = method(ty, k, d);
                c.push(RefFunc(if ty == POPUP_MENU && !k.starts_with("fire") {
                    l.special_call(class, &callback, false)?.0
                } else {
                    l.virtual_call(class, &callback, false)?.0
                }));
            }
            c.push(Call(l.import(Import::SwingPopupLifecycle)));
        }
        "clearPopupSelection" => c.extend([
            LocalGet(0),
            call!(
                POPUP_MENU,
                "getSelectionModel",
                "()Ljavax/swing/SingleSelectionModel;"
            ),
            Call(
                l.virtual_call(
                    class,
                    &method("javax/swing/SingleSelectionModel", "clearSelection", "()V"),
                    true,
                )?
                .0,
            ),
        ]),
        "notifyVisible" => c.extend([
            LocalGet(0),
            literal!("visible"),
            LocalGet(1),
            I32Eqz,
            boolean!(),
            LocalGet(1),
            boolean!(),
            call!(
                COMPONENT,
                "firePropertyChange",
                "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
            ),
        ]),
        "takeCanceled" => {
            let name = "JPopupMenu.firePopupMenuCanceled";
            c.extend([
                LocalGet(0),
                literal!(name),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                I32Const(1),
                boolean!(),
                RefEq,
                If(BlockType::Result(ValType::I32)),
                LocalGet(0),
                literal!(name),
                I32Const(0),
                boolean!(),
                call!(
                    COMPONENT,
                    "putClientProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
                I32Const(1),
                Else,
                I32Const(0),
                End,
            ]);
        }
        "createPopup" => {
            c.extend([
                LocalGet(0),
                call!(POPUP_MENU, "getUI", "()Ljavax/swing/plaf/PopupMenuUI;"),
                LocalGet(0),
            ]);
            for index in [x, y] {
                field(class, index, 0, &mut c);
            }
            c.push(call!(
                POPUP_UI,
                "getPopup",
                "(Ljavax/swing/JPopupMenu;II)Ljavax/swing/Popup;"
            ));
        }
        "popupPath" | "menuSelectionChanged" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(POPUP_MENU, "getInvoker", INVOKER),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SUBMENU)?)),
                If(EMPTY),
            ]);
            if key == "menuSelectionChanged" {
                c.extend([
                    LocalGet(2),
                    LocalGet(1),
                    call!(SUBMENU, "setPopupMenuVisible", VISIBLE),
                    Else,
                    LocalGet(1),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    I32Const(0),
                    call!(POPUP_MENU, "setVisible", VISIBLE),
                    End,
                    End,
                ]);
            } else {
                let array = l.classes.load(MENU_PATH)?;
                locals.push(PAYLOAD);
                c.extend([
                    Return,
                    End,
                    Call(l.call(
                        class,
                        &method(
                            MENUS,
                            "defaultManager",
                            "()Ljavax/swing/MenuSelectionManager;",
                        ),
                        false,
                    )?),
                    LocalSet(2),
                    LocalGet(1),
                    If(EMPTY),
                    I32Const(1),
                    l.new_array(array),
                    LocalTee(3),
                    cast(array),
                    I32Const(0),
                    LocalGet(0),
                    ArraySet(array),
                    LocalGet(2),
                    LocalGet(3),
                    call!(MENUS, "setSelectedPath", SET_MENU),
                    Else,
                    LocalGet(2),
                    call!(MENUS, "clearSelectedPath", "()V"),
                    End,
                ]);
            }
        }
        "setLocation" => {
            field(class, x, 0, &mut c);
            c.extend([LocalGet(1), I32Ne]);
            field(class, y, 0, &mut c);
            c.extend([LocalGet(2), I32Ne, I32Or]);
            for (idx, arg) in [(x, 1), (y, 2)] {
                c.extend([LocalGet(0), cast(class), LocalGet(arg), store(class, idx)]);
            }
            field(class, active, 0, &mut c);
            c.extend([
                RefIsNull,
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(0),
                Call(
                    l.special_call(class, &method(POPUP_MENU, "refreshPopup", "()V"), false)?
                        .0,
                ),
                End,
            ]);
        }
        "show" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(POPUP_MENU, "setInvoker", "(Ljava/awt/Component;)V"),
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                call!(AWT, "getLocationOnScreen", "()Ljava/awt/Point;"),
                LocalSet(4),
            ]);
            for name in ["x", "y"] {
                field(
                    l.classes.load("java/awt/Point")?,
                    slot(l, class, m, "java/awt/Point", name, "I")?,
                    4,
                    &mut c,
                );
            }
            c.extend([
                LocalGet(2),
                LocalGet(3),
                Call(l.import(Import::SwingPopupPosition)),
                LocalSet(3),
                LocalSet(2),
                End,
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                call!(POPUP_MENU, "setLocation", "(II)V"),
                LocalGet(0),
                I32Const(1),
                call!(POPUP_MENU, "setVisible", VISIBLE),
            ]);
        }
        _ => bail!("unknown popup callback {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
