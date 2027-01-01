//! Focus traversal overloads available since Java 9.
use super::*;
pub const REQUEST: &str = "(Ljava/awt/event/FocusEvent$Cause;)V";
pub const WINDOW: &str = "(Ljava/awt/event/FocusEvent$Cause;)Z";
pub fn handles(n: &str, k: &str, d: &str) -> bool {
    n == component::SWITCH
        && matches!(
            (k, d),
            ("requestFocus", REQUEST) | ("requestFocusInWindow", WINDOW)
        )
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if n == component::SWITCH {
        f.declare_method(PUBLIC | NATIVE, "requestFocus", REQUEST);
        f.declare_method(PUBLIC | NATIVE, "requestFocusInWindow", WINDOW);
    }
}
