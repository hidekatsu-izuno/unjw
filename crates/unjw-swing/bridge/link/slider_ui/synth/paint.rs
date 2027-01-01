use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let start = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let [slider, ctx, painter, r, clip, txt, x, len] =
        std::array::from_fn::<_, 8, _>(|i| start + i as u32);
    let mut locals = vec![PAYLOAD; 6];
    locals.extend([I; 2]);
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let ui = l.classes.load(UI)?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! read {
        ($key:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $key, "I")?,
                r,
                &mut c,
            )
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
    base!("slider", u::SLIDER);
    c.push(LocalSet(slider));
    if k == "paint" {
        for op in [
            "recalculateIfInsetsChanged",
            "recalculateIfOrientationChanged",
            "calculateGeometry",
        ] {
            c.extend([LocalGet(0), call!(UI, op, "()V")]);
        }
        c.extend([
            LocalGet(2),
            call!(G, "getClipBounds", "()Ljava/awt/Rectangle;"),
            LocalSet(clip),
        ]);
        get!("paintValue", "Z");
        c.push(If(E));
        c.extend([
            LocalGet(slider),
            call!(S, "getValue", "()I"),
            Call(l.call(
                class,
                &method(INT, "toString", "(I)Ljava/lang/String;"),
                false,
            )?),
            LocalSet(txt),
            LocalGet(slider),
            LocalGet(slider),
            call!(AWT, "getFont", "()Ljava/awt/Font;"),
            call!(
                JC,
                "getFontMetrics",
                "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
            ),
            LocalGet(txt),
            call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
            LocalSet(len),
        ]);
        base!("thumbRect", u::RECT);
        c.push(LocalSet(r));
        read!("x");
        read!("width");
        c.extend([
            LocalGet(len),
            I32Sub,
            I32Const(2),
            I32DivS,
            I32Add,
            LocalSet(x),
            LocalGet(slider),
            call!(S, "getOrientation", "()I"),
            I32Eqz,
            If(E),
        ]);
        base!("contentRect", u::RECT);
        c.push(LocalSet(r));
        read!("width");
        base!("insetCache", u::INSETS);
        c.push(LocalSet(r));
        field(
            l.classes.load(INS)?,
            read_slot(l, class, m, INS, "left", "I")?,
            r,
            &mut c,
        );
        c.extend([
            I32Add,
            LocalGet(len),
            I32Sub,
            LocalTee(len),
            LocalGet(x),
            I32LtS,
            If(E),
            LocalGet(len),
            LocalSet(x),
            End,
            LocalGet(x),
            I32Const(0),
            I32LtS,
            If(E),
            I32Const(0),
            LocalSet(x),
            End,
            End,
        ]);
        let id = l.classes.load(sy::COLOR)?;
        let fg = l
            .field(
                class,
                m,
                &FieldRef {
                    class: sy::COLOR.into(),
                    name: "TEXT_FOREGROUND".into(),
                    descriptor: sy::COLOR_REF.into(),
                },
                true,
                false,
            )?
            .index;
        get!("valueRect", u::RECT);
        c.extend([LocalSet(r), LocalGet(2)]);
        get!("style", sy::STYLE_REF);
        c.extend([
            LocalGet(1),
            Call(l.initialize(id)),
            GlobalGet(fg),
            call!(sy::STYLE, "getColor", sy::GET_COLOR),
            call!(G, "setColor", "(Ljava/awt/Color;)V"),
        ]);
        get!("style", sy::STYLE_REF);
        c.extend([
            LocalGet(1),
            call!(sy::STYLE, "getGraphicsUtils", UTILS),
            LocalGet(1),
            LocalGet(2),
            LocalGet(txt),
            LocalGet(x),
        ]);
        read!("y");
        c.extend([
            I32Const(-1),
            call!(sy::GRAPHICS, "paintText", sy::graphics::TEXT),
            End,
        ]);
        for (key, op, option, part) in [
            ("trackRect", "paintTrack", "getPaintTrack", "SLIDER_TRACK"),
            ("thumbRect", "paintThumb", "", "SLIDER_THUMB"),
            ("tickRect", "paintTicks", "getPaintTicks", ""),
            ("labelRect", "paintLabels", "getPaintLabels", ""),
        ] {
            if !option.is_empty() {
                c.extend([LocalGet(slider), call!(S, option, "()Z"), If(E)]);
            }
            base!(key, u::RECT);
            c.extend([
                LocalSet(r),
                LocalGet(clip),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(1),
                Else,
                LocalGet(clip),
                LocalGet(r),
                call!(RECT, "intersects", "(Ljava/awt/Rectangle;)Z"),
                End,
                If(E),
                LocalGet(0),
            ]);
            if !part.is_empty() {
                c.push(LocalGet(0));
                region(l, class, m, part, &mut c)?;
                c.extend([
                    Call(
                        l.special_call(class, &method(SYN, "subcontext", spec::REGION), false)?
                            .0,
                    ),
                    LocalGet(2),
                    LocalGet(r),
                    call!(SYN, op, spec::PART),
                ]);
            } else {
                c.extend([LocalGet(2), call!(UI, op, u::GRAPHICS)]);
            }
            c.push(End);
            if !option.is_empty() {
                c.push(End);
            }
        }
    } else {
        let update = k == "update";
        let border = k == "paintBorder";
        if update {
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(SYN, "getContext", t::GET_CONTEXT),
            ]);
        } else {
            c.push(LocalGet(1));
        }
        c.extend([
            LocalTee(ctx),
            call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
            LocalGet(ctx),
            call!(sy::STYLE, "getPainter", sy::GET_PAINTER),
            LocalTee(painter),
            RefIsNull,
            I32Eqz,
            If(E),
        ]);
        for suffix in ["Background", "Border"] {
            if update && suffix == "Border" || border && suffix == "Background" {
                continue;
            }
            c.extend([LocalGet(painter), LocalGet(ctx)]);
            if update {
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(slider),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(slider),
                    call!(AWT, "getHeight", "()I"),
                ]);
            } else if border {
                c.extend((2..=6).map(LocalGet));
            } else {
                c.extend([LocalGet(3), LocalSet(r), LocalGet(2)]);
                for axis in ["x", "y", "width", "height"] {
                    read!(axis);
                }
            }
            let part = if update || border {
                ""
            } else if k == "paintThumb" {
                "Thumb"
            } else {
                "Track"
            };
            c.extend([
                LocalGet(slider),
                call!(S, "getOrientation", "()I"),
                call!(
                    sy::PAINTER,
                    &format!("paintSlider{part}{suffix}"),
                    sy::ORIENT
                ),
            ]);
        }
        c.push(End);
        if update {
            c.extend([
                LocalGet(0),
                LocalGet(ctx),
                LocalGet(1),
                call!(SYN, "paint", t::PAINT_CONTEXT),
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
