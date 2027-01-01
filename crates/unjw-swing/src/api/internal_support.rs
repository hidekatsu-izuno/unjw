//! Internal helpers used by the Synth style cache, SwingWorker and Ocean.
use super::*;
pub const BAKED: &str = "javax/swing/internal/BakedArrayList";
pub const PRINT: &str = "javax/swing/internal/PrintColorUIResource";
pub const ACC: &str = "javax/swing/internal/AccumulativeRunnable";
pub const LIST: &str = "Ljava/util/List;";
pub const WITH_LIST: &str = "(Ljava/util/List;)V";
pub const WITH_COLOR: &str = "(ILjava/awt/Color;)V";
pub const FLUSH: &str = "()Ljava/util/List;";
pub fn binding(n: &str) -> bool {
    matches!(n, BAKED | PRINT | ACC)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    match n {
        BAKED => {
            f.super_class = Some("java/util/ArrayList".into());
            f.declare_field(PRIVATE, "_hashCode", "I");
            for (k, d) in [
                ("<init>", "(I)V"),
                ("<init>", WITH_LIST),
                ("cacheHashCode", "()V"),
                ("hashCode", "()I"),
                ("equals", "(Ljava/lang/Object;)Z"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        PRINT => {
            f.super_class = Some(resources::COLOR.into());
            f.declare_field(PRIVATE, "printColor", "Ljava/awt/Color;");
            f.declare_method(a, "<init>", WITH_COLOR);
            f.declare_method(a, "getPrintColor", resources::COLOR_GET);
            f.declare_method(PRIVATE | NATIVE, "writeReplace", "()Ljava/lang/Object;");
        }
        _ => {
            f.access |= ABSTRACT;
            f.interfaces.push("java/lang/Runnable".into());
            f.declare_field(PRIVATE, "arguments", LIST);
            f.declare_method(a, "<init>", "()V");
            f.declare_method(PROTECTED | ABSTRACT, "run", WITH_LIST);
            f.declare_method(a | FINAL, "run", "()V");
            f.declare_method(
                a | FINAL | SYNCHRONIZED | VARARGS,
                "add",
                "([Ljava/lang/Object;)V",
            );
            f.declare_method(PROTECTED | NATIVE, "submit", "()V");
            f.declare_method(PRIVATE | SYNCHRONIZED | NATIVE, "flush", FLUSH);
        }
    }
}
