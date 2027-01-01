use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    let ints = l.classes.load("[I")?;
    let reqs = l.classes.load(SIZE_ARRAY)?;
    let size = l.classes.load(SIZE)?;
    macro_rules! save_size {
        ($id:expr,$key:expr,$value:expr) => {
            c.extend([
                LocalGet($id),
                cast(size),
                $value,
                store(size, slot(l, class, m, SIZE, $key, "I")?),
            ])
        };
    }
    macro_rules! save_total {
        ($id:expr) => {{
            for (key, i) in [("minimum", 3), ("preferred", 4), ("maximum", 5)] {
                save_size!($id, key, LocalGet(i));
            }
            c.extend([
                LocalGet($id),
                cast(size),
                F32Const(0f32.into()),
                store(size, slot(l, class, m, SIZE, "alignment", "F")?),
            ]);
        }};
    }
    macro_rules! read_int {
        ($id:expr,$i:expr) => {
            c.extend([LocalGet($id), cast(ints), $i, ArrayGet(ints)])
        };
    }
    match k {
        "prepare" => {
            for (key, desc, ty) in [
                ("columnOffsets", "[I", ints),
                ("columnSpans", "[I", ints),
                ("columnRequirements", SIZE_ARRAY, reqs),
            ] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    l.new_array(ty),
                    store(class, slot(l, class, m, n, key, desc)?),
                ]);
            }
        }
        "column" => {
            locals.push(PAYLOAD);
            new_size!(4);
            save_size!(4, "minimum", LocalGet(2));
            save_size!(4, "preferred", LocalGet(3));
            save_size!(4, "maximum", I32Const(i32::MAX));
            get!("columnRequirements", SIZE_ARRAY);
            c.extend([cast(reqs), LocalGet(1), LocalGet(4), ArraySet(reqs)]);
        }
        "locate" => {
            c.extend([LocalGet(1), I32Eqz, If(E)]);
            put!("row", "I", LocalGet(4));
            for key in ["starts", "limits"] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(0),
                    call!(VIEW, "getViewCount", "()I"),
                    l.new_array(ints),
                    store(class, slot(l, class, m, n, key, "[I")?),
                ]);
            }
            c.push(End);
            for (key, id) in [("starts", 2), ("limits", 3)] {
                get!(key, "[I");
                c.extend([cast(ints), LocalGet(1), LocalGet(id), ArraySet(ints)]);
            }
        }
        "calculateMinorAxisRequirements" => {
            locals.extend([I, I, I, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                RefFunc(vf!(VIEW, "getViewCount", "()I")),
                RefFunc(vf!(n, "rowAt", v::CHILD)),
                RefFunc(vf!(VIEW, "getView", v::CHILD)),
                RefFunc(l.call(class, &method(n, "occupied", t::SPAN), false)?),
                RefFunc(vf!(VIEW, "getMinimumSpan", v::AXIS)),
                RefFunc(vf!(VIEW, "getPreferredSpan", v::AXIS)),
                RefFunc(vf!(n, "prepare", "(I)V")),
                RefFunc(vf!(n, "column", "(III)V")),
                RefFunc(vf!(t::classes(n).row, "locate", "(IIII)V")),
                Call(l.import(Import::SwingTextTableGrid)),
                LocalSet(5),
                LocalSet(4),
                LocalSet(3),
            ]);
            if n != t::TABLE {
                // HTML contributes border and inter-cell spacing. Its maximum
                // horizontal requirement tracks the adjusted preferred width.
                get!("columnRequirements", SIZE_ARRAY);
                c.extend([
                    cast(reqs),
                    ArrayLen,
                    I32Const(1),
                    I32Add,
                    LocalGet(0),
                    call!(n, "cellSpacing", "()I"),
                    I32Mul,
                    LocalGet(0),
                    call!(n, "borderSize", "()I"),
                    I32Const(2),
                    I32Mul,
                    I32Add,
                    LocalSet(5),
                    LocalGet(3),
                    LocalGet(5),
                    I32Add,
                    LocalSet(3),
                    LocalGet(4),
                    LocalGet(5),
                    I32Add,
                    LocalTee(4),
                    LocalSet(5),
                ]);
            }
            get!("totalColumnRequirements", t::REQUEST);
            c.push(LocalSet(6));
            save_total!(6);
            c.extend([LocalGet(2), RefIsNull, If(E)]);
            new_size!(2);
            c.push(End);
            save_total!(2);
            c.push(LocalGet(2));
        }
        "calculateMajorAxisRequirements" => {
            locals.extend([I, I, I, PAYLOAD]);
            parent_field!("totalColumnRequirements", t::REQUEST);
            c.push(LocalSet(6));
            for (key, i) in [("minimum", 3), ("preferred", 4), ("maximum", 5)] {
                field(size, read_slot(l, class, m, SIZE, key, "I")?, 6, &mut c);
                c.push(LocalSet(i));
            }
            new_size!(2);
            save_total!(2);
            c.push(LocalGet(2));
        }
        "layoutColumns" => c.extend([
            LocalGet(1),
            RefNull(NULL_REF),
            LocalGet(4),
            LocalGet(2),
            LocalGet(3),
            Call(l.call(
                class,
                &method(
                    SIZE,
                    "calculateTiledPositions",
                    "(ILjavax/swing/SizeRequirements;[Ljavax/swing/SizeRequirements;[I[I)V",
                ),
                false,
            )?),
        ]),
        "layoutGrid" => {
            get!("columnRequirements", SIZE_ARRAY);
            c.extend([
                RefIsNull,
                If(E),
                LocalGet(0),
                I32Const(0),
                RefNull(NULL_REF),
                call!(n, "calculateMinorAxisRequirements", t::REQUIREMENTS),
                Drop,
                End,
                LocalGet(0),
                LocalGet(1),
            ]);
            get!("columnOffsets", "[I");
            get!("columnSpans", "[I");
            get!("columnRequirements", SIZE_ARRAY);
            c.push(call!(n, "layoutColumns", t::COLUMNS));
        }
        "setSize" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            direct!(tv::BOX_VIEW, k, "(FF)V"),
            LocalGet(0),
            LocalGet(1),
            I32TruncSatF32S,
            call!(n, "layoutGrid", "(I)V"),
        ]),
        "layoutMajorAxis" => {
            // 5 cell index, 6 start, 7 limit, 8 width, 9 offsets, 10 spans.
            locals.extend([I, I, I, I, PAYLOAD, PAYLOAD]);
            parent_field!("columnOffsets", "[I");
            c.push(LocalSet(9));
            parent_field!("columnSpans", "[I");
            c.push(LocalSet(10));
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(5),
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                I32GeS,
                BrIf(1),
            ]);
            for (key, id) in [("starts", 6), ("limits", 7)] {
                get!(key, "[I");
                c.extend([cast(ints), LocalGet(5), ArrayGet(ints), LocalSet(id)]);
            }
            c.extend([LocalGet(3), cast(ints), LocalGet(5)]);
            read_int!(9, LocalGet(6));
            c.extend([
                ArraySet(ints),
                I32Const(0),
                LocalSet(8),
                Block(E),
                Loop(E),
                LocalGet(6),
                LocalGet(7),
                I32GeS,
                BrIf(1),
                LocalGet(8),
            ]);
            read_int!(10, LocalGet(6));
            c.extend([
                I32Add,
                LocalSet(8),
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
                LocalGet(4),
                cast(ints),
                LocalGet(5),
                LocalGet(8),
                ArraySet(ints),
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalSet(5),
                Br(0),
                End,
                End,
            ]);
        }
        "layoutMinorAxis" => {
            locals.extend([I, PAYLOAD, I, I, I, I]);
            if n == t::classes(n).table {
                c.extend([LocalGet(0), LocalGet(1), call!(n, "layoutGrid", "(I)V")]);
            }
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(5),
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(5),
                call!(VIEW, "getView", v::CHILD),
                LocalTee(6),
                LocalGet(2),
                call!(VIEW, "getMaximumSpan", v::AXIS),
                I32TruncSatF32S,
                LocalTee(7),
                LocalGet(1),
                I32LtS,
                If(E),
                LocalGet(1),
                LocalGet(7),
                I32Sub,
                F32ConvertI32S,
                LocalGet(6),
                LocalGet(2),
                call!(VIEW, "getAlignment", v::AXIS),
                F32Mul,
                I32TruncSatF32S,
                LocalSet(8),
                Else,
                I32Const(0),
                LocalSet(8),
                LocalGet(1),
                F32ConvertI32S,
                LocalGet(6),
                LocalGet(2),
                call!(VIEW, "getMinimumSpan", v::AXIS),
                F32Max,
                I32TruncSatF32S,
                LocalSet(7),
                End,
            ]);
            if n == t::classes(n).row {
                c.extend([
                    LocalGet(6),
                    I32Const(1),
                    Call(l.call(
                        class,
                        &method(t::classes(n).table, "occupied", t::SPAN),
                        false,
                    )?),
                    LocalSet(9),
                    I32Const(1),
                    LocalSet(10),
                    Block(E),
                    Loop(E),
                    LocalGet(10),
                    LocalGet(9),
                    I32GeS,
                    BrIf(1),
                ]);
                get!("row", "I");
                c.extend([LocalGet(10), I32Add]);
                owner!();
                c.extend([
                    call!(VIEW, "getViewCount", "()I"),
                    I32GeS,
                    BrIf(1),
                    LocalGet(7),
                ]);
                owner!();
                get!("row", "I");
                c.extend([
                    LocalGet(10),
                    I32Add,
                    call!(VIEW, "getView", v::CHILD),
                    I32Const(1),
                    call!(VIEW, "getPreferredSpan", v::AXIS),
                    I32TruncSatF32S,
                    I32Add,
                    LocalSet(7),
                    LocalGet(10),
                    I32Const(1),
                    I32Add,
                    LocalSet(10),
                    Br(0),
                    End,
                    End,
                ]);
            }
            c.extend([
                LocalGet(3),
                cast(ints),
                LocalGet(5),
                LocalGet(8),
                ArraySet(ints),
                LocalGet(4),
                cast(ints),
                LocalGet(5),
                LocalGet(7),
                ArraySet(ints),
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalSet(5),
                Br(0),
                End,
                End,
            ]);
        }
        _ => bail!("unknown table layout {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
