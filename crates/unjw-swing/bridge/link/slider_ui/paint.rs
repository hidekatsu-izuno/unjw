//! Keep individual track, tick and thumb calls virtual: application sliders
//! often replace just one part of the UI painting.
use super::*;
mod shapes;
mod thumb;
const COLOR: &str = "(Ljava/awt/Color;)V";
const T: &str = "(II)V";
const BOX: &str = "(IIII)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let metal = m.class == u::METAL;
    if k.ends_with("Label") || k == "paintLabels" {
        return super::label::bind(l, class, m, c);
    }
    if matches!(k, "paintTrack" | "paintThumb") {
        return shapes::bind(l, class, m, c);
    }
    let ui = l.classes.load(UI)?;
    let start = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let [slider, r, clip, i, spacing, offset, a, b] =
        std::array::from_fn::<_, 8, _>(|i| start + i as u32);
    let mut locals = vec![PAYLOAD; 3];
    locals.extend([I; 5]);
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(ui, read_slot(l, class, m, UI, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! read {
        ($i:expr,$k:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $k, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! ltr {
        () => {
            c.extend([
                LocalGet(slider),
                call!(AWT, "getComponentOrientation", GET_ORIENT),
                call!(ORIENT, "isLeftToRight", "()Z"),
            ])
        };
    }
    macro_rules! translate {
        ($x:expr,$neg:expr) => {{
            c.push(LocalGet(1));
            if !$x {
                c.push(I32Const(0));
            }
            if $neg {
                c.extend([I32Const(0), LocalGet(offset), I32Sub]);
            } else {
                c.push(LocalGet(offset));
            }
            if $x {
                c.push(I32Const(0));
            }
            c.push(call!(G, "translate", T));
        }};
    }
    get!("slider", u::SLIDER);
    c.push(LocalSet(slider));
    match k {
        "paint" => {
            for key in [
                "recalculateIfInsetsChanged",
                "recalculateIfOrientationChanged",
            ] {
                c.extend([LocalGet(0), call!(UI, key, "()V")]);
            }
            c.extend([
                LocalGet(1),
                call!(G, "getClipBounds", "()Ljava/awt/Rectangle;"),
                LocalSet(clip),
            ]);
            for (name, key, option) in [
                ("calculateGeometry", "trackRect", "getPaintTrack"),
                ("paintTrack", "trackRect", "getPaintTrack"),
                ("paintTicks", "tickRect", "getPaintTicks"),
                ("paintLabels", "labelRect", "getPaintLabels"),
                ("paintFocus", "focusRect", "hasFocus"),
                ("paintThumb", "thumbRect", ""),
            ] {
                if !option.is_empty() {
                    c.extend([LocalGet(slider), call!(S, option, "()Z"), If(E)]);
                }
                c.extend([
                    LocalGet(clip),
                    RefIsNull,
                    If(BlockType::Result(I)),
                    I32Const(1),
                    Else,
                    LocalGet(clip),
                ]);
                get!(key, u::RECT);
                c.extend([call!(RECT, "intersects", "(Ljava/awt/Rectangle;)Z"), End]);
                if name == "calculateGeometry" {
                    c.extend([I32Eqz, If(E), LocalGet(0), call!(UI, name, "()V"), End]);
                } else {
                    c.extend([
                        If(E),
                        LocalGet(0),
                        LocalGet(1),
                        call!(UI, name, u::GRAPHICS),
                        End,
                    ]);
                }
                if !option.is_empty() {
                    c.push(End);
                }
            }
        }
        "paintFocus" => {
            if !metal {
                get!("focusRect", u::RECT);
                c.extend([
                    LocalSet(r),
                    LocalGet(1),
                    LocalGet(0),
                    call!(UI, "getFocusColor", u::GET_COLOR),
                    call!(G, "setColor", COLOR),
                    LocalGet(1),
                ]);
                for key in ["x", "y", "width", "height"] {
                    read!(r, key);
                }
                c.push(Call(l.call(
                    class,
                    &method(
                        "javax/swing/plaf/basic/BasicGraphicsUtils",
                        "drawDashedRect",
                        "(Ljava/awt/Graphics;IIII)V",
                    ),
                    false,
                )?));
            }
        }
        "paintTicks" => {
            get!("tickRect", u::RECT);
            c.push(LocalSet(r));
            c.extend([
                lit(l, "Slider.tickColor"),
                Call(l.call(class, &method(MANAGER, "getColor", GET_COLOR), false)?),
                LocalTee(clip),
                RefIsNull,
                If(E),
                LocalGet(slider),
                call!(AWT, "getForeground", u::GET_COLOR),
                LocalSet(clip),
                End,
                LocalGet(1),
                LocalGet(clip),
                call!(G, "setColor", COLOR),
                LocalGet(slider),
                call!(S, "getOrientation", "()I"),
                If(E),
            ]);
            for vert in [true, false] {
                if !vert {
                    c.push(Else);
                }
                for major in [false, true] {
                    c.extend([
                        LocalGet(slider),
                        call!(
                            S,
                            if major {
                                "getMajorTickSpacing"
                            } else {
                                "getMinorTickSpacing"
                            },
                            "()I"
                        ),
                        LocalTee(spacing),
                        I32Const(0),
                        I32GtS,
                        If(E),
                    ]);
                    read!(r, if vert { "x" } else { "y" });
                    c.push(LocalSet(offset));
                    if vert {
                        ltr!();
                        c.extend([I32Eqz, If(E), LocalGet(offset)]);
                        if major {
                            c.push(I32Const(2));
                        } else {
                            read!(r, "width");
                            read!(r, "width");
                            c.extend([I32Const(2), I32DivS, I32Sub]);
                        }
                        c.extend([I32Add, LocalSet(offset), End]);
                    }
                    translate!(vert, false);
                    c.extend([
                        LocalGet(slider),
                        call!(S, "getMinimum", "()I"),
                        LocalSet(i),
                        Block(E),
                        Loop(E),
                        LocalGet(i),
                        LocalGet(slider),
                        call!(S, "getMaximum", "()I"),
                        I32GtS,
                        BrIf(1),
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(r),
                        LocalGet(0),
                        LocalGet(i),
                        call!(
                            UI,
                            if vert {
                                "yPositionForValue"
                            } else {
                                "xPositionForValue"
                            },
                            "(I)I"
                        ),
                        call!(UI, u::TICKS[vert as usize * 2 + major as usize], u::TICK),
                        I32Const(i32::MAX),
                        LocalGet(spacing),
                        I32Sub,
                        LocalGet(i),
                        I32LtS,
                        BrIf(1),
                        LocalGet(i),
                        LocalGet(spacing),
                        I32Add,
                        LocalSet(i),
                        Br(0),
                        End,
                        End,
                    ]);
                    translate!(vert, true);
                    c.push(End);
                }
            }
            c.push(End);
        }
        _ => {
            let vert = k.contains("Vert");
            let major = k.contains("Major");
            if metal {
                c.extend([
                    LocalGet(1),
                    LocalGet(slider),
                    call!(AWT, "isEnabled", "()Z"),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(slider),
                    call!(AWT, "getForeground", u::GET_COLOR),
                    Else,
                    Call(l.call(
                        class,
                        &method(
                            laf::METAL,
                            "getControlShadow",
                            "()Ljavax/swing/plaf/ColorUIResource;",
                        ),
                        false,
                    )?),
                    End,
                    call!(G, "setColor", COLOR),
                    I32Const(4),
                ]);
                if vert {
                    c.push(I32Const(0));
                    ltr!();
                    c.push(Select);
                }
                c.push(LocalTee(a));
                field(
                    class,
                    read_slot(l, class, m, u::METAL, "safeLength", "I")?,
                    0,
                    &mut c,
                );
                if !major {
                    c.extend([I32Const(2), I32DivS]);
                } else if !vert {
                    c.extend([I32Const(1), I32Sub]);
                }
                c.push(I32Add);
            } else {
                read!(2, if vert { "width" } else { "height" });
                if !major {
                    c.extend([I32Const(2), I32DivS]);
                }
                c.extend([I32Const(if major { 2 } else { 1 }), I32Sub]);
            }
            c.extend([LocalSet(b), LocalGet(1)]);
            for v in if vert { [a, 3, b, 3] } else { [3, a, 3, b] } {
                c.push(LocalGet(v));
            }
            c.push(call!(G, "drawLine", BOX));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
