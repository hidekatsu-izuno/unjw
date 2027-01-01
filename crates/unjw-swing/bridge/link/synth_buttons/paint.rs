//! Route painting and text geometry through the application's SynthStyle.
use super::*;
const UTILS: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;)Ljavax/swing/plaf/synth/SynthGraphicsUtils;";
const ICON: &str = "()Ljavax/swing/Icon;";
const RECT: &str = "java/awt/Rectangle";
const INSETS: &str = "java/awt/Insets";
const CONTAINER: &str = "java/awt/Container";
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == MODEL)?.0)
        };
    }
    macro_rules! style {
        ($ctx:expr) => {
            c.extend([
                LocalGet($ctx),
                call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                LocalGet($ctx),
            ])
        };
    }
    macro_rules! color {
        ($ctx:expr,$key:expr,$g:expr) => {{
            let ty = l.classes.load(sy::COLOR)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: sy::COLOR.into(),
                        name: $key.into(),
                        descriptor: sy::COLOR_REF.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.push(LocalGet($g));
            style!($ctx);
            c.extend([
                Call(l.initialize(ty)),
                GlobalGet(idx),
                call!(sy::STYLE, "getColor", sy::GET_COLOR),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
            ]);
        }};
    }
    macro_rules! dims {
        ($button:expr) => {
            c.extend([
                I32Const(0),
                I32Const(0),
                LocalGet($button),
                call!(AWT, "getWidth", "()I"),
                LocalGet($button),
                call!(AWT, "getHeight", "()I"),
            ])
        };
    }
    match k {
        "update" | "paint" if d == b::PAINT => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(UI, "getContext", t::GET_CONTEXT),
                LocalSet(3),
            ]);
            if k == "update" {
                c.extend([
                    LocalGet(2),
                    call!("javax/swing/JComponent", "isOpaque", "()Z"),
                    If(E),
                ]);
                color!(3, "BACKGROUND", 1);
                c.push(LocalGet(1));
                dims!(2);
                c.extend([
                    call!(G, "fillRect", "(IIII)V"),
                    End,
                    LocalGet(0),
                    LocalGet(3),
                    LocalGet(1),
                    LocalGet(2),
                    call!(UI, "paintBackground", sb::BACKGROUND),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(3),
                LocalGet(1),
                call!(UI, "paint", t::PAINT_CONTEXT),
            ]);
        }
        "paintBackground" | "paintBorder" => {
            let border = k == "paintBorder";
            let painter = if border { 7 } else { 4 };
            locals.push(PAYLOAD);
            if !border && matches!(n, sb::BUTTON | sb::TOGGLE) {
                c.extend([
                    LocalGet(3),
                    call!(B, "isContentAreaFilled", "()Z"),
                    I32Eqz,
                    If(E),
                    Return,
                    End,
                ]);
            }
            style!(1);
            c.extend([
                call!(sy::STYLE, "getPainter", sy::GET_PAINTER),
                LocalTee(painter),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(painter),
                LocalGet(1),
                LocalGet(2),
            ]);
            if border {
                c.extend((3..=6).map(LocalGet));
            } else {
                dims!(3);
            }
            c.push(call!(
                sy::PAINTER,
                &format!("paint{}{}", sb::prefix(n), &k[5..]),
                t::PAINT_BOUNDARY
            ));
        }
        "paint" | "getPreferredSize" | "getMinimumSize" | "getMaximumSize" | "getBaseline" => {
            let label = n == unjw_swing::api::synth_labels::LABEL;
            let component = if label {
                unjw_swing::api::component::LABEL
            } else {
                B
            };
            let paint = k == "paint";
            let baseline = k == "getBaseline";
            let (ctx, button) = if paint {
                (1, 3)
            } else if baseline {
                (4, 1)
            } else {
                (2, 1)
            };
            if paint {
                locals.extend([PAYLOAD; 2]);
                c.extend([
                    LocalGet(1),
                    call!(sy::CONTEXT, "getComponent", sy::GET_COMPONENT),
                    LocalSet(button),
                ]);
                color!(1, "TEXT_FOREGROUND", 2);
                c.push(LocalGet(2));
                style!(1);
                c.extend([
                    call!(sy::STYLE, "getFont", sy::GET_FONT),
                    call!(G, "setFont", "(Ljava/awt/Font;)V"),
                ]);
            } else {
                locals.push(PAYLOAD);
                if baseline {
                    c.extend((0..=3).map(LocalGet));
                    c.extend([
                        Call(l.special_call(class, &method(laf::UI, k, d), false)?.0),
                        Drop,
                        LocalGet(1),
                        call!(component, "getText", b::PREFIX),
                        RefIsNull,
                        If(E),
                        I32Const(-1),
                        Return,
                        End,
                        LocalGet(1),
                        call!(component, "getText", b::PREFIX),
                        call!(STR, "isEmpty", "()Z"),
                        If(E),
                        I32Const(-1),
                        Return,
                        End,
                    ]);
                } else if !label {
                    c.extend([
                        LocalGet(1),
                        call!(CONTAINER, "getComponentCount", "()I"),
                        If(E),
                        LocalGet(1),
                        call!(CONTAINER, "getLayout", "()Ljava/awt/LayoutManager;"),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        RefNull(NULL_REF),
                        Return,
                        End,
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(n, "getContext", t::GET_CONTEXT),
                    LocalSet(ctx),
                ]);
            }
            let (insets, fm, view, image, caption) = (5, 6, 7, 8, 9);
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
            if baseline {
                locals.extend([PAYLOAD; 5]);
                c.extend([
                    LocalGet(1),
                    call!("javax/swing/JComponent", "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(insets),
                    LocalGet(1),
                ]);
                style!(ctx);
                c.extend([
                    call!(sy::STYLE, "getFont", sy::GET_FONT),
                    call!(
                        AWT,
                        "getFontMetrics",
                        "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                    ),
                    LocalSet(fm),
                ]);
                let id = l.allocate(class, RECT)?;
                let ctor = l
                    .construct(class, &method(RECT, "<init>", "()V"), id, id)?
                    .context("Synth label bounds")?;
                for i in [view, image, caption] {
                    c.extend([l.new_object(id), LocalTee(i), Call(ctor)]);
                }
                c.push(LocalGet(view));
                read!(INSETS, insets, "left");
                read!(INSETS, insets, "top");
                for (a, b, i) in [("left", "right", 2), ("top", "bottom", 3)] {
                    c.push(LocalGet(i));
                    read!(INSETS, insets, a);
                    read!(INSETS, insets, b);
                    c.extend([I32Add, I32Sub]);
                }
                c.push(call!(RECT, "setBounds", "(IIII)V"));
            }
            style!(ctx);
            c.extend([call!(sy::STYLE, "getGraphicsUtils", UTILS), LocalGet(ctx)]);
            if paint {
                c.push(LocalGet(2));
            } else if baseline {
                c.push(LocalGet(fm));
            } else {
                style!(ctx);
                c.push(call!(sy::STYLE, "getFont", sy::GET_FONT));
            }
            c.extend([LocalGet(button), call!(component, "getText", b::PREFIX)]);
            if baseline {
                c.extend([LocalGet(button), call!(component, "getIcon", ICON)]);
            } else if label {
                c.extend([
                    LocalGet(button),
                    call!(AWT, "isEnabled", "()Z"),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(button),
                    call!(component, "getIcon", ICON),
                    Else,
                    LocalGet(button),
                    call!(component, "getDisabledIcon", ICON),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(button),
                    call!(
                        UI,
                        if paint { "getIcon" } else { "getSizingIcon" },
                        sb::ICON
                    ),
                ]);
            }
            for getter in [
                "getHorizontalAlignment",
                "getVerticalAlignment",
                "getHorizontalTextPosition",
                "getVerticalTextPosition",
            ] {
                c.extend([LocalGet(button), call!(component, getter, "()I")]);
            }
            if baseline {
                c.extend([LocalGet(view), LocalGet(image), LocalGet(caption)]);
            }
            c.extend([LocalGet(button), call!(component, "getIconTextGap", "()I")]);
            if baseline {
                c.extend([
                    call!(sy::GRAPHICS, "layoutText", sy::graphics::LAYOUT),
                    Drop,
                ]);
                locals.extend([PAYLOAD, I]);
                c.extend([
                    LocalGet(button),
                    lit(l, "html"),
                    call!(
                        "javax/swing/JComponent",
                        "getClientProperty",
                        "(Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    LocalTee(10),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                ]);
                for dim in ["width", "height"] {
                    read!(RECT, caption, dim);
                    c.extend([I32Const(0), I32LeS, If(E), I32Const(-1), Return, End]);
                }
                c.push(LocalGet(10));
                read!(RECT, caption, "width");
                read!(RECT, caption, "height");
                c.extend([
                    Call(l.call(
                        class,
                        &method(
                            unjw_swing::api::basic_html::HTML,
                            "getHTMLBaseline",
                            unjw_swing::api::basic_html::BASELINE,
                        ),
                        false,
                    )?),
                    LocalTee(11),
                    I32Const(0),
                    I32LtS,
                    If(E),
                    LocalGet(11),
                    Return,
                    End,
                    LocalGet(11),
                ]);
                read!(RECT, caption, "y");
                c.extend([I32Add, Return, End]);
                read!(RECT, caption, "y");
                c.extend([
                    LocalGet(fm),
                    call!("java/awt/FontMetrics", "getAscent", "()I"),
                    I32Add,
                ]);
            } else {
                c.extend([
                    LocalGet(button),
                    call!(component, "getDisplayedMnemonicIndex", "()I"),
                ]);
                if paint && label {
                    c.extend([
                        I32Const(0),
                        call!(sy::GRAPHICS, "paintText", sy::graphics::LABEL),
                    ]);
                } else if paint {
                    c.extend([
                        LocalGet(button),
                        call!(B, "getModel", GET_MODEL),
                        LocalTee(4),
                        call!(MODEL, "isArmed", "()Z"),
                        LocalGet(4),
                        call!(MODEL, "isPressed", "()Z"),
                        I32And,
                        LocalGet(button),
                        call!(B, "getPressedIcon", ICON),
                        RefIsNull,
                        I32And,
                        If(BlockType::Result(I)),
                    ]);
                    style!(ctx);
                    c.extend([
                        LocalGet(0),
                        call!(BASIC, "getPropertyPrefix", b::PREFIX),
                        lit(l, "textShiftOffset"),
                        call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                        I32Const(0),
                        call!(
                            sy::STYLE,
                            "getInt",
                            "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;I)I"
                        ),
                        Else,
                        I32Const(0),
                        End,
                        call!(sy::GRAPHICS, "paintText", sy::graphics::LABEL),
                    ]);
                } else {
                    c.push(call!(sy::GRAPHICS, k, sy::graphics::SIZE));
                }
            }
        }
        _ => bail!("Unknown Synth button method {n}.{k}{d}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
