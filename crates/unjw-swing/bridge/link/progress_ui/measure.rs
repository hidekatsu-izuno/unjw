use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
    bar: u32,
) -> Result<Body> {
    let [dim, fm, ins, key, v, w, h, x, y, len, asc] =
        std::array::from_fn::<_, 11, _>(|i| bar + 1 + i as u32);
    let mut locals = vec![PAYLOAD; 5];
    locals.extend([I; 7]);
    let k = m.name.as_str();
    let synth = m.class == p::SYNTH;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! read {
        ($o:expr,$i:expr,$k:expr) => {
            field(
                l.classes.load($o)?,
                read_slot(l, class, m, $o, $k, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! metrics {
        () => {
            c.extend([
                LocalGet(bar),
                LocalGet(bar),
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                call!(
                    JC,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                LocalSet(fm),
            ])
        };
    }
    macro_rules! metric {
        ($k:expr) => {
            c.extend([LocalGet(fm), call!(FM, $k, "()I")])
        };
    }
    macro_rules! make {
        ($o:expr,$a:expr,$b:expr) => {{
            let id = l.allocate(class, $o)?;
            let ctor = l
                .construct(class, &method($o, "<init>", "(II)V"), id, id)?
                .context("progress measurement")?;
            c.extend([
                l.new_object(id),
                LocalTee(dim),
                LocalGet($a),
                LocalGet($b),
                Call(ctor),
                LocalGet(dim),
            ]);
        }};
    }
    if k.starts_with("getBaseline") {
        c.extend([LocalGet(0), LocalGet(1)]);
        if k == "getBaseline" {
            c.extend([LocalGet(2), LocalGet(3)]);
        }
        c.extend([
            Call(
                l.special_call(class, &method(laf::UI, k, &m.descriptor), false)?
                    .0,
            ),
            W::Drop,
        ]);
    }
    if !k.starts_with("getPreferredInner") {
        c.extend([
            LocalGet(bar),
            call!(BAR, "getOrientation", "()I"),
            LocalSet(v),
        ]);
    }
    match k {
        "getPreferredInnerHorizontal" | "getPreferredInnerVertical" => {
            let horiz = k.ends_with("Horizontal");
            c.extend([
                lit(
                    l,
                    if horiz {
                        "ProgressBar.horizontalSize"
                    } else {
                        "ProgressBar.verticalSize"
                    },
                ),
                Call(l.call(class, &method(MANAGER, "get", GET), false)?),
                LocalTee(dim),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(dim),
                Return,
                End,
                I32Const(if horiz { 146 } else { 12 }),
                LocalSet(w),
                I32Const(if horiz { 12 } else { 146 }),
                LocalSet(h),
            ]);
            make!(DIM, w, h);
        }
        "getBaselineResizeBehavior" => {
            let kind =
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::BaselineResizeBehavior);
            let id = l.classes.load_builtin(kind);
            c.extend([
                Call(l.initialize(id)),
                LocalGet(bar),
                call!(BAR, "isStringPainted", "()Z"),
                LocalGet(v),
                I32Eqz,
                I32And,
                If(BlockType::Result(PAYLOAD)),
                GlobalGet(l.object_constant(kind, "CENTER_OFFSET").index),
                Else,
                GlobalGet(l.object_constant(kind, "OTHER").index),
                End,
            ]);
        }
        "getBaseline" | "getStringPlacement" => {
            if k == "getBaseline" {
                c.extend([
                    LocalGet(bar),
                    call!(BAR, "isStringPainted", "()Z"),
                    I32Eqz,
                    LocalGet(v),
                    I32Or,
                    If(E),
                    I32Const(-1),
                    Return,
                    End,
                ]);
            }
            metrics!();
            metric!("getAscent");
            c.push(LocalSet(asc));
            if k == "getBaseline" && synth {
                c.extend([LocalGet(3), LocalGet(asc), I32Sub]);
                metric!("getDescent");
                c.extend([I32Sub, I32Const(2), I32DivS, LocalGet(asc), I32Add]);
            } else {
                c.push(LocalGet(asc));
                metric!("getLeading");
                c.push(I32Sub);
                metric!("getDescent");
                c.extend([I32Sub, LocalSet(asc)]);
                if k == "getBaseline" {
                    c.extend([
                        LocalGet(bar),
                        call!(JC, "getInsets", GET_INS),
                        LocalSet(ins),
                    ]);
                    read!(INS, ins, "top");
                    c.extend([LocalTee(y), LocalGet(3), LocalGet(y), I32Sub]);
                    read!(INS, ins, "bottom");
                    c.extend([I32Sub, LocalGet(asc), I32Add, I32Const(2), I32DivS, I32Add]);
                } else {
                    c.extend([
                        LocalGet(fm),
                        LocalGet(2),
                        call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
                        LocalSet(len),
                        LocalGet(6),
                        LocalGet(5),
                        LocalGet(v),
                        Select,
                        LocalGet(len),
                        I32Sub,
                        I32Const(1),
                        I32Add,
                        I32Const(1),
                        I32ShrS,
                        LocalSet(len),
                        LocalGet(3),
                        LocalGet(5),
                        LocalGet(asc),
                        I32Sub,
                        I32Const(2),
                        I32DivS,
                        LocalGet(len),
                        LocalGet(v),
                        Select,
                        I32Add,
                        LocalSet(x),
                        LocalGet(4),
                        LocalGet(len),
                        LocalGet(6),
                        LocalGet(asc),
                        I32Add,
                        I32Const(2),
                        I32DivS,
                        LocalGet(v),
                        Select,
                        I32Add,
                        LocalSet(y),
                    ]);
                    make!("java/awt/Point", x, y);
                }
            }
        }
        "getMinimumSize" | "getMaximumSize" => {
            let limit = if k == "getMinimumSize" { 10 } else { 32767 };
            c.extend([
                LocalGet(0),
                LocalGet(bar),
                call!(UI, "getPreferredSize", b::SIZE),
                LocalSet(dim),
                I32Const(limit),
            ]);
            read!(DIM, dim, "height");
            c.extend([LocalGet(v), Select, LocalSet(h)]);
            read!(DIM, dim, "width");
            c.extend([I32Const(limit), LocalGet(v), Select, LocalSet(w)]);
            make!(DIM, w, h);
        }
        _ => {
            c.extend([
                LocalGet(bar),
                call!(JC, "getInsets", GET_INS),
                LocalSet(ins),
                LocalGet(v),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                call!(UI, "getPreferredInnerVertical", SIZE),
                Else,
                LocalGet(0),
                call!(UI, "getPreferredInnerHorizontal", SIZE),
                End,
                LocalSet(dim),
            ]);
            read!(DIM, dim, "width");
            c.push(LocalSet(w));
            read!(DIM, dim, "height");
            c.extend([
                LocalSet(h),
                LocalGet(bar),
                call!(BAR, "isStringPainted", "()Z"),
                If(E),
            ]);
            metrics!();
            c.extend([
                LocalGet(fm),
                LocalGet(bar),
                call!(BAR, "getString", GET_TEXT),
                call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
                LocalSet(len),
            ]);
            metric!("getHeight");
            metric!("getDescent");
            c.extend([I32Add, LocalSet(asc)]);
            for (axis, a, b) in [(w, asc, len), (h, len, asc)] {
                c.extend([
                    LocalGet(a),
                    LocalGet(b),
                    LocalGet(v),
                    Select,
                    LocalTee(x),
                    LocalGet(axis),
                    I32GtS,
                    If(E),
                    LocalGet(x),
                    LocalSet(axis),
                    End,
                ]);
            }
            c.push(End);
            if synth {
                c.extend([
                    LocalGet(bar),
                    lit(l, "JComponent.sizeVariant"),
                    call!(JC, "getClientProperty", GET),
                    LocalSet(key),
                ]);
                for (name, factor) in [("large", 1.15f32), ("small", 0.90), ("mini", 0.784)] {
                    c.extend([
                        lit(l, name),
                        LocalGet(key),
                        call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                        If(E),
                    ]);
                    for axis in [w, h] {
                        c.extend([
                            LocalGet(axis),
                            F32ConvertI32S,
                            F32Const(factor.into()),
                            F32Mul,
                            I32TruncSatF32S,
                            LocalSet(axis),
                        ]);
                    }
                    c.push(End);
                }
            }
            for (axis, a, b) in [(w, "left", "right"), (h, "top", "bottom")] {
                c.push(LocalGet(axis));
                read!(INS, ins, a);
                read!(INS, ins, b);
                c.extend([I32Add, I32Add, LocalSet(axis)]);
            }
            make!(DIM, w, h);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
