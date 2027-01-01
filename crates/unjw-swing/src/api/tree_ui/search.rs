use super::*;
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicTreeUI$KeyHandler";
pub const LISTENER: &str = "Ljava/awt/event/KeyListener;";
pub const CREATE: &str = "()Ljava/awt/event/KeyListener;";
pub const NEXT: &str =
    "(Ljava/lang/String;ILjavax/swing/text/Position$Bias;)Ljavax/swing/tree/TreePath;";
pub const TEXT: &str = "(Ljavax/swing/tree/TreePath;I)Ljava/lang/String;";
pub const KEY: &str = "(Ljava/awt/event/KeyEvent;)V";
pub const KEYS: &[&str] = &["keyPressed", "keyTyped", "keyReleased"];
pub fn handles(owner: &str, key: &str) -> bool {
    owner == HANDLER
        || owner == views::TREE && matches!(key, "getNextMatch" | "searchText")
        || owner == BASIC
            && matches!(
                key,
                "createKeyListener"
                    | "installSearch"
                    | "uninstallSearch"
                    | "searchPressed"
                    | "searchTyped"
            )
}
pub(super) fn tree(f: &mut Definition) {
    f.declare_method(PUBLIC | NATIVE, "getNextMatch", NEXT);
    f.declare_method(PRIVATE | NATIVE, "searchText", TEXT);
}
pub(super) fn basic(f: &mut Definition) {
    f.declare_field(PRIVATE, "keyListener", LISTENER);
    f.declare_field(PRIVATE, "typedString", "Ljava/lang/String;");
    f.declare_field(PRIVATE, "prefix", "Ljava/lang/String;");
    f.declare_field(PRIVATE, "lastTime", "J");
    f.declare_field(PRIVATE, "timeFactor", "J");
    f.declare_method(PROTECTED | NATIVE, "createKeyListener", CREATE);
    for k in ["installSearch", "uninstallSearch"] {
        f.declare_method(PRIVATE | NATIVE, k, "()V");
    }
    for k in ["searchPressed", "searchTyped"] {
        f.declare_method(NATIVE, k, KEY);
    }
}
pub(super) fn handler(f: &mut Definition) {
    f.super_class = Some("java/awt/event/KeyAdapter".into());
    f.declare_field(FINAL | SYNTHETIC, "this$0", mouse::OWNER);
    f.declare_field(PROTECTED, "repeatKeyAction", "Ljavax/swing/Action;");
    f.declare_field(PROTECTED, "isKeyDown", "Z");
    f.declare_method(PUBLIC | NATIVE, "<init>", mouse::CTOR);
    for k in KEYS {
        f.declare_method(PUBLIC | NATIVE, k, KEY);
    }
}
