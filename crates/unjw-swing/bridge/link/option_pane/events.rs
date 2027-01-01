//! Input events update the option pane, and a value change closes a visible
//! internal frame. A window close leaves an already chosen value intact.
use super::*;
use spec::events::{FRAME as FRAME_TYPE, FRAME_HANDLER};
use unjw_swing::api::{
    jlist::{MODEL_API, READ_MODEL, WIDGET},
    text::INPUT,
};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == MODEL_API)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$n:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($n),
                store(class, slot(l, class, m, owner, $k, $d)?),
            ])
        };
    }
    macro_rules! source {
        () => {
            c.extend([
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
            ])
        };
    }
    match m.name.as_str() {
        "<init>" if owner == FRAME_HANDLER => {
            put!("pane", spec::OWNER, 1);
            put!("frame", FRAME_TYPE, 2);
        }
        "<init>" => put!("this$0", spec::DELEGATE, 1),
        "propertyChange" => {
            locals.push(PAYLOAD);
            get!("frame", FRAME_TYPE);
            c.extend([
                LocalTee(2),
                call!(AWT, "isVisible", "()Z"),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            source!();
            get!("pane", spec::OWNER);
            let value = l
                .string_literal(&"value".encode_utf16().collect::<Vec<_>>())
                .1;
            c.extend([
                RefEq,
                LocalGet(1),
                call!("java/beans/PropertyChangeEvent", "getPropertyName", TEXT),
                Call(value),
                RefEq,
                I32And,
                If(E),
                LocalGet(2),
                I32Const(1),
                call!(INTERNAL, "setClosed", "(Z)V"),
                LocalGet(2),
                I32Const(0),
                call!(AWT, "setVisible", "(Z)V"),
                End,
            ]);
        }
        "internalFrameClosing" => {
            let value = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: PANE.into(),
                        name: "UNINITIALIZED_VALUE".into(),
                        descriptor: OBJ.into(),
                    },
                    true,
                    false,
                )?
                .index;
            get!("pane", spec::OWNER);
            c.extend([
                call!(PANE, "getValue", "()Ljava/lang/Object;"),
                GlobalGet(value),
                RefEq,
                If(E),
            ]);
            get!("pane", spec::OWNER);
            c.extend([
                RefNull(NULL_REF),
                call!(PANE, "setValue", "(Ljava/lang/Object;)V"),
                End,
            ]);
        }
        key @ ("actionPerformed" | "mousePressed") => {
            let click = key == "mousePressed";
            locals.extend([PAYLOAD, PAYLOAD]);
            if click {
                c.extend([
                    LocalGet(1),
                    call!("java/awt/event/MouseEvent", "getClickCount", "()I"),
                    I32Const(2),
                    I32Ne,
                    If(E),
                    Return,
                    End,
                ]);
            }
            get!("this$0", spec::DELEGATE);
            c.push(LocalSet(2));
            field(
                l.classes.load(spec::BASIC)?,
                read_slot(l, class, m, spec::BASIC, "optionPane", spec::OWNER)?,
                2,
                &mut c,
            );
            c.extend([LocalTee(3), RefIsNull, If(E), Return, End, LocalGet(3)]);
            source!();
            if click {
                c.extend([
                    LocalTee(2),
                    call!(WIDGET, "getModel", READ_MODEL),
                    LocalGet(2),
                    LocalGet(1),
                    call!(
                        "java/awt/event/MouseEvent",
                        "getPoint",
                        "()Ljava/awt/Point;"
                    ),
                    call!(WIDGET, "locationToIndex", "(Ljava/awt/Point;)I"),
                    call!(MODEL_API, "getElementAt", "(I)Ljava/lang/Object;"),
                ]);
            } else {
                c.push(call!(INPUT, "getText", TEXT));
            }
            c.push(call!(PANE, "setInputValue", "(Ljava/lang/Object;)V"));
            if click {
                c.extend([
                    LocalGet(3),
                    I32Const(0),
                    Call(l.call(
                        class,
                        &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                        false,
                    )?),
                    call!(PANE, "setValue", "(Ljava/lang/Object;)V"),
                ]);
            }
        }
        _ => {}
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
