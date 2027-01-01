//! Public and protected methods of Metal's button and menu delegates.
use super::button_ui as ui;
use super::*;

pub const PUSH: &str = "javax/swing/plaf/metal/MetalButtonUI";
pub const TOGGLE: &str = "javax/swing/plaf/metal/MetalToggleButtonUI";
pub const RADIO: &str = "javax/swing/plaf/metal/MetalRadioButtonUI";
pub const CHECK: &str = "javax/swing/plaf/metal/MetalCheckBoxUI";
pub const BAR: &str = "javax/swing/plaf/metal/MetalMenuBarUI";
pub const SEP: &str = "javax/swing/plaf/metal/MetalSeparatorUI";
pub const POPUP: &str = "javax/swing/plaf/metal/MetalPopupMenuSeparatorUI";
pub const COLORS: &[(&str, &str, &str)] = &[
    ("focusColor", "getFocusColor", "focus"),
    ("selectColor", "getSelectColor", "select"),
    ("disabledTextColor", "getDisabledTextColor", "disabledText"),
];
pub const COLOR: &str = "Ljava/awt/Color;";
pub const GET_COLOR: &str = "()Ljava/awt/Color;";
pub fn handles(n: &str, k: &str) -> bool {
    matches!(n, PUSH | TOGGLE | RADIO | CHECK | BAR | SEP | POPUP) && k != "<init>"
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !handles(n, "createUI") {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    match n {
        BAR => {
            for k in ["installUI", "uninstallUI"] {
                f.declare_method(a, k, ui::UI_ARG);
            }
            f.declare_method(a, "update", ui::PAINT);
            return;
        }
        SEP | POPUP => {
            if n == SEP {
                f.declare_method(p, "installDefaults", "(Ljavax/swing/JSeparator;)V");
            }
            f.declare_method(a, "paint", ui::PAINT);
            f.declare_method(a, "getPreferredSize", ui::SIZE);
            return;
        }
        _ => {}
    }
    f.declare_field(PRIVATE | STATIC, "shared", ui::SHARED);
    f.declare_method(a, "installDefaults", component::BUTTON_ARG);
    f.declare_method(
        if n == PUSH { a } else { p },
        "uninstallDefaults",
        component::BUTTON_ARG,
    );
    if n != PUSH {
        f.declare_field(PRIVATE, "defaults_initialized", "Z");
    }
    if n == CHECK {
        f.declare_method(a, "getPropertyPrefix", ui::PREFIX);
        return;
    }
    for &(key, get, _) in COLORS {
        f.declare_field(PROTECTED, key, COLOR);
        f.declare_method(p, get, GET_COLOR);
    }
    f.declare_method(p, "paintText", ui::TEXT);
    if n == RADIO {
        f.declare_method(a, "paint", ui::PAINT);
        f.declare_method(p, "paintFocus", ui::RADIO_FOCUS);
    } else {
        f.declare_method(a, "update", ui::PAINT);
        f.declare_method(p, "paintButtonPressed", ui::PRESSED);
        f.declare_method(p, "paintFocus", ui::DRAW_FOCUS);
        if n == PUSH {
            f.declare_method(p, "createButtonListener", ui::BUTTON_LISTENER);
        } else {
            f.declare_method(p, "paintIcon", ui::TOGGLE_ICON);
        }
    }
}
