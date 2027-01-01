//! Measure runs joined across style boundaries. Only sequences ending in
//! an actual break opportunity stop contributing to the minimum width.
use super::*;
use tv::geometry as geo;
use unjw_swing::api::size::SIZE;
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
    macro_rules! breakable {
        ($view:expr,$axis:expr) => {
            c.extend([
                LocalGet($view),
                LocalGet($axis),
                F32Const(0f32.into()),
                LocalGet($view),
                LocalGet($axis),
                call!(VIEW, "getMaximumSpan", v::AXIS),
                call!(VIEW, "getBreakWeight", "(IFF)I"),
                I32Const(0),
                I32GtS,
            ])
        };
    }
    match k {
        "findEdgeSpan" => {
            // locals 1 fragment 2 axis 3 fixed edge 4..5 search interval 6 midpoint 7 leading
            locals.extend([I, I]);
            c.extend([
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(5),
                LocalGet(4),
                I32Sub,
                I32Const(1),
                I32LeS,
                BrIf(1),
                LocalGet(4),
                LocalGet(5),
                LocalGet(4),
                I32Sub,
                I32Const(1),
                I32ShrS,
                I32Add,
                LocalTee(6),
                LocalGet(3),
                I32GtS,
                LocalSet(7),
                LocalGet(1),
                LocalGet(3),
                LocalGet(6),
                LocalGet(7),
                Select,
                LocalGet(6),
                LocalGet(3),
                LocalGet(7),
                Select,
                call!(VIEW, "createFragment", tv::FRAGMENT),
                LocalSet(1),
            ]);
            breakable!(1, 2);
            c.extend([
                LocalGet(7),
                I32Eq,
                If(EMPTY),
                LocalGet(6),
                LocalSet(5),
                Else,
                LocalGet(6),
                LocalSet(4),
                End,
                Br(0),
                End,
                End,
                LocalGet(1),
                LocalGet(2),
                call!(VIEW, "getMinimumSpan", v::AXIS),
            ]);
        }
        "calculateMinorAxisRequirements" => {
            let ty = l.classes.load(SIZE)?;
            // 3 run index, 4 run, 5 min, 6 glue, 7 span, 8 start, 9 end
            locals.extend([I, PAYLOAD, F, F, F, I, I]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                direct!(tv::FLOW, k, d),
                LocalSet(2),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(0),
                call!(n, "getLayoutViewCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(3),
                call!(n, "getLayoutView", v::CHILD),
                LocalTee(4),
                LocalGet(1),
                call!(VIEW, "getMinimumSpan", v::AXIS),
                LocalSet(7),
            ]);
            breakable!(4, 1);
            c.extend([
                If(EMPTY),
                LocalGet(4),
                call!(VIEW, "getStartOffset", "()I"),
                LocalSet(8),
                LocalGet(4),
                call!(VIEW, "getEndOffset", "()I"),
                LocalSet(9),
                LocalGet(5),
                LocalGet(7),
                LocalGet(6),
            ]);
            for edge in [8, 9] {
                c.extend([
                    LocalGet(0),
                    LocalGet(4),
                    LocalGet(1),
                    LocalGet(edge),
                    LocalGet(8),
                    LocalGet(9),
                    direct!(n, "findEdgeSpan", geo::EDGE),
                ]);
                if edge == 8 {
                    c.extend([F32Add, F32Max, F32Max, LocalSet(5)]);
                } else {
                    c.push(LocalSet(6));
                }
            }
            c.extend([
                Else,
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                F32Add,
                LocalTee(6),
                F32Max,
                LocalSet(5),
                End,
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
                LocalGet(5),
                I32TruncSatF32S,
                LocalSet(8),
            ]);
            for key in ["minimum", "preferred", "maximum"] {
                let index = read_slot(l, class, m, SIZE, key, "I")?;
                field(ty, index, 2, &mut c);
                c.push(LocalSet(9));
                if key == "preferred" {
                    c.extend([LocalGet(1), I32Eqz]);
                    get!("firstLineIndent", "I");
                    c.extend([I32Const(0), I32GtS, I32And, If(EMPTY), LocalGet(9)]);
                    get!("firstLineIndent", "I");
                    c.extend([
                        I32Add,
                        LocalTee(9),
                        I32Const(0),
                        I32LtS,
                        If(EMPTY),
                        I32Const(i32::MAX),
                        LocalSet(9),
                        End,
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(2),
                    cast(ty),
                    LocalGet(8),
                    LocalGet(9),
                    stat!("java/lang/Math", "max", "(II)I"),
                    LocalTee(8),
                    store(ty, slot(l, class, m, SIZE, key, "I")?),
                ]);
            }
            c.push(LocalGet(2));
        }
        "changedUpdate" => c.extend([
            LocalGet(0),
            call!(n, "setPropertiesFromAttributes", "()V"),
            LocalGet(0),
            I32Const(0),
            call!(tv::BOX_VIEW, "layoutChanged", "(I)V"),
            LocalGet(0),
            I32Const(1),
            call!(tv::BOX_VIEW, "layoutChanged", "(I)V"),
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            direct!(tv::FLOW, k, d),
        ]),
        "forwardUpdate" => {
            locals.extend([I, I, PAYLOAD, I, I]);
            let event = "javax/swing/event/DocumentEvent";
            c.extend([
                LocalGet(0),
                call!(n, "getAxis", "()I"),
                LocalSet(5),
                LocalGet(0),
                LocalGet(5),
                call!(n, "isLayoutValid", "(I)Z"),
                LocalSet(6),
            ]);
            c.extend((0..=4).map(LocalGet));
            c.extend([
                direct!(VIEW, k, d),
                LocalGet(6),
                LocalGet(0),
                LocalGet(5),
                call!(n, "isLayoutValid", "(I)Z"),
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(0),
                call!(VIEW, "getContainer", v::HOST),
                LocalTee(7),
                RefIsNull,
                LocalGet(3),
                RefIsNull,
                I32Or,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                LocalGet(2),
                Call(
                    l.virtual_call(class, &method(event, "getOffset", "()I"), true)?
                        .0,
                ),
                call!(tv::COMPOSITE, "getViewIndexAtPosition", "(I)I"),
                LocalSet(8),
                LocalGet(0),
                LocalGet(3),
                call!(tv::COMPOSITE, "getInsideAllocation", geo::INSIDE),
                LocalSet(3),
                LocalGet(0),
                I32Const(0),
                LocalGet(8),
                call!(n, "getOffset", "(II)I"),
                LocalSet(9),
                LocalGet(7),
            ]);
            for (key, axis, op) in [
                ("x", 0, I32Add),
                ("y", 1, I32Add),
                ("width", 0, I32Sub),
                ("height", 1, I32Sub),
            ] {
                rect!(3, key);
                c.extend([
                    LocalGet(9),
                    I32Const(0),
                    LocalGet(5),
                    I32Const(axis),
                    I32Eq,
                    Select,
                    op,
                ]);
            }
            c.extend([call!(AWT, "repaint", "(IIII)V"), End]);
        }
        _ => bail!("unsupported paragraph measurement {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
