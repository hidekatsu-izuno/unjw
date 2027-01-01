use super::*;
pub const PLACE: &str = "javax/swing/tree/PathPlaceHolder";
pub const PLACE_INIT: &str = "(Ljavax/swing/tree/TreePath;Z)V";
pub const NOTIFY: &str = "(Ljava/util/Vector;Ljavax/swing/tree/TreePath;)V";
pub const CHECK_PATHS: &str = "([Ljavax/swing/tree/TreePath;)Z";
const CHECKS: [&str; 3] = ["arePathsContiguous", "canPathsBeAdded", "canPathsBeRemoved"];
pub fn handles(n: &str, k: &str) -> bool {
    n == PLACE || matches!(k, "notifyPathChange" | "clone" | "toString") || CHECKS.contains(&k)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == PLACE {
        f.access = 0;
        f.declare_field(PROTECTED, "path", events::PATH_TYPE);
        f.declare_field(PROTECTED, "isNew", "Z");
        f.declare_method(NATIVE, "<init>", PLACE_INIT);
    } else {
        for k in CHECKS {
            f.declare_method(PROTECTED | NATIVE, k, CHECK_PATHS);
        }
        f.declare_method(PROTECTED | NATIVE, "notifyPathChange", NOTIFY);
        f.declare_method(PUBLIC | NATIVE, "clone", "()Ljava/lang/Object;");
        f.declare_method(PUBLIC | NATIVE, "toString", "()Ljava/lang/String;");
    }
}
