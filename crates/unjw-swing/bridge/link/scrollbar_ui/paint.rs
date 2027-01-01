use super::*;
const G: &str = "java/awt/Graphics";
pub(super) fn button<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut locals = vec![];
    ops!(l, class, m, c, 0);
    macro_rules! own {
        ($key:expr,$ty:expr) => {
            field(
                class,
                read_slot(l, class, m, u::BUTTON, $key, $ty)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$i:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($i),
                store(class, slot(l, class, m, u::BUTTON, $key, $ty)?),
            ])
        };
    }
    match m.name.as_str() {
        "<init>" => {
            let parent = l.classes.load(ARROW)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.construct(class, &method(ARROW, "<init>", "(I)V"), parent, class)?
                        .context("metal arrow")?,
                ),
            ]);
            put!("buttonWidth", "I", 2);
            put!("isFreeStanding", "Z", 3);
        }
        "setFreeStanding" => put!("isFreeStanding", "Z", 1),
        "getButtonWidth" => own!("buttonWidth", "I"),
        "getMinimumSize" => c.extend([LocalGet(0), call!(u::BUTTON, "getPreferredSize", u::SIZE)]),
        "getPreferredSize" | "getMaximumSize" => {
            locals.extend([PAYLOAD, I, I, I]);
            let id = l.allocate(class, DIM)?;
            if m.name == "getMaximumSize" {
                c.extend([
                    I32Const(i32::MAX),
                    LocalSet(3),
                    I32Const(i32::MAX),
                    LocalSet(4),
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    call!(ARROW, "getDirection", "()I"),
                    LocalSet(2),
                ]);
                for dir in [1, 3, 5, 7] {
                    let (length, width) = if dir == 1 || dir == 5 { (4, 3) } else { (3, 4) };
                    c.extend([LocalGet(2), I32Const(dir), I32Eq, If(E)]);
                    own!("buttonWidth", "I");
                    c.extend([LocalTee(width), I32Const(2), I32Sub]);
                    if dir == 3 || dir == 5 {
                        own!("isFreeStanding", "Z");
                        c.push(I32Add);
                    }
                    c.extend([LocalSet(length), End]);
                }
            }
            c.extend([
                l.new_object(id),
                LocalTee(1),
                LocalGet(3),
                LocalGet(4),
                ctor!(DIM, "(II)V", id),
                LocalGet(1),
            ]);
        }
        _ => bail!("unknown metal scroll button"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    ops!(l, class, m, c, 0);
    let mut locals = vec![];
    let r = l.classes.load(RECT)?;
    macro_rules! coord {
        ($i:expr,$key:expr) => {
            field(r, read_slot(l, class, m, RECT, $key, "I")?, $i, &mut c)
        };
    }
    macro_rules! color {
        ($key:expr) => {{
            c.push(LocalGet(1));
            get!($key, u::COLOR);
            c.push(call!(G, "setColor", "(Ljava/awt/Color;)V"));
        }};
    }
    macro_rules! region {
        ($op:expr,$dx:expr,$dy:expr) => {{
            c.push(LocalGet(1));
            coord!(3, "x");
            coord!(3, "y");
            coord!(3, "width");
            c.extend([I32Const($dx), I32Add]);
            coord!(3, "height");
            c.extend([I32Const($dy), I32Add, call!(G, $op, u::AREA)]);
        }};
    }
    match m.name.as_str() {
        "paint" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(0),
                call!(u::BASIC, "getTrackBounds", u::GET_RECT),
                call!(u::BASIC, "paintTrack", u::PAINT),
                LocalGet(0),
                call!(u::BASIC, "getThumbBounds", u::GET_RECT),
                LocalTee(3),
                call!(RECT, "isEmpty", "()Z"),
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                call!(u::BASIC, "paintThumb", u::PAINT),
                End,
            ]);
        }
        "paintTrack" => {
            color!("trackColor");
            region!("fillRect", 0, 0);
            for (v, op) in [(1, "paintDecreaseHighlight"), (2, "paintIncreaseHighlight")] {
                get!("trackHighlight", "I");
                c.extend([
                    I32Const(v),
                    I32Eq,
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    call!(u::BASIC, op, "(Ljava/awt/Graphics;)V"),
                    End,
                ]);
            }
        }
        "paintThumb" => {
            c.extend([LocalGet(3), call!(RECT, "isEmpty", "()Z")]);
            bar!();
            c.extend([
                call!(AWT, "isEnabled", "()Z"),
                I32Eqz,
                I32Or,
                If(E),
                Return,
                End,
            ]);
            color!("thumbDarkShadowColor");
            region!("drawRect", -1, -1);
            color!("thumbColor");
            region!("fillRect", -1, -1);
            for (key, lines) in [
                ("thumbHighlightColor", [[1, 1, 1, -2], [2, 1, -3, 1]]),
                ("thumbLightShadowColor", [[2, -2, -2, -2], [-2, 1, -2, -3]]),
            ] {
                color!(key);
                for line in lines {
                    c.push(LocalGet(1));
                    for (i, offset) in line.into_iter().enumerate() {
                        coord!(3, if i % 2 == 0 { "x" } else { "y" });
                        if offset < 0 {
                            coord!(3, if i % 2 == 0 { "width" } else { "height" });
                            c.push(I32Add);
                        }
                        c.extend([I32Const(offset), I32Add]);
                    }
                    c.push(call!(G, "drawLine", u::AREA));
                }
            }
        }
        _ => {
            locals.extend([PAYLOAD, PAYLOAD, I, I, I, I]);
            color!("trackHighlightColor");
            get!("trackRect", u::RECT);
            c.extend([
                LocalSet(2),
                LocalGet(0),
                call!(u::BASIC, "getThumbBounds", u::GET_RECT),
                LocalSet(3),
            ]);
            bar!();
            c.extend([call!(BAR, "getOrientation", "()I"), If(E)]);
            for (axis, span, other, width) in
                [("y", "height", "x", "width"), ("x", "width", "y", "height")]
            {
                let v = axis == "y";
                if !v {
                    c.push(Else);
                }
                c.push(I32Const(i32::from(m.name == "paintIncreaseHighlight")));
                if !v {
                    bar!();
                    c.extend([
                        call!(
                            AWT,
                            "getComponentOrientation",
                            "()Ljava/awt/ComponentOrientation;"
                        ),
                        call!(ORIENT, "isLeftToRight", "()Z"),
                        I32Eqz,
                        I32Xor,
                    ]);
                }
                c.push(If(E));
                coord!(3, axis);
                coord!(3, span);
                c.extend([I32Add, LocalSet(4)]);
                coord!(2, axis);
                coord!(2, span);
                c.extend([I32Add, LocalSet(5), Else]);
                coord!(2, axis);
                c.push(LocalSet(4));
                coord!(3, axis);
                c.extend([LocalSet(5), End]);
                c.push(LocalGet(1));
                if v {
                    coord!(2, other);
                }
                c.push(LocalGet(4));
                if !v {
                    coord!(2, other);
                }
                if v {
                    coord!(2, width);
                }
                c.extend([LocalGet(5), LocalGet(4), I32Sub]);
                if !v {
                    coord!(2, width);
                }
                c.push(call!(G, "fillRect", u::AREA));
            }
            c.push(End);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
