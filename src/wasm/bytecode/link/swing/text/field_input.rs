//! Action events and font/viewport callbacks for text components.
use super::*;
use crate::java::classfile::swing::{
    component::COMPONENT,
    range_controls::{BOUNDED, READ_RANGE},
    viewport::VIEW,
};
const AWT: &str = "java/awt/Component";
const DIM: &str = "java/awt/Dimension";
const INSETS: &str = "java/awt/Insets";
const RANGE: &str = "javax/swing/BoundedRangeModel";
const EVENT: &str = "java/awt/event/ActionEvent";
const LISTENER: &str = "java/awt/event/ActionListener";
const COMMAND: &str = "Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let key = m.name.as_str();
    let owner = m.class.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($ty:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($ty, $k, $d),
                    matches!($ty, BOUNDED | LISTENER),
                )?
                .0,
            )
        };
    }
    macro_rules! parent {
        () => {
            Call(
                l.special_call(class, &method(TEXT_COMPONENT, key, d), false)?
                    .0,
            )
        };
    }
    macro_rules! read {
        ($ty:expr,$name:expr,$id:expr) => {
            field(
                l.classes.load($ty)?,
                slot(l, class, m, $ty, $name, "I")?,
                $id,
                &mut c,
            )
        };
    }
    match key {
        "addActionListener" | "removeActionListener" | "getActionListeners" => {
            return super::super::event_dispatch::bind(
                l, class, m, c, COMPONENT, LISTENER, EVENT, false, None,
            );
        }
        "postActionEvent" => c.extend([LocalGet(0), call!(INPUT, "fireActionPerformed", "()V")]),
        "setActionCommand" => c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, INPUT, "command", COMMAND)?),
        ]),
        "fireActionPerformed" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let id = l.allocate(class, EVENT)?;
            let init = l
                .construct(
                    class,
                    &method(EVENT, "<init>", "(Ljava/lang/Object;ILjava/lang/String;)V"),
                    id,
                    id,
                )?
                .context("field action event")?;
            c.extend([l.new_object(id), LocalTee(1), LocalGet(0), I32Const(1001)]);
            field(
                class,
                slot(l, class, m, INPUT, "command", COMMAND)?,
                0,
                &mut c,
            );
            let reflect = "java/lang/reflect/Array";
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                call!(INPUT, "getText", "()Ljava/lang/String;"),
                Else,
                LocalGet(2),
                End,
                Call(init),
                LocalGet(0),
                call!(
                    INPUT,
                    "getActionListeners",
                    "()[Ljava/awt/event/ActionListener;"
                ),
                LocalGet(1),
                RefFunc(l.call(
                    class,
                    &method(reflect, "getLength", "(Ljava/lang/Object;)I"),
                    false,
                )?),
                RefFunc(l.call(
                    class,
                    &method(reflect, "get", "(Ljava/lang/Object;I)Ljava/lang/Object;"),
                    false,
                )?),
                RefFunc(
                    l.virtual_call(
                        class,
                        &method(
                            LISTENER,
                            "actionPerformed",
                            "(Ljava/awt/event/ActionEvent;)V",
                        ),
                        true,
                    )?
                    .0,
                ),
                Call(l.import(Import::SwingMenuDispatch)),
            ]);
        }
        "isValidateRoot" => c.extend([
            LocalGet(0),
            call!(AWT, "getParent", "()Ljava/awt/Container;"),
            RefTestNonNull(HeapType::Concrete(l.classes.load(VIEW)?)),
            I32Eqz,
        ]),
        "setDocument" => c.extend([LocalGet(0), LocalGet(1), parent!()]),
        "createDefaultModel" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, PLAIN)?;
            let init = l
                .construct(class, &method(PLAIN, "<init>", "()V"), id, id)?
                .context("field document")?;
            c.extend([l.new_object(id), LocalTee(1), Call(init), LocalGet(1)]);
        }
        "setFont" => {
            c.extend([LocalGet(0), LocalGet(1), parent!()]);
            for name in ["columnWidth", "rowHeight"] {
                if name == "rowHeight" && owner != AREA {
                    continue;
                }
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(0),
                    store(class, slot(l, class, m, owner, name, "I")?),
                ]);
            }
        }
        "getColumnWidth" | "getRowHeight" => {
            let row = key == "getRowHeight";
            let idx = slot(
                l,
                class,
                m,
                owner,
                if row { "rowHeight" } else { "columnWidth" },
                "I",
            )?;
            field(class, idx, 0, &mut c);
            c.extend([
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                cast(class),
                LocalGet(0),
                LocalGet(0),
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                call!(
                    COMPONENT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
            ]);
            if row {
                c.push(call!("java/awt/FontMetrics", "getHeight", "()I"));
            } else {
                c.extend([
                    I32Const(109),
                    call!("java/awt/FontMetrics", "charWidth", "(C)I"),
                ]);
            }
            c.extend([store(class, idx), End]);
            field(class, idx, 0, &mut c);
        }
        "getPreferredScrollableViewportSize" if owner == TEXT_COMPONENT => {
            c.extend([
                LocalGet(0),
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
            ]);
        }
        "getPreferredSize" | "getPreferredScrollableViewportSize" => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(0),
                parent!(),
                LocalSet(1),
                LocalGet(0),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(2),
            ]);
            for (count, unit, dim, before, after) in [
                ("getColumns", "getColumnWidth", "width", "left", "right"),
                ("getRows", "getRowHeight", "height", "top", "bottom"),
            ] {
                if dim == "height" && owner == INPUT {
                    continue;
                }
                c.extend([
                    LocalGet(0),
                    call!(owner, count, "()I"),
                    LocalTee(3),
                    If(EMPTY),
                    LocalGet(1),
                    cast(l.classes.load(DIM)?),
                    LocalGet(3),
                    LocalGet(0),
                    call!(owner, unit, "()I"),
                ]);
                read!(INSETS, before, 2);
                read!(INSETS, after, 2);
                if owner == AREA && key == "getPreferredSize" {
                    read!(DIM, dim, 1);
                } else {
                    c.push(I32Const(i32::MIN));
                }
                c.extend([
                    Call(l.import(Import::SwingFieldWidth)),
                    store(l.classes.load(DIM)?, slot(l, class, m, DIM, dim, "I")?),
                    End,
                ]);
            }
            c.push(LocalGet(1));
        }
        "getScrollableUnitIncrement" | "getScrollableBlockIncrement" => {
            c.extend([LocalGet(2), I32Const(1), I32GtU, If(EMPTY)]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.extend([End, LocalGet(2), If(BlockType::Result(ValType::I32))]);
            if owner == AREA {
                c.extend([
                    LocalGet(0),
                    call!(AREA, "getRowHeight", "()I"),
                    Else,
                    LocalGet(0),
                    call!(AREA, "getColumnWidth", "()I"),
                    End,
                ]);
            } else {
                read!("java/awt/Rectangle", "height", 1);
                c.push(Else);
                read!("java/awt/Rectangle", "width", 1);
                c.push(End);
                if key == "getScrollableUnitIncrement" {
                    c.extend([I32Const(10), I32DivS]);
                }
            }
        }
        "getScrollableTracksViewportWidth" if owner == AREA => {
            c.extend([
                LocalGet(0),
                call!(AREA, "getLineWrap", "()Z"),
                If(BlockType::Result(ValType::I32)),
                I32Const(1),
                Else,
                LocalGet(0),
                parent!(),
                End,
            ]);
        }
        "getScrollableTracksViewportWidth" | "getScrollableTracksViewportHeight" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let width = key.ends_with("Width");
            c.extend([
                LocalGet(0),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(VIEW)?)),
                If(BlockType::Result(ValType::I32)),
                LocalGet(1),
                call!(AWT, if width { "getWidth" } else { "getHeight" }, "()I"),
                LocalGet(0),
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(2),
            ]);
            read!(DIM, if width { "width" } else { "height" }, 2);
            c.extend([I32GtS, Else, I32Const(0), End]);
        }
        "scrollRectToVisible" => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(2),
                LocalGet(0),
                call!(INPUT, "getHorizontalVisibility", READ_RANGE),
                LocalSet(3),
            ]);
            read!("java/awt/Rectangle", "x", 1);
            read!("java/awt/Rectangle", "width", 1);
            read!(INSETS, "left", 2);
            c.extend([
                LocalGet(3),
                call!(RANGE, "getValue", "()I"),
                LocalGet(3),
                call!(RANGE, "getExtent", "()I"),
                Call(l.import(Import::SwingFieldOffset)),
                LocalSet(4),
                LocalSet(5),
                LocalGet(4),
                If(EMPTY),
                LocalGet(3),
                LocalGet(5),
                call!(RANGE, "setValue", "(I)V"),
                End,
            ]);
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
