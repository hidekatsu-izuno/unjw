use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = p::FIELD_VIEW;
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! vis {
        ($key:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method(FIELD_RANGE, $key, $sig), true)?
                    .0,
            )
        };
    }
    macro_rules! adjust {
        ($id:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet($id),
                call!(n, "adjustAllocation", p::ADJUST),
            ])
        };
    }
    match k {
        "getFontMetrics" => c.extend([
            LocalGet(0),
            call!(VIEW, "getContainer", v::HOST),
            LocalGet(0),
            call!(VIEW, "getContainer", v::HOST),
            call!(AWT, "getFont", tv::FONT),
            call!(
                AWT,
                "getFontMetrics",
                "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
            ),
        ]),
        "getResizeWeight" => c.extend([LocalGet(1), I32Eqz]),
        "getPreferredSpan" => c.extend([LocalGet(0), LocalGet(1), direct!(p::PLAIN_VIEW, k, d)]),
        "modelToView" => {
            c.extend([LocalGet(0), LocalGet(1)]);
            adjust!(2);
            c.extend([LocalGet(3), direct!(p::PLAIN_VIEW, k, d)]);
        }
        "viewToModel" => {
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2)]);
            adjust!(3);
            c.extend([LocalGet(4), direct!(p::PLAIN_VIEW, k, d)]);
        }
        "insertUpdate" | "removeUpdate" => {
            c.extend([LocalGet(0), LocalGet(1)]);
            adjust!(2);
            c.extend([LocalGet(3), direct!(p::PLAIN_VIEW, k, d)]);
            locals.extend([PAYLOAD, PAYLOAD, I, I, I]);
            c.extend([
                LocalGet(0),
                call!(VIEW, "getContainer", v::HOST),
                LocalTee(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load(FIELD)?)),
                If(EMPTY),
                LocalGet(4),
                call!(FIELD, "getHorizontalVisibility", GET_VIS),
                LocalTee(5),
                vis!("getExtent", "()I"),
                LocalSet(6),
                LocalGet(0),
                I32Const(0),
                call!(VIEW, "getPreferredSpan", v::AXIS),
                I32TruncSatF32S,
                LocalTee(7),
                LocalGet(6),
                I32LtS,
                If(EMPTY),
                LocalGet(6),
                LocalSet(7),
                End,
                LocalGet(6),
                I32Eqz,
                If(EMPTY),
                LocalGet(7),
                LocalSet(6),
                End,
                LocalGet(5),
                vis!("getValue", "()I"),
                LocalTee(8),
                LocalGet(6),
                I32Add,
                LocalGet(7),
                I32GtS,
                If(EMPTY),
                LocalGet(7),
                LocalGet(6),
                I32Sub,
                LocalSet(8),
                End,
                LocalGet(5),
                LocalGet(8),
                LocalGet(6),
                I32Const(0),
                LocalGet(7),
                I32Const(0),
                vis!("setRangeProperties", "(IIIIZ)V"),
                End,
            ]);
        }
        "paint" => {
            locals.push(PAYLOAD);
            // Paint into a graphics copy so an exception cannot alter the caller's clip.
            c.extend([
                LocalGet(1),
                call!(G, "create", "()Ljava/awt/Graphics;"),
                LocalTee(3),
            ]);
            for key in ["x", "y", "width", "height"] {
                rect!(2, key);
            }
            c.extend([call!(G, "clipRect", "(IIII)V"), LocalGet(0), LocalGet(3)]);
            adjust!(2);
            c.extend([
                direct!(p::PLAIN_VIEW, k, d),
                LocalGet(3),
                call!(G, "dispose", "()V"),
            ]);
        }
        "adjustAllocation" => {
            // 2 rect, 3 height, 4 width, 5 host, 6 visibility, 7 extent,
            // 8 maximum, 9 value, 10 remaining width, 11 alignment, 12 orientation
            locals.extend([PAYLOAD, I, I, PAYLOAD, PAYLOAD, I, I, I, I, I, I]);
            let r = l.classes.load(RECT)?;
            macro_rules! write {
                ($key:expr) => {
                    store(r, slot(l, class, m, RECT, $key, "I")?)
                };
            }
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(2),
            ]);
            for (axis, id) in [(1, 3), (0, 4)] {
                c.extend([
                    LocalGet(0),
                    I32Const(axis),
                    call!(VIEW, "getPreferredSpan", v::AXIS),
                    I32TruncSatF32S,
                    LocalSet(id),
                ]);
            }
            c.extend([LocalGet(2), cast(r)]);
            rect!(2, "y");
            rect!(2, "height");
            c.extend([
                LocalGet(3),
                I32Sub,
                I32Const(2),
                I32DivS,
                I32Add,
                write!("y"),
                LocalGet(2),
                cast(r),
                LocalGet(3),
                write!("height"),
                LocalGet(0),
                call!(VIEW, "getContainer", v::HOST),
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(l.classes.load(FIELD)?)),
                If(EMPTY),
                LocalGet(5),
                call!(FIELD, "getHorizontalVisibility", GET_VIS),
                LocalSet(6),
            ]);
            rect!(2, "width");
            c.extend([
                LocalTee(7),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                I32Const(0),
                LocalSet(7),
                End,
                LocalGet(7),
                LocalGet(4),
                LocalGet(7),
                LocalGet(4),
                I32GtS,
                Select,
                LocalSet(8),
                LocalGet(6),
                vis!("getValue", "()I"),
                LocalTee(9),
                LocalGet(7),
                I32Add,
                LocalGet(8),
                I32GtS,
                If(EMPTY),
                LocalGet(8),
                LocalGet(7),
                I32Sub,
                LocalSet(9),
                End,
                LocalGet(6),
                LocalGet(9),
                LocalGet(7),
                LocalGet(6),
                vis!("getMinimum", "()I"),
                LocalGet(8),
                I32Const(0),
                vis!("setRangeProperties", "(IIIIZ)V"),
            ]);
            rect!(2, "width");
            c.extend([
                LocalGet(4),
                I32Sub,
                LocalTee(10),
                I32Const(0),
                I32GtS,
                If(EMPTY),
                LocalGet(5),
                call!(FIELD, "getHorizontalAlignment", "()I"),
                LocalSet(11),
                LocalGet(5),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                LocalSet(12),
            ]);
            // LEADING and TRAILING resolve relative to the writing direction.
            for (key, left, right) in [(10, 2, 4), (11, 4, 2)] {
                c.extend([
                    LocalGet(11),
                    I32Const(key),
                    I32Eq,
                    If(EMPTY),
                    I32Const(left),
                    I32Const(right),
                    LocalGet(12),
                    Select,
                    LocalSet(11),
                    End,
                ]);
            }
            c.extend([
                LocalGet(11),
                I32Eqz,
                LocalGet(11),
                I32Const(4),
                I32Eq,
                I32Or,
                If(EMPTY),
                LocalGet(2),
                cast(r),
            ]);
            rect!(2, "x");
            c.extend([
                LocalGet(10),
                I32Const(1),
                I32Const(2),
                LocalGet(11),
                Select,
                I32DivS,
                I32Add,
                write!("x"),
                LocalGet(2),
                cast(r),
                LocalGet(4),
                write!("width"),
                End,
                Else,
                LocalGet(2),
                cast(r),
                LocalGet(4),
                write!("width"),
                LocalGet(2),
                cast(r),
            ]);
            rect!(2, "x");
            c.extend([
                LocalGet(6),
                vis!("getValue", "()I"),
                I32Sub,
                write!("x"),
                End,
                End,
                LocalGet(2),
            ]);
        }
        _ => bail!("unknown FieldView method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
