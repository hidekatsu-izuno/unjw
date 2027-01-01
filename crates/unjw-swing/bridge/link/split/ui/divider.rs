//! Divider lifecycle, AWT listeners, borders and accessible role.
use super::*;
use unjw_swing::api::accessible;
mod buttons;
const BORDER_API: &str = "javax/swing/border/Border";
const CTX_REF: &str = "Ljavax/accessibility/AccessibleContext;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    if matches!(n, sp::TOGGLE | sp::BUTTONS | sp::METAL_BUTTONS)
        || matches!(
            k,
            "toggle"
                | "initButtons"
                | "createLeftOneTouchButton"
                | "createRightOneTouchButton"
                | "oneTouchExpandableChanged"
        )
    {
        return buttons::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    macro_rules! border {
        ($key:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method(BORDER_API, $key, $d), true)?
                    .0,
            )
        };
    }
    match k {
        "<init>" => c.extend([
            LocalGet(0),
            LocalGet(1),
            ctor!(accessible::AWT_CONTEXT, "(Ljava/awt/Container;)V", class),
        ]),
        "getAccessibleRole" => {
            let role = "javax/accessibility/AccessibleRole";
            let ty = l.classes.load(role)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: role.into(),
                        name: "SEPARATOR".into(),
                        descriptor: "Ljavax/accessibility/AccessibleRole;".into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(ty)), GlobalGet(idx)]);
        }
        "getAccessibleContext" => {
            locals.push(PAYLOAD);
            let context = l.allocate(class, sp::CTX)?;
            get!("accessibleDivider", CTX_REF);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                l.new_object(context),
                LocalTee(1),
                LocalGet(0),
                ctor!(sp::CTX, sp::DIV_INIT, context),
            ]);
            put!("accessibleDivider", CTX_REF, LocalGet(1));
            c.extend([End, LocalGet(1)]);
        }
        "getInsets" => {
            get!("border", BORDER);
            c.extend([
                RefIsNull,
                If(OBJ),
                LocalGet(0),
                base!(CONT, k, INSETS),
                Else,
            ]);
            get!("border", BORDER);
            c.extend([
                LocalGet(0),
                border!("getBorderInsets", "(Ljava/awt/Component;)Ljava/awt/Insets;"),
                End,
            ]);
        }
        "paint" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                base!(CONT, k, "(Ljava/awt/Graphics;)V"),
            ]);
            get!("border", BORDER);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            get!("border", BORDER);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
                LocalGet(0),
                call!(AWT, "getHeight", "()I"),
                border!(
                    "paintBorder",
                    "(Ljava/awt/Component;Ljava/awt/Graphics;IIII)V"
                ),
                End,
            ]);
        }
        "setEnabled" => {
            pane!();
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            pane!();
            c.extend([call!(PANE, "isOneTouchExpandable", "()Z"), If(EMPTY)]);
            for key in ["leftButton", "rightButton"] {
                get!(key, sp::BUTTON);
                c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
                get!(key, sp::BUTTON);
                c.extend([LocalGet(1), call!(BUTTON, "setEnabled", "(Z)V"), End]);
            }
            c.extend([End, End]);
        }
        "isMouseOver" => get!("mouseOver", "Z"),
        "setMouseOver" => put!("mouseOver", "Z", LocalGet(1)),
        "setBasicSplitPaneUI" => {
            pane!();
            c.extend([
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                I32Const(0),
                call!(DIVIDER, "mouseListeners", "(Z)V"),
                End,
            ]);
            put!("splitPaneUI", BASIC_TYPE, LocalGet(1));
            put!("splitPane", PANE_TYPE, RefNull(NULL_REF));
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                cast(class),
                LocalGet(1),
                call!(BASIC, "getSplitPane", GET_PANE),
                set!("splitPane", PANE_TYPE),
            ]);
            pane!();
            c.extend([RefIsNull, If(EMPTY), Return, End, LocalGet(0), cast(class)]);
            pane!();
            c.extend([
                call!(PANE, "getOrientation", "()I"),
                set!("orientation", "I"),
                LocalGet(0),
                I32Const(1),
                call!(DIVIDER, "mouseListeners", "(Z)V"),
                LocalGet(0),
                call!(DIVIDER, "initButtons", "()V"),
            ]);
            pane!();
            c.extend([
                call!(PANE, "isOneTouchExpandable", "()Z"),
                If(EMPTY),
                LocalGet(0),
                call!(DIVIDER, "oneTouchExpandableChanged", "()V"),
                End,
            ]);
        }
        "mouseListeners" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, sp::MOUSE)?;
            c.extend([
                LocalGet(1),
                If(EMPTY),
                l.new_object(ty),
                LocalTee(2),
                LocalGet(0),
                ctor!(sp::MOUSE, sp::DIV_INIT, ty),
            ]);
            put!("mouseHandler", sp::MOUSE_TYPE, LocalGet(2));
            c.push(Else);
            get!("mouseHandler", sp::MOUSE_TYPE);
            c.extend([LocalSet(2), End]);
            for op in ["add", "remove"] {
                c.extend([
                    LocalGet(1),
                    I32Const((op == "add").into()),
                    I32Eq,
                    If(EMPTY),
                ]);
                pane!();
                c.extend([
                    LocalGet(0),
                    call!(
                        AWT,
                        &format!("{op}PropertyChangeListener"),
                        "(Ljava/beans/PropertyChangeListener;)V"
                    ),
                ]);
                for owner in [true, false] {
                    for kind in ["Mouse", "MouseMotion"] {
                        if owner {
                            pane!();
                        } else {
                            c.push(LocalGet(0));
                        }
                        c.extend([
                            LocalGet(2),
                            call!(
                                AWT,
                                &format!("{op}{kind}Listener"),
                                &format!("(Ljava/awt/event/{kind}Listener;)V")
                            ),
                        ]);
                    }
                }
                if op == "remove" {
                    put!("mouseHandler", sp::MOUSE_TYPE, RefNull(NULL_REF));
                }
                c.push(End);
            }
        }
        "propertyChange" => {
            locals.push(PAYLOAD);
            pane!();
            c.extend([
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getPropertyName",
                    "()Ljava/lang/String;"
                ),
                LocalSet(2),
            ]);
            for key in ["orientation", "oneTouchExpandable", "dividerSize"] {
                c.extend([
                    lit!(key),
                    LocalGet(2),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                ]);
                match key {
                    "orientation" => {
                        c.extend([LocalGet(0), cast(class)]);
                        pane!();
                        c.extend([
                            call!(PANE, "getOrientation", "()I"),
                            set!("orientation", "I"),
                            LocalGet(0),
                            call!(CONT, "doLayout", "()V"),
                        ]);
                    }
                    "oneTouchExpandable" => c.extend([
                        LocalGet(0),
                        call!(DIVIDER, "oneTouchExpandableChanged", "()V"),
                    ]),
                    _ => {
                        c.push(LocalGet(0));
                        pane!();
                        c.extend([
                            call!(PANE, "getDividerSize", "()I"),
                            call!(DIVIDER, "setDividerSize", "(I)V"),
                        ]);
                    }
                }
                c.push(End);
            }
        }
        _ => bail!("unsupported divider {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
