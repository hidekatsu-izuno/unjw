//! Basic and Metal internal-frame lifecycle, decorations and desktop manager.
use super::*;
use unjw_swing::api::{
    frame::internal::{self as s, title as t},
    laf,
};
mod events;
mod keyboard;
mod layout;
mod title;
const E: BlockType = BlockType::Empty;
const COMP: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const MANAGER: &str = "javax/swing/DesktopManager";
const PARENT: &str = "()Ljava/awt/Container;";
const DIM: &str = "java/awt/Dimension";
const SIZE: &str = "()Ljava/awt/Dimension;";
const LAYOUT: &str = "java/awt/LayoutManager";
const GET_TEXT: &str = "()Ljava/lang/String;";
const GET: &str = "()Ljava/lang/Object;";
const INT: ValType = ValType::I32;
fn global<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    n: &str,
    k: &str,
    write: bool,
) -> Result<u32> {
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: n.into(),
            name: k.into(),
            descriptor: TEXT_TYPE.into(),
        },
        true,
        write,
    )?
    .index)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let n = m.class.as_str();
    let d = m.descriptor.as_str();
    if t::binding(n) {
        return title::bind(l, class, m);
    }
    if n == s::LAYOUT && k != "<init>" {
        return layout::bind(l, class, m);
    }
    if n == s::MENU
        || matches!(
            k,
            "setupMenuOpenKey"
                | "setupMenuCloseKey"
                | "installKeyboardActions"
                | "uninstallKeyboardActions"
                | "activateKeyboardActions"
        )
    {
        return keyboard::bind(l, class, m);
    }
    if !matches!(n, s::BASIC | s::METAL | s::SYNTH) && k != "<init>"
        || matches!(
            k,
            "installListeners"
                | "uninstallListeners"
                | "installMouseHandlers"
                | "deinstallMouseHandlers"
        )
    {
        return events::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    let metal = n == s::METAL;
    let synth = n == s::SYNTH;
    if !matches!(k, "<clinit>" | "createUI") {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, MANAGER | LAYOUT))?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! base {
        () => {{
            c.extend((0..=l.signature(d)?.params.len() as u32).map(LocalGet));
            c.push(Call(
                l.special_call(class, &method(s::BASIC, k, d), false)?.0,
            ));
        }};
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, s::BASIC, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,s::BASIC,$k,$d)?)])};}
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("internal frame dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }};}
    macro_rules! frame {
        () => {
            get!("frame", desk::TYPE)
        };
    }
    macro_rules! invoke {
        ($key:expr) => {
            c.extend([LocalGet(0), call!(s::BASIC, $key, "()V")])
        };
    }
    match k {
        "<clinit>" => c.extend([
            lit!("JInternalFrame.isPalette"),
            GlobalSet(global(l, class, m, n, "IS_PALETTE", true)?),
        ]),
        "createUI" => {
            locals.push(PAYLOAD);
            new!(n, desk::ARG, 1, LocalGet(0));
            c.push(LocalGet(1));
        }
        "<init>" if matches!(n, s::BASIC | s::METAL | s::SYNTH) => {
            let parent = if n == s::BASIC { s::BASE } else { s::BASIC };
            let ty = l.classes.load(parent)?;
            let ctor = l
                .construct(
                    class,
                    &method(parent, k, if n == s::BASIC { "()V" } else { desk::ARG }),
                    ty,
                    class,
                )?
                .context("internal frame UI")?;
            c.push(LocalGet(0));
            if n != s::BASIC {
                c.push(LocalGet(1));
            }
            c.push(Call(ctor));
        }
        "<init>" => c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, n, "this$0", s::TYPE)?),
        ]),
        "installUI" if metal || synth => {
            base!();
            if metal {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    lit!("JInternalFrame.isPalette"),
                    call!(
                        FRAME,
                        "getClientProperty",
                        "(Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    LocalGet(2),
                    call!("java/lang/Boolean", "booleanValue", "()Z"),
                    call!(s::METAL, "setPalette", "(Z)V"),
                    End,
                ]);
            }
        }
        "uninstallUI" | "uninstallComponents" if metal || synth => {
            base!();
        }
        "installUI" => {
            put!("frame", desk::TYPE, LocalGet(1));
            for key in [
                "installDefaults",
                "installListeners",
                "installComponents",
                "installKeyboardActions",
            ] {
                invoke!(key);
            }
            c.extend([LocalGet(1), call!(FRAME, "isSelected", "()Z"), If(E)]);
            invoke!("activateKeyboardActions");
            c.extend([
                End,
                LocalGet(1),
                lit!("opaque"),
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                stat!(
                    laf::LAF,
                    "installProperty",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "uninstallUI" => {
            for key in [
                "uninstallKeyboardActions",
                "uninstallComponents",
                "uninstallListeners",
                "uninstallDefaults",
            ] {
                invoke!(key);
            }
            put!("frame", desk::TYPE, RefNull(NULL_REF));
        }
        "installDefaults" | "uninstallDefaults" => {
            let add = k == "installDefaults";
            locals.extend([PAYLOAD, PAYLOAD]);
            frame!();
            c.extend([
                LocalTee(1),
                call!(FRAME, "getFrameIcon", "()Ljavax/swing/Icon;"),
                LocalTee(2),
                RefIsNull,
                LocalGet(2),
            ]);
            let resource = l.classes.load("javax/swing/plaf/UIResource")?;
            l.type_test(resource, &mut c);
            c.extend([I32Or, If(E), LocalGet(1)]);
            if add {
                c.extend([
                    lit!("InternalFrame.icon"),
                    stat!(
                        laf::MANAGER,
                        "getIcon",
                        "(Ljava/lang/Object;)Ljavax/swing/Icon;"
                    ),
                ]);
            } else {
                c.push(RefNull(NULL_REF));
            }
            c.extend([call!(FRAME, "setFrameIcon", "(Ljavax/swing/Icon;)V"), End]);
            if add {
                put!(
                    "internalFrameLayout",
                    s::LAYOUT_TYPE,
                    LocalGet(0),
                    call!(s::BASIC, "createLayoutManager", s::GET_LAYOUT)
                );
            } else {
                put!("internalFrameLayout", s::LAYOUT_TYPE, RefNull(NULL_REF));
            }
            c.push(LocalGet(1));
            get!("internalFrameLayout", s::LAYOUT_TYPE);
            c.extend([
                call!(FRAME, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                LocalGet(1),
            ]);
            if add {
                c.extend([
                    lit!("control"),
                    stat!(
                        laf::MANAGER,
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;"
                    ),
                    call!(FRAME, "setBackground", "(Ljava/awt/Color;)V"),
                    LocalGet(1),
                    lit!("InternalFrame.border"),
                    stat!(
                        laf::LAF,
                        "installBorder",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
                    ),
                ]);
            } else {
                c.push(stat!(laf::LAF, "uninstallBorder", desk::INSTALL));
            }
        }
        "installComponents" | "uninstallComponents" => {
            for (_, suffix) in s::PANES {
                c.push(LocalGet(0));
                if k == "installComponents" {
                    c.push(LocalGet(0));
                    frame!();
                    c.push(call!(s::BASIC, &format!("create{suffix}"), s::CREATE_PANE));
                } else {
                    c.push(RefNull(NULL_REF));
                }
                c.push(call!(s::BASIC, &format!("set{suffix}"), desk::INSTALL));
            }
            if k == "uninstallComponents" {
                get!("titlePane", t::TYPE);
                c.extend([RefIsNull, I32Eqz, If(E)]);
                get!("titlePane", t::TYPE);
                c.extend([call!(t::TITLE, "uninstallDefaults", "()V"), End]);
                put!("titlePane", t::TYPE, RefNull(NULL_REF));
            }
        }
        "createNorthPane" => {
            locals.push(PAYLOAD);
            let title = if metal {
                t::METAL_TITLE
            } else if synth {
                t::SYNTH_TITLE
            } else {
                t::TITLE
            };
            new!(title, desk::ARG, 2, LocalGet(1));
            put!("titlePane", t::TYPE, LocalGet(2));
            c.push(LocalGet(2));
        }
        "createSouthPane" | "createEastPane" | "createWestPane" => c.push(RefNull(NULL_REF)),
        "replacePane" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(s::BASIC, "deinstallMouseHandlers", desk::INSTALL),
            ]);
            frame!();
            c.extend([
                LocalGet(1),
                call!(FRAME, "remove", "(Ljava/awt/Component;)V"),
                End,
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            frame!();
            c.extend([
                LocalGet(2),
                call!(FRAME, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                Drop,
                LocalGet(0),
                LocalGet(2),
                call!(s::BASIC, "installMouseHandlers", desk::INSTALL),
                End,
            ]);
        }
        key if key.ends_with("Pane") => {
            let name = s::PANES
                .iter()
                .find(|i| i.1 == &key[3..])
                .context("frame pane")?
                .0;
            if key.starts_with("get") {
                get!(name, s::PANE);
            } else {
                if name == "northPane" {
                    let title = l.classes.load(t::TITLE)?;
                    get!(name, s::PANE);
                    l.type_test(title, &mut c);
                    c.push(If(E));
                    get!(name, s::PANE);
                    c.extend([
                        call!(t::TITLE, "uninstallListeners", "()V"),
                        End,
                        LocalGet(0),
                    ]);
                    get!(name, s::PANE);
                    c.extend([
                        LocalGet(1),
                        call!(s::BASIC, "replacePane", s::REPLACE),
                        LocalGet(1),
                    ]);
                    l.type_test(title, &mut c);
                    c.push(If(E));
                    put!("titlePane", t::TYPE, LocalGet(1));
                    c.push(End);
                }
                put!(name, s::PANE, LocalGet(1));
            }
        }
        "setPalette" => {
            locals.push(PAYLOAD);
            frame!();
            c.extend([
                LocalGet(1),
                If(BlockType::Result(PAYLOAD)),
                lit!("InternalFrame.paletteBorder"),
                Else,
                lit!("InternalFrame.border"),
                End,
                stat!(
                    laf::LAF,
                    "installBorder",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
                ),
            ]);
            get!("titlePane", t::TYPE);
            let ty = l.classes.load(t::METAL_TITLE)?;
            c.push(LocalTee(2));
            l.type_test(ty, &mut c);
            c.extend([
                If(E),
                LocalGet(2),
                LocalGet(1),
                call!(t::METAL_TITLE, "setPalette", "(Z)V"),
                End,
            ]);
        }
        "isKeyBindingActive" | "isKeyBindingRegistered" => get!(&k[2..], "Z"),
        "setKeyBindingActive" | "setKeyBindingRegistered" => put!(&k[3..], "Z", LocalGet(1)),
        "getMaximumSize" | "getPreferredSize" | "getMinimumSize" => {
            locals.push(PAYLOAD);
            if k != "getMaximumSize" {
                frame!();
                c.extend([
                    LocalGet(1),
                    RefEq,
                    If(E),
                    LocalGet(1),
                    call!(FRAME, "getLayout", s::GET_LAYOUT),
                    LocalGet(1),
                    call!(
                        LAYOUT,
                        if k == "getPreferredSize" {
                            "preferredLayoutSize"
                        } else {
                            "minimumLayoutSize"
                        },
                        "(Ljava/awt/Container;)Ljava/awt/Dimension;"
                    ),
                    Return,
                    End,
                ]);
            }
            let v = match k {
                "getMaximumSize" => i32::MAX,
                "getPreferredSize" => 100,
                _ => 0,
            };
            new!(DIM, "(II)V", 2, I32Const(v), I32Const(v));
            c.push(LocalGet(2));
        }
        "getDesktopManager" => {
            locals.push(PAYLOAD);
            frame!();
            c.extend([
                call!(FRAME, "getDesktopPane", desk::GET_PANE),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(desk::PANE, "getDesktopManager", desk::GET_MANAGER),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                Return,
                End,
                End,
            ]);
            get!("fallbackManager", desk::MANAGER_TYPE);
            c.extend([RefIsNull, If(E)]);
            put!(
                "fallbackManager",
                desk::MANAGER_TYPE,
                LocalGet(0),
                call!(s::BASIC, "createDesktopManager", desk::GET_MANAGER)
            );
            c.push(End);
            get!("fallbackManager", desk::MANAGER_TYPE);
        }
        "watchParent" => {
            locals.push(PAYLOAD);
            get!("observedParent", "Ljava/awt/Container;");
            c.extend([LocalTee(2), LocalGet(1), RefEq, If(E), Return, End]);
            for (i, op) in [(2, "removeComponentListener"), (1, "addComponentListener")] {
                c.extend([LocalGet(i), RefIsNull, I32Eqz, If(E), LocalGet(i)]);
                get!("componentListener", s::COMPONENT_TYPE);
                c.extend([
                    call!(CONT, op, "(Ljava/awt/event/ComponentListener;)V"),
                    End,
                ]);
            }
            put!("observedParent", "Ljava/awt/Container;", LocalGet(1));
        }
        "createBorderListener" | "createComponentListener" if n != s::BASIC => base!(),
        "createGlassPaneDispatcher" => c.push(RefNull(NULL_REF)),
        "createDesktopManager" => {
            locals.push(PAYLOAD);
            new!(desk::MANAGER, "()V", 1);
            c.push(LocalGet(1));
        }
        key if s::MANAGEMENT.contains(&key) => c.extend([
            LocalGet(0),
            call!(s::BASIC, "getDesktopManager", desk::GET_MANAGER),
            LocalGet(1),
            call!(MANAGER, k, desk::ARG),
        ]),
        _ => {
            let ty = match k {
                "createLayoutManager" => s::LAYOUT,
                "createBorderListener" => s::BORDER,
                "createInternalFrameListener" => s::OBSERVE,
                "createComponentListener" => s::COMPONENT,
                "createPropertyChangeListener" => s::PROPERTY,
                _ => bail!("internal-frame UI {m:?}"),
            };
            locals.push(PAYLOAD);
            let i = if k == "createBorderListener" { 2 } else { 1 };
            new!(ty, s::INIT, i, LocalGet(0));
            if k == "createInternalFrameListener" {
                put!("internalFrameListener", s::FRAME_LISTENER, LocalGet(i));
            } else {
                c.push(LocalGet(i));
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
