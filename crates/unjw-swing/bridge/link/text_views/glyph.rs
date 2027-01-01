use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = tv::GLYPH;
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! check {
        () => {
            c.extend([LocalGet(0), call!(n, "checkPainter", "()V")])
        };
    }
    macro_rules! painter {
        () => {{
            get!("painter", tv::PAINTER_TYPE);
            c.push(LocalGet(0));
        }};
    }
    macro_rules! range {
        () => {
            c.extend([
                LocalGet(0),
                call!(VIEW, "getStartOffset", "()I"),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
            ])
        };
    }
    match k {
        "getGlyphPainter" => get!("painter", tv::PAINTER_TYPE),
        "setGlyphPainter" => put!("painter", tv::PAINTER_TYPE, LocalGet(1)),
        "getTabExpander" => get!("expander", tv::TAB_TYPE),
        "getStartOffset" | "getEndOffset" => {
            get!("length", "I");
            c.extend([
                I32Const(0),
                I32GtS,
                If(EMPTY),
                LocalGet(0),
                direct!(VIEW, "getStartOffset", "()I"),
            ]);
            get!("offset", "I");
            c.push(I32Add);
            if k == "getEndOffset" {
                get!("length", "I");
                c.push(I32Add);
            }
            c.extend([Return, End, LocalGet(0), direct!(VIEW, k, d)]);
        }
        "getText" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, SEGMENT)?;
            let init = l
                .construct(class, &method(SEGMENT, "<init>", "()V"), ty, ty)?
                .context("glyph segment")?;
            c.extend([
                l.new_object(ty),
                LocalTee(3),
                Call(init),
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                LocalGet(1),
                LocalGet(2),
                LocalGet(1),
                I32Sub,
                LocalGet(3),
                call!(DOC, k, "(IILjavax/swing/text/Segment;)V"),
                LocalGet(3),
            ]);
        }
        "checkPainter" => {
            locals.push(PAYLOAD);
            get!("painter", tv::PAINTER_TYPE);
            c.extend([RefIsNull, If(EMPTY)]);
            let ty = l.allocate(class, tv::PLAIN)?;
            let init = l
                .construct(class, &method(tv::PLAIN, "<init>", "()V"), ty, ty)?
                .context("plain glyph painter")?;
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                Call(init),
                LocalGet(0),
                LocalGet(1),
                call!(n, "setGlyphPainter", tv::SET_PAINTER),
                End,
            ]);
        }
        "getTabbedSpan" | "getPartialSpan" | "getPreferredSpan" => {
            check!();
            if k == "getPreferredSpan" {
                invalid_axis!();
                c.extend([LocalGet(1), If(EMPTY)]);
                painter!();
                c.extend([
                    call!(tv::PAINTER, "getHeight", tv::METRIC),
                    LocalGet(0),
                    call!(n, "isSuperscript", "()Z"),
                    If(BlockType::Result(F)),
                    F32Const((4f32 / 3f32).into()),
                    Else,
                    F32Const(1f32.into()),
                    End,
                    F32Mul,
                    Return,
                    End,
                ]);
            } else if k == "getTabbedSpan" {
                get!("expander", tv::TAB_TYPE);
                c.extend([LocalGet(2), RefEq, I32Eqz, If(EMPTY)]);
                put!("expander", tv::TAB_TYPE, LocalGet(2));
                c.extend([
                    LocalGet(0),
                    RefNull(NULL_REF),
                    I32Const(1),
                    I32Const(0),
                    call!(VIEW, "preferenceChanged", v::CHANGED),
                    End,
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    I32TruncSatF32S,
                    store(class, slot(l, class, m, n, "x", "I")?),
                ]);
            }
            painter!();
            if k == "getPartialSpan" {
                c.extend([LocalGet(1), LocalGet(2)]);
            } else {
                range!();
            }
            get!("expander", tv::TAB_TYPE);
            if k == "getTabbedSpan" {
                c.push(LocalGet(1));
            } else {
                get!("x", "I");
                c.push(F32ConvertI32S);
            }
            c.push(call!(tv::PAINTER, "getSpan", tv::SPAN));
        }
        "getAlignment" => {
            locals.push(F);
            check!();
            c.extend([
                LocalGet(1),
                I32Const(1),
                I32Ne,
                If(EMPTY),
                F32Const(0.5f32.into()),
                Return,
                End,
                LocalGet(0),
                call!(n, "isSuperscript", "()Z"),
                If(EMPTY),
                F32Const(1f32.into()),
                Return,
                End,
            ]);
            painter!();
            c.extend([
                call!(tv::PAINTER, "getHeight", tv::METRIC),
                LocalTee(2),
                F32Const(0f32.into()),
                F32Le,
                If(EMPTY),
                F32Const(0f32.into()),
                Return,
                End,
                LocalGet(2),
            ]);
            painter!();
            c.extend([
                call!(tv::PAINTER, "getDescent", tv::METRIC),
                LocalGet(0),
                call!(n, "isSubscript", "()Z"),
                If(BlockType::Result(F)),
            ]);
            painter!();
            c.extend([
                call!(tv::PAINTER, "getAscent", tv::METRIC),
                F32Const(2f32.into()),
                F32Div,
                Else,
                F32Const(0f32.into()),
                End,
                F32Add,
                F32Sub,
                LocalGet(2),
                F32Div,
            ]);
        }
        "modelToView" => {
            check!();
            painter!();
            c.extend([
                LocalGet(1),
                LocalGet(3),
                LocalGet(2),
                call!(tv::PAINTER, k, tv::GLYPH_MAP),
            ]);
        }
        "viewToModel" => {
            check!();
            painter!();
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                call!(tv::PAINTER, k, tv::GLYPH_HIT),
            ]);
        }
        "paint" => {
            check!();
            painter!();
            c.extend([LocalGet(1), LocalGet(2)]);
            range!();
            c.push(call!(tv::PAINTER, k, tv::DRAW));
        }
        "createFragment" => {
            locals.push(PAYLOAD);
            check!();
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method("java/lang/Object", "clone", "()Ljava/lang/Object;"),
                        false,
                    )?
                    .0,
                ),
                LocalTee(3),
                cast(class),
                LocalGet(1),
                LocalGet(0),
                direct!(VIEW, "getStartOffset", "()I"),
                I32Sub,
                store(class, slot(l, class, m, n, "offset", "I")?),
                LocalGet(3),
                cast(class),
                LocalGet(2),
                LocalGet(1),
                I32Sub,
                store(class, slot(l, class, m, n, "length", "I")?),
                LocalGet(3),
                cast(class),
            ]);
            get!("painter", tv::PAINTER_TYPE);
            c.extend([
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                call!(tv::PAINTER, "getPainter", tv::SUBSET),
                store(class, slot(l, class, m, n, "painter", tv::PAINTER_TYPE)?),
                LocalGet(3),
            ]);
        }
        "changedUpdate" | "insertUpdate" | "removeUpdate" => c.extend([
            LocalGet(0),
            RefNull(NULL_REF),
            I32Const(1),
            I32Const(i32::from(k == "changedUpdate")),
            call!(VIEW, "preferenceChanged", v::CHANGED),
        ]),
        _ => bail!("unknown glyph method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
