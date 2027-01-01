//! Accessible components projected from individual HTML document elements.
use super::*;
use editor_kit::access as a;
pub const ACCESS: &str = "javax/swing/text/html/AccessibleHTML";
pub const INFO: &str = "javax/swing/text/html/AccessibleHTML$ElementInfo";
pub const INFO_REF: &str = "Ljavax/swing/text/html/AccessibleHTML$ElementInfo;";
pub const SET_INFO: &str = "(Ljavax/swing/text/html/AccessibleHTML$ElementInfo;)V";
pub const INIT: &str =
    "(Ljavax/swing/text/html/AccessibleHTML;Ljavax/swing/text/html/AccessibleHTML$ElementInfo;)V";
pub const NEW_INFO: &str = "(Ljavax/swing/text/html/AccessibleHTML;Ljavax/swing/text/Element;)V";
pub const PARENT: &str = "(Ljavax/swing/text/html/AccessibleHTML;Ljavax/swing/text/Element;Ljavax/swing/text/html/AccessibleHTML$ElementInfo;)V";
pub const STATE: &str = "javax/accessibility/AccessibleStateSet";
pub const METHODS: &[(&str, &str)] = &[
    (
        "getAccessibleComponent",
        "()Ljavax/accessibility/AccessibleComponent;",
    ),
    (
        "getAccessibleStateSet",
        "()Ljavax/accessibility/AccessibleStateSet;",
    ),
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
];
pub const PROPERTIES: &[(&str, &str)] = &[
    ("Background", "Color"),
    ("Foreground", "Color"),
    ("Bounds", "Rectangle"),
    ("Size", "Dimension"),
    ("Location", "Point"),
    ("Font", "Font"),
    ("Cursor", "Cursor"),
];
pub fn binding(n: &str) -> bool {
    matches!(n, ACCESS | INFO)
}
pub fn handles(n: &str, k: &str, d: &str) -> bool {
    binding(n)
        || matches!(n, a::ROOT | a::CHILD)
            && (k == "setElementInfo"
                || d == INIT
                || METHODS.iter().any(|&(key, _)| key == k)
                || k.strip_prefix("get")
                    .or_else(|| k.strip_prefix("set"))
                    .is_some_and(|name| PROPERTIES.iter().any(|&(key, _)| key == name)))
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == ACCESS {
        f.interfaces.push("javax/accessibility/Accessible".into());
        f.declare_field(0, "editor", a::OWNER);
        f.declare_field(0, "context", icon::CONTEXT);
        f.declare_method(PUBLIC | NATIVE, "<init>", editor_kit::INSTALL);
        f.declare_method(
            PUBLIC | NATIVE,
            "getAccessibleContext",
            accessible::CONTEXT_GET,
        );
    } else {
        f.declare_field(0, "access", super::html_info::ACCESS);
        f.declare_field(0, "element", element_cursor::NODE);
        f.declare_field(0, "parent", INFO_REF);
        for d in [NEW_INFO, PARENT] {
            f.declare_method(NATIVE, "<init>", d);
        }
        f.declare_method(PUBLIC | NATIVE, "getElement", text::GET_ROOT);
    }
}
pub(super) fn extend(f: &mut Definition) {
    let a = PUBLIC | NATIVE;
    f.interfaces
        .push("javax/accessibility/AccessibleComponent".into());
    f.declare_field(PROTECTED, "elementInfo", INFO_REF);
    f.declare_method(PROTECTED | NATIVE, "setElementInfo", SET_INFO);
    f.declare_method(a, "<init>", INIT);
    for &(k, d) in METHODS {
        f.declare_method(a, k, d);
    }
    for &(key, ty) in PROPERTIES {
        f.declare_method(a, &format!("get{key}"), &format!("()Ljava/awt/{ty};"));
        f.declare_method(a, &format!("set{key}"), &format!("(Ljava/awt/{ty};)V"));
    }
}
