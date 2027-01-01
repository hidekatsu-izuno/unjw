//! Route cursor movement in visual order, giving the neighboring child the
//! first opportunity when an individual run has reached its boundary.
use super::*;
use tv::{COMPOSITE as CV, geometry as geo};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    ops!(l, class, m, n, c);
    macro_rules! test_pos {
        () => {{
            c.push(LocalGet(2));
            bias!("Backward");
            c.extend([
                RefEq,
                LocalGet(1),
                I32Const(0),
                I32GtS,
                I32And,
                If(BlockType::Result(I)),
                LocalGet(1),
                I32Const(1),
                I32Sub,
                Else,
                LocalGet(1),
                End,
            ]);
        }};
    }
    if k == "flipEastAndWestAtEnds" {
        if n == tv::BOX_VIEW {
            c.extend([
                LocalGet(0),
                call!(n, "getAxis", "()I"),
                I32Const(1),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
            ]);
            test_pos!();
            c.extend([
                call!(CV, "getViewIndexAtPosition", "(I)I"),
                LocalTee(3),
                I32Const(-1),
                I32Ne,
                If(EMPTY),
                LocalGet(0),
                LocalGet(3),
                call!(VIEW, "getView", v::CHILD),
                LocalTee(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load(CV)?)),
                If(EMPTY),
                LocalGet(4),
                LocalGet(1),
                LocalGet(2),
                call!(CV, k, d),
                Return,
                End,
                End,
                End,
            ]);
        }
        c.extend([I32Const(0), End]);
        return Ok(Body::new(vec![I, PAYLOAD], c));
    }
    let bad = l.allocate(class, BAD)?;
    let ctor = l
        .construct(
            class,
            &method(BAD, "<init>", "(Ljava/lang/String;I)V"),
            bad,
            bad,
        )?
        .context("composite view position")?;
    c.extend([
        LocalGet(1),
        I32Const(-1),
        I32LtS,
        LocalGet(1),
        LocalGet(0),
        call!(VIEW, "getDocument", GET_DOC),
        call!(DOC, "getLength", "()I"),
        I32GtS,
        I32Or,
        If(EMPTY),
        l.new_object(bad),
        LocalTee(6),
        lit!("invalid position"),
        LocalGet(1),
        Call(ctor),
        LocalGet(6),
        Throw(exceptions::TAG),
        End,
    ]);
    // AsyncBoxView delegates directly to Utilities. Only composite views
    // dispatch to the protected north/south and east/west hooks.
    if k == "getNextVisualPositionFrom" && n != unjw_swing::api::async_box::ASYNC {
        c.extend([
            LocalGet(0),
            LocalGet(3),
            call!(CV, "getInsideAllocation", geo::INSIDE),
            Drop,
        ]);
        for (a, b, hook) in [
            (1, 5, "getNextNorthSouthVisualPositionFrom"),
            (3, 7, "getNextEastWestVisualPositionFrom"),
        ] {
            c.extend([
                LocalGet(4),
                I32Const(a),
                I32Eq,
                LocalGet(4),
                I32Const(b),
                I32Eq,
                I32Or,
                If(EMPTY),
            ]);
            c.extend((0..=5).map(LocalGet));
            c.extend([call!(CV, hook, d), Return, End]);
        }
        c.extend([
            lit!("Bad direction: "),
            LocalGet(4),
            stat!(STRING, "valueOf", "(I)Ljava/lang/String;"),
            call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            LocalSet(6),
        ]);
        exceptions::throw_new_with_message(
            l.exception(Builtin::IllegalArgumentException),
            LocalGet(6),
            &mut c,
        );
        c.extend([I32Const(-1), End]);
        return Ok(Body::new(vec![PAYLOAD], c));
    }
    // locals 6 child, 7 count, 8 step, 9 child index, 10 next, 11 original bias
    let array = l.classes.load(v::BIASES)?;
    macro_rules! read_bias {
        () => {
            c.extend([LocalGet(5), cast(array), I32Const(0), ArrayGet(array)])
        };
    }
    macro_rules! visit {
        ($position:expr,$original:expr) => {{
            c.extend([
                LocalGet(0),
                LocalGet(9),
                call!(VIEW, "getView", v::CHILD),
                LocalTee(6),
                $position,
            ]);
            if $original {
                c.push(LocalGet(2));
            } else {
                read_bias!();
            }
            c.extend([
                LocalGet(0),
                LocalGet(9),
                LocalGet(3),
                call!(VIEW, "getChildAllocation", v::ALLOC),
                LocalGet(4),
                LocalGet(5),
                call!(VIEW, "getNextVisualPositionFrom", v::VISUAL),
            ]);
        }};
    }
    c.extend([
        LocalGet(0),
        call!(VIEW, "getViewCount", "()I"),
        LocalTee(7),
        I32Eqz,
        If(EMPTY),
        LocalGet(1),
        Return,
        End,
        I32Const(-1),
        I32Const(1),
        LocalGet(4),
        I32Const(1),
        I32Eq,
        LocalGet(4),
        I32Const(7),
        I32Eq,
        I32Or,
        Select,
        LocalSet(8),
        LocalGet(1),
        I32Const(-1),
        I32Eq,
        If(EMPTY),
        LocalGet(7),
        I32Const(1),
        I32Sub,
        I32Const(0),
        LocalGet(8),
        I32Const(-1),
        I32Eq,
        Select,
        LocalSet(9),
    ]);
    visit!(I32Const(-1), true);
    c.extend([
        LocalTee(10),
        I32Const(-1),
        I32Eq,
        LocalGet(8),
        I32Const(1),
        I32Eq,
        I32And,
        LocalGet(7),
        I32Const(1),
        I32GtS,
        I32And,
        If(EMPTY),
        I32Const(1),
        LocalSet(9),
    ]);
    visit!(I32Const(-1), false);
    c.extend([Return, End, LocalGet(10), Return, End, LocalGet(0)]);
    test_pos!();
    bias!("Forward");
    c.extend([
        call!(VIEW, "getViewIndex", v::INDEX),
        LocalTee(9),
        LocalGet(7),
        I32GeU,
        If(EMPTY),
        I32Const(-1),
        Return,
        End,
    ]);
    visit!(LocalGet(1), true);
    c.push(LocalSet(10));
    if k == "getNextEastWestVisualPositionFrom" {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            call!(CV, "flipEastAndWestAtEnds", geo::FLIP),
            If(EMPTY),
            I32Const(0),
            LocalGet(8),
            I32Sub,
            LocalSet(8),
            End,
        ]);
    }
    c.extend([
        LocalGet(9),
        LocalGet(8),
        I32Add,
        LocalTee(9),
        LocalGet(7),
        I32GeU,
        If(EMPTY),
        LocalGet(10),
        Return,
        End,
        LocalGet(10),
        I32Const(-1),
        I32Eq,
        If(EMPTY),
    ]);
    visit!(I32Const(-1), true);
    c.extend([LocalTee(10), LocalGet(1), I32Eq, If(EMPTY)]);
    read_bias!();
    c.extend([
        LocalGet(2),
        RefEq,
        I32Eqz,
        If(EMPTY),
        LocalGet(0),
        LocalGet(1),
    ]);
    read_bias!();
    c.extend([
        LocalGet(3),
        LocalGet(4),
        LocalGet(5),
        call!(n, k, d),
        Return,
        End,
        End,
        LocalGet(10),
        Return,
        End,
    ]);
    read_bias!();
    c.extend([
        LocalTee(11),
        LocalGet(2),
        RefEq,
        I32Eqz,
        LocalGet(8),
        I32Const(1),
        I32Eq,
        If(BlockType::Result(I)),
        LocalGet(6),
        call!(VIEW, "getEndOffset", "()I"),
        Else,
        LocalGet(6),
        call!(VIEW, "getStartOffset", "()I"),
        End,
        LocalGet(10),
        I32Eq,
        I32And,
        If(EMPTY),
    ]);
    visit!(I32Const(-1), true);
    c.push(LocalSet(9));
    read_bias!();
    c.extend([
        LocalGet(2),
        RefEq,
        If(EMPTY),
        LocalGet(9),
        Return,
        End,
        LocalGet(5),
        cast(array),
        I32Const(0),
        LocalGet(11),
        ArraySet(array),
        End,
        LocalGet(10),
        End,
    ]);
    Ok(Body::new(vec![PAYLOAD, I, I, I, I, PAYLOAD], c))
}
