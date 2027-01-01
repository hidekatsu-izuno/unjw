//! Basic look-and-feel drag recognition and its optional pre-export callback.
use super::*;
pub const SUPPORT_CLASS: &str = "javax/swing/plaf/basic/DragRecognitionSupport";
pub const BEFORE: &str = "javax/swing/plaf/basic/DragRecognitionSupport$BeforeDrag";
pub const PRESS: &str = "(Ljava/awt/event/MouseEvent;)Z";
pub const RELEASE: &str = "(Ljava/awt/event/MouseEvent;)Ljava/awt/event/MouseEvent;";
pub const DRAG: &str =
    "(Ljava/awt/event/MouseEvent;Ljavax/swing/plaf/basic/DragRecognitionSupport$BeforeDrag;)Z";
pub const START: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const ACTION: &str = "(Ljava/awt/event/MouseEvent;Ljavax/swing/TransferHandler;)I";
pub const EVENT: &str = "Ljava/awt/event/MouseEvent;";
pub const SOURCE_TYPE: &str = "Ljavax/swing/JComponent;";
pub fn binding(n: &str) -> bool {
    matches!(n, SUPPORT_CLASS | BEFORE)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == BEFORE {
        f.access |= ABSTRACT | INTERFACE;
        f.declare_method(PUBLIC | ABSTRACT, "dragStarting", START);
    } else {
        f.access = 0;
        let a = STATIC | PUBLIC | NATIVE;
        f.declare_field(STATIC | PRIVATE, "armed", EVENT);
        f.declare_field(STATIC | PRIVATE, "component", SOURCE_TYPE);
        f.declare_field(STATIC | PRIVATE, "motionThreshold", "I");
        f.declare_method(a, "mousePressed", PRESS);
        f.declare_method(a, "mouseReleased", RELEASE);
        f.declare_method(a, "mouseDragged", DRAG);
        f.declare_method(
            STATIC | NATIVE | PRIVATE,
            "mapDragOperationFromModifiers",
            ACTION,
        );
        f.declare_method(STATIC | NATIVE | PRIVATE, "clearState", "()V");
    }
}
