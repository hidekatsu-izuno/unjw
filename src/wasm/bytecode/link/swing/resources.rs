//! UI resources use public AWT constructors and delegate ordinary interface
//! calls back to the Java implementation supplied by the application.
use super::*;
use crate::java::classfile::swing::resources::*;
mod title;
const AWT_INSETS: &str = "java/awt/Insets";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    let args = l.signature(&m.descriptor)?.params.len() as u32;
    if owner == LOWERED {
        return title::lowered(l, class, m);
    }
    if owner == TITLED || owner == FACTORY && key == "createTitledBorder" {
        return title::bind(l, class, m, args);
    }
    if matches!(
        owner,
        MATTE | LINE | COMPOUND_BORDER | BEVEL | ETCH | SOFT | STROKE_BORDER
    ) || owner == FACTORY && key != "createEmptyBorder"
    {
        return edge(l, class, m, args);
    }
    let shared = if owner == FACTORY && args == 0 {
        Some((key, "emptyBorder", EMPTY_BORDER, "(IIII)V"))
    } else if owner == BORDER_UI {
        SHARED_UI.into_iter().find(|e| e.0 == key)
    } else {
        None
    };
    if let Some((_, field, ty, desc)) = shared {
        let cache = l
            .field(
                class,
                m,
                &FieldRef {
                    class: owner.into(),
                    name: field.into(),
                    descriptor: EDGE.into(),
                },
                true,
                true,
            )?
            .index;
        let id = l.allocate(class, ty)?;
        let init = l
            .construct(class, &method(ty, "<init>", desc), id, id)?
            .context("shared border")?;
        locals.push(PAYLOAD);
        c.extend([
            GlobalGet(cache),
            RefIsNull,
            If(BlockType::Empty),
            l.new_object(id),
            LocalTee(0),
        ]);
        match ty {
            EMPTY_BORDER => c.extend((0..4).map(|_| I32Const(0))),
            BEVEL_UI => c.push(I32Const((field == "loweredBevel") as i32)),
            LINE_UI => {
                let black = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: "java/awt/Color".into(),
                            name: "black".into(),
                            descriptor: "Ljava/awt/Color;".into(),
                        },
                        true,
                        false,
                    )?
                    .index;
                let color = l.classes.load("java/awt/Color")?;
                c.extend([Call(l.initialize(color)), GlobalGet(black)]);
            }
            _ => {}
        }
        c.extend([
            Call(init),
            LocalGet(0),
            GlobalSet(cache),
            End,
            GlobalGet(cache),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    let static_call = owner == FACTORY || key == "getInteriorRectangle" && args == 6;
    if !static_call {
        nonnull(0, l, &mut c);
    }
    if let Some(base) = parent(owner) {
        let id = l.classes.load(base)?;
        let copy_color = owner == COLOR && m.descriptor == "(Ljava/awt/Color;)V";
        let desc = if copy_color { "(IZ)V" } else { &m.descriptor };
        let init = l
            .construct(class, &method(base, "<init>", desc), id, class)?
            .context("UI resource parent")?;
        c.push(LocalGet(0));
        if copy_color {
            let rgb = l
                .virtual_call(class, &method(base, "getRGB", "()I"), false)?
                .0;
            c.extend([
                LocalGet(1),
                Call(rgb),
                LocalGet(1),
                Call(rgb),
                I32Const(24),
                I32ShrU,
                I32Const(255),
                I32Ne,
            ]);
        } else {
            c.extend((1..=args).map(LocalGet));
        }
        c.push(Call(init));
    } else if matches!(owner, ICON_UI | BORDER_UI) {
        let api = if owner == ICON_UI { ICON } else { BORDER };
        let delegate = slot(l, class, m, owner, "delegate", &format!("L{api};"))?;
        if key == "<init>" {
            c.extend([LocalGet(1), RefIsNull, If(BlockType::Empty)]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.extend([
                End,
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, delegate),
            ]);
        } else {
            field(class, delegate, 0, &mut c);
            c.extend((1..=args).map(LocalGet));
            c.push(Call(
                l.virtual_call(class, &method(api, key, &m.descriptor), true)?
                    .0,
            ));
        }
    } else if owner == FACTORY {
        let id = l.allocate(class, EMPTY_BORDER)?;
        let init = l
            .construct(class, &method(EMPTY_BORDER, "<init>", "(IIII)V"), id, id)?
            .context("empty border")?;
        locals.push(PAYLOAD);
        c.extend([l.new_object(id), LocalTee(args)]);
        for i in 0..4 {
            c.push(LocalGet(i));
        }
        c.extend([Call(init), LocalGet(args)]);
    } else {
        let insets = l.classes.load(AWT_INSETS)?;
        match key {
            "paintBorder" if owner == SCROLL_BORDER => {
                use crate::java::classfile::swing::scroll::{GET_VIEWPORT, PANE};
                use unjw_swing::plaf::metal::OCEAN_THEME;
                locals.extend([PAYLOAD; 4]);
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(PANE)?)),
                    If(BlockType::Empty),
                    LocalGet(2),
                ]);
                c.extend((3..=6).map(LocalGet));
                for (header, size) in [
                    ("getRowHeader", "getWidth"),
                    ("getColumnHeader", "getHeight"),
                ] {
                    c.extend([
                        LocalGet(1),
                        Call(
                            l.virtual_call(class, &method(PANE, header, GET_VIEWPORT), false)?
                                .0,
                        ),
                        LocalTee(7),
                        RefIsNull,
                        If(BlockType::Result(ValType::I32)),
                        I32Const(0),
                        Else,
                        LocalGet(7),
                        Call(
                            l.virtual_call(
                                class,
                                &method("java/awt/Component", size, "()I"),
                                false,
                            )?
                            .0,
                        ),
                        End,
                    ]);
                }
                let color = "java/awt/Color";
                let id = l.allocate(class, color)?;
                let init = l
                    .construct(class, &method(color, "<init>", "(I)V"), id, id)?
                    .context("scroll border color")?;
                for (i, argb) in [
                    OCEAN_THEME.secondary[0],
                    OCEAN_THEME.white,
                    OCEAN_THEME.secondary[2],
                ]
                .into_iter()
                .enumerate()
                {
                    let t = 8 + i as u32;
                    c.extend([
                        l.new_object(id),
                        LocalTee(t),
                        I32Const(argb as i32),
                        Call(init),
                        LocalGet(t),
                    ]);
                }
                for (k, d) in [
                    ("setColor", "(Ljava/awt/Color;)V"),
                    ("drawRect", "(IIII)V"),
                    ("drawLine", "(IIII)V"),
                ] {
                    c.push(RefFunc(
                        l.virtual_call(class, &method("java/awt/Graphics", k, d), false)?
                            .0,
                    ));
                }
                c.extend([Call(l.import(Import::SwingScrollBorder)), End]);
            }
            "paintBorder" => {}
            "isBorderOpaque" => c.push(I32Const(0)),
            "getBaselineResizeBehavior" => {
                nonnull(1, l, &mut c);
                title::resize(l, &mut c, "OTHER");
            }
            "getBaseline" => {
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    I32Or,
                    I32Const(0),
                    I32LtS,
                    If(BlockType::Empty),
                ]);
                throw(Builtin::IllegalArgumentException, l, &mut c);
                c.extend([End, I32Const(-1)]);
            }
            "getInteriorRectangle" => {
                let (component, border) = if static_call { (0, 1) } else { (1, 0) };
                let get = l
                    .virtual_call(class, &method(BORDER, "getBorderInsets", GET_INSETS), true)?
                    .0;
                let rect = l.allocate(class, "java/awt/Rectangle")?;
                let init = l
                    .construct(
                        class,
                        &method("java/awt/Rectangle", "<init>", "(IIII)V"),
                        rect,
                        rect,
                    )?
                    .context("interior rectangle")?;
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(border),
                    RefIsNull,
                    I32Eqz,
                    If(BlockType::Empty),
                    LocalGet(border),
                    LocalGet(component),
                    Call(get),
                    LocalSet(6),
                    End,
                    l.new_object(rect),
                    LocalTee(7),
                ]);
                for (arg, sides) in [
                    (2, &["left"][..]),
                    (3, &["top"][..]),
                    (4, &["left", "right"][..]),
                    (5, &["top", "bottom"][..]),
                ] {
                    c.push(LocalGet(arg));
                    for side in sides {
                        let idx = slot(l, class, m, AWT_INSETS, side, "I")?;
                        c.extend([
                            LocalGet(6),
                            RefIsNull,
                            If(BlockType::Result(ValType::I32)),
                            I32Const(0),
                            Else,
                        ]);
                        field(insets, idx, 6, &mut c);
                        c.extend([End, if arg < 4 { I32Add } else { I32Sub }]);
                    }
                }
                c.extend([Call(init), LocalGet(7)]);
            }
            "<init>" if owner == EMPTY_BORDER => {
                if args == 1 {
                    nonnull(1, l, &mut c);
                }
                for (i, side) in SIDES.into_iter().enumerate() {
                    let dst = slot(l, class, m, owner, side, "I")?;
                    c.extend([LocalGet(0), cast(class)]);
                    if args == 1 {
                        let src = slot(l, class, m, AWT_INSETS, side, "I")?;
                        field(insets, src, 1, &mut c);
                    } else {
                        c.push(LocalGet(i as u32 + 1));
                    }
                    c.push(store(class, dst));
                }
            }
            "<init>" => {}
            "getBorderInsets" if args == 2 => {
                nonnull(2, l, &mut c);
                for side in SIDES {
                    let dst = slot(l, class, m, AWT_INSETS, side, "I")?;
                    c.extend([LocalGet(2), cast(insets)]);
                    if owner == EMPTY_BORDER {
                        let src = slot(l, class, m, owner, side, "I")?;
                        field(class, src, 0, &mut c);
                    } else if owner == SCROLL_BORDER {
                        let i = SIDES.iter().position(|&s| s == side).unwrap();
                        c.push(I32Const(
                            unjw_swing::plaf::metal::ScrollPaneBorder::INSETS[i],
                        ));
                    } else {
                        c.push(I32Const(0));
                    }
                    c.push(store(insets, dst));
                }
                c.push(LocalGet(2));
            }
            "getBorderInsets" => {
                let id = l.allocate(class, AWT_INSETS)?;
                let init = l
                    .construct(class, &method(AWT_INSETS, "<init>", "(IIII)V"), id, id)?
                    .context("border insets")?;
                locals.push(PAYLOAD);
                c.extend([l.new_object(id), LocalTee(args + 1)]);
                for side in SIDES {
                    if args == 0 {
                        let src = slot(l, class, m, owner, side, "I")?;
                        field(class, src, 0, &mut c);
                    } else {
                        c.push(I32Const(0));
                    }
                }
                c.push(Call(init));
                if args == 0 {
                    c.push(LocalGet(1));
                } else {
                    let fill = l
                        .virtual_call(class, &method(ABSTRACT_BORDER, key, FILL_INSETS), false)?
                        .0;
                    c.extend([LocalGet(0), LocalGet(1), LocalGet(2), Call(fill)]);
                }
            }
            _ => bail!("unknown border operation"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
fn edge<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef, args: u32) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    let empty = BlockType::Empty;
    macro_rules! index {
        ($k:expr,$ty:expr) => {
            slot(l, class, m, name, $k, $ty)?
        };
    }
    macro_rules! get {
        ($k:expr,$ty:expr) => {
            field(class, index!($k, $ty), 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$ty:expr,$v:expr) => {
            c.extend([LocalGet(0), cast(class), $v, store(class, index!($k, $ty))])
        };
    }
    macro_rules! function {
        ($ty:expr,$key:expr,$desc:expr) => {
            l.virtual_call(class, &method($ty, $key, $desc), $ty == BORDER)?
                .0
        };
    }
    let color = "Ljava/awt/Color;";
    if !key.starts_with("create") {
        nonnull(0, l, &mut c);
    }
    match (name, key) {
        (FACTORY, "createDashedBorder") if args < 5 => {
            c.extend([LocalGet(0), F32Const(1f32.into())]);
            for i in [1, 2] {
                c.push(if args == 1 {
                    F32Const(1f32.into())
                } else {
                    LocalGet(i)
                });
            }
            c.extend([
                I32Const(0),
                Call(l.call(class, &method(FACTORY, key, DASH_ARGS[2]), false)?),
            ]);
        }
        (FACTORY, "createDashedBorder") => {
            let cache = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: FACTORY.into(),
                        name: "sharedDashedBorder".into(),
                        descriptor: EDGE.into(),
                    },
                    true,
                    true,
                )?
                .index;
            let (error, on, off, miter, cap, join, shared, dashes, stroke) =
                (5, 6, 7, 8, 9, 10, 11, 12, 13);
            locals.extend([
                ValType::I32,
                ValType::F32,
                ValType::F32,
                ValType::F32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
            ]);
            c.extend([LocalGet(0), RefIsNull, LocalGet(4), I32Eqz, I32And]);
            for i in 1..=3 {
                c.extend([LocalGet(i), F32Const(1f32.into()), F32Eq, I32And]);
            }
            c.extend([
                LocalTee(shared),
                GlobalGet(cache),
                RefIsNull,
                I32Eqz,
                I32And,
                If(empty),
                GlobalGet(cache),
                Return,
                End,
            ]);
            c.extend((1..=4).map(LocalGet));
            c.push(Call(l.import(Import::SwingDashPattern)));
            for i in (error..=join).rev() {
                c.push(LocalSet(i));
            }
            for (i, msg) in [
                "thickness is less than 1",
                "length is less than 1",
                "spacing is less than 0",
            ]
            .into_iter()
            .enumerate()
            {
                c.extend([LocalGet(error), I32Const(i as i32 + 1), I32Eq, If(empty)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    Call(l.string_literal(&msg.encode_utf16().collect::<Vec<_>>()).1),
                    &mut c,
                );
                c.push(End);
            }
            let array = l.classes.load("[F")?;
            c.extend([I32Const(2), l.new_array(array), LocalSet(dashes)]);
            for (i, local) in [on, off].into_iter().enumerate() {
                c.extend([
                    LocalGet(dashes),
                    cast(array),
                    I32Const(i as i32),
                    LocalGet(local),
                    ArraySet(array),
                ]);
            }
            let id = l.allocate(class, STROKE)?;
            let init = l
                .construct(class, &method(STROKE, "<init>", "(FIIF[FF)V"), id, id)?
                .context("dash pattern")?;
            c.extend([
                l.new_object(id),
                LocalTee(stroke),
                LocalGet(1),
                LocalGet(cap),
                LocalGet(join),
                LocalGet(miter),
                LocalGet(dashes),
                F32Const(0f32.into()),
                Call(init),
                LocalGet(stroke),
                LocalGet(0),
                Call(l.call(
                    class,
                    &method(
                        FACTORY,
                        "createStrokeBorder",
                        "(Ljava/awt/BasicStroke;Ljava/awt/Paint;)Ljavax/swing/border/Border;",
                    ),
                    false,
                )?),
                LocalTee(stroke),
                LocalGet(shared),
                If(empty),
                LocalGet(stroke),
                GlobalSet(cache),
                End,
            ]);
        }
        (STROKE_BORDER, "<init>") => {
            c.extend([LocalGet(1), RefIsNull, If(empty)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::NullPointerException),
                Call(
                    l.string_literal(&"border's stroke".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                &mut c,
            );
            c.push(End);
            put!("stroke", STROKE_TYPE, LocalGet(1));
            if args == 2 {
                put!("paint", PAINT_TYPE, LocalGet(2));
            }
        }
        (STROKE_BORDER, "getStroke") => get!("stroke", STROKE_TYPE),
        (STROKE_BORDER, "getPaint") => get!("paint", PAINT_TYPE),
        (STROKE_BORDER, "getBorderInsets") => {
            locals.push(ValType::I32);
            nonnull(2, l, &mut c);
            get!("stroke", STROKE_TYPE);
            c.extend([
                Call(function!(STROKE, "getLineWidth", "()F")),
                F32Ceil,
                I32TruncSatF32S,
                LocalSet(3),
            ]);
            let insets = l.classes.load(AWT_INSETS)?;
            for side in SIDES {
                let index = slot(l, class, m, AWT_INSETS, side, "I")?;
                c.extend([LocalGet(2), cast(insets), LocalGet(3), store(insets, index)]);
            }
            c.push(LocalGet(2));
        }
        (STROKE_BORDER, "paintBorder") => {
            let graphics = "java/awt/Graphics";
            let g2 = "java/awt/Graphics2D";
            let rect = "java/awt/geom/Rectangle2D$Float";
            let hints = l.classes.load("java/awt/RenderingHints")?;
            let constant = crate::wasm::bytecode::desktop::font::HINTS;
            let id = l.allocate(class, rect)?;
            let init = l
                .construct(class, &method(rect, "<init>", "(FFFF)V"), id, id)?
                .context("stroke bounds")?;
            locals.extend([ValType::F32, PAYLOAD, PAYLOAD]);
            get!("stroke", STROKE_TYPE);
            c.extend([
                Call(function!(STROKE, "getLineWidth", "()F")),
                LocalTee(7),
                F32Const(0f32.into()),
                F32Gt,
                If(empty),
                LocalGet(2),
                Call(function!(graphics, "create", "()Ljava/awt/Graphics;")),
                LocalTee(8),
                RefTestNonNull(HeapType::Concrete(l.classes.load(g2)?)),
                If(empty),
                LocalGet(8),
            ]);
            get!("stroke", STROKE_TYPE);
            c.extend([
                Call(function!(g2, "setStroke", "(Ljava/awt/Stroke;)V")),
                LocalGet(8),
            ]);
            get!("paint", PAINT_TYPE);
            c.extend([
                LocalTee(9),
                RefIsNull,
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                I32And,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                Call(function!("java/awt/Component", "getForeground", COLOR_GET)),
                Else,
                LocalGet(9),
                End,
                Call(function!(g2, "setPaint", "(Ljava/awt/Paint;)V")),
                Call(l.initialize(hints)),
                LocalGet(8),
                GlobalGet(l.object_constant(constant, "KEY_ANTIALIASING").index),
                GlobalGet(l.object_constant(constant, "VALUE_ANTIALIAS_ON").index),
                Call(function!(
                    g2,
                    "setRenderingHint",
                    "(Ljava/awt/RenderingHints$Key;Ljava/lang/Object;)V"
                )),
                l.new_object(id),
                LocalTee(9),
            ]);
            c.extend((3..=7).map(LocalGet));
            c.extend([
                Call(l.import(Import::SwingStrokeBounds)),
                Call(init),
                LocalGet(8),
                LocalGet(9),
                Call(function!(g2, "draw", "(Ljava/awt/Shape;)V")),
                End,
                LocalGet(8),
                Call(function!(graphics, "dispose", "()V")),
                End,
            ]);
        }
        (FACTORY, _) if key.ends_with("BevelBorder") || key.ends_with("EtchedBorder") => {
            let (class_name, kind) = if key.contains("Soft") {
                (SOFT, "SoftBevel")
            } else if key.contains("Etched") {
                (ETCH, "Etched")
            } else {
                (BEVEL, "Bevel")
            };
            let id = l.allocate(class, class_name)?;
            locals.push(PAYLOAD);
            if args <= 1 {
                let ctor = l
                    .construct(class, &method(class_name, "<init>", "(I)V"), id, id)?
                    .context("shared border")?;
                for (value, prefix) in [(0, "Raised"), (1, "Lowered")] {
                    if args == 0 && key.contains("Raised") != (value == 0) {
                        continue;
                    }
                    let cache = l
                        .field(
                            class,
                            m,
                            &FieldRef {
                                class: FACTORY.into(),
                                name: format!("{prefix}{kind}Border"),
                                descriptor: EDGE.into(),
                            },
                            true,
                            true,
                        )?
                        .index;
                    if args == 1 {
                        c.extend([LocalGet(0), I32Const(value), I32Eq, If(empty)]);
                    }
                    c.extend([
                        GlobalGet(cache),
                        RefIsNull,
                        If(empty),
                        l.new_object(id),
                        LocalTee(args),
                        I32Const(value),
                        Call(ctor),
                        LocalGet(args),
                        GlobalSet(cache),
                        End,
                        GlobalGet(cache),
                        Return,
                    ]);
                    if args == 1 {
                        c.push(End);
                    }
                }
                if class_name == ETCH {
                    let message = "type must be one of EtchedBorder.RAISED or EtchedBorder.LOWERED";
                    exceptions::throw_new_with_message(
                        l.exception(Builtin::IllegalArgumentException),
                        Call(
                            l.string_literal(&message.encode_utf16().collect::<Vec<_>>())
                                .1,
                        ),
                        &mut c,
                    );
                } else {
                    c.push(RefNull(NULL_REF));
                }
            } else {
                let desc = m.descriptor.replace(EDGE, "V");
                let ctor = l
                    .construct(class, &method(class_name, "<init>", &desc), id, id)?
                    .context("custom border")?;
                c.extend([l.new_object(id), LocalTee(args)]);
                c.extend((0..args).map(LocalGet));
                c.extend([Call(ctor), LocalGet(args)]);
            }
        }
        (BEVEL, "<init>") => {
            put!("bevelType", "I", LocalGet(1));
            if args == 3 {
                for (field_name, local, lighten) in [
                    ("highlightOuter", 2, true),
                    ("highlightInner", 2, false),
                    ("shadowOuter", 3, false),
                    ("shadowInner", 3, true),
                ] {
                    c.extend([LocalGet(0), cast(class), LocalGet(local)]);
                    if lighten {
                        c.push(Call(function!("java/awt/Color", "brighter", COLOR_GET)));
                    }
                    c.push(store(class, index!(field_name, color)));
                }
            } else if args == 5 {
                for (i, (prop, _)) in BEVEL_COLORS.iter().enumerate() {
                    put!(prop, color, LocalGet(2 + i as u32));
                }
            }
        }
        (SOFT, "<init>") => {
            let base = l.classes.load(BEVEL)?;
            let init = l
                .construct(class, &method(BEVEL, key, &m.descriptor), base, class)?
                .context("soft bevel")?;
            c.extend((0..=args).map(LocalGet));
            c.push(Call(init));
        }
        (ETCH, "<init>") => {
            put!(
                "etchType",
                "I",
                if args % 2 == 1 {
                    LocalGet(1)
                } else {
                    I32Const(1)
                }
            );
            if args >= 2 {
                put!("highlight", color, LocalGet(args - 1));
                put!("shadow", color, LocalGet(args));
            }
        }
        (BEVEL, "getBevelType") => get!("bevelType", "I"),
        (ETCH, "getEtchType") => get!("etchType", "I"),
        (BEVEL | SOFT | ETCH, "isBorderOpaque") => c.push(I32Const(i32::from(name != SOFT))),
        (BEVEL | SOFT | ETCH, "getBorderInsets") => {
            nonnull(2, l, &mut c);
            let insets = l.classes.load(AWT_INSETS)?;
            for side in SIDES {
                let dst = slot(l, class, m, AWT_INSETS, side, "I")?;
                c.extend([
                    LocalGet(2),
                    cast(insets),
                    I32Const(if name == SOFT { 3 } else { 2 }),
                    store(insets, dst),
                ]);
            }
            c.push(LocalGet(2));
        }
        (BEVEL | ETCH, _) if key.ends_with("Color") => {
            let properties = if name == ETCH {
                &ETCH_COLORS[..]
            } else {
                &BEVEL_COLORS[..]
            };
            let (prop, _) = properties
                .iter()
                .find(|(_, getter)| key == *getter)
                .context("border color")?;
            if args == 0 {
                get!(prop, color)
            } else {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    Call(function!(name, key, COLOR_GET)),
                    LocalTee(2),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(1),
                    Call(function!("java/awt/Component", "getBackground", COLOR_GET)),
                ]);
                let shade = function!(
                    "java/awt/Color",
                    if key.contains("Highlight") {
                        "brighter"
                    } else {
                        "darker"
                    },
                    COLOR_GET
                );
                c.push(Call(shade));
                if key.contains("Outer") {
                    c.push(Call(shade));
                }
                c.extend([Else, LocalGet(2), End]);
            }
        }
        (BEVEL, "paintBorder") => {
            for (kind, paint) in [(0, "paintRaisedBevel"), (1, "paintLoweredBevel")] {
                get!("bevelType", "I");
                c.extend([I32Const(kind), I32Eq, If(empty)]);
                c.extend((0..=6).map(LocalGet));
                c.extend([Call(function!(BEVEL, paint, PAINT_EDGE)), Return, End]);
            }
        }
        (BEVEL | SOFT | ETCH, _) => {
            let graphics = "java/awt/Graphics";
            if name == SOFT {
                let kind = slot(l, class, m, BEVEL, "bevelType", "I")?;
                field(class, kind, 0, &mut c);
                c.extend([I32Const(1), I32GtU, If(empty), Return, End, I32Const(1)]);
                field(class, kind, 0, &mut c);
            } else if name == ETCH {
                c.push(I32Const(2));
                get!("etchType", "I");
            } else {
                c.extend([I32Const(0), I32Const(i32::from(key == "paintLoweredBevel"))]);
            }
            c.extend((2..=6).map(LocalGet));
            let properties = if name == ETCH {
                &ETCH_COLORS[..]
            } else {
                &BEVEL_COLORS[..]
            };
            for &(_, getter) in properties {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(function!(
                        if name == ETCH { ETCH } else { BEVEL },
                        getter,
                        COLOR_FOR
                    )),
                ]);
            }
            if name == ETCH {
                c.extend([RefNull(NULL_REF), RefNull(NULL_REF)]);
            }
            c.extend([
                RefFunc(function!(graphics, "getColor", COLOR_GET)),
                RefFunc(function!(graphics, "setColor", "(Ljava/awt/Color;)V")),
                RefFunc(function!(graphics, "drawLine", "(IIII)V")),
                Call(l.import(Import::SwingRelief)),
            ]);
        }
        (FACTORY, _) => {
            let (ty, desc) = if key == "createStrokeBorder" {
                (STROKE_BORDER, STROKE_ARGS[args as usize - 1])
            } else if key == "createMatteBorder" {
                (
                    MATTE,
                    MATTE_ARGS[usize::from(m.descriptor.contains("Ljavax/swing/Icon;"))],
                )
            } else if key == "createLineBorder" {
                (LINE, LINE_ARGS[args as usize - 1])
            } else {
                (COMPOUND_BORDER, if args == 0 { "()V" } else { BORDER_PAIR })
            };
            let id = l.allocate(class, ty)?;
            let init = l
                .construct(class, &method(ty, "<init>", desc), id, id)?
                .context("border")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(id), LocalTee(args)]);
            c.extend((0..args).map(LocalGet));
            c.extend([Call(init), LocalGet(args)]);
        }
        (LINE, "createBlackLineBorder" | "createGrayLineBorder") => {
            let black = key == "createBlackLineBorder";
            let cache = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: name.into(),
                        name: if black { "Black" } else { "Gray" }.into(),
                        descriptor: EDGE.into(),
                    },
                    true,
                    true,
                )?
                .index;
            let ty = "java/awt/Color";
            let col = l.allocate(class, ty)?;
            let make = l
                .construct(class, &method(ty, "<init>", "(I)V"), col, col)?
                .context("color")?;
            let id = l.allocate(class, LINE)?;
            let init = l
                .construct(class, &method(LINE, "<init>", LINE_ARGS[0]), id, id)?
                .context("cached border")?;
            locals.extend([PAYLOAD; 2]);
            c.extend([
                GlobalGet(cache),
                RefIsNull,
                If(empty),
                l.new_object(col),
                LocalTee(0),
                I32Const(if black { 0 } else { 0x808080 }),
                Call(make),
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                Call(init),
                LocalGet(1),
                GlobalSet(cache),
                End,
                GlobalGet(cache),
            ]);
        }
        (MATTE, "<init>") => {
            let base = l.classes.load(EMPTY_BORDER)?;
            let desc = if args == 2 {
                "(Ljava/awt/Insets;)V"
            } else {
                "(IIII)V"
            };
            let init = l
                .construct(class, &method(EMPTY_BORDER, "<init>", desc), base, class)?
                .context("matte insets")?;
            c.push(LocalGet(0));
            if args == 1 {
                c.extend((0..4).map(|_| I32Const(-1)))
            } else {
                c.extend((1..args).map(LocalGet));
            }
            c.push(Call(init));
            if m.descriptor.contains("Ljavax/swing/Icon;") {
                put!("tileIcon", TILE_ICON, LocalGet(args));
            } else {
                put!("color", color, LocalGet(args));
            }
        }
        (MATTE, "getMatteColor") => get!("color", color),
        (MATTE, "getTileIcon") => get!("tileIcon", TILE_ICON),
        (MATTE, "isBorderOpaque") => {
            get!("color", color);
            c.extend([RefIsNull, I32Eqz]);
        }
        (MATTE, "getBorderInsets") => {
            let insets = l.classes.load(AWT_INSETS)?;
            if args == 0 {
                let id = l.allocate(class, AWT_INSETS)?;
                let init = l
                    .construct(class, &method(AWT_INSETS, "<init>", "(IIII)V"), id, id)?
                    .context("matte insets")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(id),
                    LocalTee(1),
                    I32Const(0),
                    I32Const(0),
                    I32Const(0),
                    I32Const(0),
                    Call(init),
                    LocalGet(0),
                    RefNull(NULL_REF),
                    LocalGet(1),
                    Call(function!(MATTE, key, FILL_INSETS)),
                ]);
            } else {
                nonnull(2, l, &mut c);
                locals.extend([ValType::I32; 2]);
                get!("tileIcon", TILE_ICON);
                c.extend([RefIsNull, I32Eqz]);
                for side in SIDES {
                    field(
                        class,
                        slot(l, class, m, EMPTY_BORDER, side, "I")?,
                        0,
                        &mut c,
                    );
                    c.extend([I32Const(-1), I32Eq, I32And]);
                }
                c.push(If(empty));
                for (getter, local) in [("getIconWidth", 3), ("getIconHeight", 4)] {
                    get!("tileIcon", TILE_ICON);
                    c.extend([
                        Call(l.virtual_call(class, &method(ICON, getter, "()I"), true)?.0),
                        LocalSet(local),
                    ]);
                }
                for (index, side) in SIDES.into_iter().enumerate() {
                    c.extend([
                        LocalGet(2),
                        cast(insets),
                        LocalGet(if index % 2 == 0 { 4 } else { 3 }),
                        store(insets, slot(l, class, m, AWT_INSETS, side, "I")?),
                    ]);
                }
                c.extend([
                    LocalGet(2),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    Call(
                        l.special_call(class, &method(EMPTY_BORDER, key, FILL_INSETS), false)?
                            .0,
                    ),
                ]);
            }
        }
        (MATTE, "paintBorder") => {
            let graphics = "java/awt/Graphics";
            let insets = l.classes.load(AWT_INSETS)?;
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(function!(ABSTRACT_BORDER, "getBorderInsets", GET_INSETS)),
                LocalSet(7),
            ]);
            get!("tileIcon", TILE_ICON);
            c.extend([
                LocalTee(8),
                RefIsNull,
                I32Eqz,
                If(empty),
                LocalGet(8),
                Call(
                    l.virtual_call(class, &method(ICON, "getIconWidth", "()I"), true)?
                        .0,
                ),
                LocalTee(9),
                I32Const(-1),
                I32Eq,
                If(empty),
            ]);
            let id = l.allocate(class, "java/awt/Color")?;
            let init = l
                .construct(class, &method("java/awt/Color", "<init>", "(I)V"), id, id)?
                .context("matte fallback color")?;
            c.extend([
                l.new_object(id),
                LocalTee(10),
                I32Const(0x808080),
                Call(init),
            ]);
            put!("color", color, LocalGet(10));
            c.push(Else);
            put!("color", color, RefNull(NULL_REF));
            c.extend([End, End]);
            get!("color", color);
            c.extend([
                LocalTee(10),
                RefIsNull,
                If(empty),
                LocalGet(8),
                RefIsNull,
                If(empty),
                Return,
                End,
                LocalGet(2),
                LocalGet(1),
                LocalGet(8),
            ]);
            for tile in [true, false] {
                c.extend((3..=6).map(LocalGet));
                for side in SIDES {
                    field(insets, slot(l, class, m, AWT_INSETS, side, "I")?, 7, &mut c);
                }
                if tile {
                    c.extend([
                        LocalGet(9),
                        LocalGet(8),
                        Call(
                            l.virtual_call(class, &method(ICON, "getIconHeight", "()I"), true)?
                                .0,
                        ),
                        RefFunc(function!(graphics, "create", "(IIII)Ljava/awt/Graphics;")),
                        RefFunc(
                            l.virtual_call(
                                class,
                                &method(
                                    ICON,
                                    "paintIcon",
                                    "(Ljava/awt/Component;Ljava/awt/Graphics;II)V",
                                ),
                                true,
                            )?
                            .0,
                        ),
                        RefFunc(function!(graphics, "dispose", "()V")),
                        Call(l.import(Import::SwingTile)),
                        Else,
                        LocalGet(2),
                        LocalGet(10),
                    ]);
                } else {
                    c.extend([
                        RefFunc(function!(graphics, "getColor", "()Ljava/awt/Color;")),
                        RefFunc(function!(graphics, "setColor", "(Ljava/awt/Color;)V")),
                        RefFunc(function!(graphics, "fillRect", "(IIII)V")),
                        Call(l.import(Import::SwingMatte)),
                        End,
                    ]);
                }
            }
        }
        (LINE, "<init>") => {
            put!("lineColor", color, LocalGet(1));
            put!(
                "thickness",
                "I",
                if args >= 2 { LocalGet(2) } else { I32Const(1) }
            );
            if args == 3 {
                put!("roundedCorners", "Z", LocalGet(3));
            }
        }
        (LINE, "getLineColor") => get!("lineColor", color),
        (LINE, "getThickness") => get!("thickness", "I"),
        (LINE, "getRoundedCorners" | "isBorderOpaque") => {
            get!("roundedCorners", "Z");
            if key == "isBorderOpaque" {
                c.push(I32Eqz);
            }
        }
        (LINE, "getBorderInsets") => {
            nonnull(2, l, &mut c);
            let insets = l.classes.load(AWT_INSETS)?;
            for side in SIDES {
                let dst = slot(l, class, m, AWT_INSETS, side, "I")?;
                c.extend([LocalGet(2), cast(insets)]);
                get!("thickness", "I");
                c.push(store(insets, dst));
            }
            c.push(LocalGet(2));
        }
        (LINE, "paintBorder") => {
            let graphics = "java/awt/Graphics";
            let g2 = "java/awt/Graphics2D";
            let path = "java/awt/geom/Path2D$Float";
            let round = "java/awt/geom/RoundRectangle2D$Float";
            let p = l.allocate(class, path)?;
            let init = l
                .construct(class, &method(path, "<init>", "(I)V"), p, p)?
                .context("outline")?;
            let r = l.allocate(class, round)?;
            let shape = l
                .construct(class, &method(round, "<init>", "(FFFFFF)V"), r, r)?
                .context("contour")?;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(g2)?)),
                If(empty),
                l.new_object(p),
                LocalTee(7),
                I32Const(0),
                Call(init),
                LocalGet(2),
            ]);
            get!("lineColor", color);
            get!("thickness", "I");
            get!("roundedCorners", "Z");
            c.extend((3..=7).map(LocalGet));
            c.extend([
                l.new_object(r),
                l.new_object(r),
                RefFunc(shape),
                RefFunc(function!(
                    "java/awt/geom/Path2D",
                    "append",
                    "(Ljava/awt/Shape;Z)V"
                )),
                RefFunc(function!(graphics, "getColor", "()Ljava/awt/Color;")),
                RefFunc(function!(graphics, "setColor", "(Ljava/awt/Color;)V")),
                RefFunc(function!(g2, "fill", "(Ljava/awt/Shape;)V")),
                Call(l.import(Import::SwingLinePaint)),
                End,
            ]);
        }
        (COMPOUND_BORDER, "<init>") => {
            if args == 2 {
                put!("outsideBorder", EDGE, LocalGet(1));
                put!("insideBorder", EDGE, LocalGet(2));
            }
        }
        (COMPOUND_BORDER, "getInsideBorder") => get!("insideBorder", EDGE),
        (COMPOUND_BORDER, "getOutsideBorder") => get!("outsideBorder", EDGE),
        (COMPOUND_BORDER, "isBorderOpaque") => {
            locals.push(PAYLOAD);
            for prop in ["outsideBorder", "insideBorder"] {
                get!(prop, EDGE);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(empty),
                    LocalGet(1),
                    Call(function!(BORDER, key, "()Z")),
                    I32Eqz,
                    If(empty),
                    I32Const(0),
                    Return,
                    End,
                    End,
                ]);
            }
            c.push(I32Const(1));
        }
        (COMPOUND_BORDER, "paintBorder" | "getBorderInsets") => {
            get!("outsideBorder", EDGE);
            get!("insideBorder", EDGE);
            c.push(LocalGet(1));
            if args == 2 {
                nonnull(2, l, &mut c);
                c.extend([RefNull(NULL_REF), LocalGet(2)]);
                c.extend((0..4).map(|_| I32Const(0)));
            } else {
                c.extend([LocalGet(2), RefNull(NULL_REF)]);
                c.extend((3..=6).map(LocalGet));
            }
            for side in SIDES {
                c.push(I32Const(slot(l, class, m, AWT_INSETS, side, "I")? as i32));
            }
            c.extend([
                RefFunc(function!(BORDER, "getBorderInsets", GET_INSETS)),
                RefFunc(function!(BORDER, "paintBorder", PAINT_EDGE)),
                Call(l.import(Import::SwingCompoundEdge)),
            ]);
            if args == 2 {
                c.push(LocalGet(2));
            }
        }
        _ => bail!("unexpected border method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
