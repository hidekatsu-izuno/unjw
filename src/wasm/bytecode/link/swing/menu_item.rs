//! Map guest menu input events and listener snapshots to the Rust dispatcher.
use super::*;
use crate::java::classfile::swing::{
    component::{ABSTRACT_BUTTON, COMPONENT, GET_MODEL, MENU_ITEM},
    menu::*,
};
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let key = m.name.as_str();
    let mut locals = vec![];
    let mouse = key.contains("Mouse");
    let menu = m.class == SUBMENU;
    let popup = m.class == crate::java::classfile::swing::component::POPUP_MENU
        && key.contains("PopupMenu");
    let manager = m.class == MENUS;
    let (kind, events, ty, base) = if manager {
        ("Change", ITEM_KEY, "javax/swing/event/ChangeEvent", "")
    } else if menu {
        ("Menu", ITEM_KEY, MENU_EVENT, "")
    } else if popup {
        ("PopupMenu", ITEM_KEY, POPUP_EVENT, "")
    } else if mouse {
        ("MenuDragMouse", ITEM_MOUSE, MOUSE, MOUSE_BASE)
    } else {
        ("MenuKey", ITEM_KEY, KEY, KEY_BASE)
    };
    let listener = format!("javax/swing/event/{kind}Listener");
    let sig = format!("(L{ty};)V");
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! item_call {
        ($name:expr) => {
            if m.class == MENU_ITEM {
                call!(MENU_ITEM, $name, &sig)
            } else {
                Call(
                    l.special_call(class, &method(&m.class, $name, &sig), false)?
                        .0,
                )
            }
        };
    }
    match key {
        "configurePropertiesFromAction" | "actionPropertyChanged" => {
            let changed = key == "actionPropertyChanged";
            let name = l
                .string_literal(
                    &unjw_swing::action::ACCELERATOR_KEY
                        .encode_utf16()
                        .collect::<Vec<_>>(),
                )
                .1;
            if changed {
                c.extend([
                    LocalGet(2),
                    Call(name),
                    RefEq,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    Call(
                        l.special_call(class, &method(ABSTRACT_BUTTON, key, &m.descriptor), false)?
                            .0,
                    ),
                    Return,
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(
                        l.special_call(class, &method(ABSTRACT_BUTTON, key, &m.descriptor), false)?
                            .0,
                    ),
                ]);
            }
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SUBMENU)?)),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(1),
                Call(name),
                Call(
                    l.virtual_call(
                        class,
                        &method(
                            "javax/swing/Action",
                            "getValue",
                            "(Ljava/lang/String;)Ljava/lang/Object;",
                        ),
                        true,
                    )?
                    .0,
                ),
                End,
                call!(MENU_ITEM, "setAccelerator", "(Ljavax/swing/KeyStroke;)V"),
                End,
            ]);
        }
        "setUI" => c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(
                    class,
                    &method(ABSTRACT_BUTTON, "setUI", "(Ljavax/swing/plaf/ButtonUI;)V"),
                    false,
                )?
                .0,
            ),
        ]),
        "setModel" => {
            let model = l.classes.load(BUTTON)?;
            let flag = slot(l, class, m, BUTTON, "menuItem", "Z")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(ABSTRACT_BUTTON, key, &m.descriptor), false)?
                        .0,
                ),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(model)),
                If(EMPTY),
                LocalGet(1),
                cast(model),
                I32Const(1),
                store(model, flag),
                End,
            ]);
        }
        "setEnabled" => {
            c.extend([LocalGet(1), I32Eqz, If(EMPTY)]);
            disabled_navigation(l, class, &mut c)?;
            c.extend([
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                I32Const(0),
                call!(MENU_ITEM, "setArmed", "(Z)V"),
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(ABSTRACT_BUTTON, key, "(Z)V"), false)?
                        .0,
                ),
            ]);
        }
        "getComponent" => c.push(LocalGet(0)),
        "getSubElements" => {
            let id = l.classes.load(MENU_PATH)?;
            c.extend([I32Const(0), l.new_array(id)]);
        }
        "menuSelectionChanged" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(MENU_ITEM, "setArmed", "(Z)V"),
        ]),
        "isArmed" | "setArmed" => {
            let model = "javax/swing/ButtonModel";
            c.extend([LocalGet(0), call!(ABSTRACT_BUTTON, "getModel", GET_MODEL)]);
            if key == "setArmed" {
                locals.push(PAYLOAD);
                c.extend([
                    LocalTee(2),
                    Call(
                        l.virtual_call(class, &method(model, "isArmed", "()Z"), true)?
                            .0,
                    ),
                    LocalGet(1),
                    I32Ne,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(1),
                ]);
            }
            c.push(Call(
                l.virtual_call(class, &method(model, key, &m.descriptor), true)?
                    .0,
            ));
            if key == "setArmed" {
                c.push(End)
            }
        }
        "getAccelerator" | "setAccelerator" => {
            let index = slot(
                l,
                class,
                m,
                MENU_ITEM,
                "accelerator",
                "Ljavax/swing/KeyStroke;",
            )?;
            field(class, index, 0, &mut c);
            if key == "setAccelerator" {
                locals.push(PAYLOAD);
                c.extend([
                    LocalSet(2),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, index),
                    LocalGet(0),
                    call!("java/awt/Component", "repaint", "()V"),
                    LocalGet(0),
                    call!(COMPONENT, "revalidate", "()V"),
                    LocalGet(0),
                    Call(
                        l.string_literal(&"accelerator".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    LocalGet(2),
                ]);
                field(class, index, 0, &mut c);
                c.push(call!(
                    COMPONENT,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ));
            }
        }
        "processKeyEvent" | "processMouseEvent" => {
            let args = if mouse { "IJIIIIIIZ" } else { "IJIIC" };
            let desc = format!("(Ljava/awt/Component;{args}{MENU_PATH}{MENU_MANAGER})V");
            let id = l.allocate(class, ty)?;
            let init = l
                .construct(class, &method(ty, "<init>", &desc), id, id)?
                .context("menu input event")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(id), LocalTee(4)]);
            for (name, d) in [
                ("getComponent", "()Ljava/awt/Component;"),
                ("getID", "()I"),
                ("getWhen", "()J"),
                ("getModifiers", "()I"),
            ] {
                c.extend([LocalGet(1), call!(base, name, d)]);
            }
            if mouse {
                for name in [
                    "getX",
                    "getY",
                    "getXOnScreen",
                    "getYOnScreen",
                    "getClickCount",
                ] {
                    c.extend([LocalGet(1), call!(base, name, "()I")]);
                }
                c.extend([LocalGet(1), call!(base, "isPopupTrigger", "()Z")]);
            } else {
                c.extend([
                    LocalGet(1),
                    call!(base, "getKeyCode", "()I"),
                    LocalGet(1),
                    call!(base, "getKeyChar", "()C"),
                ]);
            }
            c.extend([
                LocalGet(2),
                LocalGet(3),
                Call(init),
                LocalGet(0),
                LocalGet(4),
                item_call!(&format!("process{kind}Event")),
            ]);
            if !mouse {
                c.extend([
                    LocalGet(4),
                    call!(ty, "isConsumed", "()Z"),
                    If(EMPTY),
                    LocalGet(1),
                    call!(base, "consume", "()V"),
                    End,
                ]);
            }
        }
        "processMenuDragMouseEvent" | "processMenuKeyEvent" => {
            let flag = if mouse {
                Some(slot(l, class, m, MENU_ITEM, "dragged", "Z")?)
            } else {
                None
            };
            locals.extend([ValType::I32, ValType::I32]);
            c.extend([
                LocalGet(1),
                call!(base, "getID", "()I"),
                I32Const(i32::from(mouse)),
            ]);
            if let Some(index) = flag {
                field(class, index, 0, &mut c);
            } else {
                c.push(I32Const(0));
            }
            c.extend([
                Call(l.import(Import::SwingMenuInput)),
                LocalSet(2),
                LocalSet(3),
            ]);
            if let Some(index) = flag {
                c.extend([LocalGet(0), cast(class), LocalGet(2), store(class, index)]);
            }
            for (i, suffix) in events.iter().enumerate() {
                c.extend([
                    LocalGet(3),
                    I32Const(i as i32 + 1),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    item_call!(&format!("fire{kind}{suffix}")),
                    End,
                ]);
            }
        }
        _ => {
            let source = if manager { MENUS } else { COMPONENT };
            let cache = if manager {
                Some("changeEvent")
            } else if menu {
                Some("menuEvent")
            } else {
                None
            };
            return super::event_dispatch::bind(
                l,
                class,
                m,
                c,
                source,
                &listener,
                ty,
                menu || popup || manager,
                cache,
            );
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn disabled_navigation<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        Call(
            l.string_literal(
                &"MenuItem.disabledAreNavigable"
                    .encode_utf16()
                    .collect::<Vec<_>>(),
            )
            .1,
        ),
        Call(l.call(
            class,
            &method(
                "javax/swing/UIManager",
                "get",
                "(Ljava/lang/Object;)Ljava/lang/Object;",
            ),
            false,
        )?),
        I32Const(1),
        Call(l.call(
            class,
            &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
            false,
        )?),
        RefEq,
    ]);
    Ok(())
}
