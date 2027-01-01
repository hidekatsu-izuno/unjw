//! Swing timer properties and action-listener surface.
use super::*;
const VOLATILE: u16 = 0x0040;
pub const TIMER: &str = "javax/swing/Timer";
pub const LISTENER: &str = "java/awt/event/ActionListener";
pub const EVENT: &str = "java/awt/event/ActionEvent";
pub const ADD: &str = "(Ljava/awt/event/ActionListener;)V";
pub const PROPS: [(&str, &str, &str); 5] = [
    ("Delay", "delay", "I"),
    ("InitialDelay", "initialDelay", "I"),
    ("Coalesce", "coalesce", "Z"),
    ("Repeats", "repeats", "Z"),
    ("ActionCommand", "actionCommand", "Ljava/lang/String;"),
];
pub(super) fn declare(f: &mut Definition) {
    let a = PUBLIC | NATIVE;
    f.declare_field(PRIVATE | STATIC, "scheduler", SCHEDULER_TYPE);
    f.declare_field(TRANSIENT | VOLATILE, "task", TASK_TYPE);
    f.declare_field(TRANSIENT | VOLATILE, "pending", "Z");
    for k in ["start", "stop", "restart"] {
        f.declare_method(a, k, "()V");
    }
    f.declare_method(a, "isRunning", "()Z");
    f.declare_method(NATIVE, "enqueue", "(I)V");
    f.declare_method(NATIVE, "expire", "(Ljava/util/TimerTask;)V");
    f.declare_method(NATIVE, "post", "()V");
    f.declare_method(NATIVE, "deliver", "()V");
    f.declare_method(NATIVE, "cancelEvent", "()V");
    f.interfaces.push("java/io/Serializable".into());
    f.declare_method(a, "<init>", "(ILjava/awt/event/ActionListener;)V");
    f.declare_field(PROTECTED, "listenerList", component_events::LISTENER_TYPE);
    f.declare_field(PRIVATE | STATIC | VOLATILE, "logTimers", "Z");
    f.declare_method(a | STATIC, "getLogTimers", "()Z");
    f.declare_method(a | STATIC, "setLogTimers", "(Z)V");
    f.declare_method(a, "addActionListener", ADD);
    f.declare_method(a, "removeActionListener", ADD);
    f.declare_method(
        a,
        "getActionListeners",
        "()[Ljava/awt/event/ActionListener;",
    );
    f.declare_method(a, "getListeners", component_events::LISTENERS);
    f.declare_method(
        PROTECTED | NATIVE,
        "fireActionPerformed",
        "(Ljava/awt/event/ActionEvent;)V",
    );
    for (prop, field, ty) in PROPS {
        f.declare_field(PRIVATE | VOLATILE, field, ty);
        f.declare_method(
            a,
            &format!("{}{prop}", if ty == "Z" { "is" } else { "get" }),
            &format!("(){ty}"),
        );
        f.declare_method(a, &format!("set{prop}"), &format!("({ty})V"));
    }
}
pub const TASK: &str = "javax/swing/TimerQueue$ScheduledTask";
pub const POST: &str = "javax/swing/Timer$DoPostEvent";
pub const TIMER_TYPE: &str = "Ljavax/swing/Timer;";
pub const TASK_TYPE: &str = "Ljava/util/TimerTask;";
pub const INIT: &str = "(Ljavax/swing/Timer;)V";
pub const SCHEDULER: &str = "java/util/Timer";
pub const SCHEDULER_TYPE: &str = "Ljava/util/Timer;";
pub fn binding(name: &str) -> bool {
    matches!(name, TIMER | TASK | POST)
}
pub(super) fn adapter(f: &mut Definition, name: &str) {
    f.access = 0;
    if name == TASK {
        f.super_class = Some("java/util/TimerTask".into());
    } else {
        f.interfaces.push("java/lang/Runnable".into());
        f.declare_method(NATIVE, "getTimer", "()Ljavax/swing/Timer;");
    }
    f.declare_field(FINAL, "this$0", TIMER_TYPE);
    f.declare_method(NATIVE, "<init>", INIT);
    f.declare_method(PUBLIC | NATIVE, "run", "()V");
}
