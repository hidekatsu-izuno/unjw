//! Keyboard traversal wraps independently within each run, skipping disabled tabs.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = BASIC;
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    let ints = l.classes.load("[I")?;
    macro_rules! count {
        () => {{
            pane!();
            c.push(call!(PANE, "getTabCount", "()I"));
        }};
    }
    macro_rules! run_start {
        ($i:expr) => {{
            get!("tabRuns", "[I");
            c.extend([cast(ints), LocalGet($i), ArrayGet(ints)]);
        }};
    }
    match k {
        "getNextTabIndex" | "getNextTabRun" | "getPreviousTabIndex" | "getPreviousTabRun" => {
            let next = k.starts_with("getNext");
            if next {
                c.extend([LocalGet(1), I32Const(1), I32Add]);
            } else {
                c.extend([LocalGet(1), I32Const(0), I32GtS, If(INT), LocalGet(1), Else]);
            }
            if k.ends_with("Index") {
                count!();
            } else {
                get!("runCount", "I");
            }
            if next {
                c.push(I32RemS);
            } else {
                c.extend([
                    End,
                    I32Const(1),
                    I32Sub,
                    I32Const(0),
                    static_call!("java/lang/Math", "max", "(II)I"),
                ]);
            }
        }
        "lastTabInRun" => {
            locals.push(ValType::I32);
            get!("runCount", "I");
            c.extend([I32Const(1), I32LeS, If(INT), LocalGet(1), Else]);
            get!("tabRuns", "[I");
            c.extend([
                cast(ints),
                LocalGet(0),
                LocalGet(2),
                call!(BASIC, "getNextTabRun", "(I)I"),
                ArrayGet(ints),
                LocalTee(3),
                LocalGet(1),
                LocalGet(3),
                Select,
                End,
                I32Const(1),
                I32Sub,
            ]);
        }
        "getRunForTab" => {
            locals.push(ValType::I32);
            c.extend([Block(EMPTY), Loop(EMPTY), LocalGet(3)]);
            get!("runCount", "I");
            c.extend([I32GeS, BrIf(1)]);
            run_start!(3);
            c.extend([
                LocalGet(2),
                I32LeS,
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                call!(BASIC, "lastTabInRun", "(II)I"),
                LocalGet(2),
                I32GeS,
                I32And,
                If(EMPTY),
                LocalGet(3),
                Return,
                End,
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
                I32Const(0),
            ]);
        }
        "getNextTabIndexInRun" | "getPreviousTabIndexInRun" => {
            locals.push(ValType::I32);
            let next = k == "getNextTabIndexInRun";
            get!("runCount", "I");
            c.extend([
                I32Const(1),
                I32GtS,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(BASIC, "getRunForTab", "(II)I"),
                LocalSet(3),
            ]);
            for first in [!next, next] {
                if first {
                    run_start!(3);
                } else {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(3),
                        call!(BASIC, "lastTabInRun", "(II)I"),
                    ]);
                }
                if first != next {
                    c.extend([LocalGet(2), I32Eq, If(EMPTY)]);
                }
            }
            c.extend([
                Return,
                End,
                End,
                LocalGet(0),
                LocalGet(2),
                call!(
                    BASIC,
                    if next {
                        "getNextTabIndex"
                    } else {
                        "getPreviousTabIndex"
                    },
                    "(I)I"
                ),
            ]);
        }
        "selectNextTab" | "selectPreviousTab" | "selectNextTabInRun" | "selectPreviousTabInRun" => {
            let in_run = k.ends_with("InRun");
            locals.extend([ValType::I32; 2]);
            count!();
            c.extend([
                LocalSet(3),
                LocalGet(1),
                LocalSet(2),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                I32Eqz,
                BrIf(1),
                LocalGet(0),
            ]);
            if in_run {
                count!();
            }
            let step = k.replace("select", "get").replace("Tab", "TabIndex");
            c.extend([
                LocalGet(2),
                call!(BASIC, &step, if in_run { "(II)I" } else { "(I)I" }),
                LocalSet(2),
            ]);
            pane!();
            c.extend([
                LocalGet(2),
                call!(PANE, "isEnabledAt", "(I)Z"),
                BrIf(1),
                LocalGet(2),
                LocalGet(1),
                I32Eq,
                BrIf(1),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
            pane!();
            c.extend([LocalGet(2), call!(PANE, "setSelectedIndex", "(I)V")]);
        }
        "navigateSelectedTab" => {
            locals.extend([ValType::I32; 4]);
            count!();
            c.extend([LocalTee(2), I32Eqz, If(EMPTY), Return, End]);
            pane!();
            c.extend([call!(PANE, "getSelectedIndex", "()I"), LocalSet(3)]);
            pane!();
            c.extend([
                call!(PANE, "getTabPlacement", "()I"),
                LocalTee(4),
                I32Const(1),
                I32And,
                LocalSet(5),
            ]);
            for (dir, key) in [(12, "selectNextTab"), (13, "selectPreviousTab")] {
                c.extend([
                    LocalGet(1),
                    I32Const(dir),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(3),
                    call!(BASIC, key, "(I)V"),
                    Return,
                    End,
                ]);
            }
            for (dir, horizontal, forward) in [
                (1, false, false),
                (5, false, true),
                (7, true, false),
                (3, true, true),
            ] {
                c.extend([
                    LocalGet(1),
                    I32Const(dir),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(5),
                    I32Const(horizontal.into()),
                    I32Eq,
                    If(EMPTY),
                ]);
                if horizontal {
                    pane!();
                    c.extend([
                        call!(
                            AWT,
                            "getComponentOrientation",
                            "()Ljava/awt/ComponentOrientation;"
                        ),
                        call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                        I32Const(forward.into()),
                        I32Eq,
                    ]);
                } else {
                    c.push(I32Const(forward.into()));
                }
                c.extend([
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(3),
                    call!(BASIC, "selectNextTabInRun", "(I)V"),
                    Else,
                    LocalGet(0),
                    LocalGet(3),
                    call!(BASIC, "selectPreviousTabInRun", "(I)V"),
                    End,
                    Else,
                    LocalGet(0),
                    LocalGet(4),
                    LocalGet(3),
                    LocalGet(0),
                    LocalGet(4),
                    LocalGet(2),
                    LocalGet(3),
                    I32Const(forward.into()),
                    call!(BASIC, "getTabRunOffset", "(IIIZ)I"),
                    call!(BASIC, "selectAdjacentRunTab", "(III)V"),
                    End,
                    Return,
                    End,
                ]);
            }
        }
        "getTabRunOffset" => {
            locals.extend([ValType::I32; 3]);
            c.extend([
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                call!(BASIC, "getRunForTab", "(II)I"),
                LocalSet(5),
                LocalGet(1),
                I32Const(1),
                I32And,
                If(EMPTY),
            ]);
            for (height, axis) in [(true, "Height"), (false, "Width")] {
                if !height {
                    c.push(Else);
                }
                get!(&format!("maxTab{axis}"), "I");
                c.extend([LocalSet(6), LocalGet(0), LocalGet(1)]);
                get!("runCount", "I");
                c.extend([
                    LocalGet(6),
                    call!(BASIC, &format!("calculateTabArea{axis}"), "(III)I"),
                    LocalGet(6),
                    I32Sub,
                    LocalSet(7),
                ]);
            }
            c.extend([
                End,
                LocalGet(5),
                I32Eqz,
                If(INT),
                LocalGet(4),
                LocalGet(1),
                I32Const(3),
                I32LtS,
                I32Eq,
                Else,
                LocalGet(5),
            ]);
            get!("runCount", "I");
            c.extend([
                I32Const(1),
                I32Sub,
                I32Eq,
                LocalGet(4),
                LocalGet(1),
                I32Const(3),
                I32GeS,
                I32Eq,
                I32And,
                End,
                If(INT),
                LocalGet(7),
                LocalGet(4),
                If(INT),
                I32Const(-1),
                Else,
                I32Const(1),
                End,
                I32Mul,
                Else,
                LocalGet(6),
                LocalGet(4),
                If(INT),
                I32Const(1),
                Else,
                I32Const(-1),
                End,
                I32Mul,
                End,
            ]);
        }
        "selectAdjacentRunTab" => {
            locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
            c.push(LocalGet(0));
            pane!();
            c.extend([
                LocalGet(2),
                call!(BASIC, "getTabBounds", BOUNDS),
                LocalSet(4),
                LocalGet(0),
            ]);
            pane!();
            for (axis, size, horizontal) in [("x", "width", 0), ("y", "height", 1)] {
                read!(RECT, 4, axis);
                read!(RECT, 4, size);
                c.extend([
                    I32Const(2),
                    I32DivS,
                    I32Add,
                    LocalGet(3),
                    I32Const(0),
                    LocalGet(1),
                    I32Const(1),
                    I32And,
                    I32Const(horizontal),
                    I32Eq,
                    Select,
                    I32Add,
                ]);
            }
            c.extend([
                call!(BASIC, "tabForCoordinate", HIT),
                LocalTee(5),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                Return,
                End,
            ]);
            count!();
            c.extend([
                LocalSet(6),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(6),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
            ]);
            pane!();
            c.extend([
                LocalGet(5),
                call!(PANE, "isEnabledAt", "(I)Z"),
                BrIf(1),
                LocalGet(0),
                LocalGet(5),
                call!(BASIC, "getNextTabIndex", "(I)I"),
                LocalSet(5),
                LocalGet(6),
                I32Const(1),
                I32Sub,
                LocalSet(6),
                Br(0),
                End,
                End,
            ]);
            pane!();
            c.extend([LocalGet(5), call!(PANE, "setSelectedIndex", "(I)V")]);
        }
        _ => bail!("unsupported tab navigation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
