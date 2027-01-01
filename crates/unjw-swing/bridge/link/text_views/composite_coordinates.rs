//! Delegate to the child at each endpoint. Visual order can differ from
//! document order, so intermediate children are included by view index.
use super::*;
use tv::{COMPOSITE as CV, geometry as geo};
use unjw_swing::api::highlighter as hl;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    ops!(l, class, m, CV, c);
    macro_rules! effective {
        ($pos:expr,$bias:expr) => {{
            c.push(LocalGet($bias));
            bias!("Backward");
            c.extend([
                RefEq,
                LocalGet($pos),
                I32Const(0),
                I32GtS,
                I32And,
                If(BlockType::Result(I)),
                LocalGet($pos),
                I32Const(1),
                I32Sub,
                Else,
                LocalGet($pos),
                End,
            ]);
        }};
    }
    macro_rules! bad_pos {
        ($idx:expr) => {{
            let ty = l.allocate(class, BAD)?;
            let init = l
                .construct(
                    class,
                    &method(BAD, "<init>", "(Ljava/lang/String;I)V"),
                    ty,
                    ty,
                )?
                .context("composite allocation")?;
            c.extend([
                l.new_object(ty),
                LocalTee($idx),
                lit!("Position not represented by view"),
                LocalGet(1),
                Call(init),
                LocalGet($idx),
                Throw(exceptions::TAG),
            ]);
        }};
    }
    if k == "viewToModel" {
        c.extend([
            LocalGet(0),
            LocalGet(3),
            call!(CV, "getInsideAllocation", geo::INSIDE),
            LocalSet(5),
        ]);
        macro_rules! hit {
            ($name:expr,$sig:expr) => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    I32TruncSatF32S,
                    LocalGet(2),
                    I32TruncSatF32S,
                    LocalGet(5),
                    call!(CV, $name, $sig),
                ])
            };
        }
        for (edge, dir, offset) in [
            ("isBefore", 3, "getStartOffset"),
            ("isAfter", 7, "getEndOffset"),
        ] {
            hit!(edge, geo::TEST);
            c.extend([
                If(EMPTY),
                Block(EMPTY),
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    EMPTY,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(0),
                I32Const(-1),
            ]);
            bias!("Forward");
            c.extend([
                LocalGet(3),
                I32Const(dir),
                LocalGet(4),
                call!(CV, "getNextVisualPositionFrom", v::VISUAL),
                LocalTee(6),
                I32Const(-1),
                I32Ne,
                If(EMPTY),
                LocalGet(6),
                Return,
                End,
                Br(2),
                End,
                Unreachable,
                End,
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BAD)?)),
                LocalGet(5),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/lang/IllegalArgumentException")?,
                )),
                I32Or,
                I32Eqz,
                If(EMPTY),
                LocalGet(5),
                Throw(exceptions::TAG),
                End,
                End,
            ]);
            let array = l.classes.load(v::BIASES)?;
            c.extend([LocalGet(4), cast(array), I32Const(0)]);
            bias!("Forward");
            c.extend([
                ArraySet(array),
                LocalGet(0),
                call!(VIEW, offset, "()I"),
                I32Const(i32::from(dir == 7)),
                I32Sub,
                Return,
                End,
            ]);
        }
        hit!("getViewAtPoint", geo::POINT);
        c.extend([
            LocalTee(7),
            RefIsNull,
            If(EMPTY),
            I32Const(-1),
            Return,
            End,
            LocalGet(7),
            LocalGet(1),
            LocalGet(2),
            LocalGet(5),
            LocalGet(4),
            call!(VIEW, k, d),
            End,
        ]);
        return Ok(Body::new(vec![PAYLOAD, I, PAYLOAD], c));
    }
    if d == ONE_VIEW {
        effective!(1, 3);
        c.extend([LocalSet(4), LocalGet(3)]);
        bias!("Backward");
        c.extend([
            RefEq,
            LocalGet(4),
            LocalGet(0),
            call!(VIEW, "getStartOffset", "()I"),
            I32LtS,
            I32And,
            If(EMPTY),
            RefNull(NULL_REF),
            Return,
            End,
            LocalGet(0),
            LocalGet(4),
            call!(CV, "getViewIndexAtPosition", "(I)I"),
            LocalTee(5),
            LocalGet(0),
            call!(VIEW, "getViewCount", "()I"),
            I32LtU,
            If(EMPTY),
            LocalGet(0),
            LocalGet(5),
            call!(VIEW, "getView", v::CHILD),
            LocalTee(6),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(4),
            LocalGet(6),
            call!(VIEW, "getStartOffset", "()I"),
            I32GeS,
            LocalGet(4),
            LocalGet(6),
            call!(VIEW, "getEndOffset", "()I"),
            I32LtS,
            I32And,
            If(EMPTY),
            LocalGet(0),
            LocalGet(5),
            LocalGet(2),
            call!(VIEW, "getChildAllocation", v::ALLOC),
            LocalTee(7),
            RefIsNull,
            If(EMPTY),
            RefNull(NULL_REF),
            Return,
            End,
            LocalGet(6),
            LocalGet(1),
            LocalGet(7),
            LocalGet(3),
            call!(VIEW, k, d),
            LocalTee(7),
            RefIsNull,
            If(EMPTY),
            LocalGet(6),
            call!(VIEW, "getEndOffset", "()I"),
            LocalGet(1),
            I32Eq,
            LocalGet(5),
            I32Const(1),
            I32Add,
            LocalTee(5),
            LocalGet(0),
            call!(VIEW, "getViewCount", "()I"),
            I32LtS,
            I32And,
            If(EMPTY),
            LocalGet(0),
            LocalGet(5),
            call!(VIEW, "getView", v::CHILD),
            LocalGet(1),
            LocalGet(0),
            LocalGet(5),
            LocalGet(2),
            call!(VIEW, "getChildAllocation", v::ALLOC),
            LocalGet(3),
            call!(VIEW, k, d),
            Return,
            End,
            End,
            LocalGet(7),
            Return,
            End,
            End,
            End,
        ]);
        bad_pos!(7);
        c.push(End);
        return Ok(Body::new(vec![I, I, PAYLOAD, PAYLOAD], c));
    }
    // 6,7 endpoint rectangles 8,9 endpoint views 10 child index
    // 11 child 12 accumulated range 13 child bounds
    c.extend([
        LocalGet(1),
        LocalGet(0),
        call!(VIEW, "getStartOffset", "()I"),
        I32Eq,
        LocalGet(3),
        LocalGet(0),
        call!(VIEW, "getEndOffset", "()I"),
        I32Eq,
        I32And,
        If(EMPTY),
        LocalGet(5),
        Return,
        End,
    ]);
    for (pos, slot) in [(1, 6), (3, 7)] {
        c.extend([
            LocalGet(0),
            LocalGet(5),
            call!(CV, "getInsideAllocation", geo::INSIDE),
            LocalSet(slot),
            LocalGet(0),
        ]);
        effective!(pos, pos + 1);
        c.extend([
            LocalGet(slot),
            call!(CV, "getViewAtPosition", geo::AT),
            LocalSet(slot + 2),
        ]);
    }
    c.extend([
        LocalGet(8),
        LocalGet(9),
        RefEq,
        If(EMPTY),
        LocalGet(8),
        RefIsNull,
        If(EMPTY),
        LocalGet(5),
        Return,
        End,
        LocalGet(8),
        LocalGet(1),
        LocalGet(2),
        LocalGet(3),
        LocalGet(4),
        LocalGet(6),
        call!(VIEW, k, hl::MODEL_VIEW),
        Return,
        End,
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(10),
        LocalGet(0),
        call!(VIEW, "getViewCount", "()I"),
        I32GeS,
        BrIf(1),
        LocalGet(0),
        LocalGet(10),
        call!(VIEW, "getView", v::CHILD),
        LocalTee(11),
        LocalGet(8),
        RefEq,
        If(EMPTY),
        LocalGet(8),
        LocalGet(1),
        LocalGet(2),
        LocalGet(8),
        call!(VIEW, "getEndOffset", "()I"),
    ]);
    bias!("Backward");
    c.extend([
        LocalGet(6),
        call!(VIEW, k, d),
        call!(SHAPE, "getBounds", BOUNDS),
        LocalSet(13),
        Else,
        LocalGet(11),
        LocalGet(9),
        RefEq,
        If(EMPTY),
        LocalGet(9),
        LocalGet(9),
        call!(VIEW, "getStartOffset", "()I"),
    ]);
    bias!("Forward");
    c.extend([
        LocalGet(3),
        LocalGet(4),
        LocalGet(7),
        call!(VIEW, k, d),
        call!(SHAPE, "getBounds", BOUNDS),
        LocalSet(13),
        Else,
        LocalGet(12),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(0),
        LocalGet(10),
        LocalGet(5),
        call!(VIEW, "getChildAllocation", v::ALLOC),
        call!(SHAPE, "getBounds", BOUNDS),
        LocalSet(13),
        End,
        End,
        End,
        LocalGet(13),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(12),
        RefIsNull,
        If(EMPTY),
        LocalGet(13),
        LocalSet(12),
        Else,
        LocalGet(12),
        LocalGet(13),
        call!(RECT, "add", "(Ljava/awt/Rectangle;)V"),
        LocalGet(11),
        LocalGet(8),
        RefEq,
        LocalGet(11),
        LocalGet(9),
        RefEq,
        I32Or,
        BrIf(3),
        End,
        End,
        LocalGet(10),
        I32Const(1),
        I32Add,
        LocalSet(10),
        Br(0),
        End,
        End,
        LocalGet(12),
        RefIsNull,
        If(EMPTY),
    ]);
    bad_pos!(12);
    c.extend([End, LocalGet(12), End]);
    Ok(Body::new(
        vec![
            PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, PAYLOAD, PAYLOAD, PAYLOAD,
        ],
        c,
    ))
}
