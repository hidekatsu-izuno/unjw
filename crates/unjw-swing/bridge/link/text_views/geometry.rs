use super::*;
use tv::geometry as g;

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
    macro_rules! inset {
        ($idx:expr) => {
            c.extend([LocalGet(0), call!(tv::COMPOSITE, g::INSETS[$idx].1, "()S")])
        };
    }
    macro_rules! axis {
        () => {
            c.extend([LocalGet(0), call!(tv::BOX_VIEW, "getAxis", "()I")])
        };
    }
    match k {
        "setInsets" | "setParagraphInsets" => {
            for (i, (key, _, getter)) in g::INSETS.iter().enumerate() {
                c.extend([LocalGet(0), cast(class)]);
                if k == "setInsets" {
                    c.push(LocalGet(i as u32 + 1));
                } else {
                    c.extend([
                        LocalGet(1),
                        stat!(attrs::STYLE, getter, "(Ljavax/swing/text/AttributeSet;)F"),
                        I32TruncSatF32S,
                    ]);
                }
                c.extend([I32Extend16S, store(class, slot(l, class, m, n, key, "S")?)]);
            }
        }
        "getInsideAllocation" => {
            locals.push(PAYLOAD);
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
            let r = l.classes.load(RECT)?;
            for (index, key, size) in [(1, "x", "width"), (0, "y", "height")] {
                c.extend([LocalGet(2), cast(r)]);
                rect!(2, key);
                inset!(index);
                c.extend([
                    I32Add,
                    store(r, slot(l, class, m, RECT, key, "I")?),
                    LocalGet(2),
                    cast(r),
                ]);
                rect!(2, size);
                inset!(index);
                inset!(index + 2);
                c.extend([
                    I32Add,
                    I32Sub,
                    store(r, slot(l, class, m, RECT, size, "I")?),
                ]);
            }
            c.push(LocalGet(2));
        }
        "getViewIndexAtPosition" => c.extend([
            LocalGet(0),
            call!(VIEW, "getElement", v::GET_ELEMENT),
            LocalGet(1),
            call!(ELEMENT, "getElementIndex", "(I)I"),
        ]),
        "getViewAtPosition" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(tv::COMPOSITE, "getViewIndexAtPosition", "(I)I"),
                LocalTee(1),
                I32Const(0),
                I32LtS,
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                I32GeS,
                I32Or,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(tv::COMPOSITE, "childAllocation", g::CHILD),
                End,
                LocalGet(0),
                LocalGet(1),
                call!(VIEW, "getView", v::CHILD),
            ]);
        }
        "getChildAllocation" if n == tv::BOX_VIEW => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                direct!(tv::COMPOSITE, k, v::ALLOC),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                call!(tv::BOX_VIEW, "isAllocationValid", "()Z"),
                I32Eqz,
                If(EMPTY),
            ]);
            rect!(2, "width");
            rect!(2, "height");
            c.extend([
                I32Or,
                I32Eqz,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                End,
                LocalGet(2),
            ]);
        }
        "getChildAllocation" => c.extend([
            LocalGet(0),
            LocalGet(2),
            call!(tv::COMPOSITE, "getInsideAllocation", g::INSIDE),
            LocalTee(2),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            call!(tv::COMPOSITE, "childAllocation", g::CHILD),
            End,
            LocalGet(2),
        ]),
        "isBefore" | "isAfter" => {
            axis!();
            c.push(If(BlockType::Result(I)));
            for (idx, key, size) in [(2, "y", "height"), (1, "x", "width")] {
                c.push(LocalGet(idx));
                rect!(3, key);
                if k == "isAfter" {
                    rect!(3, size);
                    c.extend([I32Add, I32GtS]);
                } else {
                    c.push(I32LtS);
                }
                c.push(if idx == 2 { Else } else { End });
            }
        }
        "getViewAtPoint" => {
            locals.extend([I, I, I]);
            c.extend([
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                LocalTee(4),
                I32Eqz,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            axis!();
            c.extend([If(BlockType::Result(I)), LocalGet(2)]);
            rect!(3, "y");
            c.extend([I32Sub, Else, LocalGet(1)]);
            rect!(3, "x");
            c.extend([
                I32Sub,
                End,
                LocalSet(6),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalGet(4),
                I32GeS,
                BrIf(1),
                LocalGet(6),
                LocalGet(0),
            ]);
            axis!();
            c.extend([
                LocalGet(5),
                I32Const(1),
                I32Add,
                call!(tv::BOX_VIEW, "getOffset", "(II)I"),
                I32LtS,
                BrIf(1),
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalSet(5),
                Br(0),
                End,
                End,
                LocalGet(0),
                LocalGet(5),
                LocalGet(3),
                call!(tv::COMPOSITE, "childAllocation", g::CHILD),
                LocalGet(0),
                LocalGet(5),
                call!(VIEW, "getView", v::CHILD),
            ]);
        }
        "paintChild" => c.extend([
            LocalGet(0),
            LocalGet(3),
            call!(VIEW, "getView", v::CHILD),
            LocalGet(1),
            LocalGet(2),
            call!(VIEW, "paint", tv::PAINT),
        ]),
        "isAllocationValid" => {
            get!("validAxes", "I");
            c.extend([I32Const(3), I32Eq]);
        }
        "isLayoutValid" | "layoutChanged" => {
            if k == "layoutChanged" {
                c.extend([LocalGet(0), cast(class)]);
            }
            get!("validAxes", "I");
            c.extend([I32Const(1), LocalGet(1), I32Shl]);
            if k == "layoutChanged" {
                c.extend([
                    I32Const(-1),
                    I32Xor,
                    I32And,
                    store(class, slot(l, class, m, n, "validAxes", "I")?),
                ]);
            } else {
                c.extend([I32And, I32Eqz, I32Eqz]);
            }
        }
        _ => {
            let Some((key, _, _)) = g::INSETS.iter().find(|(_, getter, _)| *getter == k) else {
                bail!("unknown view geometry {m:?}")
            };
            get!(key, "S");
            c.push(I32Extend16S);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
