//! Remember the press event inside the guest until release or export.
//! The source can change its transfer handler while the drag is armed.
use super::*;
use unjw_swing::{
    api::transfer::basic::drag as d,
    transfer::{COPY, LINK, MOVE},
};
const MOUSE: &str = "java/awt/event/MouseEvent";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! global {
        ($name:expr,$sig:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: n.into(),
                    name: $name.into(),
                    descriptor: $sig.into(),
                },
                true,
                false,
            )?
            .index
        };
    }
    macro_rules! call {
        ($ty:expr,$name:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method($ty, $name, $sig), $ty == d::BEFORE)?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($ty:expr,$name:expr,$sig:expr) => {
            Call(l.call(class, &method($ty, $name, $sig), false)?)
        };
    }
    let armed = global!("armed", d::EVENT);
    let component = global!("component", d::SOURCE_TYPE);
    let threshold = global!("motionThreshold", "I");
    match k {
        "clearState" => c.extend([
            RefNull(NULL_REF),
            GlobalSet(armed),
            RefNull(NULL_REF),
            GlobalSet(component),
        ]),
        "mapDragOperationFromModifiers" => {
            locals.push(INT);
            c.extend([
                LocalGet(1),
                RefIsNull,
                LocalGet(0),
                stat!("javax/swing/SwingUtilities", "isLeftMouseButton", d::PRESS),
                I32Eqz,
                I32Or,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                GlobalGet(component),
                call!(HANDLER, "getSourceActions", SOURCE),
                LocalSet(2),
                LocalGet(0),
                call!(MOUSE, "isControlDown", "()Z"),
                If(E),
                LocalGet(2),
                I32Const(LINK),
                I32Const(COPY),
                LocalGet(0),
                call!(MOUSE, "isShiftDown", "()Z"),
                Select,
                I32And,
                Return,
                End,
                LocalGet(0),
                call!(MOUSE, "isShiftDown", "()Z"),
                LocalGet(2),
                I32Const(MOVE),
                I32And,
                I32Or,
                If(E),
                LocalGet(2),
                I32Const(MOVE),
                I32And,
                Return,
                End,
                I32Const(COPY),
                LocalGet(2),
                I32Const(LINK),
                I32And,
                LocalGet(2),
                I32Const(COPY),
                I32And,
                Select,
            ]);
        }
        "mousePressed" => {
            c.extend([
                LocalGet(0),
                call!(MOUSE, "getSource", "()Ljava/lang/Object;"),
                GlobalSet(component),
                LocalGet(0),
                GlobalGet(component),
                call!(COMPONENT, "getTransferHandler", GET),
                stat!(n, "mapDragOperationFromModifiers", d::ACTION),
                I32Eqz,
                If(E),
                stat!(n, "clearState", "()V"),
                I32Const(0),
                Return,
                End,
                Call(
                    l.string_literal(&"awt.dnd.drag.threshold".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                I32Const(5),
                stat!(
                    "java/lang/Integer",
                    "getInteger",
                    "(Ljava/lang/String;I)Ljava/lang/Integer;"
                ),
                call!("java/lang/Integer", "intValue", "()I"),
                GlobalSet(threshold),
                GlobalGet(threshold),
                I32Const(0),
                I32LeS,
                If(E),
                I32Const(5),
                GlobalSet(threshold),
                End,
                LocalGet(0),
                GlobalSet(armed),
                I32Const(1),
            ]);
        }
        "mouseReleased" => {
            c.extend([
                GlobalGet(armed),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                call!(MOUSE, "getSource", "()Ljava/lang/Object;"),
                GlobalGet(component),
                RefEq,
                If(BlockType::Result(PAYLOAD)),
                GlobalGet(armed),
                Else,
                RefNull(NULL_REF),
                End,
                stat!(n, "clearState", "()V"),
            ]);
        }
        "mouseDragged" => {
            locals.extend([PAYLOAD, INT]);
            c.extend([
                GlobalGet(armed),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                call!(MOUSE, "getSource", "()Ljava/lang/Object;"),
                GlobalGet(component),
                RefEq,
                I32Eqz,
                If(E),
                stat!(n, "clearState", "()V"),
                I32Const(0),
                Return,
                End,
            ]);
            for key in ["getX", "getY"] {
                c.extend([
                    LocalGet(0),
                    call!(MOUSE, key, "()I"),
                    GlobalGet(armed),
                    call!(MOUSE, key, "()I"),
                    I32Sub,
                    stat!("java/lang/Math", "abs", "(I)I"),
                    GlobalGet(threshold),
                    I32GtS,
                ]);
            }
            c.extend([
                I32Or,
                If(E),
                LocalGet(0),
                GlobalGet(component),
                call!(COMPONENT, "getTransferHandler", GET),
                LocalTee(2),
                stat!(n, "mapDragOperationFromModifiers", d::ACTION),
                LocalTee(3),
                If(E),
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                GlobalGet(armed),
                call!(d::BEFORE, "dragStarting", d::START),
                End,
                LocalGet(2),
                GlobalGet(component),
                GlobalGet(armed),
                LocalGet(3),
                call!(
                    HANDLER,
                    "exportAsDrag",
                    "(Ljavax/swing/JComponent;Ljava/awt/event/InputEvent;I)V"
                ),
                stat!(n, "clearState", "()V"),
                End,
                End,
                I32Const(1),
            ]);
        }
        _ => bail!("unknown basic drag helper {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
