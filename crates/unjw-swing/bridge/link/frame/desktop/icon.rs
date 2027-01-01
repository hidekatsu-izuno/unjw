//! Separate desktop-icon delegates and their state transitions.
use super::*;
use unjw_swing::api::{
    component::{LABEL, PUSH},
    frame::{desktop::icon as s, internal::title as t},
    panel_ui, synth as sy,
    text_views::themes as styles,
};
mod mouse;
mod themed;
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const OBJECT: BlockType = BlockType::Result(PAYLOAD);
const LAYOUT: &str = "java/awt/LayoutManager";
const DIM: &str = "java/awt/Dimension";
const GET_SIZE: &str = "()Ljava/awt/Dimension;";
const INS: &str = "java/awt/Insets";
const GET_INS: &str = "()Ljava/awt/Insets;";
const MGR: &str = "javax/swing/DesktopManager";
const MOUSE: &str = "java/awt/event/MouseEvent";
const BORDER: &str = "java/awt/BorderLayout";
const SET_LAYOUT: &str = "(Ljava/awt/LayoutManager;)V";
const ADD: &str = "(Ljava/awt/Component;Ljava/lang/Object;)V";
const PCL_ARG: &str = "(Ljava/beans/PropertyChangeListener;)V";
const SET_TEXT: &str = "(Ljava/lang/String;)V";
const GET_TEXT: &str = "()Ljava/lang/String;";
const TOGGLE: &str = "javax/swing/JToggleButton";
const LISTEN: &str = "(Ljava/awt/event/ActionListener;)V";
const CHANGE_ARG: &str = "(IZ)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if n == s::MOUSE {
        return mouse::bind(l, class, m);
    }
    if n == s::SYNTH
        && (matches!(k, "getContext" | "updateStyle" | "paintBorder" | "update")
            || k == "paint" && d != styles::PAINT_CONTEXT)
    {
        return super::super::super::panel_ui::bind(l, class, m);
    }
    if n == s::TITLE || n == s::HANDLE || n != s::BASIC && !matches!(k, "<init>" | "createUI") {
        return themed::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, LAYOUT | MGR))?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $d)?),
            ])
        };
    }
    macro_rules! icon {
        () => {
            get!("desktopIcon", ICON_TYPE)
        };
    }
    macro_rules! frame {
        () => {
            get!("frame", TYPE)
        };
    }
    macro_rules! own {
        ($k:expr) => {
            c.extend([LocalGet(0), call!(s::BASIC, $k, "()V")])
        };
    }
    macro_rules! make {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
let id=l.allocate(class,$t)?;let ctor=l.construct(class,&method($t,"<init>",$d),id,id)?.context("desktop icon")?;
c.extend([l.new_object(id),LocalTee($i),$($v,)*Call(ctor)]);
}};}
    match k {
        "<init>" => {
            let parent = if n == s::BASIC { s::UI } else { s::BASIC };
            let ty = l.classes.load(parent)?;
            if let Some(init) = l.construct(class, &method(parent, k, "()V"), ty, class)? {
                c.extend([LocalGet(0), Call(init)]);
            }
        }
        "createUI" => {
            locals.push(PAYLOAD);
            make!(n, "()V", 1);
            c.push(LocalGet(1));
        }
        "installUI" | "uninstallUI" => {
            let install = k == "installUI";
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!(ICON, "getInternalFrame", GET),
                LocalSet(2),
            ]);
            if install {
                put!("desktopIcon", ICON_TYPE, LocalGet(1));
                put!("frame", TYPE, LocalGet(2));
                own!("installDefaults");
                own!("installComponents");
            } else {
                own!("uninstallDefaults");
                own!("uninstallComponents");
            }
            c.extend([LocalGet(2), call!(FRAME, "isIcon", "()Z"), If(E)]);
            if install {
                c.extend([
                    LocalGet(2),
                    call!(FRAME, "getParent", PARENT),
                    RefIsNull,
                    If(E),
                ]);
            }
            c.extend([
                LocalGet(1),
                call!(ICON, "getDesktopPane", GET_PANE),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(3),
                call!(PANE, "getDesktopManager", GET_MANAGER),
                LocalTee(3),
            ]);
            let mgr = l.classes.load(MANAGER)?;
            l.type_test(mgr, &mut c);
            c.push(If(E));
            if install {
                c.extend([
                    LocalGet(3),
                    LocalGet(2),
                    call!(MGR, "iconifyFrame", ARG),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(2),
                    lit!("wasIconOnce"),
                    RefNull(NULL_REF),
                    call!(
                        COMPONENT,
                        "putClientProperty",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    LocalGet(1),
                    I32Const(i32::MIN),
                    I32Const(0),
                    call!(ICON, "setLocation", "(II)V"),
                ]);
            }
            c.extend([End, End, End]);
            if install {
                own!("installListeners");
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    stat!(LAYERS, "getLayer", "(Ljavax/swing/JComponent;)I"),
                    stat!(LAYERS, "putLayer", "(Ljavax/swing/JComponent;I)V"),
                ]);
            } else {
                own!("uninstallListeners");
                put!("frame", TYPE, RefNull(NULL_REF));
                put!("desktopIcon", ICON_TYPE, RefNull(NULL_REF));
            }
        }
        "installDefaults" => {
            icon!();
            c.extend([
                lit!("DesktopIcon.border"),
                stat!(
                    look::LAF,
                    "installBorder",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
                ),
            ]);
            icon!();
            c.extend([
                lit!("opaque"),
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                stat!(
                    look::LAF,
                    "installProperty",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "uninstallDefaults" => {
            icon!();
            c.push(stat!(look::LAF, "uninstallBorder", INSTALL));
        }
        "installComponents" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            frame!();
            c.push(LocalSet(2));
            make!(t::TITLE, ARG, 1, LocalGet(2));
            put!("iconPane", s::ICON_PANE, LocalGet(1));
            make!(BORDER, "()V", 2);
            icon!();
            c.extend([LocalGet(2), call!(CONT, "setLayout", SET_LAYOUT)]);
            icon!();
            c.extend([LocalGet(1), lit!("Center"), call!(CONT, "add", ADD)]);
        }
        "uninstallComponents" => {
            icon!();
            get!("iconPane", s::ICON_PANE);
            c.push(call!(CONT, "remove", "(Ljava/awt/Component;)V"));
            icon!();
            c.extend([RefNull(NULL_REF), call!(CONT, "setLayout", SET_LAYOUT)]);
            put!("iconPane", s::ICON_PANE, RefNull(NULL_REF));
        }
        "createMouseInputListener" => {
            locals.push(PAYLOAD);
            make!(s::MOUSE, s::INIT, 1, LocalGet(0));
            c.push(LocalGet(1));
        }
        "installListeners" | "uninstallListeners" => {
            let install = k == "installListeners";
            if install {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(s::BASIC, "createMouseInputListener", s::CREATE),
                    LocalSet(1),
                ]);
                put!("mouseInputListener", s::MOUSE_REF, LocalGet(1));
            }
            for (suffix, desc) in [
                (
                    "MouseMotionListener",
                    "(Ljava/awt/event/MouseMotionListener;)V",
                ),
                ("MouseListener", "(Ljava/awt/event/MouseListener;)V"),
            ] {
                icon!();
                get!("mouseInputListener", s::MOUSE_REF);
                c.push(call!(
                    ICON,
                    &format!("{}{suffix}", if install { "add" } else { "remove" }),
                    desc
                ));
            }
            if !install {
                put!("mouseInputListener", s::MOUSE_REF, RefNull(NULL_REF));
            }
        }
        "getPreferredSize" => {
            icon!();
            c.push(call!(CONT, "getLayout", "()Ljava/awt/LayoutManager;"));
            icon!();
            c.push(call!(
                LAYOUT,
                "preferredLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;"
            ));
        }
        "getMaximumSize" => {
            get!("iconPane", s::ICON_PANE);
            c.push(call!(COMPONENT, k, GET_SIZE));
        }
        "getInsets" => {
            frame!();
            c.push(call!(FRAME, "getInsets", GET_INS));
        }
        "getMinimumSize" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("iconPane", s::ICON_PANE);
            c.extend([call!(COMPONENT, k, GET_SIZE), LocalSet(2)]);
            frame!();
            c.extend([call!(FRAME, "getInsets", GET_INS), LocalSet(3)]);
            let dim = l.allocate(class, DIM)?;
            let ctor = l
                .construct(class, &method(DIM, "<init>", "(II)V"), dim, dim)?
                .context("icon size")?;
            let ins = l.classes.load(INS)?;
            c.extend([l.new_object(dim), LocalTee(1)]);
            for key in ["width", "height"] {
                field(dim, read_slot(l, class, m, DIM, key, "I")?, 2, &mut c);
            }
            for side in ["top", "bottom"] {
                field(ins, read_slot(l, class, m, INS, side, "I")?, 3, &mut c);
                c.push(I32Add);
            }
            c.extend([Call(ctor), LocalGet(1)]);
        }
        "deiconize" => c.extend([
            LocalGet(0),
            I32Const(0),
            I32Const(0),
            call!(s::BASIC, "setFrameState", CHANGE_ARG),
        ]),
        "setFrameState" => {
            locals.push(PAYLOAD);
            c.extend([
                Block(OBJECT),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(1),
                If(E),
            ]);
            frame!();
            c.extend([LocalGet(2), call!(FRAME, "setSelected", "(Z)V"), Else]);
            frame!();
            c.extend([
                LocalGet(2),
                call!(FRAME, "setIcon", "(Z)V"),
                End,
                End,
                RefNull(NULL_REF),
                End,
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/beans/PropertyVetoException")?,
                )),
                I32Eqz,
                If(E),
                LocalGet(3),
                Throw(exceptions::TAG),
                End,
                End,
            ]);
        }
        _ => bail!("unknown desktop icon {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
