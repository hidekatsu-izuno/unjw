use super::*;
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicTreeUI$MouseHandler";
pub const OWNER: &str = "Ljavax/swing/plaf/basic/BasicTreeUI;";
pub const CTOR: &str = "(Ljavax/swing/plaf/basic/BasicTreeUI;)V";
pub const LISTENER: &str = "Ljava/awt/event/MouseListener;";
pub const CREATE: &str = "()Ljava/awt/event/MouseListener;";
pub const CALLBACK: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const TEST: &str = "(Ljava/awt/event/MouseEvent;)Z";
pub const SELECT: &str = "(Ljavax/swing/tree/TreePath;Ljava/awt/event/MouseEvent;)V";
pub const CLICK: &str = "(Ljavax/swing/tree/TreePath;II)V";
pub const HIT: &str = "(Ljavax/swing/tree/TreePath;II)Z";
pub const OP: &str = "(Ljava/awt/event/MouseEvent;Ljavax/swing/tree/TreePath;I)I";
pub const METHODS: &[(&str, &str)] = &[
    ("createMouseListener", CREATE),
    ("installListeners", "()V"),
    ("uninstallListeners", "()V"),
    ("isToggleEvent", TEST),
    ("isMultiSelectEvent", TEST),
    ("isToggleSelectionEvent", TEST),
    ("selectPathForEvent", SELECT),
    ("startEditing", tree_widget::editing::MOUSE_EDIT),
    ("toggleExpandState", tree_widget::PATH_ARG),
    ("checkForClickInExpandControl", CLICK),
    ("isLocationInExpandControl", HIT),
    ("handleExpandControlClick", CLICK),
    ("treeMousePressed", CALLBACK),
    ("mouseQuery", OP),
    ("mouseSend", OP),
];
pub(super) fn basic(f: &mut Definition) {
    f.declare_field(PRIVATE, "mouseListener", LISTENER);
    for &(k, d) in METHODS {
        f.declare_method(
            NATIVE
                | match k {
                    "treeMousePressed" => 0,
                    "mouseQuery" | "mouseSend" => PRIVATE,
                    _ => PROTECTED,
                },
            k,
            d,
        );
    }
}
pub(super) fn handler(f: &mut Definition) {
    f.super_class = Some("java/awt/event/MouseAdapter".into());
    f.interfaces
        .push("java/awt/event/MouseMotionListener".into());
    f.declare_field(FINAL | SYNTHETIC, "this$0", OWNER);
    f.declare_method(PUBLIC | NATIVE, "<init>", CTOR);
    for k in [
        "mousePressed",
        "mouseDragged",
        "mouseMoved",
        "mouseReleased",
    ] {
        f.declare_method(PUBLIC | NATIVE, k, CALLBACK);
    }
}
