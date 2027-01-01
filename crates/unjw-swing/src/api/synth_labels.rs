//! Label factories and Synth label / tool tip lifecycle.
use super::{
    laf::{BASIC_LABEL, METAL_LABEL},
    text_views::themes as t,
    tip_ui::SYNTH as TIP,
    *,
};
pub const LABEL: &str = "javax/swing/plaf/synth/SynthLabelUI";
pub fn handles(n: &str, k: &str) -> bool {
    matches!(n, BASIC_LABEL | METAL_LABEL) && matches!(k, "<clinit>" | "createUI")
        || matches!(n, LABEL | TIP) && k != "<init>"
}
pub fn shared(n: &str) -> &'static str {
    if n == BASIC_LABEL {
        "labelUI"
    } else {
        "metalLabelUI"
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if matches!(n, BASIC_LABEL | METAL_LABEL) {
        f.declare_field(STATIC | PROTECTED, shared(n), &format!("L{n};"));
        f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
        f.declare_method(a | STATIC, "createUI", laf::GET_UI);
        return;
    }
    if !matches!(n, LABEL | TIP) {
        return;
    }
    let arg = if n == LABEL {
        laf::LABEL_ARG
    } else {
        button_ui::UI_ARG
    };
    if n == TIP {
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
    }
    f.interfaces.push(t::SYNTH_UI.into());
    f.declare_field(PRIVATE, "style", synth::STYLE_REF);
    for k in ["installDefaults", "uninstallDefaults"] {
        f.declare_method(p, k, arg);
    }
    f.declare_method(a, "update", button_ui::PAINT);
    f.declare_method(p, "paint", t::PAINT_CONTEXT);
    f.declare_method(a, "getContext", t::GET_CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "getContext", panel_ui::CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "updateStyle", arg);
    f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
    f.declare_method(a, "propertyChange", menu::FIRE_PROP);
    if n == LABEL {
        f.declare_method(a | STATIC, "createUI", laf::GET_UI);
        f.declare_method(a, "paint", button_ui::PAINT);
        f.declare_method(a, "getBaseline", panel_ui::BASELINE);
        for k in ["getPreferredSize", "getMinimumSize", "getMaximumSize"] {
            f.declare_method(a, k, button_ui::SIZE);
        }
    } else {
        for k in ["installListeners", "uninstallListeners"] {
            f.declare_method(p, k, arg);
        }
    }
}
