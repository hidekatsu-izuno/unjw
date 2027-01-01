use super::*;
pub(super) fn compound<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
    view: u32,
    icon: u32,
    text: u32,
) -> Result<()> {
    for idx in [0, 4, 9, 6, 16, 17, 18, 19] {
        let (key, d) = u::PARAMS[idx];
        field(
            class,
            read_slot(l, class, m, H, &u::property(key), d)?,
            0,
            c,
        );
    }
    c.extend([LocalGet(view), LocalGet(icon), LocalGet(text)]);
    field(class, read_slot(l, class, m, H, "gap", "I")?, 0, c);
    c.extend([
        Call(l.call(
            class,
            &method(
                unjw_swing::api::UTILITIES,
                "layoutCompoundLabel",
                unjw_swing::api::label_layout::WITH_COMPONENT,
            ),
            false,
        )?),
        W::Drop,
    ]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let start = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let [tmp, obj, r, s, t, w, h] = std::array::from_fn::<_, 7, _>(|i| start + i as u32);
    let mut locals = vec![PAYLOAD; 5];
    locals.extend([I; 3]);
    let candidate = h + 1;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($o, $k, $d), matches!($o, ICON | u::FACTORY))?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, H, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, H, $key, $d)?),
            ])
        };
    }
    macro_rules! size {
        ($i:expr) => {
            get!(&format!("{}Size", u::property(u::NAMES[$i])), u::SIZE_REF)
        };
    }
    macro_rules! value {
        ($i:expr,$k:expr) => {{
            size!($i);
            c.push(call!(SIZE, $k, "()I"));
        }};
    }
    macro_rules! client {
        ($i:expr) => {
            c.push(static_field(
                l,
                class,
                m,
                H,
                u::KEYS[$i],
                u::KEY_REF,
                false,
            )?)
        };
    }
    macro_rules! item {
        ($key:expr,$d:expr) => {
            c.extend([LocalGet(1), call!(ITEM, $key, $d)])
        };
    }
    macro_rules! prop {
        ($key:expr) => {
            c.extend([
                LocalGet(11),
                lit(l, $key),
                call!(STR, "concat", APPEND),
                stat!(MANAGER, "get", GET),
            ])
        };
    }
    macro_rules! new {
        ($o:expr,$v:expr) => {{
            let ty = l.allocate(class, $o)?;
            let ctor = l
                .construct(class, &method($o, "<init>", "()V"), ty, ty)?
                .context("menu layout measurement")?;
            c.extend([l.new_object(ty), LocalTee($v), Call(ctor)]);
        }};
    }
    match k {
        "reset" => {
            for (i, id) in [
                (0, 1),
                (7, 2),
                (8, 3),
                (24, 4),
                (20, 5),
                (13, 7),
                (2, 8),
                (3, 9),
                (12, 10),
            ] {
                let (name, d) = u::PARAMS[i];
                put!(&u::property(name), d, LocalGet(id));
            }
            c.extend([
                LocalGet(1),
                stat!(H, "getMenuItemParent", u::PARENT),
                LocalTee(tmp),
                RefIsNull,
                LocalSet(w),
            ]);
            put!("menuItemParent", "Ljavax/swing/JComponent;", LocalGet(tmp));
            put!("topLevelMenu", "Z", LocalGet(w));
            item!("getAccelerator", "()Ljavax/swing/KeyStroke;");
            c.extend([
                LocalTee(tmp),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                lit(l, ""),
                Else,
                LocalGet(tmp),
                call!(STROKE, "getModifiers", "()I"),
                LocalTee(w),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(w),
                stat!(KEY, "getKeyModifiersText", "(I)Ljava/lang/String;"),
                LocalGet(6),
                call!(STR, "concat", APPEND),
                Else,
                lit(l, ""),
                End,
                LocalGet(tmp),
                call!(STROKE, "getKeyCode", "()I"),
                LocalTee(w),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(w),
                stat!(KEY, "getKeyText", "(I)Ljava/lang/String;"),
                Else,
                LocalGet(tmp),
                call!(STROKE, "getKeyChar", "()C"),
                stat!(STR, "valueOf", "(C)Ljava/lang/String;"),
                End,
                call!(STR, "concat", APPEND),
                LocalSet(obj),
                LocalGet(obj),
                End,
                LocalSet(obj),
            ]);
            put!("accText", u::STR, LocalGet(obj));
            for (key, _) in &u::PARAMS[16..20] {
                item!(&format!("get{key}"), "()I");
                c.push(LocalSet(w));
                put!(&u::property(key), "I", LocalGet(w));
            }
            c.push(LocalGet(7));
            for field in [
                "horizontalAlignment",
                "horizontalTextPosition",
                "verticalTextPosition",
            ] {
                get!(field, "I");
            }
            c.extend([stat!(H, "isColumnLayout", "(ZIII)Z"), LocalSet(w)]);
            put!("columnLayout", "Z", LocalGet(w));
            for (i, field) in [(8, "fontMetrics"), (9, "accFontMetrics")] {
                c.extend([
                    LocalGet(1),
                    LocalGet(i),
                    call!(
                        ITEM,
                        "getFontMetrics",
                        "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                    ),
                    LocalSet(obj),
                ]);
                put!(field, u::FM, LocalGet(obj));
            }
            item!("getText", "()Ljava/lang/String;");
            c.push(LocalSet(obj));
            put!("text", u::STR, LocalGet(obj));
            c.extend([
                LocalGet(1),
                lit(l, "html"),
                call!(JC, "getClientProperty", GET),
                LocalSet(tmp),
            ]);
            put!("htmlView", "Ljavax/swing/text/View;", LocalGet(tmp));
            prop!(".checkIconFactory");
            c.extend([
                LocalTee(tmp),
                RefIsNull,
                I32Eqz,
                LocalGet(w),
                I32And,
                LocalGet(10),
                I32And,
                If(BlockType::Result(I)),
                LocalGet(tmp),
                LocalGet(2),
                LocalGet(11),
                call!(u::FACTORY, "isCompatible", u::COMPAT),
                Else,
                I32Const(0),
                End,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
            ]);
            item!("getIcon", "()Ljavax/swing/Icon;");
            c.extend([End, LocalSet(obj)]);
            put!("icon", u::ICON, LocalGet(obj));
            for (key, field, v) in [
                (".minimumTextOffset", "minTextOffset", I32Const(0)),
                (".afterCheckIconGap", "afterCheckIconGap", LocalGet(5)),
            ] {
                prop!(key);
                c.extend([
                    LocalTee(tmp),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(INT)?)),
                    If(BlockType::Result(I)),
                    LocalGet(tmp),
                    call!(INT, "intValue", "()I"),
                    Else,
                    v,
                    End,
                    LocalSet(w),
                ]);
                put!(field, "I", LocalGet(w));
            }
            for name in u::NAMES {
                new!(SIZE, tmp);
                put!(
                    &format!("{}Size", u::property(name)),
                    u::SIZE_REF,
                    LocalGet(tmp)
                );
            }
            let helpers = l.classes.load(p::UTILS)?;
            c.extend([
                Call(l.initialize(helpers)),
                I32Const(0),
                I32Const(0),
                LocalGet(1),
            ]);
            get!("fontMetrics", u::FM);
            get!("text", u::STR);
            c.extend([
                stat!(
                    p::UTILS,
                    "getLeftSideBearing",
                    "(Ljavax/swing/JComponent;Ljava/awt/FontMetrics;Ljava/lang/String;)I"
                ),
                I32Sub,
                stat!("java/lang/Math", "max", "(II)I"),
                LocalSet(w),
            ]);
            put!("leftTextExtraWidth", "I", LocalGet(w));
            c.extend([LocalGet(0), call!(H, "calcWidthsAndHeights", "()V")]);
            for i in 0..5 {
                size!(i);
                value!(i, "getWidth");
                c.push(call!(SIZE, "setOrigWidth", "(I)V"));
            }
            c.extend([
                LocalGet(0),
                call!(H, "calcMaxWidths", "()V"),
                LocalGet(5),
                LocalSet(w),
            ]);
            value!(3, "getMaxWidth");
            c.extend([I32Const(0), I32GtS, If(E)]);
            prop!(".checkIconOffset");
            c.extend([
                LocalTee(tmp),
                RefTestNonNull(HeapType::Concrete(l.classes.load(INT)?)),
                If(E),
                LocalGet(tmp),
                call!(INT, "intValue", "()I"),
                LocalSet(w),
                End,
                End,
            ]);
            put!("leadingGap", "I", LocalGet(w));
            get!("columnLayout", "Z");
            get!("leftToRight", "Z");
            c.extend([
                I32And,
                If(E),
                LocalGet(0),
                static_field(l, class, m, p::UTILS, p::TEXT_KEY, u::KEY_REF, false)?,
            ]);
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, "x", "I")?,
                4,
                &mut c,
            );
            c.extend([LocalGet(w), I32Add]);
            for (idx, gap) in [(3, "afterCheckIconGap"), (0, "gap")] {
                value!(idx, "getMaxWidth");
                c.extend([LocalTee(h), If(BlockType::Result(I)), LocalGet(h)]);
                get!(gap, "I");
                c.extend([I32Add, Else, I32Const(0), End, I32Add]);
            }
            get!("minTextOffset", "I");
            c.extend([
                stat!("java/lang/Math", "max", "(II)I"),
                call!(H, "calcMaxValue", u::MAX_VALUE),
                W::Drop,
                End,
            ]);
        }
        "calcWidthsAndHeights" => {
            for (i, key) in [(0, "icon"), (3, "checkIcon"), (4, "arrowIcon")] {
                get!(key, u::ICON);
                c.extend([LocalTee(tmp), RefIsNull, I32Eqz]);
                if i != 0 {
                    get!("useCheckAndArrow", "Z");
                    c.push(I32And);
                }
                c.push(If(E));
                for axis in ["Width", "Height"] {
                    size!(i);
                    c.extend([
                        LocalGet(tmp),
                        call!(ICON, &format!("getIcon{axis}"), "()I"),
                        call!(SIZE, &format!("set{axis}"), "(I)V"),
                    ]);
                }
                c.push(End);
            }
            for (i, key, fm) in [(1, "text", "fontMetrics"), (2, "accText", "accFontMetrics")] {
                get!(key, u::STR);
                c.extend([LocalTee(tmp), RefIsNull, If(E)]);
                put!(key, u::STR, lit(l, ""));
                c.extend([
                    Else,
                    LocalGet(tmp),
                    call!(STR, "isEmpty", "()Z"),
                    I32Eqz,
                    If(E),
                ]);
                if i == 1 {
                    get!("htmlView", "Ljavax/swing/text/View;");
                    c.extend([LocalTee(obj), RefIsNull, I32Eqz, If(E)]);
                    for (axis, id) in [(0, w), (1, h)] {
                        c.extend([
                            LocalGet(obj),
                            I32Const(axis),
                            call!("javax/swing/text/View", "getPreferredSpan", "(I)F"),
                            I32TruncSatF32S,
                            LocalSet(id),
                        ]);
                    }
                    c.push(Else);
                }
                get!(fm, u::FM);
                c.extend([
                    LocalTee(obj),
                    LocalGet(tmp),
                    call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
                    LocalSet(w),
                    LocalGet(obj),
                    call!(FM, "getHeight", "()I"),
                    LocalSet(h),
                ]);
                if i == 1 {
                    c.push(End);
                }
                for (id, key) in [(w, "setWidth"), (h, "setHeight")] {
                    size!(i);
                    c.extend([LocalGet(id), call!(SIZE, key, "(I)V")]);
                }
                c.extend([End, End]);
            }
            get!("columnLayout", "Z");
            c.push(If(E));
            value!(0, "getWidth");
            value!(1, "getWidth");
            get!("gap", "I");
            c.extend([I32Add, I32Add, LocalSet(w), I32Const(0), LocalSet(h)]);
            for i in 0..5 {
                value!(i, "getHeight");
                c.extend([
                    LocalTee(candidate),
                    LocalGet(h),
                    I32GtS,
                    If(E),
                    LocalGet(candidate),
                    LocalSet(h),
                    End,
                ]);
            }
            c.push(Else);
            new!(RECT, r);
            new!(RECT, s);
            get!("viewRect", u::RECT);
            c.push(LocalSet(t));
            compound(l, class, m, &mut c, t, r, s)?;
            let rt = l.classes.load(RECT)?;
            c.extend([LocalGet(s), cast(rt)]);
            field(rt, read_slot(l, class, m, RECT, "width", "I")?, s, &mut c);
            get!("leftTextExtraWidth", "I");
            c.extend([I32Add, store(rt, slot(l, class, m, RECT, "width", "I")?)]);
            c.extend([
                LocalGet(r),
                LocalGet(s),
                call!(RECT, "union", "(Ljava/awt/Rectangle;)Ljava/awt/Rectangle;"),
                LocalSet(tmp),
            ]);
            for (key, id) in [("width", w), ("height", h)] {
                field(
                    l.classes.load(RECT)?,
                    read_slot(l, class, m, RECT, key, "I")?,
                    tmp,
                    &mut c,
                );
                c.push(LocalSet(id));
            }
            c.push(End);
            for (id, key) in [(w, "setWidth"), (h, "setHeight")] {
                size!(5);
                c.extend([LocalGet(id), call!(SIZE, key, "(I)V")]);
            }
        }
        "calcMaxWidths" => {
            macro_rules! maximum {
                ($i:expr) => {{
                    c.push(LocalGet(0));
                    size!($i);
                    client!($i);
                    c.push(call!(H, "calcMaxWidth", u::MAX_WIDTH));
                }};
            }
            for i in [3, 4, 2] {
                maximum!(i);
            }
            get!("columnLayout", "Z");
            c.push(If(E));
            maximum!(0);
            maximum!(1);
            size!(5);
            c.push(LocalGet(0));
            client!(5);
            value!(0, "getMaxWidth");
            c.push(LocalTee(w));
            value!(1, "getMaxWidth");
            c.extend([
                LocalTee(h),
                I32Add,
                LocalGet(w),
                I32Eqz,
                LocalGet(h),
                I32Eqz,
                I32Or,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
            ]);
            get!("gap", "I");
            c.extend([
                End,
                I32Add,
                call!(H, "calcMaxValue", u::MAX_VALUE),
                call!(SIZE, "setMaxWidth", "(I)V"),
                Else,
            ]);
            size!(0);
            c.push(LocalGet(0));
            client!(0);
            c.extend([
                call!(H, "getParentIntProperty", u::INT_PROP),
                LocalTee(w),
                call!(SIZE, "setMaxWidth", "(I)V"),
            ]);
            maximum!(5);
            size!(1);
            c.push(LocalGet(0));
            client!(1);
            value!(5, "getMaxWidth");
            c.extend([
                LocalGet(w),
                I32Sub,
                LocalGet(w),
                I32Const(0),
                I32GtS,
                If(BlockType::Result(I)),
            ]);
            get!("gap", "I");
            c.extend([
                Else,
                I32Const(0),
                End,
                I32Sub,
                call!(H, "calcMaxValue", u::MAX_VALUE),
                call!(SIZE, "setMaxWidth", "(I)V"),
                End,
            ]);
        }
        _ => bail!("unsupported menu layout measurement {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
