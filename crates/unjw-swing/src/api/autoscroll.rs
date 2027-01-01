//! Shared Swing timer for out-of-bounds mouse drags.
use super::*;
pub const AUTO: &str = "javax/swing/Autoscroller";
pub const AUTO_REF: &str = "Ljavax/swing/Autoscroller;";
pub const COMP: &str = "Ljavax/swing/JComponent;";
pub const MOUSE: &str = "java/awt/event/MouseEvent";
pub const MOUSE_REF: &str = "Ljava/awt/event/MouseEvent;";
pub const MOTION: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const TIMER_REF: &str = "Ljavax/swing/Timer;";
pub const STOP: &str = "(Ljavax/swing/JComponent;)V";
pub const DRAG: &str = "(Ljavax/swing/JComponent;Ljava/awt/event/MouseEvent;)Z";
pub const MAP: &str =
    "(Ljavax/swing/JComponent;Ljava/awt/event/MouseEvent;Z)Ljava/awt/event/MouseEvent;";
pub fn handles(n: &str, k: &str) -> bool {
    n == AUTO
        || n == component::COMPONENT
            && matches!(
                k,
                "processMouseMotionEvent"
                    | "processMouseEvent"
                    | "processFocusEvent"
                    | "superProcessMouseMotionEvent"
            )
}
pub(super) fn component(f: &mut Definition) {
    for k in ["processMouseMotionEvent", "processMouseEvent"] {
        f.declare_method(PROTECTED | NATIVE, k, MOTION);
    }
    f.declare_method(NATIVE, "superProcessMouseMotionEvent", MOTION);
    f.declare_method(
        PROTECTED | NATIVE,
        "processFocusEvent",
        "(Ljava/awt/event/FocusEvent;)V",
    );
    f.declare_method(
        PUBLIC | NATIVE,
        "requestFocus",
        "(Ljava/awt/event/FocusEvent$Cause;)V",
    );
    f.declare_method(
        PUBLIC | NATIVE,
        "requestFocusInWindow",
        "(Ljava/awt/event/FocusEvent$Cause;)Z",
    );
}
pub(super) fn declare(f: &mut Definition) {
    f.access = FINAL;
    f.interfaces.push(timer::LISTENER.into());
    for (key, sig) in [
        ("timer", TIMER_REF),
        ("component", COMP),
        ("event", MOUSE_REF),
    ] {
        f.declare_field(STATIC | PRIVATE, key, sig);
    }
    for (key, sig) in [("stop", STOP), ("drag", DRAG), ("translate", MAP)] {
        f.declare_method(STATIC | NATIVE, key, sig);
    }
    f.declare_method(
        PUBLIC | NATIVE,
        "actionPerformed",
        "(Ljava/awt/event/ActionEvent;)V",
    );
}
