//! Route icon measurements through the actual SynthContext, including
//! measurements made by the shared compound-label layout algorithm.
use super::*;
use s::graphics as g;
const SYNTH_ICON: &str = "javax/swing/plaf/synth/SynthIcon";
const ICON: &str = "javax/swing/Icon";
const RECT: &str = "java/awt/Rectangle";
const G: &str = "java/awt/Graphics";
const FM: &str = "java/awt/FontMetrics";
const METRICS: &str = "(Ljava/awt/Font;)Ljava/awt/FontMetrics;";
const HEIGHT: &str = "(Ljavax/swing/plaf/synth/SynthContext;)I";
const I: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    if n == g::WRAPPER || !matches!(k, "paintIcon" | "getIconHeight" | "getIconWidth") {
        nonnull(0, l, &mut c);
    }
    ops!(l, class, m, n, c);
    macro_rules! iface {
        ($name:expr,$key:expr,$sig:expr) => {
            Call(l.virtual_call(class, &method($name, $key, $sig), true)?.0)
        };
    }
    macro_rules! rect {
        ($id:expr,$key:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $key, "I")?,
                $id,
                &mut c,
            )
        };
    }
    macro_rules! component {
        () => {
            c.extend([
                LocalGet(1),
                call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
            ])
        };
    }
    match k {
        "<init>" => {
            if n == g::WRAPPER {
                put!("icon", "Ljavax/swing/plaf/synth/SynthIcon;", LocalGet(1));
                put!(
                    "context",
                    "Ljavax/swing/plaf/synth/SynthContext;",
                    LocalGet(2)
                );
            }
        }
        "getIconWidth" | "getIconHeight" | "paintIcon" if n == g::WRAPPER => {
            get!("icon", "Ljavax/swing/plaf/synth/SynthIcon;");
            get!("context", "Ljavax/swing/plaf/synth/SynthContext;");
            if k == "paintIcon" {
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(0),
                    call!(n, "getIconWidth", "()I"),
                    LocalGet(0),
                    call!(n, "getIconHeight", "()I"),
                    iface!(SYNTH_ICON, k, s::PAINT_BOUNDARY),
                ]);
            } else {
                c.push(iface!(SYNTH_ICON, k, HEIGHT));
            }
        }
        "getIconWidth" | "getIconHeight" | "paintIcon" => {
            let paint = k == "paintIcon";
            c.extend([LocalGet(0), RefIsNull, If(EMPTY)]);
            if !paint {
                c.push(I32Const(0));
            }
            c.extend([
                Return,
                End,
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SYNTH_ICON)?)),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
            ]);
            if paint {
                c.extend((2..=6).map(LocalGet));
                c.push(iface!(SYNTH_ICON, k, s::PAINT_BOUNDARY));
            } else {
                c.push(iface!(SYNTH_ICON, k, HEIGHT));
            }
            c.extend([Return, End, LocalGet(0)]);
            if paint {
                component!();
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    iface!(ICON, k, "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"),
                ]);
            } else {
                c.push(iface!(ICON, k, "()I"));
            }
        }
        "computeStringWidth" => c.extend([
            LocalGet(3),
            LocalGet(4),
            call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
        ]),
        "getMaximumCharHeight" => {
            locals.push(PAYLOAD);
            component!();
            c.extend([
                LocalGet(1),
                call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                LocalGet(1),
                call!(s::STYLE, "getFont", s::GET_FONT),
                call!(AWT, "getFontMetrics", METRICS),
                LocalTee(2),
                call!(FM, "getAscent", "()I"),
                LocalGet(2),
                call!(FM, "getDescent", "()I"),
                I32Add,
            ]);
        }
        "drawLine" if d == g::LINE => {
            c.extend((3..=7).map(LocalGet));
            c.push(call!(G, "drawLine", "(IIII)V"));
        }
        "drawLine" => {
            c.extend([
                lit!("dashed"),
                LocalGet(8),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                If(EMPTY),
            ]);
            c.extend((0..=7).map(LocalGet));
            c.extend([call!(n, k, g::LINE), Return, End]);
            for (fixed, start, end) in [(4, 5, 7), (5, 4, 6)] {
                c.extend([
                    LocalGet(fixed),
                    LocalGet(fixed + 2),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(start),
                    LocalGet(start),
                    I32Const(2),
                    I32RemS,
                    I32Add,
                    LocalSet(start),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(start),
                    LocalGet(end),
                    I32GtS,
                    BrIf(1),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(5),
                    LocalGet(4),
                    LocalGet(5),
                    call!(G, "drawLine", "(IIII)V"),
                    LocalGet(start),
                    I32Const(i32::MAX - 2),
                    I32GtS,
                    BrIf(1),
                    LocalGet(start),
                    I32Const(2),
                    I32Add,
                    LocalSet(start),
                    Br(0),
                    End,
                    End,
                    Return,
                    End,
                ]);
            }
        }
        "layoutText" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, g::WRAPPER)?;
            let ctor = l
                .construct(class, &method(g::WRAPPER, "<init>", g::INIT), ty, ty)?
                .context("Synth icon measurement wrapper")?;
            c.extend([
                LocalGet(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SYNTH_ICON)?)),
                If(EMPTY),
                l.new_object(ty),
                LocalTee(13),
                LocalGet(4),
                LocalGet(1),
                Call(ctor),
                LocalGet(13),
                LocalSet(4),
                End,
            ]);
            component!();
            c.extend([2, 3, 4, 6, 5, 8, 7, 9, 10, 11, 12].map(LocalGet));
            c.push(static_call!(
                "javax/swing/SwingUtilities",
                "layoutCompoundLabel",
                unjw_swing::api::label_layout::WITH_COMPONENT
            ));
        }
        "paintText" if d == g::BOUNDS => {
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2), LocalGet(3)]);
            rect!(4, "x");
            rect!(4, "y");
            c.extend([LocalGet(5), call!(n, k, g::TEXT)]);
        }
        "paintText" if d == g::TEXT => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(3),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(5),
                LocalGet(2),
                call!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                LocalTee(7),
                call!(FM, "getAscent", "()I"),
                I32Add,
                LocalSet(5),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                call!(G, "drawString", "(Ljava/lang/String;II)V"),
                LocalGet(6),
                LocalGet(3),
                call!(STRING, "length", "()I"),
                I32LtU,
                If(EMPTY),
                LocalGet(4),
                LocalGet(7),
                LocalGet(3),
                I32Const(0),
                LocalGet(6),
                call!(STRING, "substring", "(II)Ljava/lang/String;"),
                call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
                I32Add,
                LocalSet(8),
                LocalGet(2),
                LocalGet(8),
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalGet(7),
                LocalGet(3),
                LocalGet(6),
                call!(STRING, "charAt", "(I)C"),
                call!(FM, "charWidth", "(C)I"),
                I32Const(1),
                call!(G, "fillRect", "(IIII)V"),
                End,
            ]);
        }
        "paintText" | "getMinimumSize" | "getPreferredSize" | "getMaximumSize" => {
            let paint = k == "paintText";
            // Share one set of bounds for both measurement and rendering.
            if !paint {
                locals.push(I);
            }
            locals.extend([
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I,
            ]);
            let rect_ty = l.allocate(class, RECT)?;
            let ctor = l
                .construct(class, &method(RECT, "<init>", "()V"), rect_ty, rect_ty)?
                .context("text bounds")?;
            component!();
            c.extend([
                LocalTee(12),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(13),
            ]);
            for idx in [14, 15, 16] {
                c.extend([l.new_object(rect_ty), LocalTee(idx), Call(ctor)]);
            }
            let insets = "java/awt/Insets";
            let inset_ty = l.classes.load(insets)?;
            for (x, a, b, w, getter, total) in [
                ("x", "left", "right", "width", "getWidth", 19),
                ("y", "top", "bottom", "height", "getHeight", 20),
            ] {
                c.extend([LocalGet(14), cast(rect_ty)]);
                field(
                    inset_ty,
                    read_slot(l, class, m, insets, a, "I")?,
                    13,
                    &mut c,
                );
                c.push(store(rect_ty, slot(l, class, m, RECT, x, "I")?));
                rect!(14, x);
                field(
                    inset_ty,
                    read_slot(l, class, m, insets, b, "I")?,
                    13,
                    &mut c,
                );
                c.extend([I32Add, LocalSet(total), LocalGet(14), cast(rect_ty)]);
                if paint {
                    c.extend([
                        LocalGet(12),
                        call!(AWT, getter, "()I"),
                        LocalGet(total),
                        I32Sub,
                    ]);
                } else {
                    c.push(I32Const(32767));
                }
                c.push(store(rect_ty, slot(l, class, m, RECT, w, "I")?));
            }
            if paint {
                c.extend([
                    LocalGet(2),
                    call!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                ]);
            } else {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    LocalSet(3),
                    LocalGet(12),
                    call!(AWT, "getFont", "()Ljava/awt/Font;"),
                    LocalSet(2),
                    End,
                    LocalGet(12),
                    LocalGet(2),
                    call!(AWT, "getFontMetrics", METRICS),
                ]);
            }
            c.extend([
                LocalSet(17),
                LocalGet(0),
                LocalGet(1),
                LocalGet(17),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                LocalGet(8),
                LocalGet(14),
                LocalGet(15),
                LocalGet(16),
                LocalGet(9),
                call!(n, "layoutText", g::LAYOUT),
                LocalSet(18),
            ]);
            if paint {
                c.extend([LocalGet(4), LocalGet(1), LocalGet(2)]);
                for key in ["x", "y", "width", "height"] {
                    rect!(15, key);
                    if matches!(key, "x" | "y") {
                        c.extend([LocalGet(11), I32Add]);
                    }
                }
                c.extend([
                    static_call!(n, "paintIcon", g::PAINT_ICON),
                    LocalGet(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(18),
                ]);
                for key in ["x", "y"] {
                    rect!(16, key);
                    c.extend([LocalGet(11), I32Add]);
                }
                c.extend([LocalGet(10), call!(n, "paintText", g::TEXT), End]);
            } else {
                let dim = "java/awt/Dimension";
                let ty = l.allocate(class, dim)?;
                let init = l
                    .construct(class, &method(dim, "<init>", "(II)V"), ty, ty)?
                    .context("synth size")?;
                c.extend([l.new_object(ty), LocalTee(17)]);
                for (pos, span, total) in [("x", "width", 19), ("y", "height", 20)] {
                    for idx in [15, 16] {
                        rect!(idx, pos);
                        rect!(idx, span);
                        c.push(I32Add);
                    }
                    c.push(static_call!("java/lang/Math", "max", "(II)I"));
                    rect!(15, pos);
                    rect!(16, pos);
                    c.extend([
                        static_call!("java/lang/Math", "min", "(II)I"),
                        I32Sub,
                        LocalGet(total),
                        I32Add,
                    ]);
                }
                c.extend([Call(init), LocalGet(17)]);
            }
        }
        _ => bail!("unknown Synth graphics {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
