//! Swing timer listener lists and mutable settings.
use super::*;
use unjw_swing::api::{
    component_events::{LISTENER_TYPE, LISTENERS},
    events::REGISTRY,
    timer::{EVENT, INIT, LISTENER, *},
};
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    if !key.ends_with("LogTimers") {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, TIMER, $k, $d)?),
            ])
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, &m.class, $k, $d)?, 0, &mut c)
        };
    }
    if m.class != TIMER {
        match key {
            "<init>" => {
                if m.class == TASK {
                    let ty = l.classes.load("java/util/TimerTask")?;
                    let init = l
                        .construct(
                            class,
                            &method("java/util/TimerTask", "<init>", "()V"),
                            ty,
                            class,
                        )?
                        .context("timer task base")?;
                    c.extend([LocalGet(0), Call(init)]);
                }
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, slot(l, class, m, &m.class, "this$0", TIMER_TYPE)?),
                ]);
            }
            "getTimer" => get!("this$0", TIMER_TYPE),
            "run" => {
                get!("this$0", TIMER_TYPE);
                if m.class == TASK {
                    c.extend([
                        LocalGet(0),
                        call!(TIMER, "expire", "(Ljava/util/TimerTask;)V"),
                    ]);
                } else {
                    c.push(call!(TIMER, "deliver", "()V"));
                }
            }
            _ => bail!("unknown timer adapter method {m:?}"),
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    match key {
        "start" => {
            get!("task", TASK_TYPE);
            c.extend([
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                LocalGet(0),
                call!(TIMER, "getInitialDelay", "()I"),
                call!(TIMER, "enqueue", "(I)V"),
                End,
            ]);
        }
        "stop" => {
            put!("pending", "Z", I32Const(0));
            get!("task", TASK_TYPE);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            get!("task", TASK_TYPE);
            c.extend([call!("java/util/TimerTask", "cancel", "()Z"), Drop]);
            put!("task", TASK_TYPE, RefNull(NULL_REF));
            c.push(End);
        }
        "restart" => c.extend([
            LocalGet(0),
            call!(TIMER, "stop", "()V"),
            LocalGet(0),
            call!(TIMER, "start", "()V"),
        ]),
        "isRunning" => {
            get!("task", TASK_TYPE);
            c.extend([RefIsNull, I32Eqz]);
        }
        "enqueue" => {
            let global = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: TIMER.into(),
                        name: "scheduler".into(),
                        descriptor: SCHEDULER_TYPE.into(),
                    },
                    true,
                    true,
                )?
                .index;
            locals.push(PAYLOAD);
            let scheduler = l.allocate(class, SCHEDULER)?;
            let init = l
                .construct(
                    class,
                    &method(SCHEDULER, "<init>", "(Z)V"),
                    scheduler,
                    scheduler,
                )?
                .context("shared timer thread")?;
            c.extend([
                GlobalGet(global),
                RefIsNull,
                If(EMPTY),
                l.new_object(scheduler),
                LocalTee(2),
                I32Const(1),
                Call(init),
                LocalGet(2),
                GlobalSet(global),
                End,
            ]);
            let task = l.allocate(class, TASK)?;
            let init = l
                .construct(class, &method(TASK, "<init>", INIT), task, task)?
                .context("timer expiration")?;
            c.extend([l.new_object(task), LocalTee(2), LocalGet(0), Call(init)]);
            put!("task", TASK_TYPE, LocalGet(2));
            c.extend([
                GlobalGet(global),
                LocalGet(2),
                LocalGet(1),
                I32Const(0),
                LocalGet(1),
                I32Const(0),
                I32GtS,
                Select,
                I64ExtendI32S,
                call!(SCHEDULER, "schedule", "(Ljava/util/TimerTask;J)V"),
            ]);
        }
        "expire" => {
            get!("task", TASK_TYPE);
            c.extend([
                LocalGet(1),
                RefEq,
                If(EMPTY),
                LocalGet(0),
                call!(TIMER, "post", "()V"),
            ]);
            put!("task", TASK_TYPE, RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                call!(TIMER, "isRepeats", "()Z"),
                If(EMPTY),
                LocalGet(0),
                LocalGet(0),
                call!(TIMER, "getDelay", "()I"),
                call!(TIMER, "enqueue", "(I)V"),
                End,
                End,
            ]);
        }
        "cancelEvent" => put!("pending", "Z", I32Const(0)),
        "post" => {
            get!("pending", "Z");
            get!("coalesce", "Z");
            c.extend([I32And, If(EMPTY), Return, End]);
            put!("pending", "Z", I32Const(1));
            locals.push(PAYLOAD);
            let task = l.allocate(class, POST)?;
            let init = l
                .construct(class, &method(POST, "<init>", INIT), task, task)?
                .context("deferred timer event")?;
            c.extend([
                l.new_object(task),
                LocalTee(1),
                LocalGet(0),
                Call(init),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        "java/awt/EventQueue",
                        "invokeLater",
                        "(Ljava/lang/Runnable;)V",
                    ),
                    false,
                )?),
            ]);
        }
        "deliver" => {
            get!("pending", "Z");
            c.push(If(EMPTY));
            locals.push(PAYLOAD);
            let event = l.allocate(class, EVENT)?;
            let init = l
                .construct(
                    class,
                    &method(
                        EVENT,
                        "<init>",
                        "(Ljava/lang/Object;ILjava/lang/String;JI)V",
                    ),
                    event,
                    event,
                )?
                .context("timer action event")?;
            c.extend([
                l.new_object(event),
                LocalTee(1),
                LocalGet(0),
                I32Const(0),
                LocalGet(0),
                call!(TIMER, "getActionCommand", "()Ljava/lang/String;"),
                Call(l.call(
                    class,
                    &method("java/lang/System", "currentTimeMillis", "()J"),
                    false,
                )?),
                I32Const(0),
                Call(init),
                LocalGet(0),
                LocalGet(1),
                call!(
                    TIMER,
                    "fireActionPerformed",
                    "(Ljava/awt/event/ActionEvent;)V"
                ),
            ]);
            get!("coalesce", "Z");
            c.extend([
                If(EMPTY),
                LocalGet(0),
                call!(TIMER, "cancelEvent", "()V"),
                End,
                End,
            ]);
        }
        "getLogTimers" | "setLogTimers" => {
            let global = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: TIMER.into(),
                        name: "logTimers".into(),
                        descriptor: "Z".into(),
                    },
                    true,
                    key == "setLogTimers",
                )?
                .index;
            if key == "setLogTimers" {
                c.extend([LocalGet(0), GlobalSet(global)]);
            } else {
                c.push(GlobalGet(global));
            }
        }
        "<init>" => {
            let ty = l.allocate(class, REGISTRY)?;
            let init = l
                .construct(class, &method(REGISTRY, "<init>", "()V"), ty, ty)?
                .context("timer listeners")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(ty), LocalTee(3), Call(init)]);
            put!("listenerList", LISTENER_TYPE, LocalGet(3));
            for k in ["initialDelay", "delay"] {
                put!(k, "I", LocalGet(1));
            }
            for k in ["repeats", "coalesce"] {
                put!(k, "Z", I32Const(1));
            }
            c.extend([
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                call!(TIMER, "addActionListener", ADD),
                End,
            ]);
        }
        "getListeners" => {
            field(
                class,
                read_slot(l, class, m, TIMER, "listenerList", LISTENER_TYPE)?,
                0,
                &mut c,
            );
            c.extend([LocalGet(1), call!(REGISTRY, "getListeners", LISTENERS)]);
        }
        "addActionListener"
        | "removeActionListener"
        | "getActionListeners"
        | "fireActionPerformed" => {
            return super::event_dispatch::bind(
                l, class, m, c, TIMER, LISTENER, EVENT, false, None,
            );
        }
        _ => {
            let (_, name, ty) = PROPS
                .into_iter()
                .find(|(k, _, _)| {
                    key.strip_prefix("set")
                        .or_else(|| key.strip_prefix("get"))
                        .or_else(|| key.strip_prefix("is"))
                        == Some(*k)
                })
                .context("unknown timer property")?;
            if key.starts_with("set") {
                if ty == "I" {
                    c.extend([LocalGet(1), I32Const(0), I32LtS, If(EMPTY)]);
                    throw(Builtin::IllegalArgumentException, l, &mut c);
                    c.push(End);
                }
                if name == "coalesce" {
                    get!("coalesce", "Z");
                    c.extend([
                        I32Eqz,
                        LocalGet(1),
                        I32And,
                        If(EMPTY),
                        LocalGet(0),
                        call!(TIMER, "cancelEvent", "()V"),
                        End,
                    ]);
                }
                put!(name, ty, LocalGet(1));
            } else {
                field(class, read_slot(l, class, m, TIMER, name, ty)?, 0, &mut c);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
