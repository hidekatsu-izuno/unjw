//! Metal's editable combo field and the border around its text.
use super::*;
use unjw_swing::api::metal_theme;
const G: &str = "java/awt/Graphics";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    macro_rules! call {
        ($t:expr,$n:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $n, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($n:expr,$d:expr) => {
            Call(l.call(class, &method(laf::METAL, $n, $d), false)?)
        };
    }
    macro_rules! color {
        ($key:expr) => {
            c.extend([
                LocalGet(2),
                stat!($key, metal_theme::COLOR),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
            ])
        };
    }
    macro_rules! init {
        ($t:expr,$i:expr) => {{
            let id = l.allocate(class, $t)?;
            let ctor = l
                .construct(class, &method($t, "<init>", "()V"), id, id)?
                .context("Metal editor dependency")?;
            c.extend([l.new_object(id), LocalTee($i), Call(ctor)]);
        }};
    }
    match k {
        "<init>" => {
            let input = m.class == METAL_INPUT;
            let parent = if input {
                INPUT
            } else if m.class == METAL_BORDER {
                "javax/swing/border/AbstractBorder"
            } else {
                BASIC_EDITOR
            };
            let id = l.classes.load(parent)?;
            if let Some(ctor) = l.construct(
                class,
                &method(parent, k, if input { "(I)V" } else { "()V" }),
                id,
                class,
            )? {
                c.push(LocalGet(0));
                if input {
                    c.push(I32Const(9));
                }
                c.push(Call(ctor));
            }
            if m.class == METAL_EDITOR {
                locals.extend([PAYLOAD, PAYLOAD]);
                init!(METAL_INPUT, 1);
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(
                        class,
                        slot(
                            l,
                            class,
                            m,
                            BASIC_EDITOR,
                            "editor",
                            "Ljavax/swing/JTextField;",
                        )?,
                    ),
                ]);
                init!(METAL_BORDER, 2);
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                ]);
            }
        }
        "setText" => c.extend([
            LocalGet(0),
            call!(INPUT, "getText", READ_TEXT),
            LocalGet(1),
            call!(STR, "equals", "(Ljava/lang/Object;)Z"),
            I32Eqz,
            If(EMPTY),
            LocalGet(0),
            LocalGet(1),
            Call(l.special_call(class, &method(INPUT, k, d), false)?.0),
            End,
        ]),
        "getMinimumSize" | "getPreferredSize" => {
            locals.push(PAYLOAD);
            let dim = "java/awt/Dimension";
            let id = l.classes.load(dim)?;
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(INPUT, k, d), false)?.0),
                LocalTee(1),
                cast(id),
            ]);
            field(id, read_slot(l, class, m, dim, "height", "I")?, 1, &mut c);
            c.extend([
                I32Const(4),
                I32Add,
                store(id, slot(l, class, m, dim, "height", "I")?),
                LocalGet(1),
            ]);
        }
        "getBorderInsets" => c.extend([
            LocalGet(2),
            I32Const(2),
            I32Const(2),
            I32Const(2),
            I32Const(0),
            call!("java/awt/Insets", "set", "(IIII)V"),
            LocalGet(2),
        ]),
        "paintBorder" => {
            c.extend([
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                call!(G, "translate", "(II)V"),
            ]);
            color!("getControlDarkShadow");
            c.push(stat!("getCurrentTheme", metal_theme::CURRENT));
            let ocean = l.classes.load(metal_theme::OCEAN)?;
            l.type_test(ocean, &mut c);
            c.push(If(EMPTY));
            for i in [0, 1] {
                if i == 1 {
                    color!("getControlShadow");
                }
                c.extend([
                    LocalGet(2),
                    I32Const(i),
                    I32Const(i),
                    LocalGet(5),
                    I32Const(i * 2),
                    I32Sub,
                    LocalGet(6),
                    I32Const(i * 2 + 1),
                    I32Sub,
                    call!(G, "drawRect", "(IIII)V"),
                ]);
            }
            c.push(Else);
            for i in [0, 1] {
                if i == 1 {
                    color!("getControlHighlight");
                }
                for line in [[i, i, -1, i], [i, i, i, i - 2], [i, i - 2, -1, i - 2]] {
                    c.push(LocalGet(2));
                    for (j, x) in line.into_iter().enumerate() {
                        if x < 0 {
                            c.extend([
                                LocalGet(if j % 2 == 0 { 5 } else { 6 }),
                                I32Const(x),
                                I32Add,
                            ]);
                        } else {
                            c.push(I32Const(x));
                        }
                    }
                    c.push(call!(G, "drawLine", "(IIII)V"));
                }
            }
            color!("getControl");
            c.extend([
                LocalGet(2),
                I32Const(1),
                LocalGet(6),
                I32Const(2),
                I32Sub,
                I32Const(1),
                LocalGet(6),
                I32Const(2),
                I32Sub,
                call!(G, "drawLine", "(IIII)V"),
                End,
                LocalGet(2),
                I32Const(0),
                LocalGet(3),
                I32Sub,
                I32Const(0),
                LocalGet(4),
                I32Sub,
                call!(G, "translate", "(II)V"),
            ]);
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
