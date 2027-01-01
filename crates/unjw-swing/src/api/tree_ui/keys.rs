use super::*;
pub const ACTIONS: &str = "javax/swing/plaf/basic/BasicTreeUI$Actions";
pub const INIT: &str = "(Ljava/lang/String;I)V";
pub const MAP: &str = "(I)Ljavax/swing/InputMap;";
pub const QUERY: &str = "(Ljavax/swing/JTree;II)I";
pub const PATH_AT: &str = "(Ljavax/swing/JTree;I)Ljavax/swing/tree/TreePath;";
pub const SCROLL: &str = "(Ljavax/swing/JTree;IIII)V";
pub(super) fn methods(f: &mut Definition) {
    f.declare_method(NATIVE, "getInputMap", MAP);
    for key in ["installKeyboardActions", "uninstallKeyboardActions"] {
        f.declare_method(PROTECTED | NATIVE, key, "()V");
    }
}
pub(super) fn declare(f: &mut Definition) {
    f.access = 0;
    f.declare_method(STATIC | NATIVE, "perform", actions::RUN);
    f.super_class = Some(action::ACTION.into());
    f.declare_field(PRIVATE | FINAL, "command", "I");
    f.declare_method(NATIVE, "<init>", INIT);
    f.declare_method(PUBLIC | NATIVE, "actionPerformed", button::ACTION_DESC);
    f.declare_method(PUBLIC | NATIVE, "accept", "(Ljava/lang/Object;)Z");
    for (k, d) in [("query", QUERY), ("path", PATH_AT), ("scroll", SCROLL)] {
        f.declare_method(PRIVATE | STATIC | NATIVE, k, d);
    }
}
