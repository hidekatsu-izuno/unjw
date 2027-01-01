use super::*;
use unjw_swing::api::laf::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];

    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), false)?
                    .0,
            )
        };
    }
    use unjw_swing::api::{
        component::{ABSTRACT_BUTTON, CHECK_ITEM, COMPONENT, RADIO_ITEM},
        menu::{GET_MENU, MENUS, MOUSE, SET_MENU},
    };
    let empty = BlockType::Empty;
    const AWT: &str = "java/awt/Component";
    const ITEM: &str = "Ljavax/swing/JMenuItem;";
    nonnull(0, l, &mut c);
    if owner == BASIC_ITEM {
        let item = slot(l, class, m, owner, "menuItem", ITEM)?;
        locals.extend([PAYLOAD, ValType::I32]);
        // Check and radio items can opt out of dismissing the current menu.
        for (ty, property) in [
            (CHECK_ITEM, "CheckBoxMenuItem.doNotCloseOnMouseClick"),
            (RADIO_ITEM, "RadioButtonMenuItem.doNotCloseOnMouseClick"),
        ] {
            let key = l
                .string_literal(&property.encode_utf16().collect::<Vec<_>>())
                .1;
            field(class, item, 0, &mut c);
            c.extend([
                RefTestNonNull(HeapType::Concrete(l.classes.load(ty)?)),
                If(empty),
            ]);
            field(class, item, 0, &mut c);
            c.extend([
                Call(key),
                invoke!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Boolean")?)),
                If(BlockType::Result(ValType::I32)),
                LocalGet(2),
                invoke!("java/lang/Boolean", "booleanValue", "()Z"),
                Else,
                Call(key),
                Call(l.call(
                    class,
                    &method(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                    false,
                )?),
                End,
                LocalSet(3),
                End,
            ]);
        }
        c.extend([
            LocalGet(3),
            I32Eqz,
            If(empty),
            LocalGet(1),
            RefIsNull,
            If(empty),
            Call(l.call(
                class,
                &method(
                    MENUS,
                    "defaultManager",
                    "()Ljavax/swing/MenuSelectionManager;",
                ),
                false,
            )?),
            LocalSet(1),
            End,
            LocalGet(1),
            invoke!(MENUS, "clearSelectedPath", "()V"),
            End,
        ]);
        field(class, item, 0, &mut c);
        c.extend([I32Const(0), invoke!(ABSTRACT_BUTTON, "doClick", "(I)V")]);
    } else {
        let ui = slot(
            l,
            class,
            m,
            owner,
            "ui",
            "Ljavax/swing/plaf/basic/BasicMenuItemUI;",
        )?;
        let item = slot(l, class, m, owner, "item", ITEM)?;
        if key == "<init>" {
            for (idx, arg) in [(ui, 1), (item, 2)] {
                c.extend([LocalGet(0), cast(class), LocalGet(arg), store(class, idx)]);
            }
        } else {
            locals.extend([ValType::I32, PAYLOAD]);
            let op = match key {
                "menuDragMouseEntered" => 504,
                "menuDragMouseDragged" => 506,
                "menuDragMouseReleased" => 502,
                _ => 505,
            };
            c.push(I32Const(op));
            if op == 502 {
                field(class, item, 0, &mut c);
                c.extend([
                    invoke!(AWT, "isEnabled", "()Z"),
                    LocalGet(1),
                    invoke!(MOUSE, "getX", "()I"),
                    LocalGet(1),
                    invoke!(MOUSE, "getY", "()I"),
                ]);
                for k in ["getWidth", "getHeight"] {
                    field(class, item, 0, &mut c);
                    c.push(invoke!(AWT, k, "()I"));
                }
            } else {
                for _ in 0..5 {
                    c.push(I32Const(0));
                }
            }
            c.extend([
                Call(l.import(Import::SwingMenuDrag)),
                LocalTee(2),
                I32Eqz,
                If(empty),
                Return,
                End,
                LocalGet(1),
                invoke!(
                    MOUSE,
                    "getMenuSelectionManager",
                    "()Ljavax/swing/MenuSelectionManager;"
                ),
                LocalSet(3),
                LocalGet(2),
                I32Const(1),
                I32Eq,
                If(empty),
                LocalGet(3),
                LocalGet(1),
                invoke!(MOUSE, "getPath", GET_MENU),
                invoke!(MENUS, "setSelectedPath", SET_MENU),
                Else,
                LocalGet(2),
                I32Const(2),
                I32Eq,
                If(empty),
                LocalGet(3),
                invoke!(MENUS, "clearSelectedPath", "()V"),
                Else,
            ]);
            field(class, ui, 0, &mut c);
            c.extend([
                LocalGet(3),
                invoke!(
                    BASIC_ITEM,
                    "doClick",
                    "(Ljavax/swing/MenuSelectionManager;)V"
                ),
                End,
                End,
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
