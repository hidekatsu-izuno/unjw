use super::*;
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicTreeUI$MouseInputHandler";
pub const COMPONENT: &str = "Ljava/awt/Component;";
pub const CTOR: &str = "(Ljavax/swing/plaf/basic/BasicTreeUI;Ljava/awt/Component;Ljava/awt/Component;Ljava/awt/event/MouseEvent;)V";
pub const FOCUSED: &str = "(Ljavax/swing/plaf/basic/BasicTreeUI;Ljava/awt/Component;Ljava/awt/Component;Ljava/awt/event/MouseEvent;Ljava/awt/Component;)V";
pub const EDITOR: &str = "()Ljava/awt/Component;";
pub(super) fn handler(f: &mut Definition) {
    f.interfaces
        .push("javax/swing/event/MouseInputListener".into());
    f.declare_field(FINAL | SYNTHETIC, "this$0", mouse::OWNER);
    f.declare_field(PROTECTED, "source", COMPONENT);
    f.declare_field(PROTECTED, "destination", COMPONENT);
    f.declare_field(PRIVATE, "focusComponent", COMPONENT);
    f.declare_field(PRIVATE, "dispatchedEvent", "Z");
    f.declare_method(PUBLIC | NATIVE, "<init>", CTOR);
    f.declare_method(NATIVE, "<init>", FOCUSED);
    f.declare_method(PROTECTED | NATIVE, "removeFromSource", "()V");
    f.declare_method(PRIVATE | NATIVE, "forwardMouse", mouse::CALLBACK);
    for k in [
        "mouseClicked",
        "mousePressed",
        "mouseReleased",
        "mouseEntered",
        "mouseExited",
        "mouseMoved",
        "mouseDragged",
    ] {
        f.declare_method(PUBLIC | NATIVE, k, mouse::CALLBACK);
    }
}
