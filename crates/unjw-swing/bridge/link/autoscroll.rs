//! While dragging beyond the visible rectangle, repeat the last event using
//! its screen position and the component's current location.
use super::*;
use unjw_swing::api::{
    autoscroll::{AUTO, COMP, DRAG, MAP, MOTION, MOUSE, MOUSE_REF, STOP, TIMER_REF},
    component::COMPONENT,
    timer::TIMER,
};
const E: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! global {
        ($key:expr,$sig:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: AUTO.into(),
                    name: $key.into(),
                    descriptor: $sig.into(),
                },
                true,
                true,
            )?
            .index
        };
    }
    macro_rules! call {
        ($n:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($n, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($k:expr,$d:expr) => {
            Call(l.call(class, &method(AUTO, $k, $d), false)?)
        };
    }
    if m.class == COMPONENT {
        nonnull(0, l, &mut c);
        let motion = k == "processMouseMotionEvent";
        let direct = k == "superProcessMouseMotionEvent";
        if !direct {
            let (ty, id) = match k {
                "processFocusEvent" => ("java/awt/event/FocusEvent", 1005),
                "processMouseEvent" => (MOUSE, 502),
                _ => (MOUSE, 506),
            };
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "getAutoscrolls", "()Z"),
                If(E),
                LocalGet(1),
                call!(ty, "getID", "()I"),
                I32Const(id),
                I32Eq,
                If(E),
                LocalGet(0),
            ]);
            if motion {
                c.extend([LocalGet(1), stat!("drag", DRAG), I32Eqz, If(E), Return, End]);
            } else {
                c.push(stat!("stop", STOP));
            }
            c.extend([End, End]);
        }
        let name = if direct { "processMouseMotionEvent" } else { k };
        c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(class, &method(AWT, name, &m.descriptor), false)?
                    .0,
            ),
        ]);
    } else {
        let comp = global!("component", COMP);
        let timer = global!("timer", TIMER_REF);
        let event = global!("event", MOUSE_REF);
        match k {
            "stop" => {
                c.extend([
                    GlobalGet(comp),
                    LocalGet(0),
                    RefEq,
                    If(E),
                    GlobalGet(timer),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    GlobalGet(timer),
                    call!(TIMER, "stop", "()V"),
                    End,
                ]);
                for index in [timer, comp, event] {
                    c.extend([RefNull(NULL_REF), GlobalSet(index)]);
                }
                c.push(End);
            }
            "drag" => {
                locals.extend([ValType::I32, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    GlobalGet(comp),
                    RefEq,
                    If(E),
                    GlobalGet(timer),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    GlobalGet(timer),
                    call!(TIMER, "isRunning", "()Z"),
                    LocalSet(2),
                    End,
                    End,
                    LocalGet(0),
                    call!(COMPONENT, "isShowing", "()Z"),
                    If(E),
                    LocalGet(0),
                    call!(COMPONENT, "getVisibleRect", "()Ljava/awt/Rectangle;"),
                    LocalGet(1),
                    call!(MOUSE, "getX", "()I"),
                    LocalGet(1),
                    call!(MOUSE, "getY", "()I"),
                    call!("java/awt/Rectangle", "contains", "(II)Z"),
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    GlobalGet(comp),
                    RefEq,
                    I32Eqz,
                    If(E),
                    GlobalGet(comp),
                    stat!("stop", STOP),
                    End,
                    LocalGet(0),
                    GlobalSet(comp),
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(1),
                    stat!("translate", MAP),
                    GlobalSet(event),
                    GlobalGet(timer),
                    RefIsNull,
                    If(E),
                ]);
                let ty = l.allocate(class, TIMER)?;
                let ctor = l
                    .construct(
                        class,
                        &method(TIMER, "<init>", "(ILjava/awt/event/ActionListener;)V"),
                        ty,
                        ty,
                    )?
                    .context("autoscroll timer")?;
                let listener = l.allocate(class, AUTO)?;
                c.extend([
                    Call(l.initialize(ty)),
                    l.new_object(ty),
                    LocalTee(3),
                    I32Const(100),
                    l.new_object(listener),
                    Call(ctor),
                    LocalGet(3),
                    GlobalSet(timer),
                    End,
                    GlobalGet(timer),
                    call!(TIMER, "isRunning", "()Z"),
                    I32Eqz,
                    If(E),
                    GlobalGet(timer),
                    call!(TIMER, "start", "()V"),
                    End,
                    LocalGet(2),
                    I32Eqz,
                    Return,
                    End,
                    End,
                    LocalGet(0),
                    stat!("stop", STOP),
                    LocalGet(2),
                    I32Eqz,
                ]);
            }
            "translate" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                let p = l.classes.load("java/awt/Point")?;
                let ty = l.allocate(class, MOUSE)?;
                let ctor = l
                    .construct(
                        class,
                        &method(MOUSE, "<init>", "(Ljava/awt/Component;IJIIIIIIZI)V"),
                        ty,
                        ty,
                    )?
                    .context("autoscroll event")?;
                c.extend([
                    LocalGet(0),
                    call!(COMPONENT, "getLocationOnScreen", "()Ljava/awt/Point;"),
                    LocalSet(3),
                    Call(l.initialize(ty)),
                    l.new_object(ty),
                    LocalTee(4),
                    LocalGet(0),
                    LocalGet(1),
                    call!(MOUSE, "getID", "()I"),
                    LocalGet(1),
                    call!(MOUSE, "getWhen", "()J"),
                    LocalGet(1),
                    call!(MOUSE, "getModifiers", "()I"),
                ]);
                for (key, prop) in [("getX", "x"), ("getY", "y")] {
                    c.extend([LocalGet(1), call!(MOUSE, key, "()I")]);
                    field(
                        p,
                        read_slot(l, class, m, "java/awt/Point", prop, "I")?,
                        3,
                        &mut c,
                    );
                    c.extend([
                        I32Const(1),
                        I32Const(-1),
                        LocalGet(2),
                        Select,
                        I32Mul,
                        I32Add,
                    ]);
                }
                for key in ["getXOnScreen", "getYOnScreen", "getClickCount"] {
                    c.extend([LocalGet(1), call!(MOUSE, key, "()I")]);
                }
                c.extend([
                    LocalGet(1),
                    call!(MOUSE, "isPopupTrigger", "()Z"),
                    I32Const(0),
                    Call(ctor),
                    LocalGet(4),
                ]);
            }
            "actionPerformed" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    GlobalGet(comp),
                    LocalTee(2),
                    RefIsNull,
                    GlobalGet(event),
                    LocalTee(3),
                    RefIsNull,
                    I32Or,
                    If(E),
                    LocalGet(2),
                    stat!("stop", STOP),
                    Return,
                    End,
                    LocalGet(2),
                    call!(COMPONENT, "isShowing", "()Z"),
                    If(E),
                    LocalGet(2),
                    LocalGet(2),
                    LocalGet(3),
                    I32Const(0),
                    stat!("translate", MAP),
                    call!(COMPONENT, "superProcessMouseMotionEvent", MOTION),
                    Else,
                    LocalGet(2),
                    stat!("stop", STOP),
                    End,
                ]);
            }
            _ => bail!("unknown autoscroller {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
