//! BasicArrowButton uses the button model's pressed state and keeps custom
//! borders. The triangle rows share the same coordinates on both axes.
use super::*;
use unjw_swing::api::component::GET_MODEL;
const G: &str = "java/awt/Graphics";
const SET: &str = "(Ljava/awt/Color;)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == MODEL)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$t:expr) => {
            field(class, read_slot(l, class, m, u::ARROW, $k, $t)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$t:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, u::ARROW, $k, $t)?),
            ])
        };
    }
    macro_rules! color {
        ($k:expr) => {{
            c.push(LocalGet(1));
            get!($k, u::COLOR);
            c.push(call!(G, "setColor", SET));
        }};
    }
    match k {
        "<init>" if m.descriptor == "(I)V" => {
            let init = l
                .construct(class, &method(u::ARROW, "<init>", u::COLORS), class, class)?
                .context("arrow colors")?;
            c.extend([LocalGet(0), LocalGet(1)]);
            for key in [
                "control",
                "controlShadow",
                "controlDkShadow",
                "controlLtHighlight",
            ] {
                c.extend([
                    lit(l, key),
                    Call(l.call(
                        class,
                        &method(MANAGER, "getColor", "(Ljava/lang/Object;)Ljava/awt/Color;"),
                        false,
                    )?),
                ]);
            }
            c.push(Call(init));
        }
        "<init>" => {
            let button = l.classes.load(PUSH)?;
            let init = l
                .construct(class, &method(PUSH, "<init>", "()V"), button, class)?
                .context("arrow button")?;
            c.extend([
                LocalGet(0),
                Call(init),
                LocalGet(0),
                I32Const(0),
                call!(JC, "setRequestFocusEnabled", "(Z)V"),
                LocalGet(0),
                LocalGet(1),
                call!(u::ARROW, "setDirection", "(I)V"),
                LocalGet(0),
                LocalGet(2),
                call!(AWT, "setBackground", SET),
            ]);
            for (key, i) in [("shadow", 3), ("darkShadow", 4), ("highlight", 5)] {
                put!(key, u::COLOR, LocalGet(i));
            }
        }
        "getDirection" => get!("direction", "I"),
        "setDirection" => put!("direction", "I", LocalGet(1)),
        "getMinimumSize" | "getPreferredSize" | "getMaximumSize" => {
            let size = match k {
                "getPreferredSize" => 16,
                "getMinimumSize" => 5,
                _ => i32::MAX,
            };
            let dim = l.allocate(class, DIM)?;
            let init = l
                .construct(class, &method(DIM, "<init>", "(II)V"), dim, dim)?
                .context("arrow size")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(dim),
                LocalTee(1),
                I32Const(size),
                I32Const(size),
                Call(init),
                LocalGet(1),
            ]);
        }
        "isFocusTraversable" => c.push(I32Const(0)),
        "paint" => {
            locals.extend([PAYLOAD, I, I, I, I]);
            macro_rules! line {
                ($x:expr,$y:expr,$a:expr,$b:expr) => {{
                    c.push(LocalGet(1));
                    for (v, idx) in [($x, 3), ($y, 4), ($a, 3), ($b, 4)] {
                        if v < 0 {
                            c.extend([LocalGet(idx), I32Const(v), I32Add]);
                        } else {
                            c.push(I32Const(v));
                        }
                    }
                    c.push(call!(G, "drawLine", "(IIII)V"));
                }};
            }
            c.extend([
                LocalGet(1),
                call!(G, "getColor", "()Ljava/awt/Color;"),
                LocalSet(2),
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
                LocalSet(3),
                LocalGet(0),
                call!(AWT, "getHeight", "()I"),
                LocalSet(4),
                LocalGet(0),
                call!(BUTTON, "getModel", GET_MODEL),
                call!(MODEL, "isPressed", "()Z"),
                LocalSet(5),
                LocalGet(1),
                LocalGet(0),
                call!(AWT, "getBackground", "()Ljava/awt/Color;"),
                call!(G, "setColor", SET),
                LocalGet(1),
                I32Const(1),
                I32Const(1),
                LocalGet(3),
                I32Const(2),
                I32Sub,
                LocalGet(4),
                I32Const(2),
                I32Sub,
                call!(G, "fillRect", "(IIII)V"),
                LocalGet(0),
                call!(JC, "getBorder", GET_BORDER),
                RefIsNull,
                I32Eqz,
                LocalGet(0),
                call!(JC, "getBorder", GET_BORDER),
            ]);
            let res = l.classes.load(RESOURCE)?;
            l.type_test(res, &mut c);
            c.extend([
                I32Eqz,
                I32And,
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(JC, "paintBorder", "(Ljava/awt/Graphics;)V"),
                Else,
                LocalGet(5),
                If(E),
            ]);
            color!("shadow");
            c.extend([
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalGet(4),
                I32Const(1),
                I32Sub,
                call!(G, "drawRect", "(IIII)V"),
                Else,
            ]);
            line!(0, 0, 0, -1);
            line!(1, 0, -2, 0);
            color!("highlight");
            line!(1, 1, 1, -3);
            line!(2, 1, -3, 1);
            color!("shadow");
            line!(1, -2, -2, -2);
            line!(-2, 1, -2, -3);
            color!("darkShadow");
            line!(0, -1, -1, -1);
            line!(-1, -1, -1, 0);
            c.extend([
                End,
                End,
                LocalGet(3),
                I32Const(5),
                I32GeS,
                LocalGet(4),
                I32Const(5),
                I32GeS,
                I32And,
                If(E),
                LocalGet(3),
                LocalGet(4),
                LocalGet(3),
                LocalGet(4),
                I32LtS,
                Select,
                I32Const(4),
                I32Sub,
                I32Const(3),
                I32DivS,
                LocalTee(6),
                I32Const(2),
                I32LtS,
                If(E),
                I32Const(2),
                LocalSet(6),
                End,
                LocalGet(1),
                LocalGet(5),
                LocalGet(5),
                call!(G, "translate", "(II)V"),
                LocalGet(0),
                LocalGet(1),
            ]);
            for i in [3, 4] {
                c.extend([LocalGet(i), LocalGet(6), I32Sub, I32Const(2), I32DivS]);
            }
            c.push(LocalGet(6));
            get!("direction", "I");
            c.extend([
                LocalGet(0),
                call!(AWT, "isEnabled", "()Z"),
                call!(u::ARROW, "paintTriangle", u::TRIANGLE),
                LocalGet(1),
                I32Const(0),
                LocalGet(5),
                I32Sub,
                I32Const(0),
                LocalGet(5),
                I32Sub,
                call!(G, "translate", "(II)V"),
                End,
                LocalGet(1),
                LocalGet(2),
                call!(G, "setColor", SET),
            ]);
        }
        "paintTriangle" => {
            locals.push(PAYLOAD);
            locals.extend([I; 5]);
            c.extend([
                LocalGet(1),
                call!(G, "getColor", "()Ljava/awt/Color;"),
                LocalSet(7),
                LocalGet(4),
                I32Const(2),
                I32LtS,
                If(E),
                I32Const(2),
                LocalSet(4),
                End,
                LocalGet(4),
                I32Const(2),
                I32DivS,
                I32Const(1),
                I32Sub,
                LocalSet(8),
            ]);
            for (dir, vertical, reverse) in [
                (1, true, false),
                (3, false, true),
                (5, true, true),
                (7, false, false),
            ] {
                c.extend([LocalGet(5), I32Const(dir), I32Eq, If(E)]);
                macro_rules! line {
                    () => {{
                        c.push(LocalGet(1));
                        for end in [10, 11] {
                            c.extend([
                                LocalGet(2),
                                LocalGet(if vertical { end } else { 12 }),
                                I32Add,
                                LocalGet(3),
                                LocalGet(if vertical { 12 } else { end }),
                                I32Add,
                            ]);
                        }
                        c.push(call!(G, "drawLine", "(IIII)V"));
                    }};
                }
                for shadow in [true, false] {
                    if shadow {
                        if !reverse {
                            continue;
                        }
                        c.extend([LocalGet(6), I32Eqz, If(E)]);
                        color!("highlight");
                    } else {
                        c.extend([LocalGet(6), If(E)]);
                        color!("darkShadow");
                        c.push(Else);
                        color!("shadow");
                        c.push(End);
                    }
                    c.extend([
                        I32Const(0),
                        LocalSet(9),
                        Loop(E),
                        LocalGet(8),
                        LocalGet(9),
                        I32Sub,
                        I32Const(i32::from(shadow)),
                        I32Add,
                        LocalSet(10),
                        LocalGet(8),
                        LocalGet(9),
                        I32Add,
                        I32Const(i32::from(shadow)),
                        I32Add,
                        LocalSet(11),
                    ]);
                    if reverse {
                        c.extend([
                            LocalGet(4),
                            I32Const(i32::from(!shadow)),
                            I32Sub,
                            LocalGet(9),
                            I32Sub,
                        ]);
                    } else {
                        c.push(LocalGet(9));
                    }
                    c.push(LocalSet(12));
                    line!();
                    c.extend([
                        LocalGet(9),
                        I32Const(1),
                        I32Add,
                        LocalTee(9),
                        LocalGet(4),
                        I32LtS,
                        BrIf(0),
                        End,
                    ]);
                    if shadow {
                        c.push(End);
                    }
                }
                if !reverse {
                    c.extend([LocalGet(6), I32Eqz, If(E)]);
                    color!("highlight");
                    c.extend([
                        LocalGet(10),
                        I32Const(1),
                        I32Add,
                        LocalSet(10),
                        LocalGet(11),
                        I32Const(1),
                        I32Add,
                        LocalSet(11),
                        LocalGet(4),
                        LocalSet(12),
                    ]);
                    line!();
                    c.push(End);
                }
                c.push(End);
            }
            c.extend([LocalGet(1), LocalGet(7), call!(G, "setColor", SET)]);
        }
        _ => bail!("unknown arrow button {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
