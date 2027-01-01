//! SwingWorker bridges guest values and the application's RunnableFuture.
use super::*;
pub const WORKER: &str = "javax/swing/SwingWorker";
pub const WORK_TYPE: &str = "Ljavax/swing/SwingWorker;";
pub const CALLABLE: &str = "javax/swing/SwingWorker$Background";
pub const POST: &str = "javax/swing/SwingWorker$Dispatch";
pub const FACTORY: &str = "javax/swing/SwingWorker$WorkerFactory";
pub const STATE: &str = "javax/swing/SwingWorker$StateValue";
pub const STATE_TYPE: &str = "Ljavax/swing/SwingWorker$StateValue;";
pub const FUTURE: &str = "java/util/concurrent/FutureTask";
pub const FUTURE_TYPE: &str = "Ljava/util/concurrent/FutureTask;";
pub const POOL_TYPE: &str = "Ljava/util/concurrent/ExecutorService;";
pub const CHANGE: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
pub const LISTEN: &str = "(Ljava/beans/PropertyChangeListener;)V";
pub const OWNER_ARG: &str = "(Ljavax/swing/SwingWorker;)V";
pub const PROCESS: &str = "(Ljava/util/List;)V";
pub const LIST: &str = "Ljava/util/ArrayList;";
pub const OBJ: &str = "()Ljava/lang/Object;";
pub const FUTURE_METHODS: [(&str, &str); 6] = [
    ("run", "()V"),
    ("get", OBJ),
    (
        "get",
        "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;",
    ),
    ("cancel", "(Z)Z"),
    ("isDone", "()Z"),
    ("isCancelled", "()Z"),
];
pub fn binding(name: &str) -> bool {
    matches!(name, WORKER | CALLABLE | POST | FACTORY)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == FACTORY {
        f.access = FINAL;
        f.interfaces
            .push("java/util/concurrent/ThreadFactory".into());
        f.declare_method(a, "newThread", "(Ljava/lang/Runnable;)Ljava/lang/Thread;");
        f.declare_method(NATIVE, "<init>", "()V");
        return;
    }
    if name != WORKER {
        f.access = FINAL;
        f.declare_field(FINAL, "owner", WORK_TYPE);
        if name == CALLABLE {
            f.interfaces.push("java/util/concurrent/Callable".into());
            f.declare_method(NATIVE, "<init>", OWNER_ARG);
            f.declare_method(a, "call", OBJ);
        } else {
            f.interfaces.push("java/lang/Runnable".into());
            f.declare_field(FINAL, "kind", "I");
            f.declare_method(NATIVE, "<init>", "(Ljavax/swing/SwingWorker;I)V");
            f.declare_method(a, "run", "()V");
        }
        return;
    }
    f.access |= ABSTRACT;
    f.signature=Some("<T:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/concurrent/RunnableFuture<TT;>;".into());
    f.interfaces
        .push("java/util/concurrent/RunnableFuture".into());
    f.declare_field(PRIVATE | STATIC, "pool", POOL_TYPE);
    for (k, t) in [
        ("future", FUTURE_TYPE),
        ("support", column::PROPS_TY),
        ("chunks", LIST),
        ("pending", "Z"),
        ("previous", "I"),
    ] {
        f.declare_field(PRIVATE, k, t);
    }
    for (k, t) in [("state", STATE_TYPE), ("progress", "I")] {
        f.declare_field(PRIVATE | 0x40, k, t);
    }
    f.declare_method(a, "<init>", "()V");
    f.declare_method(PROTECTED | ABSTRACT, "doInBackground", OBJ);
    f.declare_method(PROTECTED | NATIVE, "done", "()V");
    f.declare_method(PROTECTED | NATIVE, "process", PROCESS);
    f.declare_method(PROTECTED | NATIVE | FINAL, "setProgress", "(I)V");
    f.declare_method(
        PROTECTED | NATIVE | FINAL | VARARGS,
        "publish",
        "([Ljava/lang/Object;)V",
    );
    for (key, d) in FUTURE_METHODS.into_iter().chain([
        ("getState", "()Ljavax/swing/SwingWorker$StateValue;"),
        ("getProgress", "()I"),
        ("execute", "()V"),
        (
            "getPropertyChangeSupport",
            "()Ljava/beans/PropertyChangeSupport;",
        ),
        ("addPropertyChangeListener", LISTEN),
        ("removePropertyChangeListener", LISTEN),
        ("firePropertyChange", CHANGE),
    ]) {
        f.declare_method(a | FINAL, key, d);
    }
    for (k, d) in [
        ("background", OBJ),
        ("transition", "(Ljavax/swing/SwingWorker$StateValue;)V"),
        ("enqueue", "(I)V"),
        ("dispatch", "(I)V"),
        ("finished", "()V"),
    ] {
        f.declare_method(FINAL | NATIVE, k, d);
    }
}
