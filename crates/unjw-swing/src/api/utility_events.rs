//! Hierarchy helpers and public forwarding methods on AccessibleJComponent.
use super::*;
pub const HELPERS: &[(&str, &str)] = &[
    (
        "convertMouseEvent",
        "(Ljava/awt/Component;Ljava/awt/event/MouseEvent;Ljava/awt/Component;)Ljava/awt/event/MouseEvent;",
    ),
    (
        "findFocusOwner",
        "(Ljava/awt/Component;)Ljava/awt/Component;",
    ),
    (
        "getAccessibleAt",
        "(Ljava/awt/Component;Ljava/awt/Point;)Ljavax/accessibility/Accessible;",
    ),
    (
        "getUnwrappedParent",
        "(Ljava/awt/Component;)Ljava/awt/Container;",
    ),
    (
        "getUnwrappedView",
        "(Ljavax/swing/JViewport;)Ljava/awt/Component;",
    ),
];
pub fn handles(n: &str, k: &str) -> bool {
    n == UTILITIES && HELPERS.iter().any(|&(name, _)| name == k)
        || n == accessible::BASE_CONTEXT && k == "getAccessibleAt"
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if n == UTILITIES {
        for &(k, d) in HELPERS {
            f.declare_method(PUBLIC | STATIC | NATIVE, k, d);
        }
    }
    if n != accessible::BASE_CONTEXT {
        return;
    }
    // The AWT accessibility implementation is inherited through a protected
    // superclass, so javac also exposes public forwarding bridges.
    let bridge = PUBLIC | NATIVE | BRIDGE | SYNTHETIC;
    for (k, d) in [
        ("getAccessibleAt", jlist::HIT),
        (
            "getAccessibleComponent",
            "()Ljavax/accessibility/AccessibleComponent;",
        ),
        ("getAccessibleIndexInParent", "()I"),
        ("getAccessibleParent", "()Ljavax/accessibility/Accessible;"),
        ("getLocale", "()Ljava/util/Locale;"),
        ("getFontMetrics", "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"),
        ("getLocationOnScreen", "()Ljava/awt/Point;"),
        ("isEnabled", "()Z"),
        ("isVisible", "()Z"),
        ("isFocusTraversable", "()Z"),
        ("isShowing", "()Z"),
        ("setEnabled", "(Z)V"),
        ("setVisible", "(Z)V"),
        ("contains", "(Ljava/awt/Point;)Z"),
        ("requestFocus", "()V"),
        ("addFocusListener", "(Ljava/awt/event/FocusListener;)V"),
        ("removeFocusListener", "(Ljava/awt/event/FocusListener;)V"),
    ] {
        f.declare_method(bridge, k, d);
    }
    for (key, ty) in [
        ("Background", "Color"),
        ("Foreground", "Color"),
        ("Bounds", "Rectangle"),
        ("Size", "Dimension"),
        ("Location", "Point"),
        ("Font", "Font"),
        ("Cursor", "Cursor"),
    ] {
        f.declare_method(bridge, &format!("get{key}"), &format!("()Ljava/awt/{ty};"));
        f.declare_method(bridge, &format!("set{key}"), &format!("(Ljava/awt/{ty};)V"));
    }
}
