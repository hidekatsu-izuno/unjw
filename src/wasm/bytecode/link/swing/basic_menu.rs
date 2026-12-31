use super::*;
use crate::java::classfile::swing::laf::*;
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
    macro_rules! manager {
        ($key:expr,$desc:expr) => {
            Call(l.call(class, &method(MANAGER, $key, $desc), false)?)
        };
    }

    use crate::java::classfile::swing::{
        component::{ABSTRACT_BUTTON, MENU_ITEM},
        menu::{GET_MENU, MENUS, MOUSE, SET_MENU},
    };
    let empty = BlockType::Empty;
    const AWT: &str = "java/awt/Component";
    const ITEM: &str = "Ljavax/swing/JMenuItem;";
    const DRAG: &str = "Ljavax/swing/event/MenuDragMouseListener;";
    nonnull(0, l, &mut c);
    if owner == BASIC_ITEM {
        let item = slot(l, class, m, owner, "menuItem", ITEM)?;
        let handler = slot(l, class, m, owner, "menuDragMouseListener", DRAG)?;
        let old = slot(l, class, m, owner, "oldBorderPainted", "Z")?;
        match key {
            "installUI" => {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, item),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    invoke!(ABSTRACT_BUTTON, "isBorderPainted", "()Z"),
                    store(class, old),
                ]);
                c.extend([
                    LocalGet(1),
                    manager!("getLookAndFeel", GET_LAF),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(METAL)?)),
                    invoke!(ABSTRACT_BUTTON, "setBorderPainted", "(Z)V"),
                ]);
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(0),
                    LocalGet(1),
                    invoke!(owner, "createMenuDragMouseListener", CREATE_MENU_DRAG),
                    store(class, handler),
                ]);
            }
            "uninstallUI" => {
                c.push(LocalGet(1));
                field(class, old, 0, &mut c);
                c.push(invoke!(ABSTRACT_BUTTON, "setBorderPainted", "(Z)V"));
            }
            "createMenuDragMouseListener" => {
                let id = l.allocate(class, MENU_DRAG)?;
                let init = l
                    .construct(class, &method(MENU_DRAG, "<init>", DRAG_INIT), id, id)?
                    .context("menu drag listener")?;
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
            _ => {
                c.extend([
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
                ]);
                field(class, item, 0, &mut c);
                c.extend([I32Const(0), invoke!(ABSTRACT_BUTTON, "doClick", "(I)V")]);
            }
        }
        if matches!(key, "installUI" | "uninstallUI") {
            field(class, handler, 0, &mut c);
            c.extend([RefIsNull, I32Eqz, If(empty), LocalGet(1)]);
            field(class, handler, 0, &mut c);
            c.extend([
                invoke!(
                    MENU_ITEM,
                    if key == "installUI" {
                        "addMenuDragMouseListener"
                    } else {
                        "removeMenuDragMouseListener"
                    },
                    "(Ljavax/swing/event/MenuDragMouseListener;)V"
                ),
                End,
            ]);
            if key == "uninstallUI" {
                for index in [item, handler] {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        RefNull(NULL_REF),
                        store(class, index),
                    ]);
                }
            }
        }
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
    return Ok(Body::new(locals, c));
}
