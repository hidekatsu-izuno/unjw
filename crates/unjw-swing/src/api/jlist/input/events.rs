//! List input listeners and compatibility wrappers for BasicListUI subclasses.
use super::*;
pub const MOUSE: &str = "javax/swing/plaf/basic/BasicListUI$MouseInputHandler";
pub const FOCUS: &str = "javax/swing/plaf/basic/BasicListUI$FocusHandler";
pub const OWNER: &str = "Ljavax/swing/plaf/basic/BasicListUI;";
pub const CTOR: &str = "(Ljavax/swing/plaf/basic/BasicListUI;)V";
pub const MOUSE_TY: &str = "Ljavax/swing/event/MouseInputListener;";
pub const FOCUS_TY: &str = "Ljava/awt/event/FocusListener;";
pub const LISTENERS: [(&str, &str, &str); 2] = [
    ("focusListener", FOCUS_TY, "createFocusListener"),
    ("mouseInputListener", MOUSE_TY, "createMouseInputListener"),
];
pub fn handles(owner: &str, key: &str) -> bool {
    matches!(owner, MOUSE | FOCUS)
        || (owner == HANDLER
            && (key.starts_with("mouse") || key.starts_with("key") || key.starts_with("focus")))
        || (owner == BASIC
            && matches!(
                key,
                "createFocusListener"
                    | "createMouseInputListener"
                    | "installListeners"
                    | "uninstallListeners"
                    | "eventState"
            ))
}
pub(in crate::api) fn basic(f: &mut Definition) {
    for (field, ty, method) in LISTENERS {
        f.declare_field(PROTECTED, field, ty);
        f.declare_method(PROTECTED | NATIVE, method, &format!("(){ty}"));
    }
    for key in ["installListeners", "uninstallListeners"] {
        f.declare_method(PROTECTED | NATIVE, key, "()V");
    }
    f.declare_method(PRIVATE | STATIC | NATIVE, "eventState", EVENT_STATE);
}
pub(in crate::api) fn declare(f: &mut Definition, name: &str) {
    if name != HANDLER {
        f.declare_field(SYNTHETIC | FINAL, "this$0", OWNER);
        f.declare_method(PUBLIC | NATIVE, "<init>", CTOR);
    } else {
        f.interfaces.push("java/awt/event/KeyListener".into());
        for k in ["keyPressed", "keyReleased", "keyTyped"] {
            f.declare_method(PUBLIC | NATIVE, k, keyboard::KEY_EVENT);
        }
        f.declare_field(0, "prefix", "Ljava/lang/String;");
        f.declare_field(0, "typedString", "Ljava/lang/String;");
        f.declare_field(0, "lastTime", "J");
    }
    if name != FOCUS {
        f.interfaces
            .push("javax/swing/event/MouseInputListener".into());
        for k in [
            "mouseClicked",
            "mousePressed",
            "mouseReleased",
            "mouseEntered",
            "mouseExited",
            "mouseMoved",
            "mouseDragged",
        ] {
            f.declare_method(PUBLIC | NATIVE, k, "(Ljava/awt/event/MouseEvent;)V");
        }
    }
    if name != MOUSE {
        f.interfaces.push("java/awt/event/FocusListener".into());
        for k in ["focusGained", "focusLost"] {
            f.declare_method(PUBLIC | NATIVE, k, "(Ljava/awt/event/FocusEvent;)V");
        }
        if name == FOCUS {
            f.declare_method(PROTECTED | NATIVE, "repaintCellFocus", "()V");
        }
    }
}
