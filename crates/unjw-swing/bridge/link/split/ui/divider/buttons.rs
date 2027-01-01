//! One-touch buttons collapse toward an edge and restore the previous location.
use super::*;
const ADD_BUTTON: &str = "(Ljava/awt/Component;)Ljava/awt/Component;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    match k {
        "<init>" => {
            put!("this$0", DIV_TYPE, LocalGet(1));
            if n == sp::TOGGLE {
                put!("left", "Z", LocalGet(2));
            }
        }
        "initButtons" => {
            let metal = l.classes.load(METAL_DIVIDER)?;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(metal)),
                If(EMPTY),
            ]);
            for (layout, d) in [
                (sp::METAL_BUTTONS, sp::METAL_INIT),
                (sp::BUTTONS, sp::DIV_INIT),
            ] {
                if layout == sp::BUTTONS {
                    c.push(Else);
                }
                let ty = l.allocate(class, layout)?;
                c.extend([
                    l.new_object(ty),
                    LocalTee(1),
                    LocalGet(0),
                    ctor!(layout, d, ty),
                ]);
            }
            c.extend([
                End,
                LocalGet(0),
                LocalGet(1),
                call!(CONT, "setLayout", SET_LAYOUT),
            ]);
        }
        "createLeftOneTouchButton" | "createRightOneTouchButton" => {
            locals.push(PAYLOAD);
            let arrow = unjw_swing::api::spinner_ui::ARROW;
            let ty = l.allocate(class, arrow)?;
            let left = k.starts_with("createLeft");
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                I32Const(if left { 7 } else { 3 }),
                I32Const(if left { 1 } else { 5 }),
            ]);
            get!("orientation", "I");
            c.extend([
                Select,
                ctor!(arrow, "(I)V", ty),
                LocalGet(1),
                I32Const(0),
                call!(COMPONENT, "setRequestFocusEnabled", "(Z)V"),
                LocalGet(1),
                I32Const(0),
                call!(AWT, "setFocusable", "(Z)V"),
                LocalGet(1),
            ]);
        }
        "oneTouchExpandableChanged" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let ty = l.allocate(class, sp::TOGGLE)?;
            pane!();
            c.push(call!(PANE, "isOneTouchExpandable", "()Z"));
            for key in ["leftButton", "rightButton"] {
                get!(key, sp::BUTTON);
                c.extend([RefIsNull, I32And]);
            }
            c.push(If(EMPTY));
            for (key, make, left) in [
                ("leftButton", "createLeftOneTouchButton", true),
                ("rightButton", "createRightOneTouchButton", false),
            ] {
                c.extend([
                    LocalGet(0),
                    call!(DIVIDER, make, sp::MAKE_BUTTON),
                    LocalSet(1),
                ]);
                put!(key, sp::BUTTON, LocalGet(1));
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    l.new_object(ty),
                    LocalTee(2),
                    LocalGet(0),
                    I32Const(left.into()),
                    ctor!(sp::TOGGLE, sp::TOGGLE_INIT, ty),
                    LocalGet(1),
                    LocalGet(2),
                    call!(
                        BUTTON,
                        "addActionListener",
                        "(Ljava/awt/event/ActionListener;)V"
                    ),
                    End,
                ]);
            }
            get!("leftButton", sp::BUTTON);
            c.push(RefIsNull);
            get!("rightButton", sp::BUTTON);
            c.extend([RefIsNull, I32Or, I32Eqz, If(EMPTY)]);
            for key in ["leftButton", "rightButton"] {
                c.push(LocalGet(0));
                get!(key, sp::BUTTON);
                c.extend([call!(CONT, "add", ADD_BUTTON), Drop]);
            }
            c.extend([End, End, LocalGet(0), call!(AWT, "revalidate", "()V")]);
            pane!();
            c.push(call!(AWT, "revalidate", "()V"));
        }
        "actionPerformed" => {
            get!("this$0", DIV_TYPE);
            get!("left", "Z");
            c.push(call!(DIVIDER, "toggle", "(Z)V"));
        }
        "toggle" => {
            locals.extend([PAYLOAD, I, I, I, I, I]);
            pane!();
            c.extend([call!(CONT, "getInsets", INSETS), LocalSet(2)]);
            get!("splitPaneUI", BASIC_TYPE);
            pane!();
            c.extend([call!(BASIC, "getDividerLocation", LOCATION), LocalSet(3)]);
            get!("orientation", "I");
            c.push(If(EMPTY));
            for (get, a, b) in [
                ("getWidth", "left", "right"),
                ("getHeight", "top", "bottom"),
            ] {
                if a == "top" {
                    c.push(Else);
                }
                object!(INS, 2, a);
                c.push(LocalSet(4));
                object!(INS, 2, b);
                c.push(LocalSet(5));
                pane!();
                c.extend([
                    call!(AWT, get, "()I"),
                    LocalGet(0),
                    call!(AWT, get, "()I"),
                    I32Sub,
                    LocalSet(6),
                ]);
            }
            c.extend([
                End,
                LocalGet(1),
                If(INT),
                LocalGet(3),
                LocalGet(6),
                LocalGet(5),
                I32Sub,
                I32GeS,
                Else,
                LocalGet(3),
                LocalGet(4),
                I32Eq,
                End,
                If(INT),
            ]);
            pane!();
            c.push(call!(PANE, "getMaximumDividerLocation", "()I"));
            pane!();
            c.extend([
                call!(PANE, "getLastDividerLocation", "()I"),
                static_call!("java/lang/Math", "min", "(II)I"),
                Else,
                LocalGet(4),
                LocalGet(6),
                LocalGet(4),
                I32Sub,
                LocalGet(1),
                Select,
                End,
                LocalTee(7),
                LocalGet(3),
                I32Ne,
                If(EMPTY),
            ]);
            pane!();
            c.extend([LocalGet(7), call!(PANE, "setDividerLocation", "(I)V")]);
            pane!();
            c.extend([
                LocalGet(3),
                call!(PANE, "setLastDividerLocation", "(I)V"),
                End,
            ]);
        }
        "addLayoutComponent" | "removeLayoutComponent" => {} // Buttons are tracked by the divider.
        "minimumLayoutSize" | "preferredLayoutSize" => {
            locals.push(PAYLOAD);
            let dim = l.allocate(class, DIM)?;
            if n == sp::BUTTONS {
                get!("this$0", DIV_TYPE);
                c.extend([
                    LocalGet(1),
                    RefEq,
                    If(EMPTY),
                    LocalGet(1),
                    call!(DIVIDER, "getPreferredSize", SIZE),
                    Return,
                    End,
                ]);
            }
            c.extend([
                l.new_object(dim),
                LocalTee(2),
                I32Const(0),
                I32Const(0),
                ctor!(DIM, "(II)V", dim),
                LocalGet(2),
            ]);
        }
        "layoutContainer" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I, I, I]);
            get!("this$0", DIV_TYPE);
            c.extend([LocalGet(1), RefEq, I32Eqz, If(EMPTY), Return, End]);
            if n == sp::METAL_BUTTONS {
                c.extend([
                    LocalGet(1),
                    call!(CONT, "getComponentCount", "()I"),
                    I32Const(2),
                    I32LtS,
                    If(EMPTY),
                    Return,
                    End,
                ]);
                for i in [0, 1] {
                    c.extend([
                        LocalGet(1),
                        I32Const(i),
                        call!(CONT, "getComponent", "(I)Ljava/awt/Component;"),
                        LocalSet(2 + i as u32),
                    ]);
                }
            } else {
                read!(DIVIDER, 1, "leftButton", sp::BUTTON);
                c.extend([LocalTee(2), RefIsNull]);
                read!(DIVIDER, 1, "rightButton", sp::BUTTON);
                c.extend([LocalTee(3), RefIsNull, I32Or, If(EMPTY), Return, End]);
            }
            c.extend([
                LocalGet(1),
                call!(
                    DIVIDER,
                    "getBasicSplitPaneUI",
                    "()Ljavax/swing/plaf/basic/BasicSplitPaneUI;"
                ),
                call!(BASIC, "getSplitPane", GET_PANE),
            ]);
            c.extend([
                call!(PANE, "isOneTouchExpandable", "()Z"),
                I32Eqz,
                If(EMPTY),
            ]);
            for i in [2, 3] {
                c.extend([
                    LocalGet(i),
                    I32Const(-5),
                    I32Const(-5),
                    I32Const(1),
                    I32Const(1),
                    call!(AWT, "setBounds", "(IIII)V"),
                ]);
            }
            c.extend([
                Return,
                End,
                LocalGet(1),
                call!(DIVIDER, "getInsets", INSETS),
                LocalSet(4),
            ]);
            c.extend([
                LocalGet(1),
                call!(
                    DIVIDER,
                    "getBasicSplitPaneUI",
                    "()Ljavax/swing/plaf/basic/BasicSplitPaneUI;"
                ),
                call!(BASIC, "getOrientation", "()I"),
            ]);
            c.push(If(EMPTY));
            for (x, first, last, other, get) in [
                (true, "left", "right", "top", "getWidth"),
                (false, "top", "bottom", "left", "getHeight"),
            ] {
                if !x {
                    c.push(Else);
                }
                c.extend([
                    LocalGet(1),
                    if n == sp::METAL_BUTTONS {
                        call!(DIVIDER, "getDividerSize", "()I")
                    } else {
                        call!(AWT, get, "()I")
                    },
                    LocalTee(5),
                ]);
                object!(INS, 4, first);
                object!(INS, 4, last);
                c.extend([
                    I32Add,
                    I32Sub,
                    I32Const(0),
                    static_call!("java/lang/Math", "max", "(II)I"),
                    I32Const(6),
                    static_call!("java/lang/Math", "min", "(II)I"),
                    LocalSet(6),
                ]);
                if n == sp::METAL_BUTTONS {
                    object!(INS, 4, first);
                    c.extend([LocalSet(7), I32Const(0), LocalSet(8)]);
                } else {
                    c.extend([
                        LocalGet(5),
                        LocalGet(6),
                        I32Sub,
                        I32Const(2),
                        I32DivS,
                        LocalSet(7),
                    ]);
                    object!(INS, 4, other);
                    c.push(LocalSet(8));
                }
                for (i, offset) in [(2, 2), (3, 14)] {
                    c.push(LocalGet(i));
                    for axis in [true, false] {
                        if x == axis {
                            c.push(LocalGet(7));
                        } else {
                            c.extend([LocalGet(8), I32Const(offset), I32Add]);
                        }
                    }
                    for axis in [true, false] {
                        c.push(LocalGet(6));
                        if x != axis {
                            c.extend([I32Const(2), I32Mul]);
                        }
                    }
                    c.push(call!(AWT, "setBounds", "(IIII)V"));
                }
            }
            c.push(End);
        }
        _ => bail!("unsupported one touch button {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
