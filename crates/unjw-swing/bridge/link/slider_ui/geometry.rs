//! Collect live guest measurements before invoking the native slider geometry.
//! Each protected calculation updates just its own cached rectangle.
use super::*;
mod size;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    let start = l.signature(d)?.params.len() as u32 + 1;
    let [slider, data, r, tmp, thumb, v, a, b] =
        std::array::from_fn::<_, 8, _>(|i| start + i as u32);
    locals.extend([PAYLOAD; 5]);
    locals.extend([I; 3]);
    let arr = l.classes.load("[I")?;
    let ui = l.classes.load(UI)?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(ui, read_slot(l, class, m, UI, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(ui),
                $v,
                store(ui, slot(l, class, m, UI, $key, $d)?),
            ])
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
    macro_rules! widget {
        ($k:expr,$d:expr) => {
            c.extend([LocalGet(slider), call!(S, $k, $d)])
        };
    }
    macro_rules! ui {
        ($k:expr,$d:expr) => {
            c.extend([LocalGet(0), call!(UI, $k, $d)])
        };
    }
    macro_rules! ltr {
        () => {
            c.extend([
                LocalGet(slider),
                call!(AWT, "getComponentOrientation", GET_ORIENT),
                call!(ORIENT, "isLeftToRight", "()Z"),
            ])
        };
    }
    macro_rules! push {
        ($i:expr) => {
            c.extend([LocalGet(data), cast(arr), I32Const($i)])
        };
    }
    macro_rules! begin {
        () => {
            c.extend([I32Const(geom::LEN as i32), l.new_array(arr), LocalSet(data)])
        };
    }
    macro_rules! arg {
        ($i:expr,$op:expr) => {{
            push!($i);
            $op;
            c.push(ArraySet(arr));
        }};
    }
    macro_rules! operate {
        ($op:expr) => {
            c.extend([LocalGet(data), cast(arr), I32Const($op)])
        };
    }
    macro_rules! apply {
        () => {
            c.push(Call(l.import(Import::SwingSliderGeometry)))
        };
    }
    get!("slider", u::SLIDER);
    c.push(LocalSet(slider));
    match k {
        "calculateGeometry" => {
            for key in u::COMPUTE {
                ui!(key, "()V");
            }
        }
        "recalculateIfInsetsChanged" => {
            widget!("getInsets", GET_INS);
            c.push(LocalTee(tmp));
            get!("insetCache", u::INSETS);
            c.extend([call!(INS, "equals", "(Ljava/lang/Object;)Z"), I32Eqz, If(E)]);
            put!("insetCache", u::INSETS, LocalGet(tmp));
            ui!("calculateGeometry", "()V");
            c.push(End);
        }
        "recalculateIfOrientationChanged" => {
            ltr!();
            c.push(LocalTee(v));
            get!("leftToRightCache", "Z");
            c.extend([I32Ne, If(E)]);
            put!("leftToRightCache", "Z", LocalGet(v));
            ui!("calculateGeometry", "()V");
            c.push(End);
        }
        "drawInverted" => {
            widget!("getInverted", "()Z");
            widget!("getOrientation", "()I");
            c.push(I32Eqz);
            ltr!();
            c.extend([I32Eqz, I32And, I32Xor]);
        }
        "getTickSpacing" => {
            widget!("getMinorTickSpacing", "()I");
            c.extend([
                LocalTee(v),
                I32Const(0),
                I32GtS,
                If(E),
                LocalGet(v),
                Return,
                End,
            ]);
            widget!("getMajorTickSpacing", "()I");
            c.extend([
                LocalTee(v),
                I32Const(0),
                I32LtS,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(v),
                End,
            ]);
        }
        "calculateThumbSize" => {
            ui!("getThumbSize", SIZE);
            c.push(LocalSet(tmp));
            get!("thumbRect", u::RECT);
            read!(DIM, tmp, "width");
            read!(DIM, tmp, "height");
            c.push(call!(RECT, "setSize", "(II)V"));
        }
        "calculateTrackBuffer" => {
            widget!("getOrientation", "()I");
            c.push(LocalSet(v));
            get!("thumbRect", u::RECT);
            c.extend([LocalSet(thumb), LocalGet(v), If(BlockType::Result(I))]);
            read!(RECT, thumb, "height");
            c.push(Else);
            read!(RECT, thumb, "width");
            c.extend([End, LocalSet(a)]);
            widget!("getPaintLabels", "()Z");
            c.push(If(E));
            widget!("getLabelTable", labels::GET);
            c.extend([RefIsNull, I32Eqz, If(E)]);
            for getter in ["getHighestValueLabel", "getLowestValueLabel"] {
                ui!(getter, u::GET_LABEL);
                c.extend([
                    LocalTee(tmp),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(v),
                    If(BlockType::Result(I)),
                    LocalGet(tmp),
                    call!(AWT, "getHeight", "()I"),
                    Else,
                    LocalGet(tmp),
                    call!(AWT, "getWidth", "()I"),
                    End,
                    LocalTee(b),
                    LocalGet(a),
                    I32GtS,
                    If(E),
                    LocalGet(b),
                    LocalSet(a),
                    End,
                    End,
                ]);
            }
            c.extend([End, End, LocalGet(a), I32Const(2), I32DivS, LocalSet(a)]);
            put!("trackBuffer", "I", LocalGet(a));
        }
        "calculateFocusRect"
        | "calculateContentRect"
        | "calculateTrackRect"
        | "calculateTickRect"
        | "calculateLabelRect" => {
            let (op, source, target) = match k {
                "calculateFocusRect" => (geom::FOCUS, "", "focusRect"),
                "calculateContentRect" => (geom::CONTENT, "focusRect", "contentRect"),
                "calculateTrackRect" => (geom::TRACK, "contentRect", "trackRect"),
                "calculateTickRect" => (geom::TICKS, "trackRect", "tickRect"),
                _ => (geom::LABELS, "tickRect", "labelRect"),
            };
            begin!();
            if op == geom::FOCUS {
                arg!(2, widget!("getWidth", "()I"));
                arg!(3, widget!("getHeight", "()I"));
            } else {
                get!(source, u::RECT);
                c.push(LocalSet(r));
                for (i, field) in ["x", "y", "width", "height"].into_iter().enumerate() {
                    arg!(i as i32, read!(RECT, r, field));
                }
            }
            if matches!(op, geom::FOCUS | geom::CONTENT) {
                get!(
                    if op == geom::FOCUS {
                        "insetCache"
                    } else {
                        "focusInsets"
                    },
                    u::INSETS
                );
                c.push(LocalSet(tmp));
                for (i, key) in ["left", "top", "right", "bottom"].into_iter().enumerate() {
                    arg!(i as i32 + 4, read!(INS, tmp, key));
                }
            }
            if op == geom::TRACK {
                get!("thumbRect", u::RECT);
                c.push(LocalSet(thumb));
                arg!(4, read!(RECT, thumb, "width"));
                arg!(5, read!(RECT, thumb, "height"));
            }
            if matches!(op, geom::TRACK | geom::TICKS) {
                widget!("getPaintTicks", "()Z");
                c.push(If(E));
                arg!(8, ui!("getTickLength", "()I"));
                c.push(End);
            }
            if matches!(op, geom::TRACK | geom::LABELS) {
                widget!("getPaintLabels", "()Z");
                c.push(If(E));
                if op == geom::LABELS {
                    arg!(4, c.push(I32Const(1)));
                }
                push!(9);
                widget!("getOrientation", "()I");
                c.push(If(BlockType::Result(I)));
                ui!("getWidthOfWidestLabel", "()I");
                c.push(Else);
                ui!("getHeightOfTallestLabel", "()I");
                c.extend([End, ArraySet(arr), End]);
            }
            operate!(op);
            widget!("getOrientation", "()I");
            ltr!();
            get!("trackBuffer", "I");
            apply!();
            c.push(W::Drop);
            get!(target, u::RECT);
            for i in 0..4 {
                push!(i);
                c.push(ArrayGet(arr));
            }
            c.push(call!(RECT, "setBounds", "(IIII)V"));
        }
        "calculateThumbLocation" => {
            widget!("getSnapToTicks", "()Z");
            c.push(If(E));
            begin!();
            arg!(0, widget!("getMinimum", "()I"));
            operate!(geom::SNAP);
            widget!("getValue", "()I");
            get!("lastValue", "I");
            ui!("getTickSpacing", "()I");
            apply!();
            c.push(LocalTee(a));
            widget!("getValue", "()I");
            c.extend([
                I32Ne,
                If(E),
                LocalGet(slider),
                LocalGet(a),
                call!(S, "setValue", "(I)V"),
                End,
                End,
            ]);
            get!("thumbRect", u::RECT);
            c.push(LocalSet(thumb));
            get!("trackRect", u::RECT);
            c.extend([LocalSet(r), LocalGet(thumb)]);
            widget!("getOrientation", "()I");
            c.push(If(E));
            read!(RECT, r, "x");
            c.push(LocalSet(a));
            c.push(LocalGet(0));
            widget!("getValue", "()I");
            c.push(call!(UI, "yPositionForValue", "(I)I"));
            read!(RECT, thumb, "height");
            c.extend([I32Const(2), I32DivS, I32Sub, LocalSet(b), Else, LocalGet(0)]);
            widget!("getValue", "()I");
            c.push(call!(UI, "xPositionForValue", "(I)I"));
            read!(RECT, thumb, "width");
            c.extend([I32Const(2), I32DivS, I32Sub, LocalSet(a)]);
            read!(RECT, r, "y");
            c.extend([
                LocalSet(b),
                End,
                LocalGet(a),
                LocalGet(b),
                call!(RECT, "setLocation", "(II)V"),
            ]);
        }
        "setThumbLocation" => {
            get!("thumbRect", u::RECT);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(RECT, "setLocation", "(II)V"),
                LocalGet(slider),
                call!(AWT, "repaint", "()V"),
            ]);
        }
        "scrollDueToClickInTrack" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(
                UI,
                if m.class == u::METAL {
                    "scrollByUnit"
                } else {
                    "scrollByBlock"
                },
                "(I)V"
            ),
        ]),
        "scrollByBlock" | "scrollByUnit" => {
            begin!();
            arg!(0, widget!("getMinimum", "()I"));
            arg!(1, widget!("getMaximum", "()I"));
            arg!(3, ui!("getTickSpacing", "()I"));
            arg!(4, widget!("getSnapToTicks", "()Z"));
            c.push(LocalGet(slider));
            operate!(geom::STEP);
            widget!("getValue", "()I");
            c.extend([I32Const(i32::from(k == "scrollByBlock")), LocalGet(1)]);
            apply!();
            c.push(call!(S, "setValue", "(I)V"));
        }
        "yPositionForValue" if d == "(I)I" => {
            get!("trackRect", u::RECT);
            c.extend([LocalSet(r), LocalGet(0), LocalGet(1)]);
            read!(RECT, r, "y");
            read!(RECT, r, "height");
            c.push(call!(UI, k, "(III)I"));
        }
        "xPositionForValue" | "yPositionForValue" | "valueForXPosition" | "valueForYPosition" => {
            let op = match k {
                "xPositionForValue" => geom::X,
                "yPositionForValue" => geom::Y,
                "valueForXPosition" => geom::FROM_X,
                _ => geom::FROM_Y,
            };
            begin!();
            arg!(0, widget!("getMinimum", "()I"));
            arg!(1, widget!("getMaximum", "()I"));
            arg!(2, ui!("drawInverted", "()Z"));
            operate!(op);
            c.push(LocalGet(1));
            if op == geom::Y {
                c.extend([LocalGet(2), LocalGet(3)]);
            } else {
                get!("trackRect", u::RECT);
                c.push(LocalSet(r));
                let vertical = op == geom::FROM_Y;
                read!(RECT, r, if vertical { "y" } else { "x" });
                read!(RECT, r, if vertical { "height" } else { "width" });
            }
            apply!();
        }
        _ => return size::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
