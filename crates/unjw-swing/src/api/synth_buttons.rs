//! Button family sharing a Synth style and context, with region-specific painters.
use super::{button_ui as b, text_views::themes as t, *};
pub const BUTTON: &str = "javax/swing/plaf/synth/SynthButtonUI";
pub const TOGGLE: &str = "javax/swing/plaf/synth/SynthToggleButtonUI";
pub const RADIO: &str = "javax/swing/plaf/synth/SynthRadioButtonUI";
pub const CHECK: &str = "javax/swing/plaf/synth/SynthCheckBoxUI";
pub const ICON: &str = "(Ljavax/swing/AbstractButton;)Ljavax/swing/Icon;";
pub const BACKGROUND: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;Ljavax/swing/JComponent;)V";
pub const STATE_ICON: &str = "(Ljavax/swing/AbstractButton;I)Ljavax/swing/Icon;";
pub fn handles(n: &str, k: &str) -> bool {
    matches!(n, BUTTON | TOGGLE | RADIO | CHECK) && k != "<init>"
}
pub fn prefix(n: &str) -> &'static str {
    match n {
        spinner_ui::SYNTH_BUTTON => "ArrowButton",
        TOGGLE => "ToggleButton",
        RADIO => "RadioButton",
        CHECK => "CheckBox",
        _ => "Button",
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !handles(n, "createUI") {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
    f.declare_method(NATIVE, "paintBackground", BACKGROUND);
    if n == BUTTON || n == RADIO {
        f.declare_method(p, "getSizingIcon", ICON);
    }
    if n != BUTTON {
        f.declare_method(p, "getPropertyPrefix", b::PREFIX);
        return;
    }
    f.interfaces.extend([
        "java/beans/PropertyChangeListener".into(),
        t::SYNTH_UI.into(),
    ]);
    f.declare_field(PRIVATE, "style", synth::STYLE_REF);
    for k in [
        "installDefaults",
        "installListeners",
        "uninstallDefaults",
        "uninstallListeners",
    ] {
        f.declare_method(p, k, component::BUTTON_ARG);
    }
    f.declare_method(a, "getBaseline", panel_ui::BASELINE);
    f.declare_method(a, "getContext", t::GET_CONTEXT);
    f.declare_method(NATIVE, "getContext", panel_ui::CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "updateStyle", component::BUTTON_ARG);
    f.declare_method(NATIVE, "refreshStyle", component::BUTTON_ARG);
    f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
    for k in ["getPreferredSize", "getMaximumSize", "getMinimumSize"] {
        f.declare_method(a, k, b::SIZE);
    }
    for k in ["getDefaultIcon", "getIcon"] {
        f.declare_method(p, k, ICON);
    }
    f.declare_method(NATIVE, "getSynthIcon", STATE_ICON);
    for k in ["paint", "update"] {
        f.declare_method(a, k, b::PAINT);
    }
    f.declare_method(p, "paint", t::PAINT_CONTEXT);
}
