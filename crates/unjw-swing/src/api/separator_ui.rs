//! Basic separators share their lifecycle with the Metal delegates.
use super::*;
use toolbar::BASIC_SEP;
pub const BASIC: &str = "javax/swing/plaf/basic/BasicSeparatorUI";
pub const POPUP: &str = "javax/swing/plaf/basic/BasicPopupMenuSeparatorUI";
pub const ARG: &str = "(Ljavax/swing/JSeparator;)V";
pub fn handles(n: &str, k: &str) -> bool {
    matches!(n, BASIC | POPUP | BASIC_SEP) && k != "<init>"
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !handles(n, "createUI") {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    f.declare_method(a, "paint", button_ui::PAINT);
    f.declare_method(a, "getPreferredSize", button_ui::SIZE);
    if n != POPUP {
        f.declare_method(p, "installDefaults", ARG);
    }
    if n == BASIC {
        for k in ["shadow", "highlight"] {
            f.declare_field(PROTECTED, k, "Ljava/awt/Color;");
        }
        for k in ["installUI", "uninstallUI"] {
            f.declare_method(a, k, button_ui::UI_ARG);
        }
        for k in [
            "installListeners",
            "uninstallListeners",
            "uninstallDefaults",
        ] {
            f.declare_method(p, k, ARG);
        }
        for k in ["getMinimumSize", "getMaximumSize"] {
            f.declare_method(a, k, button_ui::SIZE);
        }
    }
}
