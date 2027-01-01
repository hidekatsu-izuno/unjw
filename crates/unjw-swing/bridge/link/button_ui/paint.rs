//! Compound-label geometry is shared between measurement, baseline and painting.
use super::*;
use unjw_swing::api::{label_layout::WITH_COMPONENT, laf::UI as BASE};
const G: &str = "java/awt/Graphics";
const METRICS: &str = "java/awt/FontMetrics";
const RECT: &str = "java/awt/Rectangle";
const ICON: &str = "javax/swing/Icon";
const INSETS: &str = "java/awt/Insets";
const DIM: &str = "java/awt/Dimension";
const GET_ICON: &str = "()Ljavax/swing/Icon;";
const COLOR: &str = "()Ljava/awt/Color;";
const DRAW: &str = "(Ljava/awt/Component;Ljava/awt/Graphics;II)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let n = m.class.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, ICON | MODEL))?
                    .0,
            )
        };
    }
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
    macro_rules! new{($t:expr,$i:expr,$d:expr $(,$arg:expr)*)=>{{
    let id=l.allocate(class,$t)?;let ctor=l.construct(class,&method($t,"<init>",$d),id,id)?.context("button bounds")?;
    c.extend([l.new_object(id),LocalTee($i),$($arg,)* Call(ctor)]);
 }}}
    macro_rules! model {
        ($k:expr) => {
            c.extend([
                LocalGet(2),
                call!(B, "getModel", GET_MODEL),
                call!(MODEL, $k, "()Z"),
            ])
        };
    }
    macro_rules! icon {
        ($k:expr) => {
            c.extend([
                LocalGet(2),
                call!(B, $k, GET_ICON),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(5),
                LocalSet(4),
                End,
            ])
        };
    }
    match k {
        "paintFocus" | "paintButtonPressed" => {}
        "paintIcon" => {
            locals.extend([PAYLOAD, PAYLOAD, I, PAYLOAD]);
            let toggle = n == ui::TOGGLE;
            if !toggle {
                c.extend([
                    LocalGet(2),
                    call!(B, "getIcon", GET_ICON),
                    LocalTee(4),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                ]);
                model!("isSelected");
                c.push(If(E));
                icon!("getSelectedIcon");
                c.extend([LocalGet(5), LocalSet(7), End]);
            }
            model!("isEnabled");
            c.extend([I32Eqz, If(E)]);
            model!("isSelected");
            c.push(If(E));
            icon!("getDisabledSelectedIcon");
            if !toggle {
                c.extend([
                    LocalGet(5),
                    RefIsNull,
                    LocalGet(7),
                    RefIsNull,
                    I32And,
                    If(E),
                ]);
                icon!("getDisabledIcon");
                c.push(End);
            }
            c.push(Else);
            icon!("getDisabledIcon");
            c.extend([End, Else]);
            model!("isPressed");
            model!("isArmed");
            c.extend([I32And, If(E)]);
            icon!("getPressedIcon");
            if toggle {
                c.extend([LocalGet(5), RefIsNull, If(E)]);
                icon!("getSelectedIcon");
                c.push(End);
            } else {
                c.extend([
                    LocalGet(5),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    call!(UI, "clearTextShiftOffset", "()V"),
                    End,
                    LocalGet(0),
                    call!(UI, "getTextShiftOffset", "()I"),
                    LocalSet(6),
                ]);
            }
            c.extend([Else, LocalGet(2), call!(B, "isRolloverEnabled", "()Z")]);
            model!("isRollover");
            c.extend([I32And, If(E)]);
            model!("isSelected");
            c.push(If(E));
            icon!("getRolloverSelectedIcon");
            if toggle {
                c.extend([LocalGet(5), RefIsNull, If(E)]);
                icon!("getSelectedIcon");
                c.push(End);
            } else {
                c.extend([
                    LocalGet(5),
                    RefIsNull,
                    LocalGet(7),
                    RefIsNull,
                    I32And,
                    If(E),
                ]);
                icon!("getRolloverIcon");
                c.push(End);
            }
            c.push(Else);
            icon!("getRolloverIcon");
            c.push(End);
            if toggle {
                c.push(Else);
                model!("isSelected");
                c.push(If(E));
                icon!("getSelectedIcon");
                c.push(End);
            }
            c.extend([End, End, End]);
            if toggle {
                c.extend([LocalGet(4), RefIsNull, If(E)]);
                icon!("getIcon");
                c.push(End);
            }
            c.extend([LocalGet(4), LocalGet(2), LocalGet(1)]);
            for key in ["x", "y"] {
                read!(RECT, 3, key);
                c.extend([LocalGet(6), I32Add]);
            }
            c.push(call!(ICON, "paintIcon", DRAW));
        }
        "paintText" if m.descriptor == ui::BUTTON_TEXT => {
            c.extend((0..=4).map(LocalGet));
            c.push(call!(UI, k, ui::TEXT));
        }
        "paintText" => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(1),
                call!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                LocalSet(5),
            ]);
            model!("isEnabled");
            c.push(If(E));
            for step in [0, 1, 2] {
                if step == 1 {
                    c.push(Else);
                }
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(
                        AWT,
                        if step == 0 {
                            "getForeground"
                        } else {
                            "getBackground"
                        },
                        COLOR
                    ),
                ]);
                if step > 0 {
                    c.push(call!(
                        "java/awt/Color",
                        if step == 1 { "brighter" } else { "darker" },
                        COLOR
                    ));
                }
                c.push(call!(G, "setColor", "(Ljava/awt/Color;)V"));
                if step == 0 {
                    c.extend([LocalGet(0), call!(UI, "getTextShiftOffset", "()I")]);
                } else {
                    c.push(I32Const(1 - step));
                }
                c.extend([LocalSet(6), LocalGet(1), LocalGet(4), LocalGet(5)]);
                read!(RECT, 3, "x");
                c.extend([LocalGet(6), I32Add]);
                read!(RECT, 3, "y");
                c.extend([
                    LocalGet(6),
                    I32Add,
                    LocalGet(5),
                    call!(METRICS, "getAscent", "()I"),
                    I32Add,
                    LocalGet(2),
                    call!(B, "getDisplayedMnemonicIndex", "()I"),
                    LocalGet(4),
                    call!(STR, "length", "()I"),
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
            c.push(End);
        }
        "getMinimumSize" | "getMaximumSize" => {
            locals.extend([PAYLOAD; 2]);
            caption::size(l, class, m, &mut c, false)?;
        }
        "getBaselineResizeBehavior" => {
            locals.push(I);
            let kind =
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::BaselineResizeBehavior);
            let id = l.classes.load_builtin(kind);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(BASE, k, &m.descriptor), false)?
                        .0,
                ),
                Drop,
                Call(l.initialize(id)),
            ]);
            caption::view(l, class, &mut c, 1)?;
            c.extend([
                RefIsNull,
                I32Eqz,
                If(E),
                GlobalGet(l.object_constant(kind, "OTHER").index),
                Return,
                End,
                LocalGet(1),
                call!(B, "getVerticalAlignment", "()I"),
                LocalSet(2),
            ]);
            for (a, b) in [
                (0, "CENTER_OFFSET"),
                (1, "CONSTANT_ASCENT"),
                (3, "CONSTANT_DESCENT"),
            ] {
                c.extend([
                    LocalGet(2),
                    I32Const(a),
                    I32Eq,
                    If(E),
                    GlobalGet(l.object_constant(kind, b).index),
                    Return,
                    End,
                ]);
            }
            c.push(GlobalGet(l.object_constant(kind, "OTHER").index));
        }
        "getPreferredSize" | "paint" | "getBaseline" => {
            let paint = k == "paint";
            let size = k == "getPreferredSize";
            let radio = n == ui::RADIO;
            let b = if paint { 2 } else { 1 };
            let base = l.signature(&m.descriptor)?.params.len() as u32 + 1;
            let [insets, icon, text, fm, view, image, caption, result, dx, dy] =
                std::array::from_fn::<_, 10, _>(|i| base + i as u32);
            locals.extend([PAYLOAD; 8]);
            locals.extend([I, I]);
            if size {
                c.extend([
                    LocalGet(1),
                    call!("java/awt/Container", "getComponentCount", "()I"),
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
            }
            if k == "getBaseline" {
                c.extend((0..=3).map(LocalGet));
                c.extend([
                    Call(
                        l.special_call(class, &method(BASE, k, &m.descriptor), false)?
                            .0,
                    ),
                    Drop,
                ]);
            }
            c.extend([
                LocalGet(b),
                call!(B, "getText", ui::PREFIX),
                LocalSet(text),
                LocalGet(b),
                call!(B, "getIcon", GET_ICON),
                LocalSet(icon),
            ]);
            if radio {
                c.extend([
                    LocalGet(icon),
                    RefIsNull,
                    If(E),
                    LocalGet(0),
                    call!(ui::RADIO, "getDefaultIcon", GET_ICON),
                    LocalSet(icon),
                    End,
                ]);
            }
            if k == "getBaseline" {
                c.extend([
                    LocalGet(text),
                    RefIsNull,
                    If(E),
                    I32Const(-1),
                    Return,
                    End,
                    LocalGet(text),
                    call!(STR, "isEmpty", "()Z"),
                    If(E),
                    I32Const(-1),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(b),
                RefNull(NULL_REF),
                call!(JC, "getInsets", "(Ljava/awt/Insets;)Ljava/awt/Insets;"),
                LocalSet(insets),
            ]);
            for (a, z, o) in [("left", "right", dx), ("top", "bottom", dy)] {
                read!(INSETS, insets, a);
                read!(INSETS, insets, z);
                c.extend([I32Add, LocalSet(o)]);
            }
            if paint {
                if n != UI {
                    c.extend([
                        LocalGet(1),
                        LocalGet(b),
                        call!(AWT, "getFont", "()Ljava/awt/Font;"),
                        call!(G, "setFont", "(Ljava/awt/Font;)V"),
                    ]);
                }
                c.extend([
                    LocalGet(1),
                    call!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                ]);
            } else {
                c.extend([
                    LocalGet(b),
                    LocalGet(b),
                    call!(AWT, "getFont", "()Ljava/awt/Font;"),
                    call!(
                        AWT,
                        "getFontMetrics",
                        "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                    ),
                ]);
            }
            c.push(LocalSet(fm));
            for rect in [view, image, caption] {
                new!(RECT, rect, "()V");
            }
            c.push(LocalGet(view));
            if size {
                c.extend([I32Const(0), I32Const(0), I32Const(32767), I32Const(32767)]);
            } else {
                read!(INSETS, insets, "left");
                read!(INSETS, insets, "top");
                for (getter, arg, edge) in [("getWidth", 2, dx), ("getHeight", 3, dy)] {
                    if paint {
                        c.extend([LocalGet(b), call!(AWT, getter, "()I")]);
                    } else {
                        c.push(LocalGet(arg));
                    }
                    c.extend([LocalGet(edge), I32Sub]);
                }
            }
            c.extend([
                call!(RECT, "setBounds", "(IIII)V"),
                LocalGet(b),
                LocalGet(fm),
                LocalGet(text),
                LocalGet(icon),
            ]);
            for getter in [
                "getVerticalAlignment",
                "getHorizontalAlignment",
                "getVerticalTextPosition",
                "getHorizontalTextPosition",
            ] {
                c.extend([LocalGet(b), call!(B, getter, "()I")]);
            }
            c.extend([
                LocalGet(view),
                LocalGet(image),
                LocalGet(caption),
                LocalGet(text),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(b),
                call!(B, "getIconTextGap", "()I"),
                End,
                Call(l.call(
                    class,
                    &method(UTILITIES, "layoutCompoundLabel", WITH_COMPONENT),
                    false,
                )?),
                LocalSet(text),
            ]);
            if size {
                for rect in [image, caption] {
                    for p in ["x", "y", "width", "height"] {
                        read!(RECT, rect, p);
                    }
                }
                c.extend([
                    LocalGet(dx),
                    LocalGet(dy),
                    Call(l.import(Import::SwingLabelSize)),
                    LocalSet(dy),
                    LocalSet(dx),
                ]);
                new!(DIM, result, "(II)V", LocalGet(dx), LocalGet(dy));
                c.push(LocalGet(result));
            } else if !paint {
                caption::baseline(l, class, m, &mut c, caption, result, dy)?;
                read!(RECT, caption, "y");
                c.extend([LocalGet(fm), call!(METRICS, "getAscent", "()I"), I32Add]);
            } else {
                if radio {
                    c.extend([
                        LocalGet(b),
                        call!(JC, "isOpaque", "()Z"),
                        If(E),
                        LocalGet(1),
                        LocalGet(b),
                        call!(AWT, "getBackground", COLOR),
                        call!(G, "setColor", "(Ljava/awt/Color;)V"),
                        LocalGet(1),
                        I32Const(0),
                        I32Const(0),
                        LocalGet(b),
                        call!(AWT, "getWidth", "()I"),
                        LocalGet(b),
                        call!(AWT, "getHeight", "()I"),
                        call!(G, "fillRect", "(IIII)V"),
                        End,
                    ]);
                } else {
                    if n == UI {
                        c.extend([LocalGet(0), call!(UI, "clearTextShiftOffset", "()V")]);
                    }
                    model!("isArmed");
                    model!("isPressed");
                    c.push(I32And);
                    if n == ui::TOGGLE {
                        model!("isSelected");
                        c.push(I32Or);
                    }
                    c.extend([
                        If(E),
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(b),
                        call!(UI, "paintButtonPressed", ui::PRESSED),
                        End,
                    ]);
                }
                c.extend([LocalGet(icon), RefIsNull, I32Eqz, If(E)]);
                if radio {
                    c.extend([
                        LocalGet(b),
                        call!(B, "getIcon", GET_ICON),
                        RefIsNull,
                        If(E),
                        LocalGet(icon),
                        LocalGet(b),
                        LocalGet(1),
                    ]);
                    read!(RECT, image, "x");
                    read!(RECT, image, "y");
                    c.extend([call!(ICON, "paintIcon", DRAW), Else]);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(b),
                    LocalGet(image),
                    if n == UI {
                        call!(UI, "paintIcon", ui::ICON)
                    } else {
                        call!(ui::TOGGLE, "paintIcon", ui::TOGGLE_ICON)
                    },
                    End,
                ]);
                if radio {
                    c.push(End);
                }
                c.extend([
                    LocalGet(text),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(text),
                    call!(STR, "isEmpty", "()Z"),
                    I32Eqz,
                    If(E),
                ]);
                caption::paint(l, class, &mut c, b, caption, result)?;
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(b),
                    LocalGet(caption),
                    LocalGet(text),
                    call!(UI, "paintText", ui::BUTTON_TEXT),
                    End,
                    End,
                    End,
                    LocalGet(b),
                    call!(B, "isFocusPainted", "()Z"),
                    LocalGet(b),
                    call!(AWT, "hasFocus", "()Z"),
                    I32And,
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                ]);
                if radio {
                    c.extend([
                        LocalGet(caption),
                        LocalGet(b),
                        call!(AWT, "getSize", "()Ljava/awt/Dimension;"),
                        call!(ui::RADIO, "paintFocus", ui::RADIO_FOCUS),
                    ]);
                } else {
                    c.extend([
                        LocalGet(b),
                        LocalGet(view),
                        LocalGet(caption),
                        LocalGet(image),
                        call!(UI, "paintFocus", ui::DRAW_FOCUS),
                    ]);
                }
                c.push(End);
            }
        }
        _ => bail!("unknown button delegate {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
