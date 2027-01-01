//! Copy run metadata after layout without replacing existing tab rectangles.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = BASIC;
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    let ints = l.classes.load("[I")?;
    let rects = l.classes.load(spec::RECTS)?;
    match m.name.as_str() {
        "applyLayout" => {
            // 2: count, 3: index, 4: row offset
            locals.extend([ValType::I32; 3]);
            macro_rules! info {
                ($idx:expr) => {
                    c.extend([LocalGet(1), cast(ints), I32Const($idx), ArrayGet(ints)])
                };
            }
            c.push(LocalGet(0));
            info!(15);
            c.extend([
                LocalTee(2),
                call!(BASIC, "assureRectsCreated", "(I)V"),
                Block(EMPTY),
                Loop(EMPTY),
            ]);
            get!("tabRuns", "[I");
            c.extend([cast(ints), ArrayLen]);
            info!(18);
            c.extend([
                I32GeS,
                BrIf(1),
                LocalGet(0),
                call!(BASIC, "expandTabRunsArray", "()V"),
                Br(0),
                End,
                End,
            ]);
            for (idx, key) in [
                (18, "runCount"),
                (19, "maxTabWidth"),
                (20, "maxTabHeight"),
                (21, "selectedRun"),
            ] {
                c.extend([LocalGet(0), cast(class)]);
                info!(idx);
                c.push(set!(key, "I"));
            }
            c.extend([
                I32Const(22),
                LocalSet(4),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(2),
                I32GeS,
                BrIf(1),
                LocalGet(3),
            ]);
            get!("runCount", "I");
            c.extend([I32LtS, If(EMPTY)]);
            get!("tabRuns", "[I");
            c.extend([
                cast(ints),
                LocalGet(3),
                LocalGet(1),
                cast(ints),
                LocalGet(4),
                ArrayGet(ints),
                ArraySet(ints),
                End,
            ]);
            get!("rects", spec::RECTS);
            c.extend([cast(rects), LocalGet(3), ArrayGet(rects)]);
            for j in 1..=4 {
                c.extend([
                    LocalGet(1),
                    cast(ints),
                    LocalGet(4),
                    I32Const(j),
                    I32Add,
                    ArrayGet(ints),
                ]);
            }
            c.extend([
                call!(RECT, "setBounds", "(IIII)V"),
                LocalGet(4),
                I32Const(5),
                I32Add,
                LocalSet(4),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
        }
        "expandTabRunsArray" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("tabRuns", "[I");
            c.extend([
                LocalTee(1),
                cast(ints),
                ArrayLen,
                I32Const(10),
                I32Add,
                l.new_array(ints),
                LocalTee(2),
                cast(ints),
                I32Const(0),
                LocalGet(1),
                cast(ints),
                I32Const(0),
            ]);
            get!("runCount", "I");
            c.push(W::ArrayCopy {
                array_type_index_dst: ints,
                array_type_index_src: ints,
            });
            put!("tabRuns", "[I", LocalGet(2));
        }
        "assureRectsCreated" => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
            get!("rects", spec::RECTS);
            c.extend([
                LocalTee(2),
                cast(rects),
                ArrayLen,
                LocalTee(4),
                LocalGet(1),
                I32Eq,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                l.new_array(rects),
                LocalTee(3),
                cast(rects),
                I32Const(0),
                LocalGet(2),
                cast(rects),
                I32Const(0),
                LocalGet(4),
                LocalGet(1),
                LocalGet(4),
                LocalGet(1),
                I32LtS,
                Select,
                W::ArrayCopy {
                    array_type_index_dst: rects,
                    array_type_index_src: rects,
                },
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                LocalGet(1),
                I32GeS,
                BrIf(1),
                LocalGet(3),
                cast(rects),
                LocalGet(4),
            ]);
            make!(RECT, 5);
            c.extend([
                ArraySet(rects),
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
            ]);
            put!("rects", spec::RECTS, LocalGet(3));
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
