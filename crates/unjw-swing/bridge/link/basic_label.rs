//! Adapters for application overrides of BasicLabelUI and AWT graphics methods.
use super::*;
use unjw_swing::api::{
    basic_html,
    highlighter::{VIEW, view::CHILD},
};
use unjw_swing::api::{
    component::{COMPONENT, LABEL},
    label_layout::WITH_COMPONENT,
    laf::{BASIC_LABEL, LABEL_DRAW, LABEL_LAYOUT, METAL_LABEL, UI},
};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const G: &str = "java/awt/Graphics";
const STR: &str = "java/lang/String";
const METRICS: &str = "java/awt/FontMetrics";
const RECT: &str = "java/awt/Rectangle";
const INSETS: &str = "java/awt/Insets";
const ICON: &str = "javax/swing/Icon";
const DIM: &str = "java/awt/Dimension";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let name = m.name.as_str();
    macro_rules! invoke {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($ty, $key, $desc), $ty == ICON)?
                    .0,
            )
        };
    }
    macro_rules! read {
        ($ty:expr,$local:expr,$key:expr) => {
            field(
                l.classes.load($ty)?,
                slot(l, class, m, $ty, $key, "I")?,
                $local,
                &mut c,
            )
        };
    }
    macro_rules! make {
        ($ty:expr,$local:expr,$desc:expr,$args:expr) => {{
            let id = l.allocate(class, $ty)?;
            let init = l
                .construct(class, &method($ty, "<init>", $desc), id, id)?
                .context("label UI geometry")?;
            c.extend([l.new_object(id), LocalTee($local)]);
            c.extend($args);
            c.push(Call(init));
        }};
    }
    match name {
        "layoutCL" => {
            c.extend((1..=4).map(LocalGet));
            for getter in [
                "getVerticalAlignment",
                "getHorizontalAlignment",
                "getVerticalTextPosition",
                "getHorizontalTextPosition",
            ] {
                c.extend([LocalGet(1), invoke!(LABEL, getter, "()I")]);
            }
            c.extend([
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                LocalGet(1),
                invoke!(LABEL, "getIconTextGap", "()I"),
                Call(l.call(
                    class,
                    &method(
                        "javax/swing/SwingUtilities",
                        "layoutCompoundLabel",
                        WITH_COMPONENT,
                    ),
                    false,
                )?),
            ]);
        }
        "paintEnabledText" | "paintDisabledText" => {
            let metal = m.class == METAL_LABEL;
            let disabled = name == "paintDisabledText";
            locals.push(ValType::I32);
            c.extend([
                LocalGet(1),
                invoke!(LABEL, "getDisplayedMnemonicIndex", "()I"),
                LocalSet(6),
            ]);
            for step in (0..=i32::from(disabled && !metal)).rev() {
                c.push(LocalGet(2));
                if metal {
                    c.extend([
                        Call(
                            l.string_literal(
                                &"Label.disabledForeground"
                                    .encode_utf16()
                                    .collect::<Vec<_>>(),
                            )
                            .1,
                        ),
                        Call(l.call(
                            class,
                            &method(
                                "javax/swing/UIManager",
                                "getColor",
                                "(Ljava/lang/Object;)Ljava/awt/Color;",
                            ),
                            false,
                        )?),
                    ]);
                } else if disabled {
                    c.extend([
                        LocalGet(1),
                        invoke!(AWT, "getBackground", "()Ljava/awt/Color;"),
                        invoke!(
                            "java/awt/Color",
                            if step == 1 { "brighter" } else { "darker" },
                            "()Ljava/awt/Color;"
                        ),
                    ]);
                } else {
                    c.extend([
                        LocalGet(1),
                        invoke!(AWT, "getForeground", "()Ljava/awt/Color;"),
                    ]);
                }
                c.extend([
                    invoke!(G, "setColor", "(Ljava/awt/Color;)V"),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(2),
                    invoke!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                    LocalGet(4),
                    I32Const(step),
                    I32Add,
                    LocalGet(5),
                    I32Const(step),
                    I32Add,
                    LocalGet(6),
                    LocalGet(3),
                    invoke!(STR, "length", "()I"),
                ]);
                for (ty, key, d) in [
                    (G, "drawString", "(Ljava/lang/String;II)V"),
                    (STR, "substring", "(II)Ljava/lang/String;"),
                    (STR, "charAt", "(I)C"),
                    (METRICS, "stringWidth", "(Ljava/lang/String;)I"),
                    (METRICS, "charWidth", "(C)I"),
                    (G, "fillRect", "(IIII)V"),
                ] {
                    c.push(RefFunc(
                        l.virtual_call(class, &method(ty, key, d), false)?.0,
                    ));
                }
                c.push(Call(l.import(Import::SwingUnderline)));
            }
        }
        "getMinimumSize" | "getMaximumSize" => {
            locals.extend([PAYLOAD; 2]);
            let dim = l.classes.load(DIM)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                invoke!(BASIC_LABEL, "getPreferredSize", &m.descriptor),
                LocalSet(2),
                LocalGet(1),
                Call(
                    l.string_literal(&"html".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                invoke!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                cast(dim),
            ]);
            read!(DIM, 2, "width");
            c.extend([
                F32ConvertI32S,
                LocalGet(3),
                I32Const(0),
                invoke!(
                    VIEW,
                    if name == "getMinimumSize" {
                        "getMinimumSpan"
                    } else {
                        "getMaximumSpan"
                    },
                    "(I)F"
                ),
                LocalGet(3),
                I32Const(0),
                invoke!(VIEW, "getPreferredSpan", "(I)F"),
                F32Sub,
                F32Add,
                I32TruncSatF32S,
                store(dim, slot(l, class, m, DIM, "width", "I")?),
                End,
                LocalGet(2),
            ]);
        }
        "getBaselineResizeBehavior" => {
            let kind =
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::BaselineResizeBehavior);
            let id = l.classes.load_builtin(kind);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(UI, name, &m.descriptor), false)?
                        .0,
                ),
                Drop,
                Call(l.initialize(id)),
                LocalGet(1),
                Call(
                    l.string_literal(&"html".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                invoke!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                RefIsNull,
                If(EMPTY),
            ]);
            locals.push(ValType::I32);
            c.extend([
                LocalGet(1),
                invoke!(LABEL, "getVerticalAlignment", "()I"),
                LocalSet(2),
            ]);
            for (align, behavior) in [
                (0, "CENTER_OFFSET"),
                (1, "CONSTANT_ASCENT"),
                (3, "CONSTANT_DESCENT"),
            ] {
                c.extend([
                    LocalGet(2),
                    I32Const(align),
                    I32Eq,
                    If(EMPTY),
                    GlobalGet(l.object_constant(kind, behavior).index),
                    Return,
                    End,
                ]);
            }
            c.extend([End, GlobalGet(l.object_constant(kind, "OTHER").index)]);
        }
        "paint" | "getPreferredSize" | "getBaseline" => {
            let painting = name == "paint";
            let sizing = name == "getPreferredSize";
            let label = if painting { 2 } else { 1 };
            let start = l.signature(&m.descriptor)?.params.len() as u32 + 1;
            let [
                text,
                icon,
                insets,
                font,
                fm,
                view,
                image,
                caption,
                clipped,
                result,
                dx,
                dy,
                w,
                h,
            ] = std::array::from_fn(|i| start + i as u32);
            locals.extend([PAYLOAD; 10]);
            locals.extend([ValType::I32; 4]);
            let html = h + 1;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(label),
                Call(
                    l.string_literal(&"html".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                invoke!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalSet(html),
            ]);
            if name == "getBaseline" {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    Call(
                        l.special_call(class, &method(UI, name, &m.descriptor), false)?
                            .0,
                    ),
                    Drop,
                ]);
            }
            c.extend([
                LocalGet(label),
                invoke!(LABEL, "getText", "()Ljava/lang/String;"),
                LocalSet(text),
            ]);
            if name == "getBaseline" {
                c.extend([
                    LocalGet(text),
                    RefIsNull,
                    If(EMPTY),
                    I32Const(-1),
                    Return,
                    End,
                    LocalGet(text),
                    invoke!(STR, "isEmpty", "()Z"),
                    If(EMPTY),
                    I32Const(-1),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(label),
                invoke!(AWT, "isEnabled", "()Z"),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(label),
                invoke!(LABEL, "getIcon", "()Ljavax/swing/Icon;"),
                Else,
                LocalGet(label),
                invoke!(LABEL, "getDisabledIcon", "()Ljavax/swing/Icon;"),
                End,
                LocalSet(icon),
            ]);
            if painting {
                c.extend([
                    LocalGet(text),
                    RefIsNull,
                    LocalGet(icon),
                    RefIsNull,
                    I32And,
                    If(EMPTY),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(label),
                RefNull(NULL_REF),
                invoke!(
                    COMPONENT,
                    "getInsets",
                    "(Ljava/awt/Insets;)Ljava/awt/Insets;"
                ),
                LocalSet(insets),
            ]);
            for (a, b, out) in [("left", "right", dx), ("top", "bottom", dy)] {
                read!(INSETS, insets, a);
                read!(INSETS, insets, b);
                c.extend([I32Add, LocalSet(out)]);
            }
            if painting {
                c.extend([LocalGet(1), invoke!(G, "getFont", "()Ljava/awt/Font;")]);
            } else {
                c.extend([
                    LocalGet(label),
                    invoke!(AWT, "getFont", "()Ljava/awt/Font;"),
                ]);
            }
            c.push(LocalSet(font));
            if sizing {
                c.extend([
                    LocalGet(text),
                    RefIsNull,
                    LocalGet(font),
                    RefIsNull,
                    I32Or,
                    If(EMPTY),
                    LocalGet(icon),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                ]);
                for (getter, out) in [("getIconWidth", dx), ("getIconHeight", dy)] {
                    c.extend([
                        LocalGet(icon),
                        invoke!(ICON, getter, "()I"),
                        LocalGet(out),
                        I32Add,
                        LocalSet(out),
                    ]);
                }
                c.push(End);
                make!(DIM, result, "(II)V", [LocalGet(dx), LocalGet(dy)]);
                c.extend([LocalGet(result), Return, End]);
            } else if !painting {
                c.extend([
                    LocalGet(font),
                    RefIsNull,
                    If(EMPTY),
                    I32Const(-1),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(label),
                LocalGet(font),
                invoke!(
                    AWT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                LocalSet(fm),
            ]);
            if sizing {
                c.extend([
                    LocalGet(html),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(basic_html::RENDERER)?)),
                    If(EMPTY),
                    LocalGet(label),
                    invoke!(AWT, "getWidth", "()I"),
                    LocalGet(dx),
                    I32Sub,
                    LocalSet(w),
                    LocalGet(icon),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(label),
                    invoke!(LABEL, "getHorizontalTextPosition", "()I"),
                    If(EMPTY),
                    LocalGet(w),
                    LocalGet(icon),
                    invoke!(ICON, "getIconWidth", "()I"),
                    LocalGet(label),
                    invoke!(LABEL, "getIconTextGap", "()I"),
                    I32Add,
                    I32Sub,
                    LocalSet(w),
                    End,
                    End,
                    LocalGet(w),
                    I32Const(0),
                    I32GtS,
                    If(EMPTY),
                    LocalGet(html),
                    I32Const(0),
                    invoke!(VIEW, "getView", CHILD),
                    LocalGet(w),
                    F32ConvertI32S,
                    LocalGet(html),
                    I32Const(0),
                    invoke!(VIEW, "getPreferredSpan", "(I)F"),
                    F32Min,
                    LocalGet(label),
                    invoke!(AWT, "getHeight", "()I"),
                    LocalGet(dy),
                    I32Sub,
                    F32ConvertI32S,
                    I32Const(0),
                    F32ConvertI32S,
                    F32Max,
                    invoke!(VIEW, "setSize", "(FF)V"),
                    End,
                    End,
                ]);
            }
            make!(RECT, view, "()V", []);
            make!(RECT, image, "()V", []);
            make!(RECT, caption, "()V", []);
            c.push(LocalGet(view));
            if sizing {
                c.extend([LocalGet(dx), LocalGet(dy), I32Const(32767), I32Const(32767)]);
            } else {
                read!(INSETS, insets, "left");
                read!(INSETS, insets, "top");
                for (getter, param, edge) in [("getWidth", 2, dx), ("getHeight", 3, dy)] {
                    if painting {
                        c.extend([LocalGet(label), invoke!(AWT, getter, "()I")]);
                    } else {
                        c.push(LocalGet(param));
                    }
                    c.extend([LocalGet(edge), I32Sub]);
                }
            }
            c.extend([
                invoke!(RECT, "setBounds", "(IIII)V"),
                LocalGet(0),
                LocalGet(label),
                LocalGet(fm),
                LocalGet(text),
                LocalGet(icon),
                LocalGet(view),
                LocalGet(image),
                LocalGet(caption),
                invoke!(BASIC_LABEL, "layoutCL", LABEL_LAYOUT),
                LocalSet(clipped),
            ]);
            if sizing {
                for rect in [image, caption] {
                    for k in ["x", "y", "width", "height"] {
                        read!(RECT, rect, k);
                    }
                }
                c.extend([
                    LocalGet(dx),
                    LocalGet(dy),
                    Call(l.import(Import::SwingLabelSize)),
                    LocalSet(h),
                    LocalSet(w),
                ]);
                make!(DIM, result, "(II)V", [LocalGet(w), LocalGet(h)]);
                c.push(LocalGet(result));
            } else if painting {
                c.extend([
                    LocalGet(html),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(icon),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(icon),
                    LocalGet(label),
                    LocalGet(1),
                ]);
                read!(RECT, image, "x");
                read!(RECT, image, "y");
                c.extend([
                    invoke!(
                        ICON,
                        "paintIcon",
                        "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
                    ),
                    End,
                    LocalGet(text),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(html),
                    LocalGet(1),
                    LocalGet(caption),
                    invoke!(VIEW, "paint", unjw_swing::api::text_views::PAINT),
                    End,
                    Return,
                    End,
                ]);
                c.extend([
                    LocalGet(0),
                    LocalGet(label),
                    LocalGet(1),
                    LocalGet(icon),
                    LocalGet(text),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    RefNull(NULL_REF),
                    Else,
                    LocalGet(clipped),
                    End,
                    LocalGet(fm),
                ]);
                for rect in [image, caption] {
                    for k in ["x", "y"] {
                        read!(RECT, rect, k);
                    }
                }
                for (ty, key, d) in [
                    (
                        ICON,
                        "paintIcon",
                        "(Ljava/awt/Component;Ljava/awt/Graphics;II)V",
                    ),
                    (AWT, "isEnabled", "()Z"),
                    (METRICS, "getAscent", "()I"),
                    (BASIC_LABEL, "paintDisabledText", LABEL_DRAW),
                    (BASIC_LABEL, "paintEnabledText", LABEL_DRAW),
                ] {
                    c.push(RefFunc(
                        l.virtual_call(class, &method(ty, key, d), ty == ICON)?.0,
                    ));
                }
                c.push(Call(l.import(Import::SwingLabelPaint)));
            } else {
                c.extend([LocalGet(html), RefIsNull, I32Eqz, If(EMPTY), LocalGet(html)]);
                read!(RECT, caption, "width");
                read!(RECT, caption, "height");
                c.extend([
                    Call(l.call(
                        class,
                        &method(basic_html::HTML, "getHTMLBaseline", basic_html::BASELINE),
                        false,
                    )?),
                    LocalTee(h),
                    I32Const(0),
                    I32LtS,
                    If(EMPTY),
                    LocalGet(h),
                    Return,
                    End,
                    LocalGet(h),
                ]);
                read!(RECT, caption, "y");
                c.extend([I32Add, Return, End]);
                read!(RECT, caption, "y");
                c.extend([LocalGet(fm), invoke!(METRICS, "getAscent", "()I"), I32Add]);
            }
        }
        _ => bail!("unknown label delegate {name}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
