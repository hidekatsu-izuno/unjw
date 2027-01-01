use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let metal = m.class == u::METAL;
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let ui = l.classes.load(UI)?;
    let locals = vec![PAYLOAD, PAYLOAD, PAYLOAD, I, I, I];
    let (slider, dim, tmp, vertical, w, h) = (2, 3, 4, 5, 6, 7);
    // Size methods with no arguments have no component local. Reserve it here
    // so callbacks share the same local numbers.
    let mut locals = locals;
    if m.descriptor.starts_with("()") {
        locals.insert(0, PAYLOAD);
    }
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == ICON)?.0)
        };
    }
    macro_rules! get {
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
    macro_rules! make {
        () => {{
            let id = l.allocate(class, DIM)?;
            let init = l
                .construct(class, &method(DIM, "<init>", "(II)V"), id, id)?
                .context("slider geometry")?;
            c.extend([
                l.new_object(id),
                LocalTee(dim),
                LocalGet(w),
                LocalGet(h),
                Call(init),
                LocalGet(dim),
            ]);
        }};
    }
    get!("slider", u::SLIDER);
    c.push(LocalSet(slider));
    if !matches!(
        k,
        "getPreferredHorizontalSize"
            | "getPreferredVerticalSize"
            | "getMinimumHorizontalSize"
            | "getMinimumVerticalSize"
    ) {
        c.extend([
            LocalGet(slider),
            call!(S, "getOrientation", "()I"),
            LocalSet(vertical),
        ]);
    }
    match k {
        "getTickLength" if metal => {
            field(
                class,
                read_slot(l, class, m, u::METAL, "safeLength", "I")?,
                0,
                &mut c,
            );
            c.extend([I32Const(7), I32Const(5), LocalGet(vertical), Select, I32Add]);
        }
        "getTickLength" => c.push(I32Const(8)),
        "getThumbSize" => {
            if metal {
                c.extend([
                    LocalGet(vertical),
                    If(BlockType::Result(PAYLOAD)),
                    global(l, class, m, "vertThumbIcon", "Ljavax/swing/Icon;", false)?,
                    Else,
                    global(l, class, m, "horizThumbIcon", "Ljavax/swing/Icon;", false)?,
                    End,
                    LocalTee(tmp),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(tmp),
                    call!(ICON, "getIconWidth", "()I"),
                    LocalSet(w),
                    LocalGet(tmp),
                    call!(ICON, "getIconHeight", "()I"),
                    LocalSet(h),
                    Else,
                ]);
            }
            let small = if metal { 15 } else { 11 };
            let large = if metal { 16 } else { 20 };
            c.extend([
                I32Const(large),
                I32Const(small),
                LocalGet(vertical),
                Select,
                LocalSet(w),
                I32Const(small),
                I32Const(large),
                LocalGet(vertical),
                Select,
                LocalSet(h),
            ]);
            if metal {
                c.push(End);
            }
            make!();
        }
        "getTrackLength" | "getTrackWidth" => {
            let length = k == "getTrackLength";
            get!(if length { "trackRect" } else { "thumbRect" }, u::RECT);
            c.push(LocalSet(tmp));
            read!(RECT, tmp, if length { "height" } else { "width" });
            read!(RECT, tmp, if length { "width" } else { "height" });
            c.extend([LocalGet(vertical), Select]);
            if !length {
                c.extend([I32Const(7), I32Mul, I32Const(16), I32DivS]);
            }
        }
        "getThumbOverhang" => {
            c.extend([LocalGet(0), call!(UI, "getThumbSize", SIZE), LocalSet(tmp)]);
            read!(DIM, tmp, "height");
            c.extend([
                LocalGet(0),
                call!(u::METAL, "getTrackWidth", "()I"),
                I32Sub,
                I32Const(2),
                I32DivS,
            ]);
        }
        "getPreferredHorizontalSize"
        | "getPreferredVerticalSize"
        | "getMinimumHorizontalSize"
        | "getMinimumVerticalSize" => {
            let (key, width, height) = match k {
                "getPreferredHorizontalSize" => ("horizontalSize", 200, 21),
                "getPreferredVerticalSize" => ("verticalSize", 21, 200),
                "getMinimumHorizontalSize" => ("minimumHorizontalSize", 36, 21),
                _ => ("minimumVerticalSize", 21, 36),
            };
            c.extend([
                lit(l, &format!("Slider.{key}")),
                Call(l.call(class, &method(MANAGER, "get", GET), false)?),
                LocalTee(dim),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(dim),
                Return,
                End,
                I32Const(width),
                LocalSet(w),
                I32Const(height),
                LocalSet(h),
            ]);
            make!();
        }
        "getPreferredSize" | "getMinimumSize" | "getMaximumSize" => {
            let maximum = k == "getMaximumSize";
            if maximum {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(UI, "getPreferredSize", b::SIZE),
                    LocalSet(dim),
                ]);
            } else {
                c.extend([LocalGet(0), call!(UI, "recalculateIfInsetsChanged", "()V")]);
            }
            c.extend([LocalGet(vertical), If(E)]);
            for (is_vert, name, major, minor, dim_key, metric, a, b) in [
                (true, "Vertical", h, w, "height", "width", "left", "right"),
                (
                    false,
                    "Horizontal",
                    w,
                    h,
                    "width",
                    "height",
                    "top",
                    "bottom",
                ),
            ] {
                if !is_vert {
                    c.push(Else);
                }
                if maximum {
                    c.extend([I32Const(32767), LocalSet(major)]);
                    read!(DIM, dim, metric);
                    c.push(LocalSet(minor));
                    continue;
                }
                let prefix = if k == "getMinimumSize" {
                    "Minimum"
                } else {
                    "Preferred"
                };
                c.extend([
                    LocalGet(0),
                    call!(UI, &format!("get{prefix}{name}Size"), SIZE),
                    LocalSet(dim),
                ]);
                read!(DIM, dim, dim_key);
                c.push(LocalSet(major));
                for key in ["focusInsets", "insetCache"] {
                    get!(key, u::INSETS);
                    c.extend([LocalSet(tmp), LocalGet(minor)]);
                    read!(INS, tmp, a);
                    read!(INS, tmp, b);
                    c.extend([I32Add, I32Add, LocalSet(minor)]);
                }
                for key in ["trackRect", "tickRect", "labelRect"] {
                    get!(key, u::RECT);
                    c.extend([LocalSet(tmp), LocalGet(minor)]);
                    read!(RECT, tmp, metric);
                    c.extend([I32Add, LocalSet(minor)]);
                }
            }
            c.push(End);
            make!();
        }
        _ => bail!("Unexpected slider geometry {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
