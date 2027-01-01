//! Per-VM tooltip manager, listener identities and event routing.
use super::*;
use unjw_swing::api::{
    component::{COMPONENT, MENU_ITEM, TIP},
    laf::{FACTORY, GET_FACTORY, GET_POPUP, POPUP},
    menu::{KEY_BASE, MOUSE_BASE},
    timer::{TIMER, TIMER_TYPE},
    tooltip::*,
};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const MOTION_ARG: &str = "(Ljava/awt/event/MouseMotionListener;)V";
const EVENT: &str = "Ljava/awt/event/MouseEvent;";
const WINDOW: &str = "Ljavax/swing/Popup;";
const TEXT: &str = "Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let key = m.name.as_str();
    if key != "sharedInstance" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $k, $d)?),
            ])
        };
    }
    macro_rules! stop {
        ($k:expr) => {{
            get!($k, TIMER_TYPE);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            get!($k, TIMER_TYPE);
            c.extend([call!(TIMER, "stop", "()V"), End]);
        }};
    }
    macro_rules! restart {
        ($i:expr) => {{
            let (adapter, field_name, delay) = TIMERS[$i];
            let local = l.signature(&m.descriptor)?.params.len() as u32 + 1 + locals.len() as u32;
            locals.extend([PAYLOAD, PAYLOAD]);
            let ty = l.allocate(class, adapter)?;
            let init = l
                .construct(class, &method(adapter, "<init>", ADAPTER_INIT), ty, ty)?
                .context("tooltip timeout")?;
            let timer = l.allocate(class, TIMER)?;
            let ctor = l
                .construct(
                    class,
                    &method(TIMER, "<init>", "(ILjava/awt/event/ActionListener;)V"),
                    timer,
                    timer,
                )?
                .context("tooltip timer")?;
            get!(field_name, TIMER_TYPE);
            c.extend([
                RefIsNull,
                If(EMPTY),
                l.new_object(ty),
                LocalTee(local),
                LocalGet(0),
                Call(init),
                l.new_object(timer),
                LocalTee(local + 1),
                I32Const(0),
                LocalGet(local),
                Call(ctor),
                LocalGet(local + 1),
                I32Const(0),
                call!(TIMER, "setRepeats", "(Z)V"),
            ]);
            put!(field_name, TIMER_TYPE, LocalGet(local + 1));
            c.push(End);
            get!(field_name, TIMER_TYPE);
            get!(delay, "I");
            c.push(call!(TIMER, "setInitialDelay", "(I)V"));
            get!(field_name, TIMER_TYPE);
            c.push(call!(TIMER, "restart", "()V"));
        }};
    }
    match key {
        "<init>" if TIMERS.iter().any(|(t, _, _)| owner == *t) => {
            put!("this$0", INSTANCE, LocalGet(1))
        }
        "actionPerformed" => {
            let index = TIMERS
                .iter()
                .position(|(t, _, _)| *t == owner)
                .context("timer listener")?;
            get!("this$0", INSTANCE);
            c.extend([I32Const(index as i32), call!(MANAGER, "tipTimeout", "(I)V")]);
        }
        "tipTimeout" => {
            c.extend([LocalGet(1), I32Eqz, If(EMPTY)]);
            get!("insideComponent", COMP);
            c.extend([RefIsNull, If(EMPTY), Return, End]);
            get!("insideComponent", COMP);
            c.extend([
                call!(AWT, "isShowing", "()Z"),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
            ]);
            get!("mouseEvent", EVENT);
            c.extend([RefIsNull, If(EMPTY), Return, End]);
            get!("insideComponent", COMP);
            get!("mouseEvent", EVENT);
            locals.push(PAYLOAD);
            c.extend([
                call!(
                    COMPONENT,
                    "getToolTipText",
                    unjw_swing::api::table_component::TOOL_TIP
                ),
                LocalSet(2),
            ]);
            put!("toolTipText", TEXT, LocalGet(2));
            c.extend([LocalGet(2), RefIsNull, If(EMPTY)]);
            put!("insideComponent", COMP, RefNull(NULL_REF));
            put!("mouseEvent", EVENT, RefNull(NULL_REF));
            c.extend([LocalGet(0), call!(MANAGER, "hideTipWindow", "()V"), Else]);
            put!("showImmediately", "Z", I32Const(1));
            c.extend([
                LocalGet(0),
                call!(MANAGER, "showTipWindow", "()V"),
                End,
                Else,
            ]);
            put!("showImmediately", "Z", I32Const(0));
            c.extend([
                LocalGet(1),
                I32Const(2),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                call!(MANAGER, "hideTipWindow", "()V"),
            ]);
            stop!("enterTimer");
            put!("insideComponent", COMP, RefNull(NULL_REF));
            put!("mouseEvent", EVENT, RefNull(NULL_REF));
            c.extend([End, End]);
        }
        "sharedInstance" => {
            let global = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: owner.into(),
                        name: "instance".into(),
                        descriptor: INSTANCE.into(),
                    },
                    true,
                    true,
                )?
                .index;
            let id = l.allocate(class, owner)?;
            let init = l
                .construct(class, &method(owner, "<init>", "()V"), id, id)?
                .context("tooltip manager")?;
            locals.push(PAYLOAD);
            c.extend([
                GlobalGet(global),
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                LocalTee(0),
                Call(init),
                LocalGet(0),
                GlobalSet(global),
                End,
                GlobalGet(global),
            ]);
        }
        "<init>" => {
            let base = parent(owner);
            let ty = l.classes.load(base)?;
            let init = l
                .construct(class, &method(base, key, "()V"), ty, class)?
                .context("tooltip adapter")?;
            c.extend([LocalGet(0), Call(init)]);
            if owner == MANAGER {
                let defaults = unjw_swing::managers::ToolTipManager::default();
                put!("enabled", "Z", I32Const(1));
                put!(
                    "lightWeightPopupEnabled",
                    "Z",
                    I32Const(i32::from(defaults.lightweight_popup_enabled))
                );
                for (k, v) in [
                    ("initialDelay", defaults.initial_delay),
                    ("reshowDelay", defaults.reshow_delay),
                    ("dismissDelay", defaults.dismiss_delay),
                ] {
                    put!(k, "I", I32Const(v as i32));
                }
                locals.push(PAYLOAD);
                for (t, k, d) in [
                    (MOVEMENT, "moveBeforeEnterListener", MOTION),
                    (ACCESS, "accessibilityKeyListener", KEYS),
                ] {
                    let ty = l.allocate(class, t)?;
                    let init = l
                        .construct(class, &method(t, key, ADAPTER_INIT), ty, ty)?
                        .context("tooltip listener")?;
                    c.extend([l.new_object(ty), LocalTee(1), LocalGet(0), Call(init)]);
                    put!(k, d, LocalGet(1));
                }
            } else {
                put!("this$0", INSTANCE, LocalGet(1));
            }
        }
        "registerComponent" | "unregisterComponent" => {
            nonnull(1, l, &mut c);
            let register = key == "registerComponent";
            for (ty, suffix, d, listener) in [
                (
                    AWT,
                    "MouseListener",
                    "(Ljava/awt/event/MouseListener;)V",
                    None,
                ),
                (
                    AWT,
                    "MouseMotionListener",
                    MOTION_ARG,
                    Some(("moveBeforeEnterListener", MOTION)),
                ),
                (
                    MENU_ITEM,
                    "MenuKeyListener",
                    "(Ljavax/swing/event/MenuKeyListener;)V",
                    Some(("accessibilityKeyListener", KEYS)),
                ),
                (
                    AWT,
                    "KeyListener",
                    "(Ljava/awt/event/KeyListener;)V",
                    Some(("accessibilityKeyListener", KEYS)),
                ),
            ] {
                if ty == MENU_ITEM {
                    c.extend([
                        LocalGet(1),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(MENU_ITEM)?)),
                        If(EMPTY),
                    ]);
                }
                for prefix in ["remove", "add"] {
                    if prefix == "add" && !register {
                        continue;
                    }
                    c.push(LocalGet(1));
                    if let Some((k, d)) = listener {
                        get!(k, d);
                    } else {
                        c.push(LocalGet(0));
                    }
                    c.push(call!(ty, &format!("{prefix}{suffix}"), d));
                }
                if ty == MENU_ITEM {
                    c.push(Else);
                }
            }
            c.push(End);
        }
        "mouseMoved" if owner == MOVEMENT => {
            get!("this$0", INSTANCE);
            c.extend([LocalGet(1), call!(MANAGER, "mouseEntered", MOUSE_ARG)]);
        }
        "mouseEntered" => c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(class, &method(MANAGER, "initiateToolTip", MOUSE_ARG), false)?
                    .0,
            ),
        ]),
        "initiateToolTip" | "mouseMoved" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(MOUSE_BASE, "getSource", "()Ljava/lang/Object;"),
                LocalSet(2),
            ]);
            if key == "initiateToolTip" {
                c.push(LocalGet(2));
                get!("moveBeforeEnterListener", MOTION);
                c.push(call!(AWT, "removeMouseMotionListener", MOTION_ARG));
                for (coord, extent) in [("getX", "getWidth"), ("getY", "getHeight")] {
                    c.extend([
                        LocalGet(1),
                        call!(MOUSE_BASE, coord, "()I"),
                        LocalGet(2),
                        call!(AWT, extent, "()I"),
                        I32GeU,
                        If(EMPTY),
                        Return,
                        End,
                    ]);
                }
                for name in ["removeMouseMotionListener", "addMouseMotionListener"] {
                    c.extend([LocalGet(2), LocalGet(0), call!(AWT, name, MOTION_ARG)]);
                }
            }
            put!("insideComponent", COMP, LocalGet(2));
            put!("mouseEvent", EVENT, LocalGet(1));
            stop!("exitTimer");
            get!("showImmediately", "Z");
            c.extend([
                If(EMPTY),
                LocalGet(0),
                I32Const(0),
                call!(MANAGER, "tipTimeout", "(I)V"),
                Else,
            ]);
            restart!(0);
            c.push(End);
        }
        "mouseExited" | "mousePressed" => {
            stop!("enterTimer");
            if key == "mousePressed" {
                put!("showImmediately", "Z", I32Const(0));
            }
            if key == "mouseExited" {
                get!("insideComponent", COMP);
                c.extend([RefIsNull, If(EMPTY), Return, End]);
                get!("insideComponent", COMP);
                c.extend([
                    LocalGet(0),
                    call!(AWT, "removeMouseMotionListener", MOTION_ARG),
                ]);
            }
            c.extend([LocalGet(0), call!(MANAGER, "hideTipWindow", "()V")]);
            put!("insideComponent", COMP, RefNull(NULL_REF));
            put!("mouseEvent", EVENT, RefNull(NULL_REF));
            if key == "mouseExited" {
                restart!(1);
            }
        }
        "hideTipWindow" => {
            stop!("insideTimer");
            get!("tipWindow", WINDOW);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            get!("tipWindow", WINDOW);
            c.push(call!(POPUP, "hide", "()V"));
            put!("tipWindow", WINDOW, RefNull(NULL_REF));
            c.push(End);
        }
        "show" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("tipWindow", WINDOW);
            c.extend([
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(MANAGER, "hideTipWindow", "()V"),
            ]);
            put!("insideComponent", COMP, RefNull(NULL_REF));
            c.extend([Return, End]);
            put!("insideComponent", COMP, LocalGet(1));
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                call!(COMPONENT, "getToolTipText", "()Ljava/lang/String;"),
                LocalSet(2),
            ]);
            put!("toolTipText", TEXT, LocalGet(2));
            put!("mouseEvent", EVENT, RefNull(NULL_REF));
            c.extend([LocalGet(0), call!(MANAGER, "showTipWindow", "()V")]);
        }
        "showTipWindow" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("insideComponent", COMP);
            c.extend([LocalTee(1), RefIsNull, If(EMPTY), Return, End]);
            get!("toolTipText", TEXT);
            c.push(LocalSet(2));
            get!("enabled", "Z");
            c.extend([
                LocalGet(1),
                call!(AWT, "isShowing", "()Z"),
                I32And,
                If(EMPTY),
                LocalGet(1),
                call!(COMPONENT, "createToolTip", "()Ljavax/swing/JToolTip;"),
                LocalTee(3),
                LocalGet(2),
                call!(TIP, "setTipText", "(Ljava/lang/String;)V"),
                LocalGet(1),
                call!(AWT, "getLocationOnScreen", "()Ljava/awt/Point;"),
                LocalSet(4),
                stat!(FACTORY, "getSharedInstance", GET_FACTORY),
                LocalGet(1),
                LocalGet(3),
            ]);
            for (k, coord) in [("x", "getX"), ("y", "getY")] {
                let point = "java/awt/Point";
                field(
                    l.classes.load(point)?,
                    read_slot(l, class, m, point, k, "I")?,
                    4,
                    &mut c,
                );
                get!("mouseEvent", EVENT);
                c.extend([RefIsNull, If(BlockType::Result(ValType::I32)), I32Const(10)]);
                if k == "y" {
                    c.extend([LocalGet(1), call!(AWT, "getHeight", "()I"), I32Add]);
                }
                c.push(Else);
                get!("mouseEvent", EVENT);
                c.push(call!(MOUSE_BASE, coord, "()I"));
                if k == "y" {
                    c.extend([I32Const(20), I32Add]);
                }
                c.extend([End, I32Add]);
            }
            c.extend([call!(FACTORY, "getPopup", GET_POPUP), LocalSet(4)]);
            put!("tipWindow", WINDOW, LocalGet(4));
            c.extend([LocalGet(4), call!(POPUP, "show", "()V")]);
            restart!(2);
            c.push(End);
        }
        "mouseDragged" | "menuKeyReleased" | "menuKeyTyped" => {}
        "keyPressed" | "menuKeyPressed" => {
            c.extend([
                LocalGet(1),
                call!(KEY_BASE, "isConsumed", "()Z"),
                If(EMPTY),
                Return,
                End,
            ]);
            c.extend([
                LocalGet(1),
                call!(KEY_BASE, "getKeyCode", "()I"),
                I32Const(112),
                I32Eq,
                LocalGet(1),
                call!(KEY_BASE, "getModifiers", "()I"),
                I32Const(2),
                I32Eq,
                I32And,
                If(EMPTY),
            ]);
            get!("this$0", INSTANCE);
            c.extend([
                LocalGet(1),
                call!(KEY_BASE, "getComponent", "()Ljava/awt/Component;"),
                call!(MANAGER, "show", REGISTER),
                LocalGet(1),
                call!(KEY_BASE, "consume", "()V"),
                End,
            ]);
            if key == "keyPressed" {
                c.extend([
                    LocalGet(1),
                    call!(KEY_BASE, "getKeyCode", "()I"),
                    I32Const(27),
                    I32Eq,
                    If(EMPTY),
                ]);
                locals.push(PAYLOAD);
                get!("this$0", INSTANCE);
                c.push(LocalSet(2));
                field(
                    l.classes.load(MANAGER)?,
                    read_slot(l, class, m, MANAGER, "tipWindow", WINDOW)?,
                    2,
                    &mut c,
                );
                c.extend([
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    call!(MANAGER, "hideTipWindow", "()V"),
                    LocalGet(1),
                    call!(KEY_BASE, "consume", "()V"),
                    End,
                    End,
                ]);
            }
        }
        _ => {
            let property = key.strip_prefix("is").unwrap_or(&key[3..]);
            let name = format!("{}{}", property[..1].to_lowercase(), &property[1..]);
            let ty = if DELAYS.contains(&property) { "I" } else { "Z" };
            if key.starts_with("set") {
                if ty == "I" {
                    c.extend([LocalGet(1), I32Const(0), I32LtS, If(EMPTY)]);
                    throw(Builtin::IllegalArgumentException, l, &mut c);
                    c.push(End);
                }
                put!(&name, ty, LocalGet(1));
                if key == "setEnabled" {
                    c.extend([
                        LocalGet(1),
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(0),
                        call!(MANAGER, "hideTipWindow", "()V"),
                        End,
                    ]);
                }
            } else {
                get!(&name, ty);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn register<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        Call(l.call(class, &method(MANAGER, "sharedInstance", SHARED), false)?),
        LocalGet(0),
        Call(
            l.virtual_call(
                class,
                &method(MANAGER, "registerComponent", REGISTER),
                false,
            )?
            .0,
        ),
    ]);
    Ok(())
}

