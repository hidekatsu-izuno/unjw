use super::*;
const METRICS: &str = "java/awt/FontMetrics";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut locals = vec![];
    let n = m.class.as_str();
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == MODEL)?.0)
        };
    }
    macro_rules! read {
        ($t:expr,$i:expr,$k:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $k, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! color {
        ($get:expr) => {
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(n, $get, GET_COLOR),
                call!(G, "setColor", SET_COLOR),
            ])
        };
    }
    macro_rules! model {
        ($get:expr) => {
            c.extend([
                LocalGet(2),
                call!(B, "getModel", GET_MODEL),
                call!(MODEL, $get, "()Z"),
            ])
        };
    }
    match m.name.as_str() {
        "paintButtonPressed" => {
            c.extend([LocalGet(2), call!(B, "isContentAreaFilled", "()Z"), If(E)]);
            color!("getSelectColor");
            c.extend([
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                LocalGet(2),
                call!(AWT, "getWidth", "()I"),
                LocalGet(2),
                call!(AWT, "getHeight", "()I"),
                call!(G, "fillRect", "(IIII)V"),
                End,
            ]);
        }
        "paintText" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                LocalSet(5),
                LocalGet(1),
            ]);
            model!("isEnabled");
            c.extend([
                If(BlockType::Result(PAYLOAD)),
                LocalGet(2),
                call!(AWT, "getForeground", GET_COLOR),
                Else,
            ]);
            if n == TOGGLE {
                model!("isSelected");
                c.extend([
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(2),
                    call!(AWT, "getBackground", GET_COLOR),
                    Else,
                ]);
            }
            c.extend([LocalGet(0), call!(n, "getDisabledTextColor", GET_COLOR)]);
            if n == TOGGLE {
                c.push(End);
            }
            c.extend([
                End,
                call!(G, "setColor", SET_COLOR),
                LocalGet(1),
                LocalGet(4),
                LocalGet(5),
            ]);
            read!(RECT, 3, "x");
            read!(RECT, 3, "y");
            c.extend([
                LocalGet(5),
                call!(METRICS, "getAscent", "()I"),
                I32Add,
                LocalGet(2),
                call!(B, "getDisplayedMnemonicIndex", "()I"),
                LocalGet(4),
                call!(STR, "length", "()I"),
            ]);
            for (ty, key, d) in [
                (G, "drawString", "(Ljava/lang/String;II)V"),
                (STR, "substring", "(II)Ljava/lang/String;"),
                (STR, "charAt", "(I)C"),
                (METRICS, "stringWidth", "(Ljava/lang/String;)I"),
                (METRICS, "charWidth", "(C)I"),
                (G, "fillRect", "(IIII)V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, d), false)?.0,
                ));
            }
            c.push(Call(l.import(Import::SwingUnderline)));
        }
        "paintFocus" => {
            let (rect, size, xy) = if n == RADIO {
                locals.extend([I, I]);
                (2, 3, 4)
            } else {
                locals.extend([PAYLOAD, PAYLOAD, I, I]);
                let ty = l.allocate(class, RECT)?;
                let ctor = l
                    .construct(class, &method(RECT, "<init>", "()V"), ty, ty)?
                    .context("metal focus")?;
                c.extend([
                    LocalGet(2),
                    call!(B, "getIcon", "()Ljavax/swing/Icon;"),
                    RefIsNull,
                    I32Eqz,
                    LocalSet(8),
                    LocalGet(2),
                    call!(B, "getText", "()Ljava/lang/String;"),
                    LocalTee(6),
                    RefIsNull,
                    If(BlockType::Result(I)),
                    I32Const(0),
                    Else,
                    LocalGet(6),
                    call!(STR, "isEmpty", "()Z"),
                    I32Eqz,
                    End,
                    If(E),
                    LocalGet(8),
                    If(E),
                    LocalGet(5),
                    LocalGet(4),
                    call!(RECT, "union", "(Ljava/awt/Rectangle;)Ljava/awt/Rectangle;"),
                    LocalSet(6),
                    Else,
                    LocalGet(4),
                    LocalSet(6),
                    End,
                    Else,
                    LocalGet(8),
                    If(E),
                    LocalGet(5),
                    LocalSet(6),
                    Else,
                    l.new_object(ty),
                    LocalTee(6),
                    Call(ctor),
                    End,
                    End,
                ]);
                if n != TOGGLE {
                    c.extend([
                        LocalGet(2),
                        call!(AWT, "getSize", "()Ljava/awt/Dimension;"),
                        LocalSet(7),
                    ]);
                }
                (6, 7, 8)
            };
            color!("getFocusColor");
            c.push(LocalGet(1));
            for (i, key) in [(xy, "x"), (xy + 1, "y")] {
                read!(RECT, rect, key);
                c.extend([I32Const(1), I32Sub]);
                if n != TOGGLE {
                    c.extend([
                        I32Const(0),
                        Call(l.call(class, &method("java/lang/Math", "max", "(II)I"), false)?),
                        LocalTee(i),
                    ]);
                }
            }
            for (i, at, key) in [(xy, "x", "width"), (xy + 1, "y", "height")] {
                read!(RECT, rect, key);
                if n == TOGGLE {
                    c.extend([I32Const(1), I32Add]);
                } else {
                    read!(RECT, rect, at);
                    c.push(I32Add);
                    read!(DIM, size, key);
                    c.extend([
                        I32Const(1),
                        I32Sub,
                        Call(l.call(class, &method("java/lang/Math", "min", "(II)I"), false)?),
                        LocalGet(i),
                        I32Sub,
                    ]);
                }
            }
            c.push(call!(G, "drawRect", "(IIII)V"));
        }
        "paint" | "getPreferredSize" => {
            let size = m.name == "getPreferredSize";
            let b = if size { 1 } else { 2 };
            if n == SEP {
                c.extend([
                    LocalGet(b),
                    call!(SEPARATOR, "getOrientation", "()I"),
                    I32Const(1),
                    I32Eq,
                    If(E),
                ]);
            }
            for vertical in [true, false] {
                if n == POPUP && vertical {
                    continue;
                }
                if size {
                    let ty = l.allocate(class, DIM)?;
                    let ctor = l
                        .construct(class, &method(DIM, "<init>", "(II)V"), ty, ty)?
                        .context("separator size")?;
                    if locals.is_empty() {
                        locals.push(PAYLOAD);
                    }
                    let (w, h) = if vertical {
                        (2, 0)
                    } else if n == POPUP {
                        (0, 4)
                    } else {
                        (0, 2)
                    };
                    c.extend([
                        l.new_object(ty),
                        LocalTee(2),
                        I32Const(w),
                        I32Const(h),
                        Call(ctor),
                        LocalGet(2),
                        Return,
                    ]);
                } else {
                    for (idx, key) in [(0, "getForeground"), (1, "getBackground")] {
                        let p = idx + i32::from(n == POPUP);
                        c.extend([
                            LocalGet(1),
                            LocalGet(2),
                            call!(AWT, key, GET_COLOR),
                            call!(G, "setColor", SET_COLOR),
                            LocalGet(1),
                        ]);
                        if vertical {
                            c.extend([
                                I32Const(p),
                                I32Const(0),
                                I32Const(p),
                                LocalGet(2),
                                call!(AWT, "getHeight", "()I"),
                            ]);
                        } else {
                            c.extend([
                                I32Const(0),
                                I32Const(p),
                                LocalGet(2),
                                call!(AWT, "getWidth", "()I"),
                                I32Const(p),
                            ]);
                        }
                        c.push(call!(G, "drawLine", "(IIII)V"));
                    }
                    if n == POPUP {
                        for y in [0, 3] {
                            c.extend([
                                LocalGet(1),
                                I32Const(0),
                                I32Const(y),
                                I32Const(0),
                                I32Const(y),
                                call!(G, "drawLine", "(IIII)V"),
                            ]);
                        }
                    }
                }
                if vertical {
                    c.push(End);
                }
            }
        }
        _ => bail!("unknown Metal painting method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
