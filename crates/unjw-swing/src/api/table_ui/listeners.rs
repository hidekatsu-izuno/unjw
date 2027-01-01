//! Compatibility handlers exposed by BasicTableUI to subclasses.
use super::*;
pub const FOCUS: &str = "javax/swing/plaf/basic/BasicTableUI$FocusHandler";
pub const KEY: &str = "javax/swing/plaf/basic/BasicTableUI$KeyHandler";
pub const LISTENERS: [(&str, &str, &str, &str); 2] = [
    (
        "focusListener",
        "Ljava/awt/event/FocusListener;",
        "createFocusListener",
        "()Ljava/awt/event/FocusListener;",
    ),
    (
        "keyListener",
        "Ljava/awt/event/KeyListener;",
        "createKeyListener",
        "()Ljava/awt/event/KeyListener;",
    ),
];
pub(super) fn basic(f: &mut Definition) {
    for (field, ty, factory, d) in LISTENERS {
        f.declare_field(PROTECTED, field, ty);
        f.declare_method(PROTECTED | NATIVE, factory, d);
    }
}
pub(super) fn handler(f: &mut Definition, name: &str) {
    f.declare_field(FINAL | SYNTHETIC, "this$0", mouse::OWNER);
    f.declare_method(PUBLIC | NATIVE, "<init>", mouse::CTOR);
    if name == FOCUS {
        f.interfaces.push("java/awt/event/FocusListener".into());
        for k in ["focusGained", "focusLost"] {
            f.declare_method(PUBLIC | NATIVE, k, "(Ljava/awt/event/FocusEvent;)V");
        }
    } else {
        f.interfaces.push("java/awt/event/KeyListener".into());
        for k in ["keyPressed", "keyReleased", "keyTyped"] {
            f.declare_method(PUBLIC | NATIVE, k, keyboard::KEY_EVENT);
        }
    }
}