pub(super) fn renderer_tip<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
    [renderer, source, bounds, translated]: [u32; 4],
) -> Result<()> {
    const MOUSE: &str = MOUSE_BASE;
    const RECT: &str = "java/awt/Rectangle";
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    let event = l.allocate(class, MOUSE)?;
    let init = l
        .construct(
            class,
            &method(MOUSE, "<init>", "(Ljava/awt/Component;IJIIIIIIZI)V"),
            event,
            event,
        )?
        .context("renderer mouse event")?;
    c.extend([
        l.new_object(event),
        LocalTee(translated),
        LocalGet(renderer),
        LocalGet(source),
        call!(MOUSE, "getID", "()I"),
        LocalGet(source),
        call!(MOUSE, "getWhen", "()J"),
        LocalGet(source),
        call!(MOUSE, "getModifiers", "()I"),
    ]);
    for (k, coord) in [("getX", "x"), ("getY", "y")] {
        c.extend([LocalGet(source), call!(MOUSE, k, "()I")]);
        field(
            l.classes.load(RECT)?,
            read_slot(l, class, m, RECT, coord, "I")?,
            bounds,
            c,
        );
        c.push(I32Sub);
    }
    for k in ["getXOnScreen", "getYOnScreen", "getClickCount"] {
        c.extend([LocalGet(source), call!(MOUSE, k, "()I")]);
    }
    c.extend([
        LocalGet(source),
        call!(MOUSE, "isPopupTrigger", "()Z"),
        I32Const(0),
        Call(init),
        LocalGet(renderer),
        LocalGet(translated),
        call!(
            COMPONENT,
            "getToolTipText",
            unjw_swing::api::table_component::TOOL_TIP
        ),
    ]);
    Ok(())
}
