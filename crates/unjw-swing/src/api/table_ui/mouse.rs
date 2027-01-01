//! BasicTableUI listener factory and public inner MouseInputHandler class.
use super::*;
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicTableUI$MouseInputHandler";
pub const OWNER: &str = "Ljavax/swing/plaf/basic/BasicTableUI;";
pub const CTOR: &str = "(Ljavax/swing/plaf/basic/BasicTableUI;)V";
pub const INPUT: &str = "Ljavax/swing/event/MouseInputListener;";
pub const FACTORY: &str = "()Ljavax/swing/event/MouseInputListener;";
pub const EVENT: &str = "Ljava/awt/event/MouseEvent;";
pub const CALLBACK: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const APPLY: &str = "(Ljava/awt/event/MouseEvent;IIII)I";
pub fn handles(name: &str, k: &str) -> bool {
    name == HANDLER
        || (name == BASIC
            && matches!(
                k,
                "createMouseInputListener" | "installListeners" | "uninstallListeners"
            ))
}
pub(super) fn basic(f: &mut Definition) {
    f.declare_field(PROTECTED, "mouseInputListener", INPUT);
    f.declare_method(PROTECTED | NATIVE, "createMouseInputListener", FACTORY);
    for k in ["installListeners", "uninstallListeners"] {
        f.declare_method(PROTECTED | NATIVE, k, "()V");
    }
}
pub(super) fn handler(f: &mut Definition) {
    f.interfaces
        .push("javax/swing/event/MouseInputListener".into());
    f.declare_field(FINAL | SYNTHETIC, "this$0", OWNER);
    f.declare_field(PRIVATE, "pressedEvent", EVENT);
    f.declare_field(PRIVATE, "dispatchComponent", table_edit::COMPONENT_TYPE);
    f.declare_field(PRIVATE, "pressedRow", "I");
    f.declare_field(PRIVATE, "pressedCol", "I");
    f.declare_method(PUBLIC | NATIVE, "<init>", CTOR);
    for k in [
        "mouseClicked",
        "mousePressed",
        "mouseReleased",
        "mouseEntered",
        "mouseExited",
        "mouseMoved",
        "mouseDragged",
    ] {
        f.declare_method(PUBLIC | NATIVE, k, CALLBACK);
    }
    f.declare_method(PRIVATE | NATIVE, "applyMouseEvent", APPLY);
    f.declare_method(PRIVATE | NATIVE, "repostEvent", CALLBACK);
    f.declare_method(PRIVATE | NATIVE, "setDispatchComponent", CALLBACK);
}
