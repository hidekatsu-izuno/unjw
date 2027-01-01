//! Route state changes to the frame's UI and the desktop's current manager.
use super::*;
mod border;
const EVENT: &str = "java/beans/PropertyChangeEvent";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    if n == s::BORDER {
        return border::bind(l, class, m);
    }
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let basic = l.classes.load(s::BASIC)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($i:expr,$k:expr,$t:expr) => {
            field(basic, read_slot(l, class, m, s::BASIC, $k, $t)?, $i, &mut c)
        };
    }
    macro_rules! put {($i:expr,$k:expr,$t:expr,$($v:expr),+)=>{c.extend([LocalGet($i),cast(basic),$($v,)+store(basic,slot(l,class,m,s::BASIC,$k,$t)?)])};}
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! when {
        ($s:expr) => {
            c.extend([
                lit!($s),
                LocalGet(4),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(E),
            ])
        };
    }
    if n == s::METAL {
        c.extend([
            LocalGet(0),
            Call(l.special_call(class, &method(s::BASIC, k, "()V"), false)?.0),
        ]);
    } else if n == s::BASIC {
        if matches!(k, "installMouseHandlers" | "deinstallMouseHandlers") {
            for kind in ["Mouse", "MouseMotion"] {
                c.push(LocalGet(1));
                get!(0, "borderListener", s::MOUSE_TYPE);
                c.push(call!(
                    COMP,
                    &format!(
                        "{}{kind}Listener",
                        if k == "installMouseHandlers" {
                            "add"
                        } else {
                            "remove"
                        }
                    ),
                    &format!("(Ljava/awt/event/{kind}Listener;)V")
                ));
            }
        } else {
            let add = k == "installListeners";
            locals.extend([PAYLOAD, PAYLOAD]);
            get!(0, "frame", desk::TYPE);
            c.push(LocalSet(1));
            if add {
                put!(
                    0,
                    "borderListener",
                    s::MOUSE_TYPE,
                    LocalGet(0),
                    LocalGet(1),
                    call!(s::BASIC, "createBorderListener", s::CREATE_BORDER)
                );
                put!(
                    0,
                    "propertyChangeListener",
                    desk::PCL,
                    LocalGet(0),
                    call!(s::BASIC, "createPropertyChangeListener", desk::CREATE_PCL)
                );
                c.push(LocalGet(1));
                get!(0, "propertyChangeListener", desk::PCL);
                c.extend([
                    call!(
                        FRAME,
                        "addPropertyChangeListener",
                        "(Ljava/beans/PropertyChangeListener;)V"
                    ),
                    LocalGet(0),
                    LocalGet(1),
                    call!(s::BASIC, "installMouseHandlers", desk::INSTALL),
                ]);
                put!(
                    0,
                    "glassPaneDispatcher",
                    s::GLASS_TYPE,
                    LocalGet(0),
                    call!(
                        s::BASIC,
                        "createGlassPaneDispatcher",
                        "()Ljavax/swing/event/MouseInputListener;"
                    )
                );
            } else {
                c.extend([
                    LocalGet(0),
                    RefNull(NULL_REF),
                    call!(s::BASIC, "watchParent", "(Ljava/awt/Container;)V"),
                ]);
            }
            get!(0, "glassPaneDispatcher", s::GLASS_TYPE);
            c.extend([LocalTee(2), RefIsNull, I32Eqz, If(E)]);
            for kind in ["Mouse", "MouseMotion"] {
                c.extend([
                    LocalGet(1),
                    call!(FRAME, "getGlassPane", "()Ljava/awt/Component;"),
                    LocalGet(2),
                    call!(
                        COMP,
                        &format!("{}{kind}Listener", if add { "add" } else { "remove" }),
                        &format!("(Ljava/awt/event/{kind}Listener;)V")
                    ),
                ]);
            }
            c.push(End);
            if add {
                put!(
                    0,
                    "componentListener",
                    s::COMPONENT_TYPE,
                    LocalGet(0),
                    call!(
                        s::BASIC,
                        "createComponentListener",
                        "()Ljava/awt/event/ComponentListener;"
                    )
                );
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(FRAME, "getParent", PARENT),
                    call!(s::BASIC, "watchParent", "(Ljava/awt/Container;)V"),
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(s::BASIC, "deinstallMouseHandlers", desk::INSTALL),
                    LocalGet(1),
                ]);
                get!(0, "propertyChangeListener", desk::PCL);
                c.push(call!(
                    FRAME,
                    "removePropertyChangeListener",
                    "(Ljava/beans/PropertyChangeListener;)V"
                ));
                for (key, ty) in [
                    ("componentListener", s::COMPONENT_TYPE),
                    ("borderListener", s::MOUSE_TYPE),
                    ("propertyChangeListener", desk::PCL),
                    ("glassPaneDispatcher", s::GLASS_TYPE),
                ] {
                    put!(0, key, ty, RefNull(NULL_REF));
                }
            }
        }
    } else {
        locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
        field(
            class,
            read_slot(l, class, m, n, "this$0", s::TYPE)?,
            0,
            &mut c,
        );
        c.push(LocalSet(2));
        get!(2, "frame", desk::TYPE);
        c.extend([LocalTee(3), RefIsNull, If(E), Return, End]);
        match k {
            "internalFrameClosed" => c.extend([
                LocalGet(3),
                LocalGet(0),
                call!(
                    FRAME,
                    "removeInternalFrameListener",
                    "(Ljavax/swing/event/InternalFrameListener;)V"
                ),
            ]),
            "internalFrameActivated" => c.extend([
                LocalGet(2),
                call!(s::BASIC, "activateKeyboardActions", "()V"),
            ]),
            "internalFrameDeactivated" => c.extend([
                LocalGet(2),
                I32Const(0),
                call!(s::BASIC, "setKeyBindingActive", "(Z)V"),
            ]),
            "componentResized" => c.extend([
                LocalGet(3),
                call!(FRAME, "isMaximum", "()Z"),
                If(E),
                LocalGet(1),
                call!("java/awt/event/ComponentEvent", "getSource", GET),
                LocalSet(4),
                LocalGet(3),
                I32Const(0),
                I32Const(0),
                LocalGet(4),
                call!(COMP, "getWidth", "()I"),
                LocalGet(4),
                call!(COMP, "getHeight", "()I"),
                call!(FRAME, "setBounds", "(IIII)V"),
                End,
            ]),
            "propertyChange" => {
                c.extend([
                    LocalGet(1),
                    call!(EVENT, "getPropertyName", GET_TEXT),
                    LocalSet(4),
                ]);
                for (prop, set, clear) in [
                    ("closed", "closeFrame", None),
                    ("icon", "iconifyFrame", Some("deiconifyFrame")),
                    ("maximum", "maximizeFrame", Some("minimizeFrame")),
                    ("selected", "activateFrame", Some("deactivateFrame")),
                ] {
                    when!(prop);
                    c.extend([
                        LocalGet(1),
                        call!(EVENT, "getNewValue", GET),
                        call!("java/lang/Boolean", "booleanValue", "()Z"),
                        If(E),
                        LocalGet(2),
                        LocalGet(3),
                        call!(s::BASIC, set, desk::ARG),
                    ]);
                    if let Some(op) = clear {
                        c.extend([
                            Else,
                            LocalGet(2),
                            LocalGet(3),
                            call!(s::BASIC, op, desk::ARG),
                        ]);
                    }
                    c.extend([End, Return, End]);
                }
                when!("ancestor");
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    call!(FRAME, "getParent", PARENT),
                    call!(s::BASIC, "watchParent", "(Ljava/awt/Container;)V"),
                    Return,
                    End,
                ]);
                when!("JInternalFrame.isPalette");
                c.push(LocalGet(2));
                let metal = l.classes.load(s::METAL)?;
                l.type_test(metal, &mut c);
                c.extend([
                    If(E),
                    LocalGet(1),
                    call!(EVENT, "getNewValue", GET),
                    LocalTee(5),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    LocalGet(5),
                    call!("java/lang/Boolean", "booleanValue", "()Z"),
                    call!(s::METAL, "setPalette", "(Z)V"),
                    End,
                    End,
                    Return,
                    End,
                ]);
                let dim = l.classes.load(DIM)?;
                for prop in ["title", "closable", "iconable", "maximizable"] {
                    when!(prop);
                    c.extend([
                        LocalGet(3),
                        call!(FRAME, "getMinimumSize", SIZE),
                        LocalSet(5),
                    ]);
                    field(dim, read_slot(l, class, m, DIM, "width", "I")?, 5, &mut c);
                    c.extend([
                        LocalGet(3),
                        call!(FRAME, "getWidth", "()I"),
                        I32GtS,
                        If(E),
                        LocalGet(3),
                    ]);
                    field(dim, read_slot(l, class, m, DIM, "width", "I")?, 5, &mut c);
                    c.extend([
                        LocalGet(3),
                        call!(FRAME, "getHeight", "()I"),
                        call!(FRAME, "setSize", "(II)V"),
                        End,
                        Return,
                        End,
                    ]);
                }
            }
            _ => {}
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
