//! BoxView major/minor requests and physical child bounds.
use super::*;
use unjw_swing::api::{size::SIZE, text_table as t};
const FIELDS: [(&str, &str, &str, &str, &str); 2] = [
    (
        "width",
        "xPositions",
        "xExtents",
        "getLeftInset",
        "getRightInset",
    ),
    (
        "height",
        "yPositions",
        "yExtents",
        "getTopInset",
        "getBottomInset",
    ),
];
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = tv::BOX_VIEW;
    let k = m.name.as_str();
    let mut locals = vec![];
    let ints = l.classes.load("[I")?;
    ops!(l, class, m, n, c);
    macro_rules! children {
        ($id:expr) => {
            c.extend([
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet($id),
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                I32GeS,
                BrIf(1),
            ])
        };
    }
    macro_rules! next {
        ($id:expr) => {
            c.extend([
                LocalGet($id),
                I32Const(1),
                I32Add,
                LocalSet($id),
                Br(0),
                End,
                End,
            ])
        };
    }
    macro_rules! child {
        ($id:expr) => {
            c.extend([LocalGet(0), LocalGet($id), call!(VIEW, "getView", v::CHILD)])
        };
    }
    macro_rules! item {
        ($id:expr) => {
            c.extend([LocalGet($id), cast(ints), LocalGet(5)])
        };
    }
    match k {
        "calculateMajorAxisRequirements" | "calculateMinorAxisRequirements" => {
            let major = k.starts_with("calculateMajor");
            locals.extend([I, PAYLOAD, F, F, F]);
            let ty = l.allocate(class, SIZE)?;
            let ctor = l
                .construct(class, &method(SIZE, "<init>", "()V"), ty, ty)?
                .context("BoxView request")?;
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                l.new_object(ty),
                LocalTee(2),
                Call(ctor),
            ]);
            if !major {
                c.extend([
                    LocalGet(2),
                    cast(ty),
                    F32Const(0.5f32.into()),
                    store(ty, slot(l, class, m, SIZE, "alignment", "F")?),
                ]);
            }
            c.push(End);
            if major {
                c.extend([
                    LocalGet(2),
                    cast(ty),
                    F32Const(0.5f32.into()),
                    store(ty, slot(l, class, m, SIZE, "alignment", "F")?),
                ]);
            } else {
                c.extend([F32Const((i32::MAX as f32).into()), LocalSet(7)]);
            }
            children!(3);
            child!(3);
            c.push(LocalSet(4));
            for (id, key) in [
                (5, "getMinimumSpan"),
                (6, "getPreferredSpan"),
                (7, "getMaximumSpan"),
            ] {
                c.extend([
                    LocalGet(id),
                    LocalGet(4),
                    LocalGet(1),
                    call!(VIEW, key, v::AXIS),
                    if major { F32Add } else { F32Max },
                    LocalSet(id),
                ]);
            }
            next!(3);
            for (id, key) in [(5, "minimum"), (6, "preferred"), (7, "maximum")] {
                c.extend([
                    LocalGet(2),
                    cast(ty),
                    LocalGet(id),
                    I32TruncSatF32S,
                    store(ty, slot(l, class, m, SIZE, key, "I")?),
                ]);
            }
            c.push(LocalGet(2));
        }
        "baselineLayout" => {
            // A resizable child must fit both sides of the shared baseline.
            locals.extend([I, PAYLOAD, F, F, F, F]);
            c.extend([
                LocalGet(1),
                F32ConvertI32S,
                LocalGet(0),
                LocalGet(2),
                call!(VIEW, "getAlignment", v::AXIS),
                F32Mul,
                F32Trunc,
                LocalSet(7),
                LocalGet(1),
                F32ConvertI32S,
                LocalGet(7),
                F32Sub,
                LocalSet(8),
            ]);
            children!(5);
            child!(5);
            c.extend([
                LocalTee(6),
                LocalGet(2),
                call!(VIEW, "getAlignment", v::AXIS),
                LocalSet(9),
                LocalGet(6),
                LocalGet(2),
                call!(VIEW, "getResizeWeight", "(I)I"),
                I32Const(0),
                I32GtS,
                If(BlockType::Result(F)),
                LocalGet(6),
                LocalGet(2),
                call!(VIEW, "getMinimumSpan", v::AXIS),
                LocalGet(6),
                LocalGet(2),
                call!(VIEW, "getMaximumSpan", v::AXIS),
                LocalGet(9),
                F32Const(0f32.into()),
                F32Eq,
                If(BlockType::Result(F)),
                LocalGet(8),
                Else,
                LocalGet(9),
                F32Const(1f32.into()),
                F32Eq,
                If(BlockType::Result(F)),
                LocalGet(7),
                Else,
                LocalGet(7),
                LocalGet(9),
                F32Div,
                LocalGet(8),
                F32Const(1f32.into()),
                LocalGet(9),
                F32Sub,
                F32Div,
                F32Min,
                End,
                End,
                F32Min,
                F32Max,
                Else,
                LocalGet(6),
                LocalGet(2),
                call!(VIEW, "getPreferredSpan", v::AXIS),
                End,
                LocalSet(10),
            ]);
            item!(3);
            c.extend([
                LocalGet(7),
                I32TruncSatF32S,
                LocalGet(10),
                LocalGet(9),
                F32Mul,
                I32TruncSatF32S,
                I32Sub,
                ArraySet(ints),
            ]);
            item!(4);
            c.extend([LocalGet(10), I32TruncSatF32S, ArraySet(ints)]);
            next!(5);
        }
        "baselineRequirements" => {
            let ty = l.allocate(class, SIZE)?;
            let ctor = l
                .construct(class, &method(SIZE, "<init>", "()V"), ty, ty)?
                .context("baseline requirements")?;
            // Each pair of accumulators holds maxima above and below the baseline.
            locals.extend([I, PAYLOAD, F, F, F, F, F, F, F, F, F, I, F]);
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                l.new_object(ty),
                LocalTee(2),
                Call(ctor),
                End,
            ]);
            children!(3);
            child!(3);
            c.extend([
                LocalTee(4),
                LocalGet(1),
                call!(VIEW, "getAlignment", v::AXIS),
                LocalSet(5),
            ]);
            for (first, key) in [
                (8, "getPreferredSpan"),
                (10, "getMinimumSpan"),
                (12, "getMaximumSpan"),
            ] {
                if first == 10 {
                    c.extend([
                        LocalGet(4),
                        LocalGet(1),
                        call!(VIEW, "getResizeWeight", "(I)I"),
                        I32Const(0),
                        I32GtS,
                        LocalSet(14),
                    ]);
                }
                if first != 8 {
                    c.extend([LocalGet(14), If(EMPTY)]);
                }
                c.extend([
                    LocalGet(4),
                    LocalGet(1),
                    call!(VIEW, key, v::AXIS),
                    LocalTee(6),
                    LocalGet(5),
                    F32Mul,
                    I32TruncSatF32S,
                    F32ConvertI32S,
                    LocalSet(7),
                ]);
                if first != 8 {
                    c.push(End);
                }
                c.extend([
                    LocalGet(first),
                    LocalGet(7),
                    F32Max,
                    LocalSet(first),
                    LocalGet(first + 1),
                    LocalGet(6),
                    LocalGet(7),
                    F32Sub,
                    F32Trunc,
                    F32Max,
                    LocalSet(first + 1),
                ]);
            }
            next!(3);
            c.extend([
                LocalGet(2),
                cast(ty),
                LocalGet(8),
                LocalGet(9),
                F32Add,
                I32TruncSatF32S,
                LocalTee(14),
                store(ty, slot(l, class, m, SIZE, "preferred", "I")?),
                LocalGet(2),
                cast(ty),
                LocalGet(14),
                If(BlockType::Result(F)),
                LocalGet(8),
                LocalGet(14),
                F32ConvertI32S,
                F32Div,
                Else,
                F32Const(0.5f32.into()),
                End,
                LocalTee(15),
                store(ty, slot(l, class, m, SIZE, "alignment", "F")?),
            ]);
            for (first, key, combine) in [(10, "minimum", F32Max), (12, "maximum", F32Min)] {
                c.extend([
                    LocalGet(2),
                    cast(ty),
                    LocalGet(15),
                    F32Const(0f32.into()),
                    F32Eq,
                    If(BlockType::Result(F)),
                    LocalGet(first + 1),
                    Else,
                    LocalGet(15),
                    F32Const(1f32.into()),
                    F32Eq,
                    If(BlockType::Result(F)),
                    LocalGet(first),
                    Else,
                    LocalGet(first),
                    LocalGet(15),
                    F32Div,
                    LocalGet(first + 1),
                    F32Const(1f32.into()),
                    LocalGet(15),
                    F32Sub,
                    F32Div,
                    combine,
                    F32Const(0.5f32.into()),
                    F32Add,
                    F32Floor,
                    End,
                    End,
                    I32TruncSatF32S,
                    store(ty, slot(l, class, m, SIZE, key, "I")?),
                ]);
            }
            c.push(LocalGet(2));
        }
        "layoutMinorAxis" => {
            locals.extend([I, PAYLOAD, I, I, I]);
            children!(5);
            child!(5);
            c.extend([
                LocalTee(6),
                LocalGet(2),
                call!(VIEW, "getMaximumSpan", v::AXIS),
                I32TruncSatF32S,
                LocalTee(7),
                LocalGet(1),
                I32LtS,
                If(EMPTY),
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
                LocalGet(6),
                LocalGet(2),
                call!(VIEW, "getMinimumSpan", v::AXIS),
                I32TruncSatF32S,
                LocalTee(9),
                LocalGet(1),
                LocalGet(9),
                LocalGet(1),
                I32GtS,
                Select,
                LocalSet(7),
                End,
            ]);
            item!(3);
            c.extend([LocalGet(8), ArraySet(ints)]);
            item!(4);
            c.extend([LocalGet(7), ArraySet(ints)]);
            next!(5);
        }
        "layoutMajorAxis" => {
            locals.extend([
                I,
                ValType::I64,
                ValType::I64,
                ValType::I64,
                PAYLOAD,
                I,
                F,
                I,
            ]);
            children!(5);
            item!(4);
            child!(5);
            c.extend([
                LocalGet(2),
                call!(VIEW, "getPreferredSpan", v::AXIS),
                I32TruncSatF32S,
                LocalTee(10),
                ArraySet(ints),
                LocalGet(6),
                LocalGet(10),
                I64ExtendI32S,
                I64Add,
                LocalSet(6),
            ]);
            next!(5);
            c.extend([
                LocalGet(1),
                I64ExtendI32S,
                LocalGet(6),
                I64Sub,
                LocalTee(7),
                I64Eqz,
                I32Eqz,
                If(EMPTY),
                LocalGet(5),
                l.new_array(ints),
                LocalSet(9),
                I32Const(0),
                LocalSet(5),
            ]);
            children!(5);
            c.extend([LocalGet(7), I64Const(0), I64LtS, If(BlockType::Result(F))]);
            child!(5);
            c.extend([LocalGet(2), call!(VIEW, "getMinimumSpan", v::AXIS), Else]);
            child!(5);
            c.extend([
                LocalGet(2),
                call!(VIEW, "getMaximumSpan", v::AXIS),
                End,
                I32TruncSatF32S,
                LocalSet(10),
                LocalGet(8),
                LocalGet(10),
                I64ExtendI32S,
                I64Add,
                LocalSet(8),
            ]);
            item!(9);
            c.extend([LocalGet(7), I64Const(0), I64LtS, If(BlockType::Result(I))]);
            item!(4);
            c.extend([ArrayGet(ints), LocalGet(10), I32Sub, Else, LocalGet(10)]);
            item!(4);
            c.extend([ArrayGet(ints), I32Sub, End, ArraySet(ints)]);
            next!(5);
            c.extend([
                LocalGet(7),
                F32ConvertI64S,
                LocalGet(8),
                LocalGet(6),
                I64Sub,
                F32ConvertI64S,
                F32Abs,
                F32Div,
                F32Const(1f32.into()),
                F32Min,
                F32Const((-1f32).into()),
                F32Max,
                LocalSet(11),
                End,
                I32Const(0),
                LocalSet(5),
            ]);
            children!(5);
            item!(3);
            c.extend([
                LocalGet(12),
                ArraySet(ints),
                LocalGet(7),
                I64Eqz,
                I32Eqz,
                If(EMPTY),
            ]);
            item!(4);
            item!(4);
            c.extend([ArrayGet(ints), LocalGet(11)]);
            item!(9);
            c.extend([
                ArrayGet(ints),
                F32ConvertI32S,
                F32Mul,
                F32Const(0.5f32.into()),
                F32Add,
                F32Floor,
                I32TruncSatF32S,
                I32Add,
                ArraySet(ints),
                End,
                LocalGet(12),
                I64ExtendI32S,
            ]);
            item!(4);
            c.extend([
                ArrayGet(ints),
                I64ExtendI32S,
                I64Add,
                LocalTee(8),
                I64Const(i32::MAX as i64),
                LocalGet(8),
                I64Const(i32::MAX as i64),
                I64LtS,
                Select,
                I32WrapI64,
                LocalSet(12),
            ]);
            next!(5);
        }
        "replace" => {
            put!("validAxes", "I", I32Const(0));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                direct!(tv::COMPOSITE, k, v::REPLACE),
            ]);
        }
        "preferenceChanged" => {
            for axis in 0..2 {
                c.extend([
                    LocalGet(axis + 2),
                    If(EMPTY),
                    LocalGet(0),
                    I32Const(axis as i32),
                    call!(n, "layoutChanged", "(I)V"),
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                direct!(tv::COMPOSITE, k, v::CHANGED),
            ]);
        }
        "getResizeWeight" | "getPreferredSpan" | "getMinimumSpan" | "getMaximumSpan"
        | "getAlignment" => {
            locals.push(PAYLOAD);
            invalid_axis!();
            let ty = l.classes.load(SIZE)?;
            c.extend([
                LocalGet(0),
                call!(n, "getAxis", "()I"),
                LocalGet(1),
                I32Eq,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                call!(n, "calculateMajorAxisRequirements", t::REQUIREMENTS),
                Else,
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                call!(n, "calculateMinorAxisRequirements", t::REQUIREMENTS),
                End,
                LocalSet(2),
            ]);
            macro_rules! req {
                ($key:expr,$sig:expr) => {
                    field(ty, read_slot(l, class, m, SIZE, $key, $sig)?, 2, &mut c)
                };
            }
            if k == "getResizeWeight" {
                req!("minimum", "I");
                req!("preferred", "I");
                c.push(I32Ne);
                req!("maximum", "I");
                req!("preferred", "I");
                c.extend([I32Ne, I32Or]);
            } else if k == "getAlignment" {
                req!("alignment", "F");
            } else {
                let name = match k {
                    "getPreferredSpan" => "preferred",
                    "getMinimumSpan" => "minimum",
                    _ => "maximum",
                };
                req!(name, "I");
                c.extend([F32ConvertI32S, LocalGet(1), If(BlockType::Result(I))]);
                for (_, _, _, a, b) in FIELDS.into_iter().rev() {
                    c.extend([
                        LocalGet(0),
                        call!(tv::COMPOSITE, a, "()S"),
                        LocalGet(0),
                        call!(tv::COMPOSITE, b, "()S"),
                        I32Add,
                        if a == "getTopInset" { Else } else { End },
                    ]);
                }
                c.extend([F32ConvertI32S, F32Add]);
            }
        }
        "setSize" => {
            c.push(LocalGet(0));
            for (i, (_, _, _, a, b)) in FIELDS.into_iter().enumerate() {
                c.extend([
                    LocalGet(i as u32 + 1),
                    LocalGet(0),
                    call!(tv::COMPOSITE, a, "()S"),
                    F32ConvertI32S,
                    F32Sub,
                    LocalGet(0),
                    call!(tv::COMPOSITE, b, "()S"),
                    F32ConvertI32S,
                    F32Sub,
                    F32Const(0f32.into()),
                    F32Max,
                    I32TruncSatF32S,
                ]);
            }
            c.push(call!(n, "layout", "(II)V"));
        }
        "layout" => {
            locals.extend([I, I]);
            c.extend([LocalGet(0), call!(VIEW, "getViewCount", "()I"), LocalSet(3)]);
            for (i, (field_name, positions, extents, _, _)) in FIELDS.into_iter().enumerate() {
                let arg = i as u32 + 1;
                put!(field_name, "I", LocalGet(arg));
                for array in [positions, extents] {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(3),
                        l.new_array(ints),
                        store(class, slot(l, class, m, n, array, "[I")?),
                    ]);
                }
                c.extend([
                    LocalGet(0),
                    call!(n, "getAxis", "()I"),
                    I32Const(i as i32),
                    I32Eq,
                    If(EMPTY),
                ]);
                for key in ["layoutMajorAxis", "layoutMinorAxis"] {
                    c.extend([LocalGet(0), LocalGet(arg), I32Const(i as i32)]);
                    get!(positions, "[I");
                    get!(extents, "[I");
                    c.extend([
                        call!(n, key, t::LAYOUT),
                        if key == "layoutMajorAxis" { Else } else { End },
                    ]);
                }
            }
            put!("validAxes", "I", I32Const(3));
            children!(4);
            child!(4);
            for (_, _, extents, _, _) in FIELDS {
                get!(extents, "[I");
                c.extend([cast(ints), LocalGet(4), ArrayGet(ints), F32ConvertI32S]);
            }
            c.push(call!(VIEW, "setSize", "(FF)V"));
            next!(4);
        }
        "getWidth" | "getHeight" => {
            let (key, _, _, a, b) = FIELDS[usize::from(k == "getHeight")];
            get!(key, "I");
            c.extend([
                LocalGet(0),
                call!(tv::COMPOSITE, a, "()S"),
                LocalGet(0),
                call!(tv::COMPOSITE, b, "()S"),
                I32Sub,
                I32Add,
            ]);
        }
        "getSpan" | "getOffset" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(1), If(BlockType::Result(PAYLOAD))]);
            for (name, positions, extents, _, _) in FIELDS.into_iter().rev() {
                get!(if k == "getSpan" { extents } else { positions }, "[I");
                c.push(if name == "height" { Else } else { End });
            }
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(2),
                LocalGet(3),
                cast(ints),
                ArrayLen,
                I32GeU,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(3),
                cast(ints),
                LocalGet(2),
                ArrayGet(ints),
            ]);
        }
        "childAllocation" => {
            let r = l.classes.load(RECT)?;
            c.extend([LocalGet(2), RefIsNull, If(EMPTY), Return, End]);
            for (axis, pos, size) in [(0, "x", "width"), (1, "y", "height")] {
                c.extend([LocalGet(2), cast(r)]);
                rect!(2, pos);
                c.extend([
                    LocalGet(0),
                    I32Const(axis),
                    LocalGet(1),
                    call!(n, "getOffset", "(II)I"),
                    I32Add,
                    store(r, slot(l, class, m, RECT, pos, "I")?),
                    LocalGet(2),
                    cast(r),
                    LocalGet(0),
                    I32Const(axis),
                    LocalGet(1),
                    call!(n, "getSpan", "(II)I"),
                    store(r, slot(l, class, m, RECT, size, "I")?),
                ]);
            }
        }
        _ => bail!("unknown box layout {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
