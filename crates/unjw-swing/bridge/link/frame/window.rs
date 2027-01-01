//! Internal frames redirect child operations to their content pane except
//! while the root or the look-and-feel delegate itself is being installed.
use super::*;
use unjw_swing::api::{
    frame::window::*,
    laf,
    menu::{GET_MENU, MENU, MENU_PATH, MENUS},
};
const CONT: &str = "java/awt/Container";
const COMP: &str = "java/awt/Component";
const UTIL: &str = "javax/swing/SwingUtilities";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == MENU)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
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
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! catching {
        () => {
            c.extend([
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
            ])
        };
    }
    let (get_ui, set_ui) = if n == FRAME {
        (GET_FRAME_UI, SET_FRAME_UI)
    } else {
        (GET_ICON_UI, SET_ICON_UI)
    };
    match k {
        "getUI" if d == get_ui => field(
            class,
            read_slot(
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
        "getUI" => c.extend([LocalGet(0), call!(n, k, get_ui)]),
        "setUI" => {
            if n == FRAME {
                locals.extend([ValType::I32, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    call!(FRAME, "isRootPaneCheckingEnabled", "()Z"),
                    LocalSet(2),
                    LocalGet(0),
                    I32Const(0),
                    call!(FRAME, "setRootPaneCheckingEnabled", "(Z)V"),
                ]);
                catching!();
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
            ]);
            if n == FRAME {
                c.extend([
                    End,
                    RefNull(NULL_REF),
                    End,
                    LocalSet(3),
                    LocalGet(0),
                    LocalGet(2),
                    call!(FRAME, "setRootPaneCheckingEnabled", "(Z)V"),
                    LocalGet(3),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                    LocalGet(3),
                    Throw(exceptions::TAG),
                ]);
            }
        }
        "updateUI" | "updateUIWhenHidden" => {
            c.extend([
                LocalGet(0),
                LocalGet(0),
                stat!(laf::MANAGER, "getUI", laf::GET_UI),
                call!(n, "setUI", set_ui),
                LocalGet(0),
                call!(n, "invalidate", "()V"),
            ]);
            if n == desk::ICON {
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    call!(n, "getPreferredSize", "()Ljava/awt/Dimension;"),
                    call!(n, "setSize", "(Ljava/awt/Dimension;)V"),
                ]);
                if k == "updateUI" {
                    locals.push(PAYLOAD);
                    get!("internalFrame", desk::TYPE);
                    c.extend([
                        LocalTee(1),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(1),
                        call!(FRAME, "getUI", GET_FRAME_UI),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(1),
                        stat!(UTIL, "updateComponentTreeUI", "(Ljava/awt/Component;)V"),
                        End,
                        End,
                    ]);
                }
            } else if k == "updateUI" {
                locals.push(PAYLOAD);
                get!("desktopIcon", desk::ICON_TYPE);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    call!(desk::ICON, "updateUIWhenHidden", "()V"),
                    End,
                ]);
            }
        }
        "getWarningString" => c.push(RefNull(NULL_REF)),
        "getFrameIcon" => get!("frameIcon", ICON_REF),
        "setFrameIcon" => {
            locals.push(PAYLOAD);
            get!("frameIcon", ICON_REF);
            c.push(LocalSet(2));
            put!("frameIcon", ICON_REF, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!("frameIcon"),
                LocalGet(2),
                LocalGet(1),
                call!(
                    COMP,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "getLastCursor" => get!("lastCursor", CURSOR),
        "setCursor" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(1),
                Else,
                LocalGet(1),
                call!("java/awt/Cursor", "getType", "()I"),
                I32Const(4),
                I32Sub,
                I32Const(8),
                I32GeU,
                End,
                If(E),
            ]);
            put!("lastCursor", CURSOR, LocalGet(1));
            c.extend([End, LocalGet(0), LocalGet(1), direct!(COMP, k, d)]);
        }
        "isRootPaneCheckingEnabled" => get!(CHECK, "Z"),
        "setRootPaneCheckingEnabled" => put!(CHECK, "Z", LocalGet(1)),
        "addImpl" | "setLayout" => {
            c.extend([
                LocalGet(0),
                call!(FRAME, "isRootPaneCheckingEnabled", "()Z"),
                If(E),
                LocalGet(0),
                call!(FRAME, "getContentPane", "()Ljava/awt/Container;"),
                LocalGet(1),
            ]);
            if k == "addImpl" {
                c.extend([LocalGet(2), LocalGet(3), call!(CONT, "add", d)]);
            } else {
                c.push(call!(CONT, k, d));
            }
            c.extend([Else, LocalGet(0), LocalGet(1)]);
            if k == "addImpl" {
                c.extend([LocalGet(2), LocalGet(3)]);
            }
            c.extend([direct!(COMPONENT, k, d), End]);
        }
        "remove" => c.extend([
            LocalGet(0),
            call!(CONT, "getComponentCount", "()I"),
            LocalGet(0),
            LocalGet(1),
            direct!(COMPONENT, k, d),
            LocalGet(0),
            call!(CONT, "getComponentCount", "()I"),
            I32Eq,
            If(E),
            LocalGet(0),
            call!(FRAME, "getContentPane", "()Ljava/awt/Container;"),
            LocalGet(1),
            call!(CONT, k, d),
            End,
        ]),
        "reshape" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            direct!(COMPONENT, k, d),
            LocalGet(0),
            call!(FRAME, "validate", "()V"),
            LocalGet(0),
            call!(FRAME, "repaint", "()V"),
        ]),
        "paintComponent" => {
            get!("isDragging", "Z");
            c.push(If(E));
            put!("danger", "Z", I32Const(1));
            c.extend([End, LocalGet(0), LocalGet(1), direct!(COMPONENT, k, d)]);
        }
        "pack" | "show" => {
            locals.push(PAYLOAD);
            if k == "show" {
                c.extend([
                    LocalGet(0),
                    call!(FRAME, "isVisible", "()Z"),
                    If(E),
                    Return,
                    End,
                ]);
                get!("opened", "Z");
                c.extend([
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    I32Const(FIRST),
                    call!(FRAME, "fireInternalFrameEvent", "(I)V"),
                ]);
                put!("opened", "Z", I32Const(1));
                c.extend([
                    End,
                    LocalGet(0),
                    call!(FRAME, "getDesktopIcon", desk::GET_ICON),
                    I32Const(1),
                    call!(desk::ICON, "setVisible", "(Z)V"),
                    LocalGet(0),
                    call!(FRAME, "toFront", "()V"),
                    LocalGet(0),
                    direct!(COMP, k, d),
                    LocalGet(0),
                    call!(FRAME, "isIcon", "()Z"),
                    LocalGet(0),
                    call!(FRAME, "isSelected", "()Z"),
                    I32Or,
                    If(E),
                    Return,
                    End,
                ]);
                catching!();
                c.extend([
                    LocalGet(0),
                    I32Const(1),
                    call!(FRAME, "setSelected", "(Z)V"),
                ]);
            } else {
                catching!();
                c.extend([
                    LocalGet(0),
                    call!(FRAME, "isIcon", "()Z"),
                    If(E),
                    LocalGet(0),
                    I32Const(0),
                    call!(FRAME, "setIcon", "(Z)V"),
                    Else,
                    LocalGet(0),
                    call!(FRAME, "isMaximum", "()Z"),
                    If(E),
                    LocalGet(0),
                    I32Const(0),
                    call!(FRAME, "setMaximum", "(Z)V"),
                    End,
                    End,
                ]);
            }
            c.extend([
                End,
                RefNull(NULL_REF),
                End,
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/beans/PropertyVetoException")?,
                )),
                If(E),
                Return,
                End,
                LocalGet(1),
                Throw(exceptions::TAG),
                End,
            ]);
            if k == "pack" {
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    call!(FRAME, "getPreferredSize", "()Ljava/awt/Dimension;"),
                    call!(FRAME, "setSize", "(Ljava/awt/Dimension;)V"),
                    LocalGet(0),
                    call!(FRAME, "validate", "()V"),
                ]);
            }
        }
        "hide" => {
            locals.extend([PAYLOAD; 3]);
            let array = l.classes.load(MENU_PATH)?;
            let popup = "javax/swing/JPopupMenu";
            c.extend([
                LocalGet(0),
                call!(FRAME, "isVisible", "()Z"),
                If(E),
                stat!(
                    MENUS,
                    "defaultManager",
                    "()Ljavax/swing/MenuSelectionManager;"
                ),
                LocalTee(1),
                call!(MENUS, "getSelectedPath", GET_MENU),
                LocalTee(2),
                cast(array),
                ArrayLen,
                If(E),
                LocalGet(2),
                cast(array),
                I32Const(0),
                ArrayGet(array),
                call!(MENU, "getComponent", "()Ljava/awt/Component;"),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(popup)?)),
                If(E),
                LocalGet(3),
                call!(popup, "getInvoker", "()Ljava/awt/Component;"),
                LocalSet(3),
                End,
                LocalGet(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(3),
                LocalGet(0),
                stat!(
                    UTIL,
                    "isDescendingFrom",
                    "(Ljava/awt/Component;Ljava/awt/Component;)Z"
                ),
                If(E),
                LocalGet(1),
                call!(MENUS, "clearSelectedPath", "()V"),
                End,
                End,
                End,
                End,
                LocalGet(0),
                call!(FRAME, "isIcon", "()Z"),
                If(E),
                LocalGet(0),
                call!(FRAME, "getDesktopIcon", desk::GET_ICON),
                I32Const(0),
                call!(desk::ICON, "setVisible", "(Z)V"),
                End,
                LocalGet(0),
                direct!(COMPONENT, k, d),
            ]);
        }
        "paramString" => {
            locals.push(PAYLOAD);
            let concat = call!(
                "java/lang/String",
                "concat",
                "(Ljava/lang/String;)Ljava/lang/String;"
            );
            c.extend([LocalGet(0), direct!(COMPONENT, k, d)]);
            for (key, sig) in [
                ("closable", "Z"),
                ("defaultCloseOperation", "I"),
                ("desktopIcon", desk::ICON_TYPE),
                ("frameIcon", ICON_REF),
                ("iconable", "Z"),
                ("isClosed", "Z"),
                ("isIcon", "Z"),
                ("isMaximum", "Z"),
                ("isSelected", "Z"),
                ("maximizable", "Z"),
                ("opened", "Z"),
                ("resizable", "Z"),
                ("rootPane", "Ljavax/swing/JRootPane;"),
                (CHECK, "Z"),
                ("title", TEXT_TYPE),
            ] {
                c.extend([lit!(format!(",{key}=")), concat.clone()]);
                if sig == "I" {
                    for (i, s) in ["DO_NOTHING_ON_CLOSE", "HIDE_ON_CLOSE", "DISPOSE_ON_CLOSE"]
                        .iter()
                        .enumerate()
                    {
                        get!("close", "I");
                        c.extend([
                            I32Const(i as i32),
                            I32Eq,
                            If(BlockType::Result(PAYLOAD)),
                            lit!(s),
                            Else,
                        ]);
                    }
                    c.extend([lit!(""), End, End, End]);
                } else {
                    get!(key, sig);
                    if sig == "Z" {
                        c.push(stat!(
                            "java/lang/String",
                            "valueOf",
                            "(Z)Ljava/lang/String;"
                        ));
                    } else {
                        c.extend([
                            LocalTee(1),
                            RefIsNull,
                            If(BlockType::Result(PAYLOAD)),
                            lit!(""),
                            Else,
                            LocalGet(1),
                            stat!(
                                "java/lang/String",
                                "valueOf",
                                "(Ljava/lang/Object;)Ljava/lang/String;"
                            ),
                            End,
                        ]);
                    }
                }
                c.push(concat.clone());
            }
        }
        _ => bail!("unknown internal frame method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
