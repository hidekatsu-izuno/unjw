use super::*;
const ML: &str = "(Ljava/awt/event/MouseListener;)V";
const MT: &str = "(Ljava/awt/event/MouseMotionListener;)V";
const PC: &str = "(Ljava/beans/PropertyChangeListener;)V";
const PROP_EVENT: &str = "java/beans/PropertyChangeEvent";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let (n, k) = (m.class.as_str(), m.name.as_str());
    let base = l.classes.load(u::BASIC)?;
    let mut locals = vec![];
    let installing = matches!(k, "installListeners" | "uninstallListeners" | "syncButtons");
    let ui = if installing { 0 } else { 2 };
    ops!(l, class, m, c, ui);
    let listener_type = |ty: &str| {
        if ty == u::PROPS {
            u::PROP.to_owned()
        } else {
            format!("L{ty};")
        }
    };
    macro_rules! listener {
        ($i:expr) => {{
            let (key, _, ty) = u::LISTENERS[$i];
            get!(key, &listener_type(ty));
        }};
    }
    macro_rules! me {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! save {
        ($key:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
        };
    }
    macro_rules! stop {
        () => {{
            get!("scrollTimer", u::TIMER);
            c.push(call!(TIMER, "stop", "()V"));
        }};
    }
    macro_rules! layout {
        () => {{
            c.push(LocalGet(ui));
            bar!();
            c.push(call!(
                u::BASIC,
                "layoutContainer",
                "(Ljava/awt/Container;)V"
            ));
            bar!();
            c.push(call!(AWT, "repaint", "()V"));
        }};
    }
    if k == "<init>" {
        save!("this$0", u::OUTER, LocalGet(1));
        if n == u::REPEAT {
            let custom = m.descriptor == u::REPEAT_INIT;
            save!(
                "direction",
                "I",
                if custom { LocalGet(2) } else { I32Const(1) }
            );
            save!(
                "useBlockIncrement",
                "Z",
                if custom { LocalGet(3) } else { I32Const(0) }
            );
        }
        c.push(End);
        return Ok(Body::new([], c));
    }
    if !installing {
        locals.push(PAYLOAD);
        me!("this$0", u::OUTER);
        c.push(LocalSet(ui));
    }
    macro_rules! free {
        ($idx:expr) => {{
            let metal = l.classes.load(u::METAL)?;
            c.extend([
                Call(l.class_mirror(metal).1),
                LocalGet(ui),
                call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                If(E),
            ]);
            bar!();
            c.extend([
                lit!(u::FREE),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                I32Const(0),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                RefEq,
                I32Eqz,
                LocalSet($idx),
            ]);
            field(
                metal,
                read_slot(l, class, m, u::METAL, "isFreeStanding", "Z")?,
                ui,
                &mut c,
            );
            c.extend([
                LocalGet($idx),
                I32Ne,
                If(E),
                LocalGet(ui),
                cast(metal),
                LocalGet($idx),
                store(metal, slot(l, class, m, u::METAL, "isFreeStanding", "Z")?),
                LocalGet(ui),
                cast(metal),
            ]);
            field(
                metal,
                read_slot(l, class, m, u::METAL, "scrollBarWidth", "I")?,
                ui,
                &mut c,
            );
            c.extend([
                I32Const(2),
                I32Const(-2),
                LocalGet($idx),
                Select,
                I32Add,
                store(metal, slot(l, class, m, u::METAL, "scrollBarWidth", "I")?),
            ]);
            for key in ["increaseButton", "decreaseButton"] {
                field(
                    metal,
                    read_slot(l, class, m, u::METAL, key, u::METAL_BTN)?,
                    ui,
                    &mut c,
                );
                c.extend([RefIsNull, If(E), Else]);
                field(
                    metal,
                    read_slot(l, class, m, u::METAL, key, u::METAL_BTN)?,
                    ui,
                    &mut c,
                );
                c.extend([
                    LocalGet($idx),
                    call!(u::BUTTON, "setFreeStanding", "(Z)V"),
                    End,
                ]);
            }
            c.extend([End, End]);
        }};
    }
    match k {
        "installListeners" | "uninstallListeners" => {
            let add = k == "installListeners";
            let prefix = if add { "add" } else { "remove" };
            if add {
                locals.push(PAYLOAD);
                for &(key, factory, ty) in u::LISTENERS {
                    let desc = if ty == u::PROPS {
                        u::PROP.to_owned()
                    } else {
                        format!("L{ty};")
                    };
                    c.extend([
                        LocalGet(0),
                        cast(base),
                        LocalGet(0),
                        call!(u::BASIC, factory, &format!("(){desc}")),
                        store(base, slot(l, class, m, u::BASIC, key, &desc)?),
                    ]);
                }
                let id = l.allocate(class, TIMER)?;
                c.extend([l.new_object(id), LocalTee(1), I32Const(60)]);
                listener!(3);
                c.extend([
                    ctor!(TIMER, "(ILjava/awt/event/ActionListener;)V", id),
                    LocalGet(1),
                    I32Const(300),
                    call!(TIMER, "setInitialDelay", "(I)V"),
                ]);
                set!("scrollTimer", u::TIMER, LocalGet(1));
                c.extend([LocalGet(0), call!(u::BASIC, "syncButtons", "()V")]);
            } else {
                stop!();
            }
            for (name, d, i) in [
                ("MouseListener", ML, 0),
                ("MouseMotionListener", MT, 0),
                ("PropertyChangeListener", PC, 4),
            ] {
                bar!();
                listener!(i);
                c.push(call!(AWT, &format!("{prefix}{name}"), d));
            }
            bar!();
            c.push(call!(BAR, "getModel", READ_RANGE));
            listener!(2);
            c.push(call!(BOUNDED, &format!("{prefix}ChangeListener"), CHANGE));
            for key in ["incrButton", "decrButton"] {
                get!(key, u::ARROW);
                c.extend([RefIsNull, If(E), Else]);
                get!(key, u::ARROW);
                listener!(1);
                c.extend([call!(AWT, &format!("{prefix}MouseListener"), ML), End]);
            }
            if !add {
                for &(key, _, ty) in u::LISTENERS {
                    set!(key, &listener_type(ty), RefNull(NULL_REF));
                }
            }
        }
        "stateChanged" => {
            layout!();
        }
        "propertyChange" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(PROP_EVENT, "getPropertyName", "()Ljava/lang/String;"),
                LocalSet(3),
            ]);
            macro_rules! prop {
                ($key:expr) => {
                    c.extend([
                        lit!($key),
                        LocalGet(3),
                        call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    ])
                };
            }
            prop!("model");
            c.push(If(E));
            for (getter, op) in [
                ("getOldValue", "removeChangeListener"),
                ("getNewValue", "addChangeListener"),
            ] {
                c.extend([
                    LocalGet(1),
                    call!(PROP_EVENT, getter, "()Ljava/lang/Object;"),
                ]);
                listener!(2);
                c.push(call!(BOUNDED, op, CHANGE));
            }
            layout!();
            c.push(End);
            prop!(u::FREE);
            prop!("orientation");
            prop!("componentOrientation");
            c.extend([
                I32Or,
                I32Or,
                If(E),
                LocalGet(ui),
                call!(u::BASIC, "syncButtons", "()V"),
                End,
            ]);
        }
        "syncButtons" if n == u::METAL => {
            locals.push(I);
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(u::BASIC, k, "()V"), false)?.0),
            ]);
            free!(1);
        }
        "syncButtons" => {
            for (key, v, a, b) in [("incrButton", 5, 3, 7), ("decrButton", 1, 7, 3)] {
                let arrow = l.classes.load(ARROW)?;
                c.push(Call(l.class_mirror(arrow).1));
                get!(key, u::ARROW);
                c.extend([
                    call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                    If(E),
                ]);
                get!(key, u::ARROW);
                bar!();
                c.extend([
                    call!(BAR, "getOrientation", "()I"),
                    If(INT),
                    I32Const(v),
                    Else,
                    I32Const(a),
                    I32Const(b),
                ]);
                bar!();
                c.extend([
                    call!(
                        AWT,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!(ORIENT, "isLeftToRight", "()Z"),
                    Select,
                    End,
                    call!(ARROW, "setDirection", "(I)V"),
                    End,
                ]);
            }
        }
        "setDirection" => save!("direction", "I", LocalGet(1)),
        "setScrollByBlock" => save!("useBlockIncrement", "Z", LocalGet(1)),
        "actionPerformed" => {
            bar!();
            c.extend([call!(AWT, "isEnabled", "()Z"), I32Eqz, If(E)]);
            stop!();
            c.extend([Return, End]);
            me!("useBlockIncrement", "Z");
            c.push(If(E));
            for op in ["scrollByBlock", "scrollByUnit"] {
                if op == "scrollByUnit" {
                    c.push(Else);
                }
                c.push(LocalGet(ui));
                me!("direction", "I");
                c.push(call!(u::BASIC, op, "(I)V"));
            }
            c.push(End);
            me!("direction", "I");
            c.extend([I32Const(0), I32GtS, If(INT)]);
            bar!();
            c.push(call!(BAR, "getValue", "()I"));
            bar!();
            c.extend([call!(BAR, "getVisibleAmount", "()I"), I32Add]);
            bar!();
            c.extend([call!(BAR, "getMaximum", "()I"), I32GeS, Else]);
            bar!();
            c.push(call!(BAR, "getValue", "()I"));
            bar!();
            c.extend([call!(BAR, "getMinimum", "()I"), I32LeS, End, If(E)]);
            stop!();
            c.push(End);
        }
        "mouseReleased" => {
            stop!();
            if n == u::ARROWS {
                save!("handledEvent", "Z", I32Const(0));
            } else {
                set!("isDragging", "Z", I32Const(0));
                set!("trackHighlight", "I", I32Const(0));
                save!("offset", "I", I32Const(0));
            }
            bar!();
            c.extend([I32Const(0), call!(BAR, "setValueIsAdjusting", "(Z)V")]);
        }
        _ => return mouse(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
// Locals 2..4 hold the delegate, thumb and track. 5 is the axis, 6 the
// mirrored direction, 7 the cursor position and 8 the increment sign.
fn mouse<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let (n, k) = (m.class.as_str(), m.name.as_str());
    let locals = [PAYLOAD, PAYLOAD, PAYLOAD, I, I, I, I];
    ops!(l, class, m, c, 2);
    let r = l.classes.load(RECT)?;
    macro_rules! axis {
        ($i:expr,$v:expr,$h:expr) => {{
            c.extend([LocalGet(5), If(INT)]);
            field(r, read_slot(l, class, m, RECT, $v, "I")?, $i, &mut c);
            c.push(Else);
            field(r, read_slot(l, class, m, RECT, $h, "I")?, $i, &mut c);
            c.push(End);
        }};
    }
    macro_rules! inside {
        () => {
            c.extend([
                LocalGet(3),
                LocalGet(1),
                call!(EVENT, "getX", "()I"),
                LocalGet(1),
                call!(EVENT, "getY", "()I"),
                call!(RECT, "contains", "(II)Z"),
            ])
        };
    }
    macro_rules! middle {
        () => {
            c.extend([
                LocalGet(1),
                stat!(
                    UTILITIES,
                    "isMiddleMouseButton",
                    "(Ljava/awt/event/MouseEvent;)Z"
                ),
            ])
        };
    }
    if k == "mouseExited" {
        c.extend([
            LocalGet(2),
            I32Const(0),
            call!(u::BASIC, "setThumbRollover", "(Z)V"),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    bar!();
    c.extend([call!(AWT, "isEnabled", "()Z"), I32Eqz, If(E), Return, End]);
    if k == "mousePressed" {
        c.extend([
            LocalGet(1),
            stat!(
                UTILITIES,
                "isLeftMouseButton",
                "(Ljava/awt/event/MouseEvent;)Z"
            ),
        ]);
        if n == u::TRACK {
            middle!();
            c.extend([
                LocalGet(2),
                call!(u::BASIC, "getSupportsAbsolutePositioning", "()Z"),
                I32And,
                I32Or,
            ]);
        }
        c.extend([I32Eqz, If(E), Return, End]);
        get!("scrollTimer", u::TIMER);
        c.push(call!(TIMER, "stop", "()V"));
    }
    if n == u::ARROWS {
        c.extend([
            LocalGet(0),
            cast(class),
            I32Const(1),
            store(class, slot(l, class, m, n, "handledEvent", "Z")?),
            I32Const(1),
            I32Const(-1),
            LocalGet(1),
            call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
        ]);
        get!("incrButton", u::ARROW);
        c.extend([
            RefEq,
            Select,
            LocalSet(8),
            LocalGet(2),
            LocalGet(8),
            call!(u::BASIC, "scrollByUnit", "(I)V"),
        ]);
        field(
            class,
            read_slot(l, class, m, n, "handledEvent", "Z")?,
            0,
            &mut c,
        );
        get!("buttonListener", &format!("L{};", u::ARROWS));
        c.extend([LocalGet(0), RefEq, I32And, I32Eqz, If(E), Return, End]);
    } else {
        get!("thumbRect", u::RECT);
        c.push(LocalSet(3));
        if k == "mouseMoved" {
            c.push(LocalGet(2));
            inside!();
            c.extend([call!(u::BASIC, "setThumbRollover", "(Z)V"), End]);
            return Ok(Body::new(locals, c));
        }
        get!("trackRect", u::RECT);
        c.push(LocalSet(4));
        bar!();
        c.extend([call!(BAR, "getOrientation", "()I"), LocalTee(5), I32Eqz]);
        bar!();
        c.extend([
            call!(
                AWT,
                "getComponentOrientation",
                "()Ljava/awt/ComponentOrientation;"
            ),
            call!(ORIENT, "isLeftToRight", "()Z"),
            I32Eqz,
            I32And,
            LocalSet(6),
        ]);
        for (key, op) in [("currentMouseX", "getX"), ("currentMouseY", "getY")] {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                call!(EVENT, op, "()I"),
                store(class, slot(l, class, m, n, key, "I")?),
            ]);
        }
        c.extend([
            LocalGet(1),
            call!(EVENT, "getY", "()I"),
            LocalGet(1),
            call!(EVENT, "getX", "()I"),
            LocalGet(5),
            Select,
            LocalSet(7),
        ]);
        if k == "mousePressed" {
            bar!();
            c.extend([I32Const(1), call!(BAR, "setValueIsAdjusting", "(Z)V")]);
            inside!();
            c.push(If(E));
            set!("isDragging", "Z", I32Const(1));
            c.extend([LocalGet(0), cast(class), LocalGet(7)]);
            axis!(3, "y", "x");
            c.extend([
                I32Sub,
                store(class, slot(l, class, m, n, "offset", "I")?),
                Return,
                End,
            ]);
            middle!();
            c.push(If(E));
            set!("isDragging", "Z", I32Const(1));
            c.extend([LocalGet(0), cast(class)]);
            axis!(3, "height", "width");
            c.extend([
                I32Const(2),
                I32DivS,
                store(class, slot(l, class, m, n, "offset", "I")?),
                End,
            ]);
        }
        get!("isDragging", "Z");
        c.push(If(E));
        bar!();
        for getter in ["getMinimum", "getMaximum", "getVisibleAmount"] {
            bar!();
            c.push(call!(BAR, getter, "()I"));
        }
        axis!(4, "height", "width");
        axis!(3, "height", "width");
        c.extend([I32Sub, LocalGet(7)]);
        field(class, read_slot(l, class, m, n, "offset", "I")?, 0, &mut c);
        c.push(I32Sub);
        axis!(4, "y", "x");
        c.extend([
            I32Sub,
            LocalGet(6),
            Call(l.import(Import::SwingScrollDrag)),
            call!(BAR, "setValue", "(I)V"),
        ]);
        bar!();
        c.extend([call!(BAR, "getOrientation", "()I"), If(E), LocalGet(2)]);
        bar!();
        c.extend([
            call!(u::BASIC, "layoutVScrollbar", u::BAR),
            Else,
            LocalGet(2),
        ]);
        bar!();
        c.extend([
            call!(u::BASIC, "layoutHScrollbar", u::BAR),
            End,
            Return,
            End,
        ]);
        if k == "mouseDragged" {
            c.push(End);
            return Ok(Body::new(locals, c));
        }
        c.extend([I32Const(-1), I32Const(1), LocalGet(7)]);
        axis!(3, "y", "x");
        c.extend([
            I32LtS,
            LocalGet(6),
            I32Xor,
            Select,
            LocalSet(8),
            LocalGet(2),
            cast(l.classes.load(u::BASIC)?),
            I32Const(1),
            I32Const(2),
            LocalGet(8),
            I32Const(0),
            I32LtS,
            Select,
        ]);
        let base = l.classes.load(u::BASIC)?;
        c.extend([
            store(base, slot(l, class, m, u::BASIC, "trackHighlight", "I")?),
            LocalGet(2),
            LocalGet(8),
            call!(u::BASIC, "scrollByBlock", "(I)V"),
        ]);
    }
    bar!();
    c.extend([RefIsNull, If(E), Return, End]);
    bar!();
    c.extend([call!(AWT, "isEnabled", "()Z"), I32Eqz, If(E), Return, End]);
    for (key, d, v) in [
        ("setDirection", "(I)V", LocalGet(8)),
        (
            "setScrollByBlock",
            "(Z)V",
            I32Const(i32::from(n == u::TRACK)),
        ),
    ] {
        get!("scrollListener", &format!("L{};", u::REPEAT));
        c.extend([v, call!(u::REPEAT, key, d)]);
    }
    get!("scrollTimer", u::TIMER);
    c.extend([call!(TIMER, "start", "()V"), End]);
    Ok(Body::new(locals, c))
}
