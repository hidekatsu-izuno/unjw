use super::*;
pub const LISTENER: &str = "javax/swing/text/html/FormView$MouseEventListener";
pub const OWNER: &str = "Ljavax/swing/text/html/FormView;";
pub const INIT: &str = "(Ljavax/swing/text/html/FormView;)V";
pub const EVENT: &str = "(Ljava/awt/event/MouseEvent;)V";
pub(super) fn declare(f: &mut Definition) {
    f.super_class = Some("java/awt/event/MouseAdapter".into());
    f.declare_field(FINAL | SYNTHETIC, "this$0", OWNER);
    f.declare_method(PROTECTED | NATIVE, "<init>", INIT);
    f.declare_method(PUBLIC | NATIVE, "mouseReleased", EVENT);
}
