//! Synth option pane additions to the Basic option pane lifecycle.
use super::{
    super::{button_ui as b, menu, panel_ui, synth as sy, text_views::themes as t},
    *,
};
pub const APPEND: &str = "(Ljava/awt/Container;Ljava/awt/GridBagConstraints;Ljava/lang/Object;IZ)V";
pub(super) fn declare(f: &mut Definition) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.interfaces.extend([
        "java/beans/PropertyChangeListener".into(),
        t::SYNTH_UI.into(),
    ]);
    f.declare_field(PRIVATE, "style", sy::STYLE_REF);
    for k in [
        "installDefaults",
        "installListeners",
        "installComponents",
        "uninstallDefaults",
        "uninstallListeners",
    ] {
        f.declare_method(p, k, "()V");
    }
    for k in ["createMessageArea", "createSeparator"] {
        f.declare_method(p, k, CONTAINER);
    }
    f.declare_method(p, "getSizeButtonsToSameWidth", "()Z");
    for k in ["updateStyle", "refreshStyle"] {
        f.declare_method(PRIVATE | NATIVE, k, b::UI_ARG);
    }
    f.declare_method(a, "getContext", t::GET_CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "getContext", panel_ui::CONTEXT);
    f.declare_method(a, "propertyChange", menu::FIRE_PROP);
    for k in ["update", "paint"] {
        f.declare_method(a, k, b::PAINT);
    }
    f.declare_method(p, "paint", t::PAINT_CONTEXT);
    f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
}
