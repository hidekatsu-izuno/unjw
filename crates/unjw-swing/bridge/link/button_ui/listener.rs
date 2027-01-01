use super::*;
use unjw_swing::api::root::{GET_ROOT, ROOT};
const MOUSE: &str = "java/awt/event/MouseEvent";
const PROP: &str = "java/beans/PropertyChangeEvent";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![PAYLOAD, PAYLOAD];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == MODEL)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! put{($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,HANDLER,$k,$d)?)])}}
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, HANDLER, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! left {
        () => {
            c.extend([
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        UTILITIES,
                        "isLeftMouseButton",
                        "(Ljava/awt/event/MouseEvent;)Z",
                    ),
                    false,
                )?),
            ])
        };
    }
    macro_rules! set {
        ($k:expr,$v:expr) => {
            c.extend([LocalGet(3), I32Const($v), call!(MODEL, $k, "(Z)V")])
        };
    }
    if !matches!(
        k,
        "<init>" | "checkOpacity" | "mouseMoved" | "mouseDragged" | "mouseClicked"
    ) {
        let event = if k.starts_with("mouse") {
            MOUSE
        } else if k.starts_with("focus") {
            "java/awt/event/FocusEvent"
        } else if k == "stateChanged" {
            "javax/swing/event/ChangeEvent"
        } else {
            PROP
        };
        c.extend([LocalGet(1), call!(event, "getSource", SOURCE), LocalSet(2)]);
    }
    match k {
        "<init>" => put!("lastPressedTimestamp", "J", I64Const(-1)),
        "mouseMoved" | "mouseDragged" | "mouseClicked" => {}
        "checkOpacity" => c.extend([
            LocalGet(1),
            LocalGet(1),
            call!(B, "isContentAreaFilled", "()Z"),
            call!(JC, "setOpaque", "(Z)V"),
        ]),
        "propertyChange" => {
            c.extend([
                LocalGet(1),
                call!(PROP, "getPropertyName", ui::PREFIX),
                LocalSet(3),
            ]);
            caption::property(l, class, &mut c, false)?;
            for (p, method) in [
                ("mnemonic", "updateMnemonicBinding"),
                ("contentAreaFilled", "checkOpacity"),
            ] {
                c.extend([
                    lit!(p),
                    LocalGet(3),
                    call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                    If(E),
                    LocalGet(0),
                    LocalGet(2),
                    call!(HANDLER, method, BUTTON_ARG),
                    End,
                ]);
            }
        }
        "stateChanged" => c.extend([LocalGet(2), call!(JC, "repaint", "()V")]),
        "focusGained" | "focusLost" => {
            let gained = k == "focusGained";
            if gained {
                c.extend([
                    LocalGet(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(PUSH)?)),
                    If(E),
                    LocalGet(2),
                    call!(PUSH, "isDefaultCapable", "()Z"),
                    If(E),
                ]);
            }
            c.extend([
                LocalGet(2),
                call!(JC, "getRootPane", GET_ROOT),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            if gained {
                c.extend([
                    LocalGet(3),
                    lit!("temporaryDefaultButton"),
                    LocalGet(2),
                    call!(
                        JC,
                        "putClientProperty",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    LocalGet(3),
                    LocalGet(2),
                    call!(ROOT, "setDefaultButton", "(Ljavax/swing/JButton;)V"),
                    LocalGet(3),
                    lit!("temporaryDefaultButton"),
                    RefNull(NULL_REF),
                    call!(
                        JC,
                        "putClientProperty",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    End,
                    End,
                    End,
                ]);
            } else {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(3),
                    lit!("initialDefaultButton"),
                    call!(JC, "getClientProperty", GET),
                    LocalTee(4),
                    LocalGet(2),
                    RefEq,
                    I32Eqz,
                    If(E),
                    LocalGet(3),
                    LocalGet(4),
                    call!(ROOT, "setDefaultButton", "(Ljavax/swing/JButton;)V"),
                    End,
                    End,
                    LocalGet(2),
                    call!(B, "getModel", GET_MODEL),
                    LocalSet(3),
                ]);
                set!("setArmed", 0);
                set!("setPressed", 0);
            }
            c.extend([LocalGet(2), call!(JC, "repaint", "()V")]);
        }
        "mousePressed" => {
            locals.extend([ValType::I64, ValType::I64]);
            left!();
            c.extend([
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(2),
                LocalGet(1),
                call!(MOUSE, "getX", "()I"),
                LocalGet(1),
                call!(MOUSE, "getY", "()I"),
                call!(JC, "contains", "(II)Z"),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            get!("lastPressedTimestamp", "J");
            c.push(LocalSet(4));
            put!(
                "lastPressedTimestamp",
                "J",
                LocalGet(1),
                call!(MOUSE, "getWhen", "()J"),
                LocalTee(5)
            );
            c.extend([
                LocalGet(4),
                I64Const(-1),
                I64Ne,
                LocalGet(5),
                LocalGet(4),
                I64Sub,
                LocalTee(5),
                I64Const(0),
                I64GtS,
                I32And,
                LocalGet(5),
                LocalGet(2),
                call!(B, "getMultiClickThreshhold", "()J"),
                I64LtS,
                I32And,
                If(E),
            ]);
            put!("shouldDiscardRelease", "Z", I32Const(1));
            c.extend([
                Return,
                End,
                LocalGet(2),
                call!(B, "getModel", GET_MODEL),
                LocalTee(3),
                call!(MODEL, "isEnabled", "()Z"),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(3),
                call!(MODEL, "isArmed", "()Z"),
                I32Eqz,
                If(E),
            ]);
            set!("setArmed", 1);
            c.push(End);
            set!("setPressed", 1);
            c.extend([
                LocalGet(2),
                call!(AWT, "hasFocus", "()Z"),
                I32Eqz,
                LocalGet(2),
                call!(JC, "isRequestFocusEnabled", "()Z"),
                I32And,
                If(E),
                LocalGet(2),
                call!(JC, "requestFocus", "()V"),
                End,
            ]);
        }
        "mouseReleased" => {
            left!();
            c.extend([I32Eqz, If(E), Return, End]);
            get!("shouldDiscardRelease", "Z");
            c.push(If(E));
            put!("shouldDiscardRelease", "Z", I32Const(0));
            c.extend([
                Return,
                End,
                LocalGet(2),
                call!(B, "getModel", GET_MODEL),
                LocalSet(3),
            ]);
            set!("setPressed", 0);
            set!("setArmed", 0);
        }
        "mouseEntered" | "mouseExited" => {
            let enter = k == "mouseEntered";
            c.extend([
                LocalGet(2),
                call!(B, "getModel", GET_MODEL),
                LocalSet(3),
                LocalGet(2),
                call!(B, "isRolloverEnabled", "()Z"),
            ]);
            if enter {
                left!();
                c.extend([I32Eqz, I32And]);
            }
            c.push(If(E));
            set!("setRollover", enter as i32);
            c.push(End);
            if enter {
                c.extend([LocalGet(3), call!(MODEL, "isPressed", "()Z"), If(E)]);
                set!("setArmed", 1);
                c.push(End);
            } else {
                set!("setArmed", 0);
            }
        }
        _ => bail!("unknown basic button listener {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
