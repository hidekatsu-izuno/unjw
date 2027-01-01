//! Direction-specific tab outlines and fills.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    let rects = l.classes.load(spec::RECTS)?;
    match k {
        "paintHighlightBelowTab" => {} // Empty hook in Metal.
        "paintFocusIndicator" => {
            locals.push(PAYLOAD);
            pane!();
            c.extend([
                call!(AWT, "hasFocus", "()Z"),
                LocalGet(7),
                I32And,
                If(EMPTY),
                LocalGet(3),
                cast(rects),
                LocalGet(4),
                ArrayGet(rects),
                LocalSet(8),
                LocalGet(1),
            ]);
            fetch!("focus", spec::COLOR);
            c.extend([call!(G, "setColor", COLOR), LocalGet(1)]);
            for (key, delta) in [("x", 3), ("y", 3), ("width", -6), ("height", -6)] {
                read!(RECT, 8, key);
                c.extend([I32Const(delta), I32Add]);
            }
            c.extend([call!(G, "drawRect", BOX), End]);
        }
        "paintTabBackground" => {
            c.push(LocalGet(1));
            if n == METAL {
                c.extend([LocalGet(8), If(OBJ)]);
                get!("selectColor", spec::COLOR);
                c.push(Else);
            }
            pane!();
            c.extend([
                LocalGet(3),
                call!(PANE, "getBackgroundAt", "(I)Ljava/awt/Color;"),
            ]);
            if n == METAL {
                c.push(End);
            }
            c.push(call!(G, "setColor", COLOR));
            for (direction, basic, metal) in [
                (1, [1, 1, -3, -1], [[4, 2, -4, -2], [2, 5, 2, -5]]),
                (2, [1, 1, -1, -3], [[5, 1, -5, -1], [2, 4, 3, -4]]),
                (3, [1, 0, -3, -1], [[2, 0, -2, -4], [5, -4, -5, 3]]),
                (4, [0, 1, -2, -3], [[0, 2, -4, -2], [-4, 5, 3, -5]]),
            ] {
                c.extend([LocalGet(2), I32Const(direction), I32Eq, If(EMPTY)]);
                for shape in if n == METAL {
                    metal.as_slice()
                } else {
                    std::slice::from_ref(&basic)
                } {
                    c.push(LocalGet(1));
                    for (idx, &delta) in shape.iter().enumerate() {
                        let id = idx as u32 + 4;
                        if id < 6 || delta < 0 {
                            c.push(LocalGet(id));
                            if id < 6 && delta < 0 {
                                c.extend([LocalGet(id + 2), I32Add]);
                            }
                            c.extend([I32Const(delta), I32Add]);
                        } else {
                            c.push(I32Const(delta));
                        }
                    }
                    c.push(call!(G, "fillRect", BOX));
                }
                c.extend([Return, End]);
            }
        }
        "paintTabBorder" if n == METAL => {
            for (i, key) in spec::SIDES.into_iter().enumerate() {
                c.extend([LocalGet(2), I32Const(i as i32 + 1), I32Eq, If(EMPTY)]);
                for id in [0, 3, 1, 4, 5, 6, 7] {
                    c.push(LocalGet(id));
                }
                for id in [5, 4] {
                    c.extend([LocalGet(id), LocalGet(id + 2), I32Add, I32Const(1), I32Sub]);
                }
                c.extend([LocalGet(8), call!(METAL, key, spec::DIRECTION), Return, End]);
            }
        }
        "paintTabBorder"
        | "paintTopTabBorder"
        | "paintLeftTabBorder"
        | "paintBottomTabBorder"
        | "paintRightTabBorder" => {
            let metal = n == METAL;
            let (g, x, y, right, bottom, slant) = if metal {
                (2, 3, 4, 8, 7, 6)
            } else {
                locals.extend([ValType::I32; 2]);
                for i in [4, 5] {
                    c.extend([
                        LocalGet(i),
                        LocalGet(i + 2),
                        I32Add,
                        I32Const(1),
                        I32Sub,
                        LocalSet(i + 5),
                    ]);
                }
                (1, 4, 5, 9, 10, 2)
            };
            for (side, key) in spec::SIDES.into_iter().enumerate() {
                if metal && k != key {
                    continue;
                }
                if !metal {
                    c.extend([LocalGet(2), I32Const(side as i32 + 1), I32Eq, If(EMPTY)]);
                }
                c.push(LocalGet(g));
                fetch!(
                    if metal {
                        "darkShadow"
                    } else {
                        "lightHighlight"
                    },
                    spec::COLOR
                );
                c.push(call!(G, "setColor", COLOR));
                let lines = match side {
                    0 | 1 => [
                        [(x, 0), (bottom, 0), (x, 0), (y, slant)],
                        [(x, 0), (y, slant), (x, slant), (y, 0)],
                        [(x, slant), (y, 0), (right, 0), (y, 0)],
                        if side == 0 {
                            [(right, 0), (y, 0), (right, 0), (bottom, 0)]
                        } else {
                            [(x, 0), (bottom, 0), (right, 0), (bottom, 0)]
                        },
                    ],
                    2 => [
                        [(x, 0), (y, 0), (x, 0), (bottom, -slant)],
                        [(x, 0), (bottom, -slant), (x, slant), (bottom, 0)],
                        [(x, slant), (bottom, 0), (right, 0), (bottom, 0)],
                        [(right, 0), (bottom, 0), (right, 0), (y, 0)],
                    ],
                    _ => [
                        [(x, 0), (y, 0), (right, -slant), (y, 0)],
                        [(right, -slant), (y, 0), (right, 0), (y, slant)],
                        [(right, 0), (y, slant), (right, 0), (bottom, 0)],
                        [(right, 0), (bottom, 0), (x, 0), (bottom, 0)],
                    ],
                };
                for (i, line) in lines.into_iter().enumerate() {
                    if !metal && i == 3 {
                        c.push(LocalGet(g));
                        fetch!("darkShadow", spec::COLOR);
                        c.push(call!(G, "setColor", COLOR));
                    }
                    c.push(LocalGet(g));
                    for (id, delta) in line {
                        c.extend([LocalGet(id), I32Const(delta), I32Add]);
                    }
                    c.push(call!(G, "drawLine", BOX));
                }
                if !metal {
                    c.push(End);
                }
            }
        }
        "shouldFillGap" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            fetch!("runCount", "I");
            c.extend([
                I32Const(2),
                I32Sub,
                LocalGet(1),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
            ]);
            pane!();
            pane!();
            c.extend([
                call!(PANE, "getTabCount", "()I"),
                I32Const(1),
                I32Sub,
                call!(BASIC, "getTabBounds", BOUNDS),
                LocalSet(5),
                LocalGet(0),
            ]);
            pane!();
            c.extend([
                LocalGet(2),
                call!(BASIC, "getTabBounds", BOUNDS),
                LocalSet(6),
            ]);
            read!(RECT, 5, "x");
            read!(RECT, 5, "width");
            c.push(I32Add);
            read!(RECT, 6, "x");
            c.extend([I32Const(3), I32Add, I32GtS, Return, End, LocalGet(1)]);
            fetch!("runCount", "I");
            c.extend([I32Const(2), I32Sub, I32LtS]);
        }
        "getColorForGap" => {
            locals.extend([ValType::I32, ValType::I32, PAYLOAD]);
            let ints = l.classes.load("[I")?;
            fetch!("tabRuns", "[I");
            c.extend([
                cast(ints),
                LocalGet(1),
                I32Const(1),
                I32Add,
                ArrayGet(ints),
                LocalSet(4),
                LocalGet(0),
            ]);
            pane!();
            c.extend([
                call!(PANE, "getTabCount", "()I"),
                LocalGet(1),
                I32Const(1),
                I32Add,
                call!(BASIC, "lastTabInRun", "(II)I"),
                LocalSet(5),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                LocalGet(5),
                I32GtS,
                BrIf(1),
                LocalGet(0),
            ]);
            pane!();
            c.extend([
                LocalGet(4),
                call!(BASIC, "getTabBounds", BOUNDS),
                LocalSet(6),
            ]);
            read!(RECT, 6, "x");
            c.extend([LocalGet(2), I32LeS]);
            read!(RECT, 6, "x");
            read!(RECT, 6, "width");
            c.extend([
                I32Add,
                I32Const(5),
                I32Sub,
                LocalGet(2),
                I32GtS,
                I32And,
                If(EMPTY),
            ]);
            pane!();
            c.extend([
                call!(PANE, "getSelectedIndex", "()I"),
                LocalGet(4),
                I32Eq,
                If(EMPTY),
            ]);
            get!("selectColor", spec::COLOR);
            c.extend([Return, End]);
            pane!();
            c.extend([
                LocalGet(4),
                call!(PANE, "getBackgroundAt", "(I)Ljava/awt/Color;"),
                Return,
                End,
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
            ]);
            pane!();
            c.push(call!(AWT, "getBackground", "()Ljava/awt/Color;"));
        }
        _ => bail!("unsupported tab painting {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
