//! Paragraph-specific alignment and tab measurement.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = tv::PARAGRAPH;
    let k = m.name.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! base {
        () => {
            get!("tabBase", "I");
            c.push(F32ConvertI32S)
        };
    }
    match k {
        "getAlignment" => {
            locals.push(I);
            invalid_axis!();
            c.extend([
                LocalGet(1),
                I32Eqz,
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                I32Eqz,
                I32Or,
                If(EMPTY),
                F32Const(0.5f32.into()),
                Return,
                End,
                LocalGet(0),
                I32Const(1),
                call!(VIEW, "getPreferredSpan", v::AXIS),
                I32TruncSatF32S,
                LocalTee(2),
                I32Eqz,
                If(EMPTY),
                F32Const(0f32.into()),
                Return,
                End,
                LocalGet(0),
                I32Const(0),
                call!(VIEW, "getView", v::CHILD),
                I32Const(1),
                call!(VIEW, "getPreferredSpan", v::AXIS),
                I32TruncSatF32S,
                I32Const(2),
                I32DivS,
                F32ConvertI32S,
                LocalGet(2),
                F32ConvertI32S,
                F32Div,
            ]);
        }
        "getBreakWeight" => c.push(I32Const(0)),
        "breakView" => {
            c.extend([
                LocalGet(1),
                I32Const(1),
                I32Eq,
                LocalGet(3),
                RefIsNull,
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(3),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(3),
                LocalGet(0),
            ]);
            rect!(3, "width");
            c.push(F32ConvertI32S);
            rect!(3, "height");
            c.extend([
                F32ConvertI32S,
                call!(VIEW, "setSize", "(FF)V"),
                End,
                LocalGet(0),
            ]);
        }
        "paint" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(2),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(3),
                LocalGet(0),
                cast(class),
            ]);
            rect!(3, "x");
            c.extend([
                LocalGet(0),
                call!(tv::COMPOSITE, "getLeftInset", "()S"),
                I32Add,
                store(class, slot(l, class, m, n, "tabBase", "I")?),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                direct!(tv::BOX_VIEW, k, tv::PAINT),
            ]);
        }
        "getTabBase" => {
            base!();
        }
        "getFlowSpan" | "getFlowStart" => {
            locals.push(I);
            c.extend([LocalGet(1), I32Eqz, If(EMPTY)]);
            get!("firstLineIndent", "I");
            c.extend([I32Extend16S, LocalSet(2), End]);
            if k == "getFlowStart" {
                get!("tabBase", "I");
                c.extend([LocalGet(2), I32Add]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    direct!(tv::FLOW, k, "(I)I"),
                    LocalTee(1),
                    I32Const(i32::MAX),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(1),
                    Return,
                    End,
                    LocalGet(1),
                    LocalGet(2),
                    I32Sub,
                ]);
            }
        }
        "getPartialSize" => {
            locals.extend([I, I, PAYLOAD, I, I, F]);
            let tabable = "javax/swing/text/TabableView";
            c.extend([
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                LocalGet(1),
                call!(ELEMENT, "getElementIndex", "(I)I"),
                LocalSet(3),
                LocalGet(0),
                call!(n, "getLayoutViewCount", "()I"),
                LocalSet(4),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(1),
                LocalGet(2),
                I32GeS,
                BrIf(1),
                LocalGet(3),
                LocalGet(4),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(3),
                call!(n, "getLayoutView", v::CHILD),
                LocalTee(5),
                call!(VIEW, "getEndOffset", "()I"),
                LocalTee(6),
                LocalGet(2),
                LocalGet(6),
                LocalGet(2),
                I32LtS,
                Select,
                LocalSet(7),
                LocalGet(8),
                LocalGet(5),
            ]);
            let tested = l.classes.load(tabable)?;
            l.type_test(tested, &mut c);
            c.extend([
                If(BlockType::Result(F)),
                LocalGet(5),
                LocalGet(1),
                LocalGet(7),
                Call(
                    l.virtual_call(class, &method(tabable, "getPartialSpan", "(II)F"), true)?
                        .0,
                ),
                Else,
                LocalGet(1),
                LocalGet(5),
                call!(VIEW, "getStartOffset", "()I"),
                I32Ne,
                LocalGet(7),
                LocalGet(6),
                I32Ne,
                I32Or,
                If(EMPTY),
                F32Const(0f32.into()),
                Return,
                End,
                LocalGet(5),
                I32Const(0),
                call!(VIEW, "getPreferredSpan", v::AXIS),
                End,
                F32Add,
                LocalSet(8),
                LocalGet(6),
                LocalSet(1),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
                LocalGet(8),
            ]);
        }
        "findOffsetToCharactersInString" => {
            locals.extend([PAYLOAD, I, I, I]);
            let chars = l.classes.load("[C")?;
            c.extend([
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                LocalTee(4),
                LocalGet(2),
                I32LeS,
                LocalGet(2),
                I32Const(0),
                I32LtS,
                I32Or,
                If(EMPTY),
                I32Const(-1),
                Return,
                End,
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                LocalGet(2),
                LocalGet(4),
                LocalGet(2),
                I32Sub,
                call!(DOC, "getText", "(II)Ljava/lang/String;"),
                LocalSet(3),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(5),
                LocalGet(1),
                cast(chars),
                ArrayLen,
                I32GeS,
                BrIf(1),
                LocalGet(3),
                LocalGet(1),
                cast(chars),
                LocalGet(5),
                ArrayGetU(chars),
                call!(STRING, "indexOf", "(I)I"),
                LocalTee(6),
                I32Const(0),
                I32GeS,
                If(EMPTY),
                LocalGet(6),
                LocalGet(2),
                I32Add,
                LocalTee(6),
                LocalGet(4),
                I32LtS,
                If(EMPTY),
                LocalGet(6),
                LocalSet(4),
                End,
                End,
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalSet(5),
                Br(0),
                End,
                End,
                LocalGet(4),
                I32Const(-1),
                LocalGet(4),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                I32LtS,
                Select,
            ]);
        }
        "nextTabStop" => {
            const STOP: &str = "javax/swing/text/TabStop";
            let chars = l.classes.load("[C")?;
            locals.extend([PAYLOAD, I, F, I, PAYLOAD]);
            get!("justification", "I");
            c.extend([
                If(EMPTY),
                LocalGet(1),
                F32Const(10f32.into()),
                F32Add,
                Return,
                End,
                LocalGet(1),
            ]);
            base!();
            c.extend([F32Sub, LocalSet(1)]);
            base!();
            c.extend([
                LocalGet(0),
                call!(n, "getTabSet", "()Ljavax/swing/text/TabSet;"),
                LocalTee(3),
                RefIsNull,
                If(BlockType::Result(F)),
                LocalGet(1),
                I32TruncSatF32S,
                I32Const(72),
                I32DivS,
                I32Const(1),
                I32Add,
                I32Const(72),
                I32Mul,
                F32ConvertI32S,
                Else,
                LocalGet(3),
                LocalGet(1),
                F32Const(0.01f32.into()),
                F32Add,
                call!(
                    "javax/swing/text/TabSet",
                    "getTabAfter",
                    "(F)Ljavax/swing/text/TabStop;"
                ),
                LocalTee(3),
                RefIsNull,
                If(BlockType::Result(F)),
                LocalGet(1),
                F32Const(5f32.into()),
                F32Add,
                Else,
                LocalGet(3),
                call!(STOP, "getPosition", "()F"),
                LocalSet(5),
                LocalGet(3),
                call!(STOP, "getAlignment", "()I"),
                LocalTee(4),
                I32Const(1),
                I32Eq,
                LocalGet(4),
                I32Const(2),
                I32Eq,
                I32Or,
                LocalGet(4),
                I32Const(4),
                I32Eq,
                I32Or,
                If(EMPTY),
                LocalGet(4),
                I32Const(4),
                I32Eq,
                I32Const(1),
                I32Add,
                l.new_array(chars),
                LocalTee(7),
                cast(chars),
                I32Const(0),
                I32Const(9),
                ArraySet(chars),
                LocalGet(4),
                I32Const(4),
                I32Eq,
                If(EMPTY),
                LocalGet(7),
                cast(chars),
                I32Const(1),
                I32Const(46),
                ArraySet(chars),
                End,
                LocalGet(0),
                LocalGet(7),
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalTee(2),
                call!(n, "findOffsetToCharactersInString", "([CI)I"),
                LocalTee(6),
                I32Const(-1),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                LocalSet(6),
                End,
                LocalGet(1),
                LocalGet(5),
                LocalGet(0),
                LocalGet(2),
                LocalGet(6),
                call!(n, "getPartialSize", "(II)F"),
                F32Const(2f32.into()),
                F32Const(1f32.into()),
                LocalGet(4),
                I32Const(2),
                I32Eq,
                Select,
                F32Div,
                F32Sub,
                F32Max,
                LocalSet(5),
                End,
                LocalGet(5),
                End,
                End,
                F32Add,
            ]);
        }
        _ => bail!("paragraph hook {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
