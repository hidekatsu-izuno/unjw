//! Delegate thumb icons to the installed Metal theme. Basic tracks and
//! thumbs are drawn directly through the application's Graphics object.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let metal = m.class == u::METAL;
    let thumb = m.name == "paintThumb";
    let ui = l.classes.load(UI)?;
    let (slider, rect, tmp, x, y, w, h, v, a, b, z, t) = (2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13);
    let mut locals = vec![PAYLOAD; 3];
    locals.extend([I; 9]);
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == ICON)?.0)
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
    macro_rules! translate {
        ($neg:expr) => {{
            c.push(LocalGet(1));
            for j in [x, y] {
                if $neg {
                    c.extend([I32Const(0), LocalGet(j), I32Sub]);
                } else {
                    c.push(LocalGet(j));
                }
            }
            c.push(call!(G, "translate", T));
        }};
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
    macro_rules! theme {
        ($key:expr) => {
            Call(l.call(
                class,
                &method(laf::METAL, $key, "()Ljavax/swing/plaf/ColorUIResource;"),
                false,
            )?)
        };
    }
    macro_rules! color {
        ($key:expr) => {
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(UI, $key, u::GET_COLOR),
                call!(G, "setColor", COLOR),
            ])
        };
    }
    macro_rules! line{($($v:expr),*)=>{c.extend([LocalGet(1),$($v,)*call!(G,"drawLine",BOX)])};}
    macro_rules! dark {
        () => {{
            let black =
                super::super::super::sorter::enum_field(l, class, m, "java/awt/Color", "BLACK")?;
            let color = l.classes.load("java/awt/Color")?;
            c.extend([
                Call(l.initialize(color)),
                LocalGet(1),
                GlobalGet(black),
                call!(G, "setColor", COLOR),
            ]);
        }};
    }
    get!("slider", u::SLIDER);
    c.push(LocalSet(slider));
    get!(if thumb { "thumbRect" } else { "trackRect" }, u::RECT);
    c.push(LocalSet(rect));
    for (key, j) in [("x", x), ("y", y), ("width", w), ("height", h)] {
        read!(rect, key);
        c.push(LocalSet(j));
    }
    c.extend([
        LocalGet(slider),
        call!(S, "getOrientation", "()I"),
        LocalSet(v),
    ]);
    if thumb && metal {
        translate!(false);
        c.extend([
            LocalGet(v),
            If(BlockType::Result(PAYLOAD)),
            global(l, class, m, "vertThumbIcon", "Ljavax/swing/Icon;", false)?,
            Else,
            global(l, class, m, "horizThumbIcon", "Ljavax/swing/Icon;", false)?,
            End,
            LocalTee(tmp),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(tmp),
            LocalGet(slider),
            LocalGet(1),
            I32Const(0),
            I32Const(0),
            call!(
                ICON,
                "paintIcon",
                "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
            ),
            End,
        ]);
    } else if thumb {
        locals.push(PAYLOAD);
        translate!(false);
        super::thumb::draw(l, class, m, &mut c)?;
    } else if metal {
        get!("thumbRect", u::RECT);
        c.extend([
            LocalSet(tmp),
            LocalGet(0),
            call!(u::METAL, "getTrackWidth", "()I"),
            LocalSet(a),
            LocalGet(0),
            call!(u::METAL, "getThumbOverhang", "()I"),
            LocalSet(b),
            LocalGet(v),
            If(E),
        ]);
        for vert in [true, false] {
            if !vert {
                c.push(Else);
            }
            let (long, short, origin, off) = if vert { (h, w, y, x) } else { (w, h, x, y) };
            c.extend([
                LocalGet(off),
                LocalGet(short),
                LocalGet(a),
                I32Sub,
                LocalGet(b),
                I32Sub,
            ]);
            if vert {
                c.push(LocalGet(b));
                ltr!();
                c.push(Select);
            }
            c.extend([
                I32Add,
                LocalSet(off),
                LocalGet(a),
                I32Const(1),
                I32Sub,
                LocalSet(short),
                LocalGet(long),
                I32Const(1),
                I32Sub,
                LocalSet(long),
            ]);
            read!(tmp, if vert { "y" } else { "x" });
            read!(tmp, if vert { "height" } else { "width" });
            c.extend([
                I32Const(2),
                I32DivS,
                I32Add,
                LocalGet(origin),
                I32Sub,
                LocalSet(z),
                LocalGet(0),
                call!(UI, "drawInverted", "()Z"),
                I32Const(vert as i32),
                I32Xor,
                LocalSet(t),
            ]);
            translate!(false);
            for first in [true, false] {
                c.extend([
                    LocalGet(z),
                    LocalGet(long),
                    LocalGet(z),
                    I32Sub,
                    I32Const(first as i32),
                    Select,
                    LocalTee(b),
                    I32Const(0),
                    I32GtS,
                    If(E),
                    LocalGet(1),
                    LocalGet(slider),
                    call!(AWT, "isEnabled", "()Z"),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(t),
                    I32Const(first as i32),
                    I32Xor,
                    If(BlockType::Result(PAYLOAD)),
                    theme!("getPrimaryControlDarkShadow"),
                    Else,
                    theme!("getControlDarkShadow"),
                    End,
                    Else,
                    theme!("getControlShadow"),
                    End,
                    call!(G, "setColor", COLOR),
                ]);
                for fill in [false, true] {
                    if fill {
                        field(
                            class,
                            read_slot(l, class, m, u::METAL, "filledSlider", "Z")?,
                            0,
                            &mut c,
                        );
                        c.extend([
                            LocalGet(t),
                            I32Const(first as i32),
                            I32Xor,
                            I32And,
                            If(E),
                            LocalGet(1),
                            theme!("getPrimaryControlShadow"),
                            call!(G, "setColor", COLOR),
                        ]);
                    }
                    c.push(LocalGet(1));
                    for axis in [true, false] {
                        if axis != vert && !first {
                            c.push(LocalGet(z));
                        } else {
                            c.push(I32Const(0));
                        }
                        if fill {
                            c.extend([I32Const(1), I32Add]);
                        }
                    }
                    for axis in [true, false] {
                        c.extend([
                            LocalGet(if axis != vert { b } else { short }),
                            I32Const(if fill { 2 } else { 1 }),
                            I32Sub,
                        ]);
                    }
                    c.push(call!(G, if fill { "fillRect" } else { "drawRect" }, BOX));
                    if fill {
                        c.push(End);
                    }
                }
                c.push(End);
            }
        }
        c.push(End);
    } else {
        c.extend([LocalGet(v), If(E)]);
        for vert in [true, false] {
            if !vert {
                c.push(Else);
            }
            let (off, short, long) = if vert { (x, w, h) } else { (y, h, w) };
            c.extend([
                LocalGet(off),
                LocalGet(short),
                I32Const(2),
                I32DivS,
                I32Add,
                I32Const(2),
                I32Sub,
                LocalSet(off),
                LocalGet(long),
                I32Const(1),
                I32Sub,
                LocalSet(a),
                LocalGet(long),
                I32Const(2),
                I32Sub,
                LocalSet(b),
            ]);
            translate!(false);
            color!("getShadowColor");
            if vert {
                line!(I32Const(0), I32Const(0), I32Const(0), LocalGet(a));
                line!(I32Const(1), I32Const(0), I32Const(2), I32Const(0));
            } else {
                line!(I32Const(0), I32Const(0), LocalGet(a), I32Const(0));
                line!(I32Const(0), I32Const(1), I32Const(0), I32Const(2));
            }
            color!("getHighlightColor");
            if vert {
                line!(I32Const(3), I32Const(0), I32Const(3), LocalGet(h));
                line!(I32Const(0), LocalGet(h), I32Const(3), LocalGet(h));
            } else {
                line!(I32Const(0), I32Const(3), LocalGet(w), I32Const(3));
                line!(LocalGet(w), I32Const(0), LocalGet(w), I32Const(3));
            }
            dark!();
            if vert {
                line!(I32Const(1), I32Const(1), I32Const(1), LocalGet(b));
            } else {
                line!(I32Const(1), I32Const(1), LocalGet(b), I32Const(1));
            }
        }
        c.push(End);
    }
    translate!(true);
    c.push(End);
    Ok(Body::new(locals, c))
}
