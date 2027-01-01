use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
    s: u32,
) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let [data, r, thumb, ins, tmp, ctx, v, a, b, pad, aux] =
        std::array::from_fn::<_, 11, _>(|i| s + 1 + i as u32);
    let mut locals = vec![PAYLOAD; 7];
    locals.extend([I; 5]);
    let ui = l.classes.load(UI)?;
    let arr = l.classes.load("[I")?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, SYN, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! base {
        ($key:expr,$d:expr) => {
            field(ui, read_slot(l, class, m, UI, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! read {
        ($o:expr,$i:expr,$key:expr) => {
            field(
                l.classes.load($o)?,
                read_slot(l, class, m, $o, $key, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! direct {
        ($o:expr,$key:expr,$ty:expr) => {
            Call(l.special_call(class, &method($o, $key, $ty), false)?.0)
        };
    }
    macro_rules! widget {
        ($key:expr,$ty:expr) => {
            c.extend([LocalGet(s), call!(S, $key, $ty)])
        };
    }
    macro_rules! begin {
        ($size:expr) => {
            c.extend([I32Const($size as i32), l.new_array(arr), LocalSet(data)])
        };
    }
    macro_rules! arg {
        ($i:expr,$op:expr) => {{
            c.extend([LocalGet(data), cast(arr), I32Const($i)]);
            $op;
            c.push(ArraySet(arr));
        }};
    }
    macro_rules! dim {
        () => {{
            let id = l.allocate(class, DIM)?;
            let ctor = l
                .construct(class, &method(DIM, "<init>", "(II)V"), id, id)?
                .context("Synth slider size")?;
            c.extend([
                l.new_object(id),
                LocalTee(tmp),
                LocalGet(a),
                LocalGet(b),
                Call(ctor),
                LocalGet(tmp),
            ]);
        }};
    }
    macro_rules! context {
        () => {
            c.extend([
                LocalGet(0),
                LocalGet(s),
                call!(SYN, "getContext", t::GET_CONTEXT),
                LocalSet(ctx),
            ])
        };
    }
    widget!("getOrientation", "()I");
    c.push(LocalSet(v));
    match k {
        "calculateGeometry" => {
            for op in ["calculateThumbSize", "layout", "calculateThumbLocation"] {
                c.extend([
                    LocalGet(0),
                    call!(if op == "layout" { SYN } else { UI }, op, "()V"),
                ]);
            }
        }
        "getThumbSize" => {
            get!("thumbHeight", "I");
            get!("thumbWidth", "I");
            c.extend([LocalGet(v), Select, LocalSet(a)]);
            get!("thumbWidth", "I");
            get!("thumbHeight", "I");
            c.extend([LocalGet(v), Select, LocalSet(b)]);
            dim!();
        }
        "calculateThumbLocation" => {
            c.extend([LocalGet(0), direct!(UI, k, d)]);
            base!("thumbRect", u::RECT);
            c.extend([LocalTee(thumb), LocalGet(v), If(BlockType::Result(I))]);
            get!("trackBorder", "I");
            c.extend([
                Else,
                I32Const(0),
                End,
                LocalGet(v),
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
            ]);
            get!("trackBorder", "I");
            c.extend([End, call!(RECT, "translate", "(II)V")]);
        }
        "setThumbLocation" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                direct!(UI, k, d),
                LocalGet(0),
                cast(class),
                I32Const(0),
                store(class, slot(l, class, m, SYN, "thumbActive", "Z")?),
            ]);
        }
        "recalculateIfInsetsChanged" => {
            context!();
            get!("style", sy::STYLE_REF);
            c.extend([
                LocalGet(ctx),
                RefNull(NULL_REF),
                call!(sy::STYLE, "getInsets", INSETS),
                LocalSet(ins),
                LocalGet(s),
                call!(JC, "getInsets", GET_INS),
                LocalSet(tmp),
            ]);
            let ty = l.classes.load(INS)?;
            for key in ["left", "top", "right", "bottom"] {
                c.extend([LocalGet(ins), cast(ty)]);
                read!(INS, ins, key);
                read!(INS, tmp, key);
                c.extend([I32Add, store(ty, slot(l, class, m, INS, key, "I")?)]);
            }
            c.push(LocalGet(ins));
            base!("insetCache", u::INSETS);
            c.extend([
                call!(INS, "equals", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                If(E),
                LocalGet(0),
                cast(ui),
                LocalGet(ins),
                store(ui, slot(l, class, m, UI, "insetCache", u::INSETS)?),
                LocalGet(0),
                call!(UI, "calculateGeometry", "()V"),
                End,
            ]);
        }
        "getPreferredSize" | "getMinimumSize" => {
            c.extend([LocalGet(0), call!(UI, "recalculateIfInsetsChanged", "()V")]);
            base!("contentRect", u::RECT);
            c.push(LocalSet(r));
            base!("thumbRect", u::RECT);
            c.push(LocalSet(thumb));
            if k == "getPreferredSize" {
                c.extend([LocalGet(s), call!(JC, "getInsets", GET_INS)]);
            } else {
                base!("insetCache", u::INSETS);
            }
            c.extend([LocalSet(ins), LocalGet(v), If(E)]);
            for (vert, size, other, key, minor, x, y) in [
                (true, b, a, "height", "width", "top", "bottom"),
                (false, a, b, "width", "height", "left", "right"),
            ] {
                if !vert {
                    c.push(Else);
                }
                if k == "getMinimumSize" {
                    read!(RECT, thumb, key);
                } else {
                    c.push(I32Const(200));
                }
                read!(INS, ins, x);
                read!(INS, ins, y);
                c.extend([I32Add, I32Add, LocalSet(size)]);
                read!(RECT, r, minor);
                c.push(LocalSet(other));
            }
            c.push(End);
            dim!();
        }
        "xPositionForValue" | "yPositionForValue" | "valueForXPosition" | "valueForYPosition" => {
            let op = match k {
                "xPositionForValue" => native::X,
                "yPositionForValue" => native::Y,
                "valueForXPosition" => native::FROM_X,
                _ => native::FROM_Y,
            };
            let vertical = matches!(op, native::Y | native::FROM_Y);
            begin!(geom::LEN);
            arg!(0, widget!("getMinimum", "()I"));
            arg!(1, widget!("getMaximum", "()I"));
            arg!(2, c.extend([LocalGet(0), call!(UI, "drawInverted", "()Z")]));
            base!("thumbRect", u::RECT);
            c.push(LocalSet(thumb));
            let side = if vertical { "height" } else { "width" };
            read!(RECT, thumb, side);
            c.extend([I32Const(2), I32DivS]);
            get!("trackBorder", "I");
            c.extend([I32Add, LocalSet(pad)]);
            if op == native::Y {
                c.extend([LocalGet(2), LocalSet(a), LocalGet(3), LocalSet(b)]);
            } else {
                base!("trackRect", u::RECT);
                c.push(LocalSet(r));
                read!(RECT, r, if vertical { "y" } else { "x" });
                c.push(LocalSet(a));
                read!(RECT, r, side);
                c.push(LocalSet(b));
            }
            c.extend([
                LocalGet(data),
                cast(arr),
                I32Const(op),
                LocalGet(1),
                LocalGet(a),
                LocalGet(pad),
                I32Add,
                LocalGet(b),
                LocalGet(pad),
                I32Const(2),
                I32Mul,
                I32Sub,
                Call(l.import(Import::SwingSliderGeometry)),
            ]);
        }
        "getBaseline" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                direct!(laf::UI, k, d),
                W::Drop,
                LocalGet(s),
                call!(S, "getPaintLabels", "()Z"),
                If(E),
                LocalGet(0),
                call!(UI, "labelsHaveSameBaselines", "()Z"),
                If(E),
                LocalGet(s),
                call!(S, "getInverted", "()Z"),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                call!(UI, "getLowestValue", u::VALUE),
                Else,
                LocalGet(0),
                call!(UI, "getHighestValue", u::VALUE),
                End,
                LocalTee(tmp),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(s),
                call!(S, "getLabelTable", labels::GET),
                LocalGet(tmp),
                call!(labels::DICT, "get", GET),
                LocalTee(ctx),
                call!(AWT, "getPreferredSize", SIZE),
                LocalSet(thumb),
                LocalGet(ctx),
            ]);
            read!(DIM, thumb, "width");
            read!(DIM, thumb, "height");
            c.extend([
                call!(JC, "getBaseline", "(II)I"),
                LocalSet(aux),
                LocalGet(v),
                If(E),
            ]);
            base!("trackRect", u::RECT);
            c.extend([
                LocalSet(r),
                LocalGet(0),
                LocalGet(tmp),
                call!(INT, "intValue", "()I"),
            ]);
            read!(RECT, r, "y");
            read!(RECT, r, "height");
            c.extend([
                LocalGet(3),
                I32Add,
                LocalGet(s),
                call!(AWT, "getHeight", "()I"),
                I32Sub,
                call!(UI, "yPositionForValue", "(III)I"),
            ]);
            read!(DIM, thumb, "height");
            c.extend([I32Const(2), I32DivS, I32Sub, LocalSet(a), Else]);
            base!("labelRect", u::RECT);
            c.push(LocalSet(r));
            read!(RECT, r, "y");
            c.extend([
                LocalGet(3),
                I32Const(2),
                I32DivS,
                I32Add,
                LocalGet(s),
                call!(AWT, "getHeight", "()I"),
                I32Const(2),
                I32DivS,
                I32Sub,
                LocalSet(a),
                End,
                LocalGet(a),
                LocalGet(aux),
                I32Add,
                Return,
                End,
                End,
                End,
                I32Const(-1),
            ]);
        }
        "layout" => {
            begin!(native::LEN);
            context!();
            base!("insetCache", u::INSETS);
            c.push(LocalSet(ins));
            get!("style", sy::STYLE_REF);
            c.push(LocalGet(0));
            region(l, class, m, "SLIDER_TRACK", &mut c)?;
            c.extend([
                direct!(SYN, "subcontext", spec::REGION),
                RefNull(NULL_REF),
                call!(sy::STYLE, "getInsets", INSETS),
                LocalSet(tmp),
            ]);
            arg!(0, widget!("getWidth", "()I"));
            arg!(1, widget!("getHeight", "()I"));
            for (i, key) in ["left", "top", "right", "bottom"].into_iter().enumerate() {
                arg!(i as i32 + 2, read!(INS, ins, key));
                arg!(i as i32 + 6, read!(INS, tmp, key));
            }
            get!("paintValue", "Z");
            c.push(If(E));
            get!("style", sy::STYLE_REF);
            c.extend([
                LocalGet(ctx),
                call!(sy::STYLE, "getGraphicsUtils", UTILS),
                LocalGet(ctx),
                call!(
                    sy::GRAPHICS,
                    "getMaximumCharHeight",
                    "(Ljavax/swing/plaf/synth/SynthContext;)I"
                ),
                LocalSet(a),
            ]);
            arg!(10, c.push(LocalGet(a)));
            c.push(End);
            c.extend([
                LocalGet(v),
                If(E),
                LocalGet(s),
                LocalGet(s),
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                call!(
                    JC,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                LocalSet(tmp),
            ]);
            for (op, j) in [("getMinimum", a), ("getMaximum", b)] {
                c.extend([
                    LocalGet(tmp),
                    LocalGet(s),
                    call!(S, op, "()I"),
                    stat!(INT, "toString", "(I)Ljava/lang/String;"),
                    call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
                    LocalSet(j),
                ]);
            }
            arg!(
                11,
                c.extend([
                    LocalGet(a),
                    LocalGet(b),
                    LocalGet(a),
                    LocalGet(b),
                    I32GtS,
                    Select
                ])
            );
            c.push(End);
            arg!(12, get!("trackHeight", "I"));
            widget!("getPaintTicks", "()Z");
            c.push(If(E));
            arg!(
                13,
                c.extend([LocalGet(0), call!(UI, "getTickLength", "()I")])
            );
            c.push(End);
            widget!("getPaintLabels", "()Z");
            c.extend([If(E), LocalGet(v), If(E)]);
            arg!(
                14,
                c.extend([LocalGet(0), call!(UI, "getWidthOfWidestLabel", "()I")])
            );
            c.push(Else);
            arg!(
                14,
                c.extend([LocalGet(0), call!(UI, "getHeightOfTallestLabel", "()I")])
            );
            base!("thumbRect", u::RECT);
            c.push(LocalSet(thumb));
            read!(RECT, thumb, "width");
            c.extend([I32Const(2), I32DivS]);
            get!("trackBorder", "I");
            c.extend([I32Add, LocalSet(aux)]);
            for op in ["getWidthOfLowValueLabel", "getWidthOfHighValueLabel"] {
                c.extend([
                    LocalGet(0),
                    call!(UI, op, "()I"),
                    I32Const(2),
                    I32DivS,
                    LocalGet(aux),
                    I32Sub,
                    LocalTee(a),
                    LocalGet(pad),
                    I32GtS,
                    If(E),
                    LocalGet(a),
                    LocalSet(pad),
                    End,
                ]);
            }
            arg!(15, c.push(LocalGet(pad)));
            c.extend([
                End,
                End,
                LocalGet(data),
                cast(arr),
                I32Const(native::LAYOUT),
                LocalGet(v),
                LocalGet(s),
                call!(AWT, "getComponentOrientation", GET_ORIENT),
                call!(ORIENT, "isLeftToRight", "()Z"),
                I32Const(0),
                Call(l.import(Import::SwingSliderGeometry)),
                W::Drop,
            ]);
            for (i, key) in [
                "contentRect",
                "valueRect",
                "trackRect",
                "tickRect",
                "labelRect",
            ]
            .into_iter()
            .enumerate()
            {
                if key == "valueRect" {
                    get!(key, u::RECT);
                } else {
                    base!(key, u::RECT);
                }
                for j in 0..4 {
                    c.extend([
                        LocalGet(data),
                        cast(arr),
                        I32Const(i as i32 * 4 + j),
                        ArrayGet(arr),
                    ]);
                }
                c.push(call!(RECT, "setBounds", "(IIII)V"));
            }
        }
        _ => bail!("unsupported Synth slider layout {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
