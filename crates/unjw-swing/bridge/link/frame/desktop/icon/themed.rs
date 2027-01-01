//! Metal title buttons and Nimbus task-bar toggles track the live frame.
use super::*;
use unjw_swing::api::metal_theme;
const CHANGE: &str = "java/beans/PropertyChangeEvent";
const MOUSE_FOCUS: &str = "(Ljava/awt/event/FocusListener;)V";
const FRAME_ICON: &str = "()Ljavax/swing/Icon;";
const SET_ICON: &str = "(Ljavax/swing/Icon;)V";
const BUTTON_INIT: &str = "(Ljava/lang/String;Ljavax/swing/Icon;)V";
const STYLE_ARG: &str = "(Ljavax/swing/plaf/synth/SynthContext;)V";
const G: &str = "java/awt/Graphics";
const SET_COLOR: &str = "(Ljava/awt/Color;)V";
const COLOR: &str = "Ljava/awt/Color;";
const HANDLE_INIT: &str = "(ILjava/awt/Color;)V";
const ENABLED: i32 = 1;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let metal = n == s::METAL;
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == LAYOUT)?.0)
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
    macro_rules! widget {
        () => {{
            if metal {
                get!("button", s::BUTTON_REF);
            } else {
                get!("iconPane", s::ICON_PANE);
            }
        }};
    }
    macro_rules! make {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
let id=l.allocate(class,$t)?;let ctor=l.construct(class,&method($t,"<init>",$d),id,id)?.context("icon decoration")?;
c.extend([l.new_object(id),LocalTee($i),$($v,)*Call(ctor)]);
}};}
    macro_rules! needs_toggle {
        () => {{
            widget!();
            let id = l.classes.load(TOGGLE)?;
            l.type_test(id, &mut c);
            c.push(If(E));
        }};
    }
    macro_rules! handle {
        () => {
            c.extend([LocalGet(0), direct!(s::METAL, "updateHandle", "()V")])
        };
    }
    if n == s::TITLE {
        match k {
            "<init>" => put!("this$0", s::METAL_REF, LocalGet(1)),
            "focusLost" => {}
            _ => {
                get!("this$0", s::METAL_REF);
                c.extend([
                    LocalGet(1),
                    call!(
                        s::METAL,
                        if k == "focusGained" {
                            "selectFrame"
                        } else {
                            "titleChanged"
                        },
                        d
                    ),
                ]);
            }
        }
    } else if n == s::HANDLE {
        match k {
            "<init>" => {
                put!("height", "I", LocalGet(1));
                put!("background", COLOR, LocalGet(2));
            }
            "getIconWidth" | "getIconHeight" => {
                get!("height", "I");
                if k == "getIconWidth" {
                    c.extend([I32Const(3), I32DivS]);
                }
                c.extend([I32Const(-2), I32And]);
            }
            "paintIcon" => {
                locals.extend([I; 4]);
                c.push(LocalGet(2));
                get!("background", COLOR);
                c.extend([
                    call!(G, "setColor", SET_COLOR),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(0),
                    call!(n, "getIconWidth", "()I"),
                    LocalTee(5),
                    LocalGet(0),
                    call!(n, "getIconHeight", "()I"),
                    LocalTee(6),
                    call!(G, "fillRect", "(IIII)V"),
                ]);
                for (method, offset) in [("getControlHighlight", 0), ("getControlDarkShadow", 1)] {
                    c.extend([
                        LocalGet(2),
                        stat!(look::METAL, method, metal_theme::COLOR),
                        call!(G, "setColor", SET_COLOR),
                        I32Const(offset),
                        LocalSet(8),
                        Block(E),
                        Loop(E),
                        LocalGet(8),
                        LocalGet(6),
                        I32GeS,
                        BrIf(1),
                        LocalGet(8),
                        I32Const(2),
                        I32And,
                        I32Const(offset),
                        I32Add,
                        LocalSet(7),
                        Block(E),
                        Loop(E),
                        LocalGet(7),
                        LocalGet(5),
                        I32GeS,
                        BrIf(1),
                        LocalGet(2),
                        LocalGet(3),
                        LocalGet(7),
                        I32Add,
                        LocalGet(4),
                        LocalGet(8),
                        I32Add,
                        I32Const(1),
                        I32Const(1),
                        call!(G, "fillRect", "(IIII)V"),
                        LocalGet(7),
                        I32Const(4),
                        I32Add,
                        LocalSet(7),
                        Br(0),
                        End,
                        End,
                        LocalGet(8),
                        I32Const(2),
                        I32Add,
                        LocalSet(8),
                        Br(0),
                        End,
                        End,
                    ]);
                }
            }
            _ => bail!("unknown icon handle {k}"),
        }
    } else {
        match k {
            "installDefaults" if metal => {
                locals.push(I);
                c.extend([LocalGet(0), direct!(s::BASIC, k, d)]);
                icon!();
                c.extend([lit!("DesktopIcon.background"),lit!("DesktopIcon.foreground"),lit!("DesktopIcon.font"),stat!(look::LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),lit!("DesktopIcon.width"),stat!(look::MANAGER,"getInt","(Ljava/lang/Object;)I"),LocalTee(1),I32Eqz,If(E),I32Const(160),LocalSet(1),End]);
                put!("width", "I", LocalGet(1));
            }
            "installDefaults" | "uninstallDefaults" => {
                c.push(LocalGet(0));
                icon!();
                c.push(direct!(
                    s::SYNTH,
                    if k == "installDefaults" {
                        "updateStyle"
                    } else {
                        "clearStyle"
                    },
                    INSTALL
                ));
            }
            "clearStyle" => {
                get!("style", sy::STYLE_REF);
                c.extend([RefIsNull, If(E), Return, End]);
                get!("style", sy::STYLE_REF);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(ENABLED),
                    direct!(n, "getContext", panel_ui::CONTEXT),
                    call!(sy::STYLE, "uninstallDefaults", STYLE_ARG),
                ]);
                put!("style", sy::STYLE_REF, RefNull(NULL_REF));
            }
            "paint" | "applyStyle" => {}
            "installComponents" => {
                locals.extend([PAYLOAD; 4]);
                frame!();
                c.push(LocalSet(1));
                icon!();
                c.push(LocalSet(2));
                if !metal {
                    c.extend([
                        lit!("InternalFrame.useTaskBar"),
                        stat!(look::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                        If(E),
                    ]);
                }
                let button = if metal { PUSH } else { TOGGLE };
                make!(
                    button,
                    BUTTON_INIT,
                    3,
                    LocalGet(1),
                    call!(FRAME, "getTitle", GET_TEXT),
                    LocalGet(1),
                    call!(FRAME, "getFrameIcon", FRAME_ICON)
                );
                for (read, write, getter, setter) in [
                    (
                        "getFont",
                        "setFont",
                        "()Ljava/awt/Font;",
                        "(Ljava/awt/Font;)V",
                    ),
                    (
                        "getForeground",
                        "setForeground",
                        "()Ljava/awt/Color;",
                        SET_COLOR,
                    ),
                    (
                        "getBackground",
                        "setBackground",
                        "()Ljava/awt/Color;",
                        SET_COLOR,
                    ),
                ] {
                    c.extend([
                        LocalGet(3),
                        LocalGet(2),
                        call!(ICON, read, getter),
                        call!(button, write, setter),
                    ]);
                }
                c.extend([
                    LocalGet(3),
                    LocalGet(0),
                    call!(button, "addActionListener", LISTEN),
                ]);
                if metal {
                    put!("button", s::BUTTON_REF, LocalGet(3));
                    make!(LABEL, "()V", 4);
                    put!("label", s::LABEL_REF, LocalGet(4));
                    handle!();
                } else {
                    c.extend([
                        LocalGet(3),
                        LocalGet(1),
                        call!(FRAME, "getTitle", GET_TEXT),
                        call!(COMPONENT, "setToolTipText", SET_TEXT),
                        Else,
                    ]);
                    make!(t::SYNTH_TITLE, ARG, 3, LocalGet(1));
                    c.extend([
                        LocalGet(3),
                        lit!("InternalFrame.northPane"),
                        call!(COMPONENT, "setName", SET_TEXT),
                        End,
                    ]);
                    put!("iconPane", s::ICON_PANE, LocalGet(3));
                }
                make!(
                    BORDER,
                    "(II)V",
                    4,
                    I32Const(if metal { 2 } else { 0 }),
                    I32Const(0)
                );
                c.extend([
                    LocalGet(2),
                    LocalGet(4),
                    call!(CONT, "setLayout", SET_LAYOUT),
                    LocalGet(2),
                    LocalGet(3),
                    lit!("Center"),
                    call!(CONT, "add", ADD),
                ]);
                if metal {
                    c.push(LocalGet(2));
                    get!("label", s::LABEL_REF);
                    c.extend([lit!("West"), call!(CONT, "add", ADD)]);
                }
            }
            "uninstallComponents" => {
                if metal {
                    widget!();
                    get!("titleListener", s::TITLE_REF);
                    c.push(call!(PUSH, "removeFocusListener", MOUSE_FOCUS));
                    icon!();
                    get!("label", s::LABEL_REF);
                    c.push(call!(CONT, "remove", "(Ljava/awt/Component;)V"));
                    put!("label", s::LABEL_REF, RefNull(NULL_REF));
                } else {
                    needs_toggle!();
                    frame!();
                    c.extend([
                        LocalGet(0),
                        call!(FRAME, "removePropertyChangeListener", PCL_ARG),
                    ]);
                }
                widget!();
                c.extend([
                    LocalGet(0),
                    call!(
                        if metal { PUSH } else { TOGGLE },
                        "removeActionListener",
                        LISTEN
                    ),
                ]);
                if !metal {
                    c.push(End);
                }
                icon!();
                widget!();
                c.push(call!(CONT, "remove", "(Ljava/awt/Component;)V"));
                icon!();
                c.extend([RefNull(NULL_REF), call!(CONT, "setLayout", SET_LAYOUT)]);
                if metal {
                    put!("button", s::BUTTON_REF, RefNull(NULL_REF));
                } else {
                    put!("iconPane", s::ICON_PANE, RefNull(NULL_REF));
                }
            }
            "installListeners" | "uninstallListeners" => {
                let add = k == "installListeners";
                let method = if add {
                    "addPropertyChangeListener"
                } else {
                    "removePropertyChangeListener"
                };
                if add {
                    c.extend([LocalGet(0), direct!(s::BASIC, k, d)]);
                }
                if metal {
                    if add {
                        locals.push(PAYLOAD);
                        make!(s::TITLE, s::METAL_INIT, 1, LocalGet(0));
                        put!("titleListener", s::TITLE_REF, LocalGet(1));
                        widget!();
                        c.extend([LocalGet(1), call!(PUSH, "addFocusListener", MOUSE_FOCUS)]);
                    }
                    frame!();
                    get!("titleListener", s::TITLE_REF);
                    c.push(call!(FRAME, method, PCL_ARG));
                    if !add {
                        put!("titleListener", s::TITLE_REF, RefNull(NULL_REF));
                    }
                } else {
                    icon!();
                    c.extend([LocalGet(0), call!(ICON, method, PCL_ARG)]);
                    if add {
                        needs_toggle!();
                        frame!();
                        c.extend([LocalGet(0), call!(FRAME, method, PCL_ARG), End]);
                    }
                }
                if !add {
                    c.extend([LocalGet(0), direct!(s::BASIC, k, d)]);
                }
            }
            "getMaximumSize" | "getPreferredSize" => c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(s::METAL, "getMinimumSize", SIZE),
            ]),
            "getMinimumSize" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                icon!();
                c.push(call!(CONT, "getLayout", "()Ljava/awt/LayoutManager;"));
                icon!();
                c.extend([
                    call!(
                        LAYOUT,
                        "minimumLayoutSize",
                        "(Ljava/awt/Container;)Ljava/awt/Dimension;"
                    ),
                    LocalSet(2),
                ]);
                let id = l.allocate(class, DIM)?;
                let init = l
                    .construct(class, &method(DIM, "<init>", "(II)V"), id, id)?
                    .context("icon minimum")?;
                c.extend([l.new_object(id), LocalTee(3)]);
                get!("width", "I");
                field(id, read_slot(l, class, m, DIM, "height", "I")?, 2, &mut c);
                c.extend([Call(init), LocalGet(3)]);
            }
            "updateHandle" => {
                locals.extend([PAYLOAD, PAYLOAD, I]);
                widget!();
                c.extend([call!(PUSH, "getPreferredSize", GET_SIZE), LocalSet(1)]);
                let dim = l.classes.load(DIM)?;
                field(dim, read_slot(l, class, m, DIM, "height", "I")?, 1, &mut c);
                c.push(LocalSet(3));
                frame!();
                c.extend([
                    call!(FRAME, "isSelected", "()Z"),
                    If(OBJECT),
                    stat!(look::METAL, "getWindowTitleBackground", metal_theme::COLOR),
                    Else,
                ]);
                icon!();
                c.extend([
                    call!(ICON, "getBackground", "()Ljava/awt/Color;"),
                    End,
                    LocalSet(2),
                ]);
                make!(s::HANDLE, HANDLE_INIT, 1, LocalGet(3), LocalGet(2));
                get!("label", s::LABEL_REF);
                c.extend([LocalGet(1), call!(LABEL, "setIcon", SET_ICON)]);
                get!("label", s::LABEL_REF);
                c.extend([
                    I32Const(0),
                    I32Const(2),
                    I32Const(0),
                    I32Const(1),
                    LocalGet(2),
                    stat!(
                        "javax/swing/BorderFactory",
                        "createMatteBorder",
                        "(IIIILjava/awt/Color;)Ljavax/swing/border/MatteBorder;"
                    ),
                    call!(LABEL, "setBorder", "(Ljavax/swing/border/Border;)V"),
                ]);
            }
            "selectFrame" => {
                c.extend([
                    LocalGet(1),
                    call!("java/awt/event/FocusEvent", "isTemporary", "()Z"),
                    If(E),
                    Return,
                    End,
                ]);
                frame!();
                c.push(call!(FRAME, "isIcon", "()Z"));
                frame!();
                c.extend([
                    call!(FRAME, "isSelected", "()Z"),
                    I32Eqz,
                    I32And,
                    If(E),
                    LocalGet(0),
                    I32Const(1),
                    I32Const(1),
                    call!(s::BASIC, "setFrameState", CHANGE_ARG),
                    End,
                ]);
            }
            "titleChanged" | "propertyChange" => {
                locals.push(PAYLOAD);
                if !metal {
                    c.extend([
                        LocalGet(1),
                        call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                    ]);
                    icon!();
                    c.extend([RefEq, If(E), LocalGet(0)]);
                    icon!();
                    c.extend([direct!(n, "updateStyle", INSTALL), Return, End]);
                    needs_toggle!();
                }
                c.extend([
                    LocalGet(1),
                    call!(CHANGE, "getPropertyName", GET_TEXT),
                    LocalSet(2),
                ]);
                let button = if metal { PUSH } else { TOGGLE };
                for (prop, write, sig) in [
                    ("title", "setText", SET_TEXT),
                    ("frameIcon", "setIcon", SET_ICON),
                    ("selected", "", ""),
                    ("icon", "", ""),
                ] {
                    c.extend([
                        lit!(prop),
                        LocalGet(2),
                        call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                        If(E),
                    ]);
                    if !write.is_empty() {
                        widget!();
                        c.extend([
                            LocalGet(1),
                            call!(CHANGE, "getNewValue", "()Ljava/lang/Object;"),
                            call!(button, write, sig),
                        ]);
                        if !metal && prop == "title" {
                            widget!();
                            frame!();
                            c.extend([
                                call!(FRAME, "getTitle", GET_TEXT),
                                call!(COMPONENT, "setToolTipText", SET_TEXT),
                            ]);
                        }
                    } else if metal {
                        handle!();
                    } else {
                        widget!();
                        frame!();
                        c.extend([call!(FRAME, "isIcon", "()Z"), I32Eqz]);
                        frame!();
                        c.extend([
                            call!(FRAME, "isSelected", "()Z"),
                            I32And,
                            call!(button, "setSelected", "(Z)V"),
                        ]);
                    }
                    c.push(End);
                }
                if !metal {
                    c.push(End);
                }
            }
            "actionPerformed" if metal => {
                c.extend([LocalGet(0), call!(s::BASIC, "deiconize", "()V")])
            }
            "actionPerformed" => {
                locals.push(I);
                widget!();
                c.extend([call!(TOGGLE, "isSelected", "()Z"), LocalTee(2), I32Eqz]);
                frame!();
                c.extend([call!(FRAME, "isIconifiable", "()Z"), I32Eqz, I32And, If(E)]);
                widget!();
                c.extend([
                    I32Const(1),
                    call!(TOGGLE, "setSelected", "(Z)V"),
                    Else,
                    LocalGet(0),
                    I32Const(0),
                    LocalGet(2),
                    I32Eqz,
                    call!(s::BASIC, "setFrameState", CHANGE_ARG),
                    LocalGet(2),
                    If(E),
                    LocalGet(0),
                    I32Const(1),
                    I32Const(1),
                    call!(s::BASIC, "setFrameState", CHANGE_ARG),
                    End,
                    End,
                ]);
            }
            _ => bail!("unknown desktop decoration {k}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
