//! Swing label tables accept any Dictionary implementation. Resolve the extrema
//! by key, independently of enumeration order or whether a label is clipped.
use super::*;
const ENUM: &str = "java/util/Enumeration";
const FM: &str = "java/awt/FontMetrics";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let ui = l.classes.load(UI)?;
    let start = l.signature(d)?.params.len() as u32 + 1;
    let [
        slider,
        dict,
        enumeration,
        entry,
        label,
        dim,
        best,
        i,
        value,
        baseline,
        offset,
    ] = std::array::from_fn::<_, 11, _>(|i| start + i as u32);
    let mut locals = vec![PAYLOAD; 7];
    locals.extend([I; 4]);
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == ENUM)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(ui, read_slot(l, class, m, UI, $key, $d)?, 0, &mut c)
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
    macro_rules! translate {
        ($v:expr,$x:expr,$neg:expr) => {{
            c.push(LocalGet(1));
            if !$x {
                c.push(I32Const(0));
            }
            if $neg {
                c.extend([I32Const(0), LocalGet($v), I32Sub]);
            } else {
                c.push(LocalGet($v));
            }
            if $x {
                c.push(I32Const(0));
            }
            c.push(call!(G, "translate", "(II)V"));
        }};
    }
    get!("slider", u::SLIDER);
    c.push(LocalSet(slider));
    let side = if k.starts_with("getHeight") {
        "height"
    } else {
        "width"
    };
    let extreme = if k.contains("High") {
        "getHighestValue"
    } else {
        "getLowestValue"
    };
    match k {
        "getBaselineResizeBehavior" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(laf::UI, k, d), false)?.0),
            ]);
        }
        "getBaseline" => {
            let (metrics, insets, focus, top, height, thumb, buffer) =
                (dict, enumeration, entry, i, value, baseline, offset);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(l.special_call(class, &method(laf::UI, k, d), false)?.0),
                W::Drop,
                LocalGet(slider),
                call!(S, "getPaintLabels", "()Z"),
                If(E),
                LocalGet(0),
                call!(UI, "labelsHaveSameBaselines", "()Z"),
                If(E),
                LocalGet(slider),
                LocalGet(slider),
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                call!(
                    JC,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                LocalSet(metrics),
                LocalGet(slider),
                call!(JC, "getInsets", GET_INS),
                LocalSet(insets),
                LocalGet(0),
                call!(UI, "getThumbSize", SIZE),
                LocalSet(dim),
            ]);
            get!("focusInsets", u::INSETS);
            c.push(LocalSet(focus));
            read!(INS, insets, "top");
            read!(INS, focus, "top");
            c.extend([I32Add, LocalSet(top), LocalGet(3), LocalGet(top), I32Sub]);
            read!(INS, insets, "bottom");
            c.push(I32Sub);
            read!(INS, focus, "bottom");
            c.extend([I32Sub, LocalSet(height)]);
            read!(DIM, dim, "height");
            c.extend([
                LocalSet(thumb),
                LocalGet(slider),
                call!(S, "getOrientation", "()I"),
                If(E),
                LocalGet(slider),
                call!(S, "getInverted", "()Z"),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                call!(UI, "getLowestValue", u::VALUE),
                Else,
                LocalGet(0),
                call!(UI, "getHighestValue", u::VALUE),
                End,
                LocalTee(best),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(metrics),
                call!(FM, "getHeight", "()I"),
                I32Const(2),
                I32DivS,
                LocalSet(buffer),
                LocalGet(thumb),
                I32Const(2),
                I32DivS,
                LocalSet(thumb),
                LocalGet(thumb),
                LocalGet(buffer),
                I32GtS,
                If(E),
                LocalGet(thumb),
                LocalSet(buffer),
                End,
                LocalGet(0),
                LocalGet(best),
                call!(INT, "intValue", "()I"),
                LocalGet(top),
                LocalGet(buffer),
                I32Add,
                LocalGet(height),
                LocalGet(buffer),
                I32Const(2),
                I32Mul,
                I32Sub,
                call!(UI, "yPositionForValue", "(III)I"),
                LocalGet(metrics),
                call!(FM, "getHeight", "()I"),
                I32Const(2),
                I32DivS,
                I32Sub,
                LocalSet(top),
                Else,
                LocalGet(slider),
                call!(S, "getPaintTicks", "()Z"),
                If(E),
                LocalGet(thumb),
                LocalGet(0),
                call!(UI, "getTickLength", "()I"),
                I32Add,
                LocalSet(thumb),
                End,
                LocalGet(top),
                LocalGet(height),
                LocalGet(thumb),
                I32Sub,
                LocalGet(0),
                call!(UI, "getHeightOfTallestLabel", "()I"),
                I32Sub,
                I32Const(1),
                I32Sub,
                I32Const(2),
                I32DivS,
                I32Add,
                LocalGet(thumb),
                I32Add,
                LocalSet(top),
                End,
                LocalGet(top),
                LocalGet(metrics),
                call!(FM, "getAscent", "()I"),
                I32Add,
                Return,
                End,
                End,
                I32Const(0),
            ]);
        }
        "paintHorizontalLabel" | "paintVerticalLabel" => {
            let horiz = k == "paintHorizontalLabel";
            c.extend([
                LocalGet(3),
                call!(AWT, "getPreferredSize", SIZE),
                LocalSet(dim),
                LocalGet(0),
                LocalGet(2),
                call!(
                    UI,
                    if horiz {
                        "xPositionForValue"
                    } else {
                        "yPositionForValue"
                    },
                    "(I)I"
                ),
            ]);
            read!(DIM, dim, if horiz { "width" } else { "height" });
            c.extend([I32Const(2), I32DivS, I32Sub, LocalSet(offset)]);
            translate!(offset, horiz, false);
            c.extend([LocalGet(3), LocalGet(1), call!(AWT, "paint", u::GRAPHICS)]);
            translate!(offset, horiz, true);
        }
        "getLowestValueLabel" | "getHighestValueLabel" => {
            c.extend([
                LocalGet(0),
                call!(UI, extreme, u::VALUE),
                LocalTee(best),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(slider),
                call!(S, "getLabelTable", labels::GET),
                LocalGet(best),
                call!(labels::DICT, "get", GET),
                End,
            ]);
        }
        _ if k.contains("ValueLabel") => {
            c.extend([
                LocalGet(0),
                call!(UI, &format!("{extreme}Label"), u::GET_LABEL),
                LocalTee(label),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(label),
                call!(AWT, "getPreferredSize", SIZE),
                LocalSet(dim),
            ]);
            read!(DIM, dim, side);
            c.push(End);
        }
        _ => {
            let key = matches!(k, "getHighestValue" | "getLowestValue");
            let same = k == "labelsHaveSameBaselines";
            let paint = k == "paintLabels";
            if paint {
                get!("labelRect", u::RECT);
                c.push(LocalSet(best));
            }
            c.extend([
                LocalGet(slider),
                call!(S, "getLabelTable", labels::GET),
                LocalTee(dict),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(dict),
                call!(labels::DICT, "keys", "()Ljava/util/Enumeration;"),
                LocalSet(enumeration),
                I32Const(-1),
                LocalSet(baseline),
                Block(E),
                Loop(E),
                LocalGet(enumeration),
                call!(ENUM, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(enumeration),
                call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
                LocalSet(entry),
            ]);
            if key || paint {
                c.extend([
                    LocalGet(entry),
                    call!(INT, "intValue", "()I"),
                    LocalSet(value),
                ]);
            }
            if key {
                c.extend([
                    LocalGet(best),
                    RefIsNull,
                    LocalGet(value),
                    LocalGet(i),
                    if k == "getHighestValue" {
                        I32GtS
                    } else {
                        I32LtS
                    },
                    I32Or,
                    If(E),
                    LocalGet(entry),
                    LocalSet(best),
                    LocalGet(value),
                    LocalSet(i),
                    End,
                ]);
            } else {
                if paint {
                    c.extend([
                        LocalGet(value),
                        LocalGet(slider),
                        call!(S, "getMinimum", "()I"),
                        I32LtS,
                        BrIf(0),
                        LocalGet(value),
                        LocalGet(slider),
                        call!(S, "getMaximum", "()I"),
                        I32GtS,
                        BrIf(0),
                    ]);
                }
                c.extend([
                    LocalGet(dict),
                    LocalGet(entry),
                    call!(labels::DICT, "get", GET),
                    LocalSet(label),
                ]);
                if paint {
                    c.extend([
                        LocalGet(label),
                        LocalGet(slider),
                        call!(AWT, "isEnabled", "()Z"),
                        call!(JC, "setEnabled", "(Z)V"),
                        LocalGet(slider),
                        call!(S, "getOrientation", "()I"),
                        If(E),
                    ]);
                    read!(RECT, best, "x");
                    c.extend([
                        LocalSet(offset),
                        LocalGet(slider),
                        call!(AWT, "getComponentOrientation", GET_ORIENT),
                        call!(ORIENT, "isLeftToRight", "()Z"),
                        I32Eqz,
                        If(E),
                        LocalGet(label),
                        call!(AWT, "getPreferredSize", SIZE),
                        LocalSet(dim),
                        LocalGet(offset),
                    ]);
                    read!(RECT, best, "width");
                    c.push(I32Add);
                    read!(DIM, dim, "width");
                    c.extend([I32Sub, LocalSet(offset), End]);
                    for vertical in [true, false] {
                        if !vertical {
                            c.push(Else);
                            read!(RECT, best, "y");
                            c.push(LocalSet(offset));
                        }
                        translate!(offset, vertical, false);
                        c.extend([
                            LocalGet(0),
                            LocalGet(1),
                            LocalGet(value),
                            LocalGet(label),
                            call!(
                                UI,
                                if vertical {
                                    "paintVerticalLabel"
                                } else {
                                    "paintHorizontalLabel"
                                },
                                u::LABEL
                            ),
                        ]);
                        translate!(offset, vertical, true);
                    }
                    c.push(End);
                } else {
                    c.extend([
                        LocalGet(label),
                        call!(AWT, "getPreferredSize", SIZE),
                        LocalSet(dim),
                    ]);
                    if same {
                        c.push(LocalGet(label));
                        read!(DIM, dim, "width");
                        read!(DIM, dim, "height");
                        c.extend([
                            call!(JC, "getBaseline", "(II)I"),
                            LocalTee(value),
                            I32Const(0),
                            I32LtS,
                            LocalGet(baseline),
                            I32Const(-1),
                            I32Ne,
                            LocalGet(baseline),
                            LocalGet(value),
                            I32Ne,
                            I32And,
                            I32Or,
                            If(E),
                            I32Const(0),
                            Return,
                            End,
                            LocalGet(value),
                            LocalSet(baseline),
                        ]);
                    } else {
                        read!(DIM, dim, side);
                        c.extend([
                            LocalTee(value),
                            LocalGet(i),
                            I32GtS,
                            If(E),
                            LocalGet(value),
                            LocalSet(i),
                            End,
                        ]);
                    }
                }
            }
            c.extend([Br(0), End, End]);
            if same {
                c.extend([I32Const(1), LocalSet(i)]);
            }
            c.push(End);
            if !paint {
                c.push(LocalGet(if key { best } else { i }));
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
