use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let start = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let [bar, text, pt, copy, style, fm, x, y, w, h] =
        std::array::from_fn::<_, 10, _>(|i| start + i as u32);
    let mut locals = vec![PAYLOAD; 6];
    locals.extend([I; 4]);
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! read {
        ($i:expr,$k:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $k, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! metric {
        ($k:expr) => {
            c.extend([LocalGet(fm), call!(FM, $k, "()I")])
        };
    }
    macro_rules! rotate {
        () => {
            c.extend([
                Call(l.call(
                    class,
                    &method(
                        "java/awt/geom/AffineTransform",
                        "getRotateInstance",
                        "(D)Ljava/awt/geom/AffineTransform;",
                    ),
                    false,
                )?),
                call!(
                    "java/awt/Font",
                    "deriveFont",
                    "(Ljava/awt/geom/AffineTransform;)Ljava/awt/Font;"
                ),
            ])
        };
    }
    let ui = l.classes.load(UI)?;
    field(
        ui,
        read_slot(l, class, m, UI, "progressBar", p::BAR_REF)?,
        0,
        &mut c,
    );
    c.push(LocalSet(bar));
    if m.class == p::SYNTH {
        let color = l.classes.load(sy::COLOR)?;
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
        c.extend([
            LocalGet(bar),
            call!(BAR, "isStringPainted", "()Z"),
            If(E),
            LocalGet(1),
            call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
            LocalTee(style),
            LocalGet(1),
            call!(sy::STYLE, "getFont", sy::GET_FONT),
            LocalSet(pt),
            LocalGet(bar),
            LocalGet(pt),
            call!(
                JC,
                "getFontMetrics",
                "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
            ),
            LocalSet(fm),
            LocalGet(bar),
            call!(BAR, "getOrientation", "()I"),
        ]);
        field(
            class,
            read_slot(l, class, m, p::SYNTH, "rotateText", "Z")?,
            0,
            &mut c,
        );
        c.extend([
            I32And,
            If(BlockType::Result(I)),
            LocalGet(bar),
            call!(AWT, "getComponentOrientation", GET_ORIENT),
            call!(ORIENT, "isLeftToRight", "()Z"),
            LocalSet(w),
            LocalGet(pt),
            F64Const((-std::f64::consts::FRAC_PI_2).into()),
            F64Const(std::f64::consts::FRAC_PI_2.into()),
            LocalGet(w),
            Select,
        ]);
        rotate!();
        c.extend([LocalSet(pt), LocalGet(bar), call!(AWT, "getWidth", "()I")]);
        metric!("getAscent");
        metric!("getDescent");
        c.extend([
            I32Sub,
            I32Const(1),
            I32Const(-1),
            LocalGet(w),
            Select,
            I32Mul,
            I32Add,
            I32Const(2),
            I32DivS,
            LocalSet(x),
            LocalGet(bar),
            call!(AWT, "getHeight", "()I"),
            LocalGet(fm),
            LocalGet(3),
            call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
            I32Const(1),
            I32Const(-1),
            LocalGet(w),
            Select,
            I32Mul,
            I32Add,
            I32Const(2),
            I32DivS,
            LocalSet(y),
            LocalGet(x),
            Else,
            LocalGet(bar),
            call!(AWT, "getWidth", "()I"),
            I32Const(2),
            I32DivS,
            LocalGet(fm),
            LocalGet(3),
            call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
            I32Const(2),
            I32DivS,
            I32Sub,
            LocalSet(x),
            LocalGet(bar),
            call!(AWT, "getHeight", "()I"),
        ]);
        metric!("getAscent");
        metric!("getDescent");
        c.extend([
            I32Add,
            I32Sub,
            I32Const(2),
            I32DivS,
            LocalTee(y),
            End,
            I32Const(0),
            I32GeS,
            If(E),
            LocalGet(2),
            LocalGet(pt),
            call!(G, "setFont", "(Ljava/awt/Font;)V"),
            LocalGet(2),
            LocalGet(style),
            LocalGet(1),
            Call(l.initialize(color)),
            GlobalGet(fg),
            call!(sy::STYLE, "getColor", sy::GET_COLOR),
            call!(G, "setColor", COLOR),
            LocalGet(style),
            LocalGet(1),
            call!(
                sy::STYLE,
                "getGraphicsUtils",
                "(Ljavax/swing/plaf/synth/SynthContext;)Ljavax/swing/plaf/synth/SynthGraphicsUtils;"
            ),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(x),
            LocalGet(y),
            I32Const(-1),
            call!(sy::GRAPHICS, "paintText", sy::graphics::TEXT),
            End,
            End,
        ]);
    } else {
        c.extend([
            LocalGet(bar),
            call!(BAR, "getString", GET_TEXT),
            LocalSet(text),
            LocalGet(1),
            LocalGet(bar),
            call!(AWT, "getFont", "()Ljava/awt/Font;"),
            LocalSet(pt),
            LocalGet(bar),
            call!(BAR, "getOrientation", "()I"),
            If(E),
            LocalGet(pt),
            F64Const(std::f64::consts::FRAC_PI_2.into()),
        ]);
        rotate!();
        c.extend([
            LocalSet(pt),
            End,
            LocalGet(pt),
            call!(G, "setFont", "(Ljava/awt/Font;)V"),
            LocalGet(0),
            LocalGet(1),
            LocalGet(text),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            LocalGet(5),
            call!(UI, "getStringPlacement", p::PLACEMENT),
            LocalSet(pt),
            LocalGet(2),
            LocalSet(x),
            LocalGet(3),
            LocalSet(y),
            LocalGet(4),
            LocalSet(w),
            LocalGet(5),
            LocalSet(h),
            LocalGet(bar),
            call!(BAR, "isIndeterminate", "()Z"),
            If(E),
        ]);
        field(
            ui,
            read_slot(l, class, m, UI, "boxRect", p::RECT)?,
            0,
            &mut c,
        );
        c.extend([LocalTee(style), RefIsNull, I32Eqz, If(E)]);
        for (key, v) in [("x", x), ("y", y), ("width", w), ("height", h)] {
            read!(style, key);
            c.push(LocalSet(v));
        }
        c.extend([
            End,
            Else,
            LocalGet(bar),
            call!(BAR, "getOrientation", "()I"),
            If(E),
            LocalGet(y),
            LocalGet(h),
            I32Add,
            LocalGet(6),
            I32Sub,
            LocalSet(y),
            LocalGet(6),
            LocalSet(h),
            Else,
            LocalGet(bar),
            call!(AWT, "getComponentOrientation", GET_ORIENT),
            call!(ORIENT, "isLeftToRight", "()Z"),
            I32Eqz,
            If(E),
            LocalGet(x),
            LocalGet(w),
            I32Add,
            LocalGet(6),
            I32Sub,
            LocalSet(x),
            End,
            LocalGet(6),
            LocalSet(w),
            End,
            End,
        ]);
        for (g, key) in [
            (1, "getSelectionBackground"),
            (copy, "getSelectionForeground"),
        ] {
            if g == copy {
                c.extend([
                    LocalGet(1),
                    call!(G, "create", "()Ljava/awt/Graphics;"),
                    LocalTee(copy),
                    LocalGet(x),
                    LocalGet(y),
                    LocalGet(w),
                    LocalGet(h),
                    call!(G, "clipRect", BOX),
                ]);
            }
            c.extend([
                LocalGet(g),
                LocalGet(0),
                call!(UI, key, "()Ljava/awt/Color;"),
                call!(G, "setColor", COLOR),
                LocalGet(g),
                LocalGet(text),
            ]);
            for axis in ["x", "y"] {
                field(
                    l.classes.load("java/awt/Point")?,
                    read_slot(l, class, m, "java/awt/Point", axis, "I")?,
                    pt,
                    &mut c,
                );
            }
            c.push(call!(G, "drawString", "(Ljava/lang/String;II)V"));
        }
        c.extend([LocalGet(copy), call!(G, "dispose", "()V")]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
