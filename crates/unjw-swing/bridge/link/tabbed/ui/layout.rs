//! Extension points used by custom tabbed pane layouts.
use super::*;
mod adjust;
const SIZE: &str = "(Ljava/awt/Container;)Ljava/awt/Dimension;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    if n == spec::METAL_LAYOUT {
        match k {
            "<init>" => {
                let ty = l.classes.load(LAYOUT)?;
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(
                        l.construct(class, &method(LAYOUT, k, LAYOUT_INIT), ty, class)?
                            .context("Metal tab layout parent")?,
                    ),
                ]);
            }
            "normalizeTabRuns" => c.extend([
                LocalGet(1),
                I32Const(1),
                I32And,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                Call(
                    l.special_call(class, &method(LAYOUT, k, &m.descriptor), false)?
                        .0,
                ),
                End,
            ]),
            // Metal keeps selection in place and never expands the selected tab.
            "rotateTabRuns" | "padSelectedTab" => {}
            _ => bail!("unsupported Metal layout {m:?}"),
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    macro_rules! delegate {
        ($idx:expr) => {{
            get!("delegate", BASIC_TYPE);
            c.push(LocalSet($idx));
        }};
    }
    macro_rules! owner {
        ($idx:expr) => {
            field(
                l.classes.load(BASIC)?,
                read_slot(l, class, m, BASIC, "tabPane", OWNER)?,
                $idx,
                &mut c,
            )
        };
    }
    match k {
        "calculateSize" => {
            locals.push(PAYLOAD);
            delegate!(2);
            c.extend([LocalGet(1), If(OBJ), LocalGet(0)]);
            owner!(2);
            c.extend([call!(LAYOUT, "minimumLayoutSize", SIZE), Else, LocalGet(0)]);
            owner!(2);
            c.extend([call!(LAYOUT, "preferredLayoutSize", SIZE), End]);
        }
        "calculateLayoutInfo" => {
            locals.push(PAYLOAD);
            delegate!(1);
            c.push(LocalGet(0));
            owner!(1);
            c.push(call!(PANE, "getTabPlacement", "()I"));
            owner!(1);
            c.extend([
                call!(PANE, "getTabCount", "()I"),
                call!(LAYOUT, "calculateTabRects", "(II)V"),
            ]);
        }
        "calculateTabRects" => {
            locals.push(PAYLOAD);
            delegate!(3);
            c.push(LocalGet(3));
            owner!(3);
            c.extend([call!(BASIC, "getTabRunCount", RUNS), Drop]);
        }
        "preferredTabAreaWidth" | "preferredTabAreaHeight" => {
            let horizontal = k.ends_with("Height");
            locals.extend([
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
            ]);
            delegate!(3);
            owner!(3);
            c.extend([
                call!(PANE, "getTabCount", "()I"),
                LocalTee(5),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(3),
                call!(BASIC, "getFontMetrics", spec::FONT),
                LocalSet(4),
                I32Const(1),
                LocalSet(6),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(7),
                LocalGet(5),
                I32GeS,
                BrIf(1),
                LocalGet(3),
                LocalGet(1),
                LocalGet(7),
                LocalGet(4),
            ]);
            if horizontal {
                c.push(call!(BASIC, "calculateTabWidth", spec::WIDTH));
            } else {
                c.extend([
                    call!(FM, "getHeight", "()I"),
                    call!(BASIC, "calculateTabHeight", "(III)I"),
                ]);
            }
            c.extend([
                LocalSet(8),
                LocalGet(9),
                I32Eqz,
                I32Eqz,
                LocalGet(9),
                LocalGet(8),
                I32Add,
                LocalGet(2),
                I32GtS,
                I32And,
                If(EMPTY),
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                I32Const(0),
                LocalSet(9),
                End,
                LocalGet(9),
                LocalGet(8),
                I32Add,
                LocalSet(9),
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
                LocalGet(3),
                LocalGet(1),
                LocalGet(6),
                LocalGet(3),
                LocalGet(1),
                call!(
                    BASIC,
                    if horizontal {
                        "calculateMaxTabHeight"
                    } else {
                        "calculateMaxTabWidth"
                    },
                    "(I)I"
                ),
                call!(
                    BASIC,
                    if horizontal {
                        "calculateTabAreaHeight"
                    } else {
                        "calculateTabAreaWidth"
                    },
                    "(III)I"
                ),
            ]);
        }
        _ => return adjust::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
