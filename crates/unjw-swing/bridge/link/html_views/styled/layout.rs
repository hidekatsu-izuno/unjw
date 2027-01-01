//! HTML box constraints, percentage sizes and spanning table rows.
use super::*;
use unjw_swing::{api::size::SIZE, text::html::css::guest};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    parent: &str,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    let size = l.classes.load(SIZE)?;
    macro_rules! dim_key {
        ($axis:expr) => {{
            c.extend([LocalGet($axis), I32Eqz, If(BlockType::Result(PAYLOAD))]);
            key!(css::KEY, "WIDTH", css::KEY_TYPE);
            c.push(Else);
            key!(css::KEY, "HEIGHT", css::KEY_TYPE);
            c.push(End);
        }};
    }
    macro_rules! length {
        ($arg:expr,$ref:expr) => {
            c.extend([
                LocalGet($arg),
                call!(STR, "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
                I32Const(guest::VIEW_LENGTH),
                $ref,
                F32Const(0f32.into()),
                Call(l.import(Import::SwingCssNumber)),
            ])
        };
    }
    macro_rules! req {
        ($key:expr) => {
            store(size, slot(l, class, m, SIZE, $key, "I")?)
        };
    }
    macro_rules! read {
        ($key:expr) => {
            field(size, read_slot(l, class, m, SIZE, $key, "I")?, 2, &mut c)
        };
    }
    macro_rules! children {
        ($idx:expr,$view:expr) => {
            c.extend([
                Block(E),
                Loop(E),
                LocalGet($idx),
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet($idx),
                call!(VIEW, "getView", v::CHILD),
                LocalSet($view),
            ])
        };
    }
    macro_rules! next {
        ($idx:expr) => {
            c.extend([
                LocalGet($idx),
                I32Const(1),
                I32Add,
                LocalSet($idx),
                Br(0),
                End,
                End,
            ])
        };
    }
    if k == "layoutMinorAxis" {
        // 5 child index, 6 child, 7 CSS length, 8 minimum, 9 maximum.
        locals.extend([I, PAYLOAD, PAYLOAD, I, I]);
        let ints = l.classes.load("[I")?;
        children!(5, 6);
        c.extend([
            LocalGet(6),
            LocalGet(2),
            call!(VIEW, "getMinimumSpan", v::AXIS),
            I32TruncSatF32S,
            LocalSet(8),
            LocalGet(6),
            LocalGet(2),
            call!(VIEW, "getMaximumSpan", v::AXIS),
            I32TruncSatF32S,
            LocalSet(9),
            LocalGet(6),
            call!(VIEW, "getAttributes", tv::ATTR),
            LocalTee(7),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(7),
        ]);
        dim_key!(2);
        c.extend([
            call!(a::ATTR, "getAttribute", a::GET),
            LocalTee(7),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(7),
            call!(OBJ, "toString", css::GET_TEXT),
            LocalTee(7),
            lit!("%"),
            call!(STR, "endsWith", "(Ljava/lang/String;)Z"),
            If(E),
            LocalGet(8),
        ]);
        length!(7, LocalGet(1));
        c.extend([
            stat!("java/lang/Math", "max", "(II)I"),
            LocalTee(8),
            LocalSet(9),
            End,
            End,
            End,
            LocalGet(3),
            cast(ints),
            LocalGet(5),
            LocalGet(9),
            LocalGet(1),
            I32LtS,
            If(BlockType::Result(I)),
            LocalGet(1),
            LocalGet(9),
            I32Sub,
            F32ConvertI32S,
            LocalGet(6),
            LocalGet(2),
            call!(VIEW, "getAlignment", v::AXIS),
            F32Mul,
            I32TruncSatF32S,
            Else,
            I32Const(0),
            End,
            ArraySet(ints),
            LocalGet(4),
            cast(ints),
            LocalGet(5),
            LocalGet(9),
            LocalGet(8),
            LocalGet(1),
            stat!("java/lang/Math", "max", "(II)I"),
            LocalGet(9),
            LocalGet(1),
            I32LtS,
            Select,
            ArraySet(ints),
        ]);
        next!(5);
    } else if n == ROW {
        locals.extend([I, PAYLOAD, I, I, I]);
        let ctor = l
            .construct(class, &method(SIZE, "<init>", "()V"), size, size)?
            .context("HTML row requirements")?;
        c.extend([
            LocalGet(2),
            RefIsNull,
            If(E),
            l.new_object(size),
            LocalTee(2),
            Call(ctor),
            LocalGet(2),
            cast(size),
            F32Const(0.5f32.into()),
            store(size, slot(l, class, m, SIZE, "alignment", "F")?),
            End,
        ]);
        put!("multiRowCells", "Z", I32Const(0));
        children!(3, 4);
        get!("this$0", hv::table::OUTER);
        c.extend([
            LocalGet(4),
            call!(hv::TABLE_VIEW, "getRowsOccupied", hv::table::OCCUPIED),
            I32Const(1),
            I32GtS,
            If(E),
        ]);
        put!("multiRowCells", "Z", I32Const(1));
        c.push(Else);
        for (id, key) in [
            (5, "getMinimumSpan"),
            (6, "getPreferredSpan"),
            (7, "getMaximumSpan"),
        ] {
            if id == 7 {
                c.push(End);
            }
            c.extend([
                LocalGet(id),
                LocalGet(4),
                LocalGet(1),
                call!(VIEW, key, v::AXIS),
                I32TruncSatF32S,
                stat!("java/lang/Math", "max", "(II)I"),
                LocalSet(id),
            ]);
        }
        next!(3);
        for (id, key) in [(5, "minimum"), (6, "preferred"), (7, "maximum")] {
            c.extend([LocalGet(2), cast(size), LocalGet(id), req!(key)]);
        }
        c.push(LocalGet(2));
    } else {
        locals.extend([PAYLOAD, I, I]);
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            direct!(parent, k, &m.descriptor),
            LocalSet(2),
            LocalGet(0),
            call!(VIEW, "getAttributes", tv::ATTR),
        ]);
        dim_key!(1);
        c.extend([
            call!(a::ATTR, "getAttribute", a::GET),
            LocalTee(3),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(3),
            call!(OBJ, "toString", css::GET_TEXT),
            LocalTee(3),
            lit!("%"),
            call!(STR, "endsWith", "(Ljava/lang/String;)Z"),
            I32Eqz,
            If(E),
        ]);
        length!(3, I32Const(0));
        c.extend([
            LocalTee(4),
            I32Const(0),
            I32GeS,
            If(E),
            LocalGet(4),
            LocalGet(1),
            I32Eqz,
            If(BlockType::Result(I)),
        ]);
        for (a, b) in [
            ("getLeftInset", "getRightInset"),
            ("getTopInset", "getBottomInset"),
        ] {
            if a == "getTopInset" {
                c.push(Else);
            }
            c.extend([
                LocalGet(0),
                call!(tv::COMPOSITE, a, "()S"),
                LocalGet(0),
                call!(tv::COMPOSITE, b, "()S"),
                I32Add,
            ]);
        }
        c.extend([End, I32Sub, LocalTee(4), LocalSet(5)]);
        if n == BLOCK {
            read!("minimum");
            c.extend([LocalGet(4), I32GtS, If(E)]);
            read!("minimum");
            c.push(LocalSet(4));
            read!("maximum");
            c.extend([
                LocalGet(5),
                stat!("java/lang/Math", "max", "(II)I"),
                LocalSet(5),
                End,
            ]);
        }
        for key in ["minimum", "preferred", "maximum"] {
            c.extend([
                LocalGet(2),
                cast(size),
                LocalGet(if key == "maximum" { 5 } else { 4 }),
                req!(key),
            ]);
        }
        c.extend([End, End, End]);
        if n == BLOCK && k == "calculateMinorAxisRequirements" {
            c.extend([
                LocalGet(1),
                I32Eqz,
                If(E),
                LocalGet(0),
                call!(VIEW, "getAttributes", tv::ATTR),
            ]);
            key!(css::KEY, "TEXT_ALIGN", css::KEY_TYPE);
            c.extend([
                call!(a::ATTR, "getAttribute", a::GET),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(3),
                call!(OBJ, "toString", css::GET_TEXT),
                LocalSet(3),
                LocalGet(2),
                cast(size),
                F32Const(0.5f32.into()),
                F32Const(1f32.into()),
                F32Const(0f32.into()),
                lit!("right"),
                LocalGet(3),
                call!(STR, "equals", a::BOOL),
                Select,
                lit!("center"),
                LocalGet(3),
                call!(STR, "equals", a::BOOL),
                Select,
                store(size, slot(l, class, m, SIZE, "alignment", "F")?),
                End,
                End,
            ]);
        }
        c.push(LocalGet(2));
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
