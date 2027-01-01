//! GlyphView breaks lines against the enclosing paragraph, so a boundary
//! at a style change is only used if it is also a real word boundary.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! spot {
        () => {
            direct!(n, "getBreakSpot", "(II)I")
        };
    }
    match k {
        "clone" => c.extend([LocalGet(0), direct!("java/lang/Object", k, d)]),
        "getBreakSpot" => {
            locals.extend([PAYLOAD, I, I, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                I32GeS,
                If(EMPTY),
                I32Const(-1),
                Return,
                End,
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                call!(ELEMENT, "getParentElement", v::GET_ELEMENT),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(VIEW, "getStartOffset", "()I"),
                LocalSet(4),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                LocalSet(5),
                Else,
                LocalGet(3),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalSet(4),
                LocalGet(3),
                call!(ELEMENT, "getEndOffset", "()I"),
                LocalSet(5),
                End,
                LocalGet(2),
                LocalGet(5),
                I32GeS,
                If(EMPTY),
                LocalGet(5),
                I32Const(1),
                I32Sub,
                LocalSet(2),
                End,
                LocalGet(1),
                LocalGet(2),
                I32GeS,
                If(EMPTY),
                I32Const(-1),
                Return,
                End,
                LocalGet(0),
                LocalGet(4),
                LocalGet(5),
                call!(n, "getText", "(II)Ljavax/swing/text/Segment;"),
                call!(SEGMENT, "toString", "()Ljava/lang/String;"),
                LocalSet(6),
            ]);
            let line = "java/text/BreakIterator";
            let boolean = "java/lang/Boolean";
            c.extend([
                I32Const(1),
                stat!(boolean, "valueOf", "(Z)Ljava/lang/Boolean;"),
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                lit!("multiByte"),
                call!(DOC, "getProperty", attrs::GET),
                call!(boolean, "equals", attrs::BOOL),
                If(EMPTY),
                stat!(line, "getLineInstance", "()Ljava/text/BreakIterator;"),
                LocalTee(7),
                LocalGet(6),
                call!(line, "setText", "(Ljava/lang/String;)V"),
                LocalGet(7),
                LocalGet(2),
                LocalGet(4),
                I32Sub,
                I32Const(1),
                I32Add,
                call!(line, "preceding", "(I)I"),
                LocalGet(4),
                I32Add,
                LocalTee(2),
                I32Const(-1),
                LocalGet(2),
                LocalGet(1),
                I32GtS,
                Select,
                Return,
                End,
            ]);
            c.extend([
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(1),
                I32LeS,
                BrIf(1),
            ]);
            for delta in [1, 0] {
                c.extend([
                    LocalGet(6),
                    LocalGet(2),
                    LocalGet(4),
                    I32Sub,
                    I32Const(delta),
                    I32Sub,
                    call!(STRING, "charAt", "(I)C"),
                    stat!("java/lang/Character", "isWhitespace", "(C)Z"),
                ]);
            }
            c.extend([
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(2),
                Return,
                End,
                LocalGet(2),
                I32Const(1),
                I32Sub,
                LocalSet(2),
                Br(0),
                End,
                End,
                I32Const(-1),
            ]);
        }
        "getMinimumSpan" => {
            locals.extend([I, I, I, F]);
            invalid_axis!();
            c.extend([
                LocalGet(1),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                direct!(VIEW, k, d),
                Return,
                End,
                LocalGet(0),
                call!(VIEW, "getStartOffset", "()I"),
                LocalSet(2),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                LocalSet(3),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(2),
                I32LeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                spot!(),
                LocalTee(4),
                I32Const(-1),
                I32Eq,
                If(EMPTY),
                LocalGet(2),
                LocalSet(4),
                End,
                LocalGet(5),
                LocalGet(0),
                LocalGet(4),
                LocalGet(3),
                call!(n, "getPartialSpan", "(II)F"),
                F32Max,
                LocalSet(5),
                LocalGet(4),
                I32Const(1),
                I32Sub,
                LocalSet(3),
                Br(0),
                End,
                End,
                LocalGet(5),
            ]);
        }
        "breakView" | "getBreakWeight" => {
            let weight = k == "getBreakWeight";
            let pos = if weight { 2 } else { 3 };
            let start = if weight {
                locals.push(I);
                4
            } else {
                2
            };
            locals.extend([I, I]);
            c.extend([LocalGet(1), If(EMPTY), LocalGet(0)]);
            if weight {
                c.extend([LocalGet(1), LocalGet(2), LocalGet(3), direct!(VIEW, k, d)]);
            }
            c.extend([Return, End, LocalGet(0), call!(n, "checkPainter", "()V")]);
            if weight {
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getStartOffset", "()I"),
                    LocalSet(start),
                ]);
            }
            get!("painter", tv::PAINTER_TYPE);
            c.extend([
                LocalGet(0),
                LocalGet(start),
                LocalGet(pos),
                LocalGet(pos + 1),
                call!(tv::PAINTER, "getBoundedPosition", tv::LIMIT),
                LocalSet(5),
            ]);
            if weight {
                c.extend([
                    LocalGet(start),
                    LocalGet(5),
                    I32Eq,
                    If(EMPTY),
                    I32Const(0),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(start),
                LocalGet(5),
                spot!(),
                LocalTee(6),
                I32Const(-1),
                I32Ne,
            ]);
            if weight {
                c.extend([
                    If(BlockType::Result(I)),
                    I32Const(2000),
                    Else,
                    I32Const(1000),
                    End,
                ]);
            } else {
                locals.push(PAYLOAD);
                c.extend([
                    If(EMPTY),
                    LocalGet(6),
                    LocalSet(5),
                    End,
                    LocalGet(0),
                    call!(VIEW, "getStartOffset", "()I"),
                    LocalGet(2),
                    I32Eq,
                    LocalGet(0),
                    call!(VIEW, "getEndOffset", "()I"),
                    LocalGet(5),
                    I32Eq,
                    I32And,
                    If(EMPTY),
                    LocalGet(0),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(5),
                    call!(n, "createFragment", tv::FRAGMENT),
                    LocalTee(7),
                    cast(class),
                    LocalGet(3),
                    I32TruncSatF32S,
                    store(class, slot(l, class, m, n, "x", "I")?),
                    LocalGet(7),
                ]);
            }
        }
        _ => bail!("unsupported glyph breaker {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
