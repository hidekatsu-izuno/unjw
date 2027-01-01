//! Collect the virtual sizing results once before passing a snapshot to the
//! run calculation. The same array holds the returned layout information.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = BASIC;
    let mut c = vec![];
    ops!(l, class, m, n, c);
    let ints = l.classes.load("[I")?;
    macro_rules! info {
        ($idx:expr) => {
            c.extend([LocalGet(1), cast(ints), I32Const($idx), ArrayGet(ints)])
        };
    }
    nonnull(0, l, &mut c);
    info!(4);
    c.push(LocalSet(3));
    for (i, k) in [
        "getTabAreaInsets",
        "getContentBorderInsets",
        "getSelectedTabPadInsets",
    ]
    .into_iter()
    .enumerate()
    {
        c.extend([
            LocalGet(0),
            LocalGet(3),
            call!(BASIC, k, spec::GET_INSETS),
            LocalSet(4),
        ]);
        for (j, f) in ["top", "left", "bottom", "right"].into_iter().enumerate() {
            c.extend([LocalGet(1), cast(ints), I32Const((18 + 4 * i + j) as i32)]);
            read!(INS, 4, f);
            c.push(ArraySet(ints));
        }
    }
    c.extend([
        LocalGet(1),
        cast(ints),
        I32Const(30),
        LocalGet(0),
        LocalGet(3),
        call!(BASIC, "getTabRunOverlay", "(I)I"),
        ArraySet(ints),
        LocalGet(3),
        I32Const(1),
        I32And,
        If(EMPTY),
    ]);
    for horizontal in [true, false] {
        if !horizontal {
            c.push(Else);
        }
        let key = if horizontal {
            "calculateMaxTabHeight"
        } else {
            "calculateMaxTabWidth"
        };
        c.extend([
            LocalGet(1),
            cast(ints),
            I32Const(31),
            LocalGet(0),
            LocalGet(3),
            call!(BASIC, key, "(I)I"),
            ArraySet(ints),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(5),
        ]);
        info!(15);
        c.extend([
            I32GeS,
            BrIf(1),
            LocalGet(1),
            cast(ints),
            LocalGet(5),
            I32Const(33),
            I32Add,
            LocalGet(0),
            LocalGet(3),
            LocalGet(5),
        ]);
        if horizontal {
            c.extend([LocalGet(2), call!(BASIC, "calculateTabWidth", spec::WIDTH)]);
        } else {
            info!(14);
            c.push(call!(BASIC, "calculateTabHeight", "(III)I"));
        }
        c.extend([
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
    c.extend([End, LocalGet(1), cast(ints), I32Const(32)]);
    get!("tabOverlap", "I");
    c.extend([ArraySet(ints), End]);
    Ok(Body::new(vec![ValType::I32, PAYLOAD, ValType::I32], c))
}
