//! Basic mouse input listener and header lifecycle hooks.
use super::*;
use crate::api::table_ui::mouse::{CALLBACK, FACTORY, INPUT};
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicTableHeaderUI$MouseInputHandler";
pub const FOCUS: &str = "javax/swing/plaf/basic/BasicTableHeaderUI$FocusHandler";
pub const OWNER: &str = "Ljavax/swing/plaf/basic/BasicTableHeaderUI;";
pub const CTOR: &str = "(Ljavax/swing/plaf/basic/BasicTableHeaderUI;)V";
pub const FOCUS_TYPE: &str = "Ljava/awt/event/FocusListener;";
pub const CURSOR: &str = "Ljava/awt/Cursor;";
pub const HIT: &str = "(Ljava/awt/Point;I)Ljavax/swing/table/TableColumn;";
pub const RESIZE: &str = "(Ljavax/swing/table/TableColumn;I)I";
pub const DRAG: &str = "(II)V";
pub fn binding(n: &str) -> bool {
    matches!(n, HANDLER | FOCUS)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == BASIC
            && matches!(
                k,
                "installListeners"
                    | "uninstallListeners"
                    | "createMouseInputListener"
                    | "rolloverColumnUpdated"
                    | "setRollover"
                    | "moveHeaderColumn"
            )
        || n == SYNTH && k == "rolloverColumnUpdated"
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == SYNTH || n == BASIC {
        f.declare_method(PROTECTED | NATIVE, "rolloverColumnUpdated", "(II)V");
        if n == BASIC {
            f.declare_field(PROTECTED, "mouseInputListener", INPUT);
            f.declare_field(PRIVATE, "focusListener", FOCUS_TYPE);
            f.declare_method(PROTECTED | NATIVE, "createMouseInputListener", FACTORY);
            for k in ["installListeners", "uninstallListeners"] {
                f.declare_method(PROTECTED | NATIVE, k, "()V");
            }
            f.declare_method(NATIVE, "setRollover", "(IZ)V");
            f.declare_method(NATIVE, "moveHeaderColumn", DRAG);
        }
        return;
    }
    f.declare_field(FINAL | SYNTHETIC, "this$0", OWNER);
    f.declare_method(a, "<init>", CTOR);
    if n == FOCUS {
        f.interfaces.push("java/awt/event/FocusListener".into());
        for k in ["focusGained", "focusLost"] {
            f.declare_method(a, k, "(Ljava/awt/event/FocusEvent;)V");
        }
        return;
    }
    f.interfaces
        .push("javax/swing/event/MouseInputListener".into());
    for (k, t) in [
        ("mouseXOffset", "I"),
        ("previousCursor", CURSOR),
        ("resizingCursor", "Z"),
        ("resizingTable", TABLE_TYPE),
        ("previousTableCursor", CURSOR),
        ("resizeCursor", CURSOR),
    ] {
        f.declare_field(PRIVATE, k, t);
    }
    for k in [
        "mouseClicked",
        "mousePressed",
        "mouseReleased",
        "mouseEntered",
        "mouseExited",
        "mouseMoved",
        "mouseDragged",
    ] {
        f.declare_method(a, k, CALLBACK);
    }
    for (k, d) in [
        ("restoreTableCursor", "()V"),
        ("setResizingCursor", "(Z)V"),
        ("resizeTarget", HIT),
        ("changeWidth", RESIZE),
        ("dragColumn", "(I)V"),
        ("viewIndex", "(Ljavax/swing/table/TableColumn;)I"),
    ] {
        f.declare_method(NATIVE, k, d);
    }
}
