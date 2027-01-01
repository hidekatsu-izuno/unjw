use super::*;
pub const QUEUE: &str = "javax/swing/text/LayoutQueue";
pub const JOB: &str = "javax/swing/text/LayoutQueue$Worker";
pub const Q: &str = "Ljavax/swing/text/LayoutQueue;";
pub const INIT: &str = "(Ljavax/swing/text/LayoutQueue;)V";
pub const TAKE: &str = "()Ljava/lang/Runnable;";
pub fn binding(n: &str) -> bool {
    matches!(n, QUEUE | JOB)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let public = PUBLIC | NATIVE;
    if n == JOB {
        f.interfaces.push("java/lang/Runnable".into());
        f.declare_field(PRIVATE | FINAL, "queue", Q);
        f.declare_method(NATIVE, "<init>", INIT);
        f.declare_method(public, "run", "()V");
        return;
    }
    f.declare_field(STATIC | PRIVATE, "current", Q);
    f.declare_field(PRIVATE, "worker", "Ljava/lang/Thread;");
    f.declare_field(PRIVATE, "tasks", "Ljava/util/Vector;");
    f.declare_method(public, "<init>", "()V");
    f.declare_method(
        public | STATIC | SYNCHRONIZED,
        "getDefaultQueue",
        "()Ljavax/swing/text/LayoutQueue;",
    );
    f.declare_method(public | STATIC | SYNCHRONIZED, "setDefaultQueue", INIT);
    f.declare_method(public | SYNCHRONIZED, "addTask", "(Ljava/lang/Runnable;)V");
    f.declare_method(PROTECTED | NATIVE | SYNCHRONIZED, "waitForWork", TAKE);
}
