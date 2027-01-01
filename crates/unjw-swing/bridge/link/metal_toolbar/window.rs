use super::*;
const G: &str = "java/awt/Graphics";
const WINDOW: &str = "java/awt/Window";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $d)?),
            ])
        };
    }
    macro_rules! bar {
        ($i:expr) => {
            field(
                l.classes.load(BASIC)?,
                read_slot(l, class, m, BASIC, "toolBar", tb::BAR)?,
                $i,
                &mut c,
            )
        };
    }
    match k {
        "createFrameListener" => {
            let t = l.allocate(class, tb::FRAME)?;
            let init = l
                .construct(
                    class,
                    &method(tb::FRAME, "<init>", tb::ctor(tb::FRAME)),
                    t,
                    t,
                )?
                .context("toolbar frame listener")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(t),
                LocalTee(1),
                LocalGet(0),
                Call(init),
                LocalGet(1),
            ]);
        }
        "windowClosing" => {
            locals.push(PAYLOAD);
            get!("delegate", tb::OWNER);
            c.push(LocalSet(2));
            bar!(2);
            c.extend([
                call!(BAR, "isFloatable", "()Z"),
                If(E),
                LocalGet(2),
                I32Const(0),
                RefNull(NULL_REF),
                call!(BASIC, "setFloating", "(ZLjava/awt/Point;)V"),
                End,
            ]);
        }
        "createDragWindow" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(BASIC, "createFloatingWindow", tb::FLOAT),
                Drop,
            ]);
            throw(HEADLESS, l, &mut c);
        }
        "<init>" => {
            let (parent, d) = if n == tb::FRAME {
                ("java/awt/event/WindowAdapter", "()V")
            } else {
                (WINDOW, "(Ljava/awt/Window;)V")
            };
            let t = l.classes.load(parent)?;
            let init = l
                .construct(class, &method(parent, k, d), t, class)?
                .context("toolbar window parent")?;
            c.push(LocalGet(0));
            if n == tb::WINDOW {
                c.push(LocalGet(2));
            }
            c.push(Call(init));
            put!("delegate", tb::OWNER, LocalGet(1));
            if n == tb::WINDOW {
                c.extend([LocalGet(0), cast(class)]);
                bar!(1);
                c.extend([
                    call!(BAR, "getOrientation", "()I"),
                    store(class, slot(l, class, m, n, "orientation", "I")?),
                ]);
                let color = l.allocate(class, "java/awt/Color")?;
                let new = l
                    .construct(
                        class,
                        &method("java/awt/Color", "<init>", "(I)V"),
                        color,
                        color,
                    )?
                    .context("toolbar color")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(color),
                    LocalTee(3),
                    I32Const(0x808080),
                    Call(new),
                ]);
                put!("borderColor", tb::COLOR, LocalGet(3));
            }
        }
        "paintDragWindow" => {
            locals.push(PAYLOAD);
            get!("dragWindow", tb::WINDOW_TYPE);
            c.push(LocalSet(2));
            for border in [false, true] {
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    if border {
                        call!(tb::WINDOW, "getBorderColor", "()Ljava/awt/Color;")
                    } else {
                        call!(AWT, "getBackground", "()Ljava/awt/Color;")
                    },
                    call!(G, "setColor", "(Ljava/awt/Color;)V"),
                    LocalGet(1),
                    I32Const(0),
                    I32Const(0),
                ]);
                for key in ["getWidth", "getHeight"] {
                    c.extend([LocalGet(2), call!(AWT, key, "()I")]);
                    if border {
                        c.extend([I32Const(1), I32Sub]);
                    }
                }
                c.push(call!(
                    G,
                    if border { "drawRect" } else { "fillRect" },
                    "(IIII)V"
                ));
            }
        }
        "getInsets" => {
            locals.push(PAYLOAD);
            let t = l.allocate(class, "java/awt/Insets")?;
            let init = l
                .construct(class, &method("java/awt/Insets", "<init>", "(IIII)V"), t, t)?
                .context("toolbar drag insets")?;
            c.extend([
                l.new_object(t),
                LocalTee(1),
                I32Const(1),
                I32Const(1),
                I32Const(1),
                I32Const(1),
                Call(init),
                LocalGet(1),
            ]);
        }
        "getOffset" => get!("offset", "Ljava/awt/Point;"),
        "setOffset" => put!("offset", "Ljava/awt/Point;", LocalGet(1)),
        "getBorderColor" => get!("borderColor", tb::COLOR),
        "setBorderColor" => {
            get!("borderColor", tb::COLOR);
            c.extend([LocalGet(1), RefEq, I32Eqz, If(E)]);
            put!("borderColor", tb::COLOR, LocalGet(1));
            c.extend([LocalGet(0), call!(AWT, "repaint", "()V"), End]);
        }
        "paint" => {
            get!("delegate", tb::OWNER);
            c.extend([
                LocalGet(1),
                call!(BASIC, "paintDragWindow", "(Ljava/awt/Graphics;)V"),
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(WINDOW, k, &m.descriptor), false)?
                        .0,
                ),
            ]);
        }
        "getOrientation" => get!("orientation", "I"),
        "setOrientation" => {
            locals.extend([I, I, PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([LocalGet(0), call!(AWT, "isShowing", "()Z"), If(E)]);
            get!("orientation", "I");
            c.extend([LocalGet(1), I32Ne, If(E)]);
            put!("orientation", "I", LocalGet(1));
            c.extend([
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
                LocalSet(2),
                LocalGet(0),
                call!(AWT, "getHeight", "()I"),
                LocalSet(3),
                LocalGet(0),
                LocalGet(3),
                LocalGet(2),
                call!(AWT, "setSize", "(II)V"),
            ]);
            get!("offset", "Ljava/awt/Point;");
            c.extend([LocalTee(4), RefIsNull, I32Eqz, If(E)]);
            get!("delegate", tb::OWNER);
            c.push(LocalSet(5));
            bar!(5);
            let point = l.allocate(class, POINT)?;
            let init = l
                .construct(class, &method(POINT, "<init>", "(II)V"), point, point)?
                .context("drag offset")?;
            c.extend([
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
                LocalSet(7),
                l.new_object(point),
                LocalTee(6),
            ]);
            locals.push(I);
            for (key, index, o) in [("y", 3, 0), ("x", 2, 1)] {
                c.extend([
                    LocalGet(7),
                    LocalGet(1),
                    I32Const(o),
                    I32Eq,
                    I32And,
                    If(BlockType::Result(I)),
                    LocalGet(index),
                ]);
                let slot = read_slot(l, class, m, POINT, key, "I")?;
                field(point, slot, 4, &mut c);
                c.extend([I32Sub, Else]);
                field(point, slot, 4, &mut c);
                c.push(End);
            }
            c.extend([
                Call(init),
                LocalGet(0),
                LocalGet(6),
                call!(tb::WINDOW, "setOffset", "(Ljava/awt/Point;)V"),
                End,
                LocalGet(0),
                call!(AWT, "repaint", "()V"),
                End,
                End,
            ]);
        }
        _ => bail!("unknown toolbar window method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
