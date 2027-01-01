//! Forward text painting and coordinate conversion through the installed root.
use super::*;
use unjw_swing::api::{caret, highlighter as hl};
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = f::BASIC_UI;
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! root {
        () => {
            get!("root", v::VIEW_TYPE)
        };
    }
    macro_rules! editor {
        () => {
            get!("editor", hl::EDITOR)
        };
    }
    macro_rules! visible {
        () => {
            c.extend([LocalGet(0), call!(n, "getVisibleEditorRect", BOUNDS)])
        };
    }
    macro_rules! inset {
        ($idx:expr,$key:expr) => {
            field(
                l.classes.load("java/awt/Insets")?,
                read_slot(l, class, m, "java/awt/Insets", $key, "I")?,
                $idx,
                &mut c,
            )
        };
    }
    macro_rules! resize {
        ($idx:expr) => {{
            root!();
            rect!($idx, "width");
            c.push(F32ConvertI32S);
            rect!($idx, "height");
            c.extend([F32ConvertI32S, call!(VIEW, "setSize", "(FF)V")]);
        }};
    }
    match k {
        "getVisibleEditorRect" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            editor!();
            c.extend([call!(AWT, "getBounds", BOUNDS), LocalSet(1)]);
            for key in ["width", "height"] {
                rect!(1, key);
                c.extend([
                    I32Const(0),
                    I32LeS,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
            }
            editor!();
            c.extend([
                call!("javax/swing/JComponent", "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(2),
            ]);
            let ty = l.classes.load(RECT)?;
            for (pos, size, a, b) in [
                ("x", "width", "left", "right"),
                ("y", "height", "top", "bottom"),
            ] {
                c.extend([LocalGet(1), cast(ty)]);
                inset!(2, a);
                c.extend([
                    store(ty, slot(l, class, m, RECT, pos, "I")?),
                    LocalGet(1),
                    cast(ty),
                ]);
                rect!(1, size);
                inset!(2, a);
                inset!(2, b);
                c.extend([I32Add, I32Sub]);
                if pos == "x" {
                    get!("caretMargin", "I");
                    c.push(I32Sub);
                }
                c.push(store(ty, slot(l, class, m, RECT, size, "I")?));
            }
            c.push(LocalGet(1));
        }
        "getMinimumSize" | "getPreferredSize" | "getMaximumSize" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!("javax/swing/JComponent", "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(2),
            ]);
            if k == "getPreferredSize" {
                visible!();
                c.extend([LocalTee(3), RefIsNull, If(EMPTY)]);
                root!();
                c.extend([
                    F32Const((i32::MAX as f32).into()),
                    F32Const((i32::MAX as f32).into()),
                    call!(VIEW, "setSize", "(FF)V"),
                    Else,
                ]);
                resize!(3);
                c.push(End);
            }
            let dim = "java/awt/Dimension";
            let ty = l.allocate(class, dim)?;
            let ctor = l
                .construct(class, &method(dim, "<init>", "(II)V"), ty, ty)?
                .context("text UI dimension")?;
            c.extend([l.new_object(ty), LocalTee(3)]);
            let span = match k {
                "getPreferredSize" => "getPreferredSpan",
                "getMinimumSize" => "getMinimumSpan",
                _ => "getMaximumSpan",
            };
            for (axis, a, b) in [(0, "left", "right"), (1, "top", "bottom")] {
                root!();
                c.extend([I32Const(axis), call!(VIEW, span, v::AXIS)]);
                inset!(2, a);
                inset!(2, b);
                c.push(I32Add);
                if axis == 0 {
                    get!("caretMargin", "I");
                    c.push(I32Add);
                }
                c.extend([F32ConvertI32S, F32Add, I32TruncSatF32S]);
            }
            c.extend([Call(ctor), LocalGet(3)]);
        }
        "update" | "paint" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(n, "paintSafely", ui::GRAPHICS),
        ]),
        "paintBackground" => {
            c.push(LocalGet(1));
            editor!();
            c.extend([
                call!(AWT, "getBackground", "()Ljava/awt/Color;"),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(1),
                I32Const(0),
                I32Const(0),
            ]);
            for key in ["getWidth", "getHeight"] {
                editor!();
                c.push(call!(AWT, key, "()I"));
            }
            c.push(call!(G, "fillRect", "(IIII)V"));
        }
        "paintSafely" => {
            locals.push(PAYLOAD);
            put!("painted", "Z", I32Const(1));
            editor!();
            c.extend([
                call!("javax/swing/JComponent", "isOpaque", "()Z"),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                call!(n, "paintBackground", ui::GRAPHICS),
                End,
            ]);
            for (key, sig, owner) in [
                ("getHighlighter", hl::GET, hl::CONTRACT),
                ("getCaret", caret::GET, caret::API),
            ] {
                if key == "getCaret" {
                    visible!();
                    c.extend([LocalTee(2), RefIsNull, I32Eqz, If(EMPTY)]);
                    root!();
                    c.extend([
                        LocalGet(1),
                        LocalGet(2),
                        call!(VIEW, "paint", tv::PAINT),
                        End,
                    ]);
                }
                editor!();
                c.extend([
                    call!(text::TEXT_COMPONENT, key, sig),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(1),
                    Call(
                        l.virtual_call(class, &method(owner, "paint", ui::GRAPHICS), true)?
                            .0,
                    ),
                    End,
                ]);
            }
        }
        "getToolTipText" => {
            locals.push(PAYLOAD);
            get!("painted", "Z");
            c.extend([I32Eqz, If(EMPTY), RefNull(NULL_REF), Return, End]);
            visible!();
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            root!();
            let point = "java/awt/Point";
            let ty = l.classes.load(point)?;
            for key in ["x", "y"] {
                field(ty, read_slot(l, class, m, point, key, "I")?, 2, &mut c);
                c.push(F32ConvertI32S);
            }
            c.extend([
                LocalGet(3),
                call!(VIEW, k, "(FFLjava/awt/Shape;)Ljava/lang/String;"),
            ]);
        }
        "modelToView"
        | "viewToModel"
        | "modelToView2D"
        | "viewToModel2D"
        | "damageRange"
        | "getNextVisualPositionFrom" => {
            let convert = k.starts_with("modelToView");
            let damage = k == "damageRange";
            let visual = k == "getNextVisualPositionFrom";
            let bias = d.contains("Position$Bias;");
            let idx = if visual || damage && bias {
                6
            } else if bias || damage {
                4
            } else {
                3
            };
            locals.push(PAYLOAD);
            if damage || visual {
                get!("painted", "Z");
                c.extend([I32Eqz, If(EMPTY)]);
                if visual {
                    c.push(I32Const(-1));
                }
                c.extend([Return, End]);
            }
            visible!();
            c.extend([LocalTee(idx), RefIsNull, If(EMPTY)]);
            if convert {
                c.push(RefNull(NULL_REF));
            } else if !damage {
                c.push(I32Const(-1));
            }
            c.extend([Return, End]);
            resize!(idx);
            root!();
            if convert {
                c.extend([LocalGet(2), LocalGet(idx)]);
                if bias {
                    c.push(LocalGet(3));
                } else {
                    bias!("Forward");
                }
                c.extend([
                    call!(VIEW, "modelToView", ONE_VIEW),
                    LocalTee(idx),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(idx),
                    if k == "modelToView2D" {
                        call!(SHAPE, "getBounds2D", "()Ljava/awt/geom/Rectangle2D;")
                    } else {
                        call!(SHAPE, "getBounds", BOUNDS)
                    },
                ]);
            } else if damage {
                c.push(LocalGet(2));
                if bias {
                    c.push(LocalGet(4));
                } else {
                    bias!("Forward");
                }
                c.push(LocalGet(3));
                if bias {
                    c.push(LocalGet(5));
                } else {
                    bias!("Backward");
                }
                c.extend([
                    LocalGet(idx),
                    call!(VIEW, "modelToView", hl::MODEL_VIEW),
                    LocalTee(idx),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(idx),
                    call!(SHAPE, "getBounds", BOUNDS),
                    LocalSet(idx),
                ]);
                editor!();
                for key in ["x", "y", "width", "height"] {
                    rect!(idx, key);
                }
                c.push(call!(AWT, "repaint", "(IIII)V"));
            } else if visual {
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(idx),
                    LocalGet(4),
                    LocalGet(5),
                    call!(VIEW, k, v::VISUAL),
                ]);
            } else {
                if k == "viewToModel2D" {
                    for key in ["getX", "getY"] {
                        c.extend([
                            LocalGet(2),
                            call!("java/awt/geom/Point2D", key, "()D"),
                            F32DemoteF64,
                        ]);
                    }
                } else {
                    let point = "java/awt/Point";
                    let ty = l.classes.load(point)?;
                    for key in ["x", "y"] {
                        field(ty, read_slot(l, class, m, point, key, "I")?, 2, &mut c);
                        c.push(F32ConvertI32S);
                    }
                }
                c.push(LocalGet(idx));
                if bias {
                    c.push(LocalGet(3));
                } else {
                    let ty = l.classes.load(v::BIASES)?;
                    c.extend([I32Const(1), l.new_array(ty)]);
                }
                c.push(call!(VIEW, "viewToModel", v::TO_MODEL));
            }
        }
        _ => bail!("text display {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
