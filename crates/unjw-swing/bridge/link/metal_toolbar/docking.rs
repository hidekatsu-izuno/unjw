//! Docking geometry, drag-handle hit testing and the headless window boundary.
use super::*;
const BORDER: &str = "java/awt/BorderLayout";
const MOUSE: &str = "java/awt/event/MouseEvent";
const P: &str = "Ljava/awt/Point;";
const D: &str = "java/awt/Dimension";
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
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! field_at {
        ($t:expr,$i:expr,$key:expr,$d:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $key, $d)?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field_at!(n, 0, $key, $d)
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
    macro_rules! pt {
        ($i:expr,$key:expr) => {
            field_at!(POINT, $i, $key, "I")
        };
    }
    macro_rules! dim {
        ($i:expr,$key:expr) => {
            field_at!(D, $i, $key, "I")
        };
    }
    match k {
        "<init>" if n == tb::MD => {
            let t = l.classes.load(tb::DOCK)?;
            let init = l
                .construct(class, &method(tb::DOCK, k, tb::ctor(tb::DOCK)), t, class)?
                .context("docking listener")?;
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2), Call(init)]);
        }
        "<init>" => {
            put!("owner", tb::OWNER, LocalGet(1));
            put!("toolBar", tb::BAR, LocalGet(2));
        }
        "setDragOffset" => {}
        "createFloatingFrame" | "createFloatingWindow" => throw(HEADLESS, l, &mut c),
        "setFloating" | "dragTo" | "floatAt" => {
            get!("toolBar", tb::BAR);
            c.extend([call!(BAR, "isFloatable", "()Z"), If(E)]);
            if k == "setFloating" {
                put!("floating", "Z", LocalGet(1));
            }
            c.push(LocalGet(0));
            get!("toolBar", tb::BAR);
            c.extend([call!(BASIC, "createFloatingWindow", tb::FLOAT), Drop, End]);
        }
        "canDock" => {
            locals.extend([I, PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                Block(E),
                LocalGet(2),
                RefIsNull,
                BrIf(0),
                LocalGet(1),
                LocalGet(2),
                call!(AWT, "contains", "(Ljava/awt/Point;)Z"),
                I32Eqz,
                BrIf(0),
            ]);
            get!("toolBar", tb::BAR);
            c.extend([
                LocalTee(4),
                call!(BAR, "getOrientation", "()I"),
                If(BlockType::Result(I)),
                LocalGet(4),
                call!(AWT, "getWidth", "()I"),
                Else,
                LocalGet(4),
                call!(AWT, "getHeight", "()I"),
                End,
                LocalSet(3),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(CT)?)),
                If(E),
                LocalGet(1),
                call!(CT, "getLayout", "()Ljava/awt/LayoutManager;"),
                LocalSet(5),
                End,
            ]);
            let border = l.classes.load(BORDER)?;
            for (edge, axis, dimension, end) in [
                ("North", "y", "getHeight", false),
                ("East", "x", "getWidth", true),
                ("West", "x", "getWidth", false),
                ("South", "y", "getHeight", true),
            ] {
                pt!(2, axis);
                if end {
                    c.extend([
                        LocalGet(1),
                        call!(AWT, dimension, "()I"),
                        LocalGet(3),
                        I32Sub,
                        I32GeS,
                    ]);
                } else {
                    c.extend([LocalGet(3), I32LtS]);
                }
                c.extend([
                    If(E),
                    LocalGet(5),
                    RefTestNonNull(HeapType::Concrete(border)),
                    If(E),
                    LocalGet(5),
                    LocalGet(1),
                    lit!(edge),
                    call!(
                        BORDER,
                        "getLayoutComponent",
                        "(Ljava/awt/Container;Ljava/lang/Object;)Ljava/awt/Component;"
                    ),
                    LocalTee(6),
                    RefIsNull,
                    LocalGet(6),
                    LocalGet(4),
                    RefEq,
                    I32Or,
                    If(E),
                    I32Const(1),
                    Return,
                    End,
                    Else,
                    I32Const(1),
                    Return,
                    End,
                    End,
                ]);
            }
            c.extend([End, I32Const(0)]);
        }
        "mouseDragged" if n == tb::MD => {
            get!("pressedInBumps", "Z");
            c.extend([
                If(E),
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(tb::DOCK, k, ui::MOUSE), false)?
                        .0,
                ),
                End,
            ]);
        }
        "mousePressed" if n == tb::MD => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(tb::DOCK, k, ui::MOUSE), false)?
                        .0,
                ),
            ]);
            field_at!(tb::DOCK, 0, "toolBar", tb::BAR);
            c.extend([
                LocalTee(2),
                call!(AWT, "isEnabled", "()Z"),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            put!("pressedInBumps", "Z", I32Const(0));
            c.extend([
                LocalGet(1),
                call!(MOUSE, "getPoint", "()Ljava/awt/Point;"),
                LocalSet(3),
                LocalGet(2),
                call!(BAR, "getOrientation", "()I"),
                I32Eqz,
                LocalSet(5),
                LocalGet(2),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
                LocalSet(6),
                Block(E),
            ]);
            pt!(3, "x");
            c.extend([
                LocalGet(5),
                If(BlockType::Result(I)),
                I32Const(14),
                Else,
                LocalGet(2),
                call!(AWT, "getWidth", "()I"),
                End,
                LocalSet(7),
            ]);
            // Convert the pointer to handle-relative x for right-to-left toolbars.
            locals.push(I);
            c.extend([
                LocalGet(5),
                LocalGet(6),
                I32And,
                If(BlockType::Result(I)),
                LocalGet(2),
                call!(AWT, "getWidth", "()I"),
                I32Const(14),
                I32Sub,
                Else,
                I32Const(0),
                End,
                I32Sub,
                LocalGet(7),
                I32GeU,
                BrIf(0),
            ]);
            pt!(3, "y");
            c.extend([
                LocalGet(5),
                If(BlockType::Result(I)),
                LocalGet(2),
                call!(AWT, "getHeight", "()I"),
                Else,
                I32Const(14),
                End,
                I32GeU,
                BrIf(0),
            ]);
            put!("pressedInBumps", "Z", I32Const(1));
            c.extend([
                LocalGet(2),
                call!(JC, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(4),
                LocalGet(5),
                If(E),
                LocalGet(6),
                If(E),
            ]);
            let t = l.classes.load(POINT)?;
            c.extend([LocalGet(3), cast(t)]);
            pt!(3, "x");
            c.extend([LocalGet(2), call!(AWT, "getWidth", "()I")]);
            dim!(4, "width");
            c.extend([
                I32Sub,
                I32Sub,
                store(t, slot(l, class, m, POINT, "x", "I")?),
                End,
            ]);
            for (axis, key, d) in [("y", "height", "getHeight"), ("x", "width", "getWidth")] {
                if axis == "x" {
                    c.push(Else);
                }
                c.extend([LocalGet(2), call!(AWT, d, "()I")]);
                dim!(4, key);
                c.extend([I32GtS, If(E), LocalGet(3), cast(t)]);
                pt!(3, axis);
                c.push(I64ExtendI32S);
                dim!(4, key);
                c.extend([
                    I64ExtendI32S,
                    I64Mul,
                    LocalGet(2),
                    call!(AWT, d, "()I"),
                    I64ExtendI32S,
                    I64DivS,
                    I32WrapI64,
                    store(t, slot(l, class, m, POINT, axis, "I")?),
                    End,
                ]);
            }
            c.push(End);
            field_at!(tb::DOCK, 0, "owner", tb::OWNER);
            c.extend([
                LocalGet(3),
                call!(METAL, "setDragOffset", "(Ljava/awt/Point;)V"),
                End,
            ]);
        }
        "mousePressed" | "mouseReleased" | "mouseDragged" => {
            get!("toolBar", tb::BAR);
            c.extend([call!(AWT, "isEnabled", "()Z"), I32Eqz, If(E), Return, End]);
            if k == "mousePressed" {
                put!("isDragging", "Z", I32Const(0));
            } else {
                if k == "mouseDragged" {
                    put!("isDragging", "Z", I32Const(1));
                }
                get!("isDragging", "Z");
                c.push(If(E));
                get!("origin", P);
                c.extend([
                    RefIsNull,
                    If(E),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    call!(
                        "java/awt/event/ComponentEvent",
                        "getComponent",
                        "()Ljava/awt/Component;"
                    ),
                    call!(AWT, "getLocationOnScreen", "()Ljava/awt/Point;"),
                    store(class, slot(l, class, m, n, "origin", P)?),
                    End,
                ]);
                get!("owner", tb::OWNER);
                c.extend([LocalGet(1), call!(MOUSE, "getPoint", "()Ljava/awt/Point;")]);
                get!("origin", P);
                c.extend([
                    call!(
                        BASIC,
                        if k == "mouseReleased" {
                            "floatAt"
                        } else {
                            "dragTo"
                        },
                        "(Ljava/awt/Point;Ljava/awt/Point;)V"
                    ),
                    End,
                ]);
                if k == "mouseReleased" {
                    put!("origin", P, RefNull(NULL_REF));
                    put!("isDragging", "Z", I32Const(0));
                }
            }
        }
        "mouseClicked" | "mouseMoved" | "mouseEntered" | "mouseExited" => {}
        _ => bail!("unknown toolbar docking method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
