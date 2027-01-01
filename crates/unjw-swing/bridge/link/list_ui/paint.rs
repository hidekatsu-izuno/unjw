//! Guest renderer dispatch for clipped lists and baseline measurement.
use super::*;
use unjw_swing::api::{
    jlist::{BASIC as B, delegate as spec},
    renderer as cell,
};
const RENDERER: &str = "javax/swing/ListCellRenderer";
const G: &str = cell::GRAPHICS;
const I: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, MODEL_API | jl::SEL | RENDERER),
                )?
                .0,
            )
        };
    }
    macro_rules! get {
        ($name:expr,$d:expr) => {
            field(class, read_slot(l, class, m, B, $name, $d)?, 0, &mut c)
        };
    }
    macro_rules! read {
        ($t:expr,$local:expr,$name:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $name, "I")?,
                $local,
                &mut c,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match k {
        "getBaselineResizeBehavior" => {
            let ty =
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::BaselineResizeBehavior);
            let id = l.classes.load_builtin(ty);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(jl::TYPE_UI, k, &m.descriptor), false)?
                        .0,
                ),
                Drop,
                Call(l.initialize(id)),
                GlobalGet(l.object_constant(ty, "CONSTANT_ASCENT").index),
            ]);
        }
        "getBaseline" => {
            locals.extend([PAYLOAD, PAYLOAD, I]);
            let id = l.allocate(class, jl::RENDERER)?;
            let ctor = l
                .construct(class, &method(jl::RENDERER, "<init>", "()V"), id, id)?
                .context("baseline list renderer")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(
                    l.special_call(class, &method(jl::TYPE_UI, k, &m.descriptor), false)?
                        .0,
                ),
                Drop,
            ]);
            get!("list", jl::LTYPE);
            c.extend([
                LocalSet(4),
                l.new_object(id),
                LocalTee(5),
                Call(ctor),
                LocalGet(5),
                LocalGet(4),
                lit!("a"),
                I32Const(-1),
                I32Const(0),
                I32Const(0),
                call!(RENDERER, "getListCellRendererComponent", RENDER),
                LocalTee(5),
                LocalGet(4),
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(4),
                call!(WIDGET, "getFixedCellHeight", "()I"),
                LocalTee(6),
                I32Const(-1),
                I32Eq,
                If(EMPTY),
                LocalGet(5),
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(4),
            ]);
            read!(DIM, 4, "height");
            c.extend([
                LocalSet(6),
                End,
                LocalGet(5),
                I32Const(i32::MAX),
                LocalGet(6),
                call!(AWT, "getBaseline", "(II)I"),
            ]);
            get!("list", jl::LTYPE);
            c.extend([
                call!(WIDGET, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(4),
            ]);
            read!(INSETS, 4, "top");
            c.push(I32Add);
        }
        "paintCell" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I, I]);
            get!("list", jl::LTYPE);
            c.extend([
                LocalSet(8),
                LocalGet(4),
                LocalGet(8),
                LocalGet(5),
                LocalGet(2),
                call!(MODEL_API, "getElementAt", "(I)Ljava/lang/Object;"),
                LocalGet(2),
                LocalGet(6),
                LocalGet(2),
                call!(jl::SEL, "isSelectedIndex", "(I)Z"),
                LocalGet(8),
                call!(AWT, "hasFocus", "()Z"),
                LocalGet(2),
                LocalGet(7),
                I32Eq,
                I32And,
                call!(RENDERER, "getListCellRendererComponent", RENDER),
                LocalSet(9),
            ]);
            read!(RECT, 3, "x");
            c.push(LocalSet(11));
            read!(RECT, 3, "width");
            c.push(LocalSet(12));
            c.extend([
                LocalGet(8),
                lit!("List.isFileList"),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(10),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Boolean")?)),
                If(EMPTY),
                LocalGet(10),
                call!("java/lang/Boolean", "booleanValue", "()Z"),
                If(EMPTY),
                LocalGet(9),
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(10),
                LocalGet(12),
            ]);
            read!(DIM, 10, "width");
            c.extend([
                I32Const(4),
                I32Add,
                Call(l.call(class, &method("java/lang/Math", "min", "(II)I"), false)?),
                LocalSet(13),
                LocalGet(8),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(11),
                LocalGet(12),
                LocalGet(13),
                I32Sub,
                I32Add,
                LocalSet(11),
                End,
                LocalGet(13),
                LocalSet(12),
                End,
                End,
            ]);
            get!("rendererPane", spec::PANE);
            c.extend([LocalGet(1), LocalGet(9), LocalGet(8), LocalGet(11)]);
            read!(RECT, 3, "y");
            c.push(LocalGet(12));
            read!(RECT, 3, "height");
            c.extend([
                I32Const(1),
                call!(cell::PANE, "paintComponent", cell::VALIDATE),
            ]);
        }
        "paint" => {
            // 3 list, 4 renderer, 5 model, 6 selection model, 7 clip, 8 bounds,
            // 9 graphics copy, 10 count, 11 lead, 12 increment, 13 column, 14 index.
            locals.extend([PAYLOAD; 7]);
            locals.extend([I; 5]);
            c.extend([LocalGet(0), call!(B, "maybeUpdateLayoutState", "()V")]);
            get!("list", jl::LTYPE);
            c.extend([
                LocalTee(3),
                call!(
                    WIDGET,
                    "getCellRenderer",
                    "()Ljavax/swing/ListCellRenderer;"
                ),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(3),
                call!(WIDGET, "getModel", READ_MODEL),
                LocalTee(5),
                call!(MODEL_API, "getSize", "()I"),
                LocalTee(10),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                LocalGet(3),
                call!(WIDGET, "getSelectionModel", jl::READ_SEL),
                LocalSet(6),
                LocalGet(3),
                call!(WIDGET, "getLeadSelectionIndex", "()I"),
                LocalTee(11),
                LocalGet(10),
                I32GeS,
                If(EMPTY),
                I32Const(-1),
                LocalSet(11),
                End,
                LocalGet(1),
                call!(G, "getClipBounds", "()Ljava/awt/Rectangle;"),
                LocalSet(7),
                I32Const(1),
                LocalSet(12),
                LocalGet(3),
                call!(WIDGET, "getLayoutOrientation", "()I"),
                I32Const(2),
                I32Eq,
                If(EMPTY),
                LocalGet(3),
                I32Const(0),
                I32Const(0),
                call!(WIDGET, "getCellBounds", "(II)Ljava/awt/Rectangle;"),
                Drop,
            ]);
            get!("columnCount", "I");
            c.extend([
                I32Const(1),
                Call(l.call(class, &method("java/lang/Math", "max", "(II)I"), false)?),
                LocalSet(12),
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(13),
                LocalGet(12),
                I32GeS,
                BrIf(1),
                LocalGet(13),
                LocalSet(14),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(14),
                LocalGet(10),
                I32GeS,
                BrIf(1),
                LocalGet(3),
                LocalGet(14),
                LocalGet(14),
                call!(WIDGET, "getCellBounds", "(II)Ljava/awt/Rectangle;"),
                LocalTee(8),
                RefIsNull,
                BrIf(1),
                Block(EMPTY),
                LocalGet(7),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(7),
                LocalGet(8),
                call!(RECT, "intersects", "(Ljava/awt/Rectangle;)Z"),
                I32Eqz,
                BrIf(1),
                End,
                LocalGet(1),
                call!(G, "create", "()Ljava/awt/Graphics;"),
                LocalTee(9),
            ]);
            for name in ["x", "y", "width", "height"] {
                read!(RECT, 8, name);
            }
            c.extend([
                call!(G, "clipRect", "(IIII)V"),
                LocalGet(0),
                LocalGet(9),
                LocalGet(14),
                LocalGet(8),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                LocalGet(11),
                call!(B, "paintCell", spec::DRAW),
                LocalGet(9),
                call!(G, "dispose", "()V"),
                End,
                LocalGet(14),
                LocalGet(12),
                I32Add,
                LocalSet(14),
                Br(0),
                End,
                End,
                LocalGet(13),
                I32Const(1),
                I32Add,
                LocalSet(13),
                Br(0),
                End,
                End,
            ]);
            get!("rendererPane", spec::PANE);
            c.push(call!(cell::CONTAINER, "removeAll", "()V"));
        }
        _ => bail!("unknown list painting method {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
