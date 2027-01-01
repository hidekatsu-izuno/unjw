//! Label and tooltip delegates use the same style context as their painters.
use super::*;
use unjw_swing::api::{
    basic_html, button_ui as b,
    component::{COMPONENT as JC, TIP},
    highlighter::VIEW,
    laf::{self, BASIC_LABEL, METAL_LABEL},
    panel_ui as p, synth as sy, synth_labels as sl,
    text_views::themes as t,
    tip_ui::SYNTH as TIP_UI,
};
const AWT: &str = "java/awt/Component";
const G: &str = "java/awt/Graphics";
const METRICS: &str = "java/awt/FontMetrics";
const INSETS: &str = "java/awt/Insets";
const UTILS: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;)Ljavax/swing/plaf/synth/SynthGraphicsUtils;";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! inset {
        ($i:expr,$name:expr) => {
            field(
                l.classes.load(INSETS)?,
                read_slot(l, class, m, INSETS, $name, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! context {
        ($i:expr) => {
            c.extend([
                LocalGet($i),
                call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                LocalGet($i),
            ])
        };
    }
    macro_rules! html {
        ($i:expr,$dst:expr) => {
            c.extend([
                LocalGet($i),
                lit(l, "html"),
                call!(
                    JC,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee($dst),
                RefIsNull,
                I32Eqz,
                If(E),
            ])
        };
    }
    if matches!(n, BASIC_LABEL | METAL_LABEL) {
        let init = k == "<clinit>";
        let field = l
            .field(
                class,
                m,
                &FieldRef {
                    class: n.into(),
                    name: sl::shared(n).into(),
                    descriptor: format!("L{n};"),
                },
                true,
                init,
            )?
            .index;
        if init {
            let id = l.allocate(class, n)?;
            let ctor = l
                .construct(class, &method(n, "<init>", "()V"), id, id)?
                .context("shared label delegate")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(0),
                Call(ctor),
                LocalGet(0),
                GlobalSet(field),
            ]);
        } else {
            c.push(GlobalGet(field));
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    match k {
        "getBaseline" | "getMinimumSize" | "getMaximumSize" | "getPreferredSize" | "paint"
            if n == sl::LABEL && d != b::PAINT =>
        {
            return super::synth_buttons::paint::bind(l, class, m, c);
        }
        "propertyChange" => {
            let event = "java/beans/PropertyChangeEvent";
            let label = n == sl::LABEL;
            locals.extend([PAYLOAD; 2]);
            if label {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(l.special_call(class, &method(BASIC_LABEL, k, d), false)?.0),
                ]);
            }
            c.extend([
                LocalGet(1),
                call!(event, "getSource", "()Ljava/lang/Object;"),
                LocalSet(2),
                stat!(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(laf::SYNTH)?)),
                If(E),
                LocalGet(3),
                LocalGet(1),
                call!(
                    laf::SYNTH,
                    "shouldUpdateStyleOnEvent",
                    "(Ljava/beans/PropertyChangeEvent;)Z"
                ),
                If(E),
                LocalGet(0),
                LocalGet(2),
                Call(
                    l.special_call(
                        class,
                        &method(
                            n,
                            "updateStyle",
                            if label { laf::LABEL_ARG } else { b::UI_ARG },
                        ),
                        false,
                    )?
                    .0,
                ),
                End,
                End,
            ]);
            if !label {
                c.extend([
                    LocalGet(1),
                    call!(event, "getPropertyName", b::PREFIX),
                    LocalSet(3),
                ]);
                for (i, name) in ["tiptext", "font", "foreground", "graphicsConfiguration"]
                    .into_iter()
                    .enumerate()
                {
                    c.extend([
                        lit(l, name),
                        LocalGet(3),
                        call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    ]);
                    if i != 0 {
                        c.push(I32Or);
                    }
                }
                c.extend([
                    If(E),
                    LocalGet(2),
                    LocalGet(2),
                    call!(TIP, "getTipText", b::PREFIX),
                    stat!(
                        basic_html::HTML,
                        "updateRenderer",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
                    ),
                    End,
                ]);
            }
        }
        "getContext" if n == TIP_UI && d == t::GET_CONTEXT => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                I32Const(8),
                LocalSet(3),
                LocalGet(1),
                call!(TIP, "getComponent", sy::GET_COMPONENT),
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(1),
                Else,
                LocalGet(2),
                call!(AWT, "isEnabled", "()Z"),
                End,
                LocalGet(1),
                call!(AWT, "isEnabled", "()Z"),
                I32And,
                If(E),
                I32Const(257),
                I32Const(1),
                LocalGet(1),
                call!(AWT, "isFocusOwner", "()Z"),
                Select,
                LocalSet(3),
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                Call(
                    l.special_call(class, &method(n, "getContext", p::CONTEXT), false)?
                        .0,
                ),
            ]);
        }
        "getPreferredSize" => {
            let (ctx, insets, text, view, font, metrics, width, height) = (2, 3, 4, 5, 6, 7, 8, 9);
            locals.extend([PAYLOAD; 6]);
            locals.extend([I; 2]);
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(n, "getContext", t::GET_CONTEXT),
                LocalSet(ctx),
                LocalGet(1),
                call!(JC, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(insets),
            ]);
            for (a, b, i) in [("left", "right", width), ("top", "bottom", height)] {
                inset!(insets, a);
                inset!(insets, b);
                c.extend([I32Add, LocalSet(i)]);
            }
            c.extend([
                LocalGet(1),
                call!(TIP, "getTipText", b::PREFIX),
                LocalTee(text),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            html!(1, view);
            for (axis, i) in [(0, width), (1, height)] {
                c.extend([
                    LocalGet(i),
                    LocalGet(view),
                    I32Const(axis),
                    call!(VIEW, "getPreferredSpan", "(I)F"),
                    I32TruncSatF32S,
                    I32Add,
                    LocalSet(i),
                ]);
            }
            c.extend([Else, LocalGet(1)]);
            context!(ctx);
            c.extend([
                call!(sy::STYLE, "getFont", sy::GET_FONT),
                LocalTee(font),
                call!(
                    AWT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                LocalSet(metrics),
                LocalGet(width),
            ]);
            context!(ctx);
            c.extend([
                call!(sy::STYLE, "getGraphicsUtils", UTILS),
                LocalGet(ctx),
                LocalGet(font),
                LocalGet(metrics),
                LocalGet(text),
                call!(sy::GRAPHICS, "computeStringWidth", sy::graphics::WIDTH),
                I32Add,
                LocalSet(width),
                LocalGet(height),
                LocalGet(metrics),
                call!(METRICS, "getHeight", "()I"),
                I32Add,
                LocalSet(height),
                End,
                End,
            ]);
            let dim = "java/awt/Dimension";
            let id = l.allocate(class, dim)?;
            let ctor = l
                .construct(class, &method(dim, "<init>", "(II)V"), id, id)?
                .context("tooltip size")?;
            c.extend([
                l.new_object(id),
                LocalTee(10),
                LocalGet(width),
                LocalGet(height),
                Call(ctor),
                LocalGet(10),
            ]);
        }
        "paint" if d == t::PAINT_CONTEXT => {
            locals.extend([PAYLOAD; 4]);
            c.extend([
                LocalGet(1),
                call!(sy::CONTEXT, "getComponent", sy::GET_COMPONENT),
                LocalTee(3),
                call!(JC, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(4),
            ]);
            html!(3, 5);
            let rect = "java/awt/Rectangle";
            let id = l.allocate(class, rect)?;
            let ctor = l
                .construct(class, &method(rect, "<init>", "(IIII)V"), id, id)?
                .context("tooltip bounds")?;
            c.extend([l.new_object(id), LocalTee(6)]);
            inset!(4, "left");
            inset!(4, "top");
            for (a, b, k) in [
                ("left", "right", "getWidth"),
                ("top", "bottom", "getHeight"),
            ] {
                c.extend([LocalGet(3), call!(AWT, k, "()I")]);
                inset!(4, a);
                inset!(4, b);
                c.extend([I32Add, I32Sub]);
            }
            c.extend([
                Call(ctor),
                LocalGet(5),
                LocalGet(2),
                LocalGet(6),
                call!(VIEW, "paint", unjw_swing::api::text_views::PAINT),
                Else,
                LocalGet(2),
            ]);
            let color = l.classes.load(sy::COLOR)?;
            let idx = l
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
            context!(1);
            c.extend([
                Call(l.initialize(color)),
                GlobalGet(idx),
                call!(sy::STYLE, "getColor", sy::GET_COLOR),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(2),
            ]);
            context!(1);
            c.extend([
                call!(sy::STYLE, "getFont", sy::GET_FONT),
                call!(G, "setFont", "(Ljava/awt/Font;)V"),
            ]);
            context!(1);
            c.extend([
                call!(sy::STYLE, "getGraphicsUtils", UTILS),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                call!(TIP, "getTipText", b::PREFIX),
            ]);
            inset!(4, "left");
            inset!(4, "top");
            c.extend([
                I32Const(-1),
                call!(sy::GRAPHICS, "paintText", sy::graphics::TEXT),
                End,
            ]);
        }
        _ => return super::panel_ui::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
