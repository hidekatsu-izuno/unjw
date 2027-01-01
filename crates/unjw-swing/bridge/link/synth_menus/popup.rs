//! BasicPopupMenuUI listener ownership, local maps and menu mnemonics.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    action::{ACTION, STROKE},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
    menu::{GET_MENU, GET_POPUP, KEY, KEY_BASE, MENU_PATH, MENUS, SET_MENU, SUBMENU},
};
const MANAGER_GET: &str = "()Ljavax/swing/MenuSelectionManager;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! utility {
        ($i:expr) => {
            stat!(UTILITIES, UI_METHODS[$i].0, UI_METHODS[$i].1)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! popup {
        () => {
            get!("popupMenu", menu_api::POPUP_TYPE)
        };
    }
    macro_rules! new{($o:expr,$i:expr,$d:expr $(,$v:expr)*)=>{{
let id=l.allocate(class,$o)?;let init=l.construct(class,&method($o,"<init>",$d),id,id)?.context("popup helper")?;
c.extend([l.new_object(id),LocalTee($i),$($v,)*Call(init)]);
}};}
    match k {
        "<init>" if matches!(n, sm::LAYOUT | sm::ACTION) => {
            let parent = if n == sm::LAYOUT { ui::LAYOUT } else { ACTION };
            let id = l.classes.load(parent)?;
            let init = l
                .construct(class, &method(parent, k, d), id, class)?
                .context("popup superclass")?;
            c.extend([LocalGet(0), LocalGet(1)]);
            if n == sm::LAYOUT {
                c.push(LocalGet(2));
            }
            c.push(Call(init));
        }
        "<init>" => put!("owner", sm::OWNER, LocalGet(1)),
        "installUI" | "uninstallUI" => {
            let add = k == "installUI";
            if add {
                put!("popupMenu", menu_api::POPUP_TYPE, LocalGet(1));
            }
            let prefix = if add { "install" } else { "uninstall" };
            for suffix in ["Defaults", "Listeners", "KeyboardActions"] {
                c.extend([LocalGet(0), call!(n, &format!("{prefix}{suffix}"), "()V")]);
            }
            if !add {
                put!("popupMenu", menu_api::POPUP_TYPE, RefNull(NULL_REF));
            }
        }
        "installListeners" | "uninstallListeners" => {
            let add = k == "installListeners";
            locals.push(PAYLOAD);
            for (name, kind, ty, listener) in sm::LISTENERS {
                get!(name, ty);
                c.extend([RefIsNull, If(E)]);
                if add {
                    new!(listener, 1, sm::INIT, LocalGet(0));
                    put!(name, ty, LocalGet(1));
                    c.push(End);
                } else {
                    c.push(Else);
                }
                popup!();
                get!(name, ty);
                c.push(call!(
                    POPUP,
                    &format!("{}{kind}Listener", if add { "add" } else { "remove" }),
                    &format!("({ty})V")
                ));
                if !add {
                    c.push(End);
                }
            }
        }
        "installKeyboardActions" => {
            locals.extend([PAYLOAD; 3]);
            new!("javax/swing/plaf/InputMapUIResource", 1, "()V");
            new!("javax/swing/plaf/ActionMapUIResource", 2, "()V");
            new!(sm::ACTION, 3, "(Ljava/lang/String;)V", lit(l, "cancel"));
            c.extend([
                LocalGet(1),
                I32Const(27),
                I32Const(0),
                I32Const(0),
                stat!(STROKE, "getKeyStroke", "(IIZ)Ljavax/swing/KeyStroke;"),
                lit(l, "cancel"),
                call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                LocalGet(2),
                lit(l, "cancel"),
                LocalGet(3),
                call!(
                    ACTION_MAP,
                    "put",
                    "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                ),
            ]);
            popup!();
            c.extend([I32Const(1), LocalGet(1), utility!(2)]);
            popup!();
            c.extend([LocalGet(2), utility!(3)]);
        }
        "uninstallKeyboardActions" => {
            popup!();
            c.extend([RefNull(NULL_REF), utility!(3)]);
            for i in [1, 2] {
                popup!();
                c.extend([I32Const(i), RefNull(NULL_REF), utility!(2)]);
            }
        }
        "actionPerformed" => {
            // Escape closes the innermost visible popup first unless the
            // application chose to collapse the entire menu tree.
            let arr = l.classes.load(MENU_PATH)?;
            let (manager, path, last, previous, len, index, remove) = (2, 3, 4, 5, 6, 7, 8);
            locals.extend([PAYLOAD; 4]);
            locals.extend([I; 3]);
            c.extend([
                stat!(MENUS, "defaultManager", MANAGER_GET),
                LocalTee(manager),
                call!(MENUS, "getSelectedPath", GET_MENU),
                LocalTee(path),
                cast(arr),
                ArrayLen,
                LocalTee(len),
                LocalSet(index),
                Block(E),
                Loop(E),
                LocalGet(index),
                I32Eqz,
                BrIf(1),
                LocalGet(path),
                cast(arr),
                LocalGet(index),
                I32Const(1),
                I32Sub,
                LocalTee(index),
                ArrayGet(arr),
                LocalTee(last),
                RefTestNonNull(HeapType::Concrete(l.classes.load(POPUP)?)),
                If(E),
                LocalGet(last),
                lit(l, "JPopupMenu.firePopupMenuCanceled"),
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                call!(
                    "javax/swing/JComponent",
                    "putClientProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
                Br(2),
                End,
                RefNull(NULL_REF),
                LocalSet(last),
                Br(0),
                End,
                End,
            ]);
            c.extend([
                LocalGet(len),
                I32Const(2),
                I32LeS,
                lit(l, "hideMenuTree"),
                lit(l, "Menu.cancelMode"),
                stat!(
                    MANAGER,
                    "getString",
                    "(Ljava/lang/Object;)Ljava/lang/String;"
                ),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                I32Or,
                If(E),
                LocalGet(manager),
                call!(MENUS, "clearSelectedPath", "()V"),
                Return,
                End,
            ]);
            c.extend([
                I32Const(2),
                LocalSet(remove),
                LocalGet(last),
                RefIsNull,
                I32Eqz,
                LocalGet(index),
                LocalGet(len),
                I32Const(1),
                I32Sub,
                I32Eq,
                I32And,
                If(E),
                LocalGet(path),
                cast(arr),
                LocalGet(index),
                I32Const(1),
                I32Sub,
                ArrayGet(arr),
                LocalTee(previous),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SUBMENU)?)),
                If(E),
                I32Const(1),
                I32Const(3),
                LocalGet(previous),
                call!(AWT, "isEnabled", "()Z"),
                LocalGet(last),
                call!(CONT, "getComponentCount", "()I"),
                I32Const(0),
                I32GtS,
                I32And,
                Select,
                LocalSet(remove),
                End,
                End,
            ]);
            c.extend([
                LocalGet(len),
                LocalGet(remove),
                I32Sub,
                LocalTee(len),
                I32Const(2),
                I32LeS,
                lit(l, "Menu.preserveTopLevelSelection"),
                stat!(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                I32And,
                If(E),
                I32Const(0),
                LocalSet(len),
                End,
                LocalGet(len),
                l.new_array(arr),
                LocalTee(last),
                cast(arr),
                I32Const(0),
                LocalGet(path),
                cast(arr),
                I32Const(0),
                LocalGet(len),
                W::ArrayCopy {
                    array_type_index_dst: arr,
                    array_type_index_src: arr,
                },
                LocalGet(manager),
                LocalGet(last),
                call!(MENUS, "setSelectedPath", SET_MENU),
            ]);
        }
        "popupMenuCanceled"
        | "popupMenuWillBecomeInvisible"
        | "popupMenuWillBecomeVisible"
        | "menuKeyReleased" => {}
        "menuKeyPressed" | "menuKeyTyped" => {
            let arr = l.classes.load(MENU_PATH)?;
            let (manager, path, children, item, matched, first, popup) = (2, 3, 4, 5, 6, 7, 8);
            let (index, count, key, len, extra) = (9, 10, 11, 12, 13);
            locals.extend([PAYLOAD; 7]);
            locals.extend([I; 5]);
            macro_rules! consume {
                () => {
                    c.extend([
                        LocalGet(1),
                        call!("java/awt/event/InputEvent", "consume", "()V"),
                    ])
                };
            }
            macro_rules! items {
                () => {
                    c.extend([
                        call!(POPUP, "getSubElements", GET_MENU),
                        LocalSet(children),
                        Block(E),
                        Loop(E),
                        LocalGet(index),
                        LocalGet(children),
                        cast(arr),
                        ArrayLen,
                        I32GeS,
                        BrIf(1),
                        LocalGet(children),
                        cast(arr),
                        LocalGet(index),
                        ArrayGet(arr),
                        LocalTee(item),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(ITEM)?)),
                        If(E),
                        LocalGet(item),
                        call!(AWT, "isEnabled", "()Z"),
                        LocalGet(item),
                        call!(AWT, "isVisible", "()Z"),
                        I32And,
                        If(E),
                    ])
                };
            }
            macro_rules! next {
                () => {
                    c.extend([
                        End,
                        End,
                        LocalGet(index),
                        I32Const(1),
                        I32Add,
                        LocalSet(index),
                        Br(0),
                        End,
                        End,
                    ])
                };
            }
            c.extend([
                LocalGet(1),
                call!(KEY, "getPath", GET_MENU),
                LocalTee(path),
                cast(arr),
                ArrayLen,
                LocalSet(len),
            ]);
            if k == "menuKeyPressed" {
                c.extend([
                    LocalGet(1),
                    call!(KEY_BASE, "getKeyChar", "()C"),
                    LocalTee(key),
                    stat!("java/lang/Character", "isLetterOrDigit", "(C)Z"),
                    I32Eqz,
                    If(E),
                    Return,
                    End,
                    LocalGet(key),
                    stat!("java/lang/Character", "toLowerCase", "(C)C"),
                    LocalSet(key),
                    LocalGet(1),
                    call!(KEY, "getMenuSelectionManager", MANAGER_GET),
                    LocalSet(manager),
                ]);
                get!("owner", sm::OWNER);
                let owner = l.classes.load(sm::BASIC)?;
                c.extend([
                    cast(owner),
                    W::StructGet {
                        struct_type_index: owner,
                        field_index: read_slot(
                            l,
                            class,
                            m,
                            sm::BASIC,
                            "popupMenu",
                            menu_api::POPUP_TYPE,
                        )?,
                    },
                ]);
                items!();
                c.extend([
                    LocalGet(item),
                    call!(B, "getMnemonic", "()I"),
                    I32Const(65535),
                    I32And,
                    stat!("java/lang/Character", "toLowerCase", "(C)C"),
                    LocalGet(key),
                    I32Eq,
                    If(E),
                    LocalGet(count),
                    I32Eqz,
                    If(E),
                    LocalGet(item),
                    LocalSet(first),
                    End,
                    LocalGet(matched),
                    RefIsNull,
                    If(E),
                    LocalGet(item),
                    LocalSet(matched),
                    End,
                    LocalGet(count),
                    I32Const(1),
                    I32Add,
                    LocalSet(count),
                    End,
                    LocalGet(item),
                    call!(ITEM, "isArmed", "()Z"),
                    LocalGet(item),
                    call!(B, "isSelected", "()Z"),
                    I32Or,
                    If(E),
                    RefNull(NULL_REF),
                    LocalSet(matched),
                    End,
                ]);
                next!();
                c.extend([
                    LocalGet(count),
                    I32Eqz,
                    If(E),
                    Return,
                    End,
                    LocalGet(matched),
                    RefIsNull,
                    If(E),
                    LocalGet(first),
                    LocalSet(matched),
                    End,
                    LocalGet(count),
                    I32Const(1),
                    I32Eq,
                    If(E),
                    LocalGet(matched),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(SUBMENU)?)),
                    If(E),
                ]);
                put!("menuToOpen", ui::MENU_TYPE, LocalGet(matched));
                c.extend([
                    Else,
                    LocalGet(manager),
                    call!(MENUS, "clearSelectedPath", "()V"),
                    LocalGet(matched),
                    call!(B, "doClick", "()V"),
                    End,
                ]);
                consume!();
                c.extend([Return, End, I32Const(1), LocalSet(extra)]);
            } else {
                get!("menuToOpen", ui::MENU_TYPE);
                c.extend([LocalTee(matched), RefIsNull, If(E), Return, End]);
                put!("menuToOpen", ui::MENU_TYPE, RefNull(NULL_REF));
                c.extend([
                    stat!(MENUS, "defaultManager", MANAGER_GET),
                    LocalSet(manager),
                    LocalGet(matched),
                    call!(SUBMENU, "getPopupMenu", GET_POPUP),
                    LocalTee(popup),
                ]);
                items!();
                c.extend([LocalGet(item), LocalSet(first), Br(3)]);
                next!();
                c.extend([
                    I32Const(3),
                    LocalGet(first),
                    RefIsNull,
                    I32Sub,
                    LocalSet(extra),
                ]);
            }
            c.extend([
                LocalGet(len),
                LocalGet(extra),
                I32Add,
                l.new_array(arr),
                LocalTee(children),
                cast(arr),
                I32Const(0),
                LocalGet(path),
                cast(arr),
                I32Const(0),
                LocalGet(len),
                W::ArrayCopy {
                    array_type_index_dst: arr,
                    array_type_index_src: arr,
                },
            ]);
            for (i, value) in [matched, popup, first].into_iter().enumerate() {
                if i != 0 && k == "menuKeyPressed" {
                    break;
                }
                c.extend([
                    LocalGet(value),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(children),
                    cast(arr),
                    LocalGet(len),
                    I32Const(i as i32),
                    I32Add,
                    LocalGet(value),
                    ArraySet(arr),
                    End,
                ]);
            }
            c.extend([
                LocalGet(manager),
                LocalGet(children),
                call!(MENUS, "setSelectedPath", SET_MENU),
            ]);
            consume!();
        }
        _ => bail!("Unexpected popup method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
