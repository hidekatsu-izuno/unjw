//! Panel, viewport and separator UI methods shared by Metal and Nimbus.
use super::*;
use text_views::themes as t;
pub const BASIC: &str = "javax/swing/plaf/basic/BasicPanelUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthPanelUI";
pub const VIEWPORT: &str = "javax/swing/plaf/basic/BasicViewportUI";
pub const SYNTH_VIEWPORT: &str = "javax/swing/plaf/synth/SynthViewportUI";
pub const SEP: &str = "javax/swing/plaf/synth/SynthSeparatorUI";
pub const PANEL: &str = "(Ljavax/swing/JPanel;)V";
pub const BASELINE: &str = "(Ljavax/swing/JComponent;II)I";
pub const RESIZE: &str = "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;";
pub const CONTEXT: &str = "(Ljavax/swing/JComponent;I)Ljavax/swing/plaf/synth/SynthContext;";
pub fn handles(n: &str, k: &str) -> bool {
    matches!(n, BASIC | SYNTH | VIEWPORT | SYNTH_VIEWPORT | SEP) && k != "<init>"
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !handles(n, "createUI") {
        return;
    }
    let arg = if n == SEP {
        separator_ui::ARG
    } else if matches!(n, VIEWPORT | SYNTH_VIEWPORT) {
        button_ui::UI_ARG
    } else {
        PANEL
    };
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    for k in ["installUI", "uninstallUI"] {
        f.declare_method(a, k, button_ui::UI_ARG);
    }
    for k in ["installDefaults", "uninstallDefaults"] {
        f.declare_method(if n == SEP { a } else { p }, k, arg);
    }
    if matches!(n, BASIC | VIEWPORT) {
        f.declare_field(PRIVATE | STATIC, "shared", button_ui::SHARED);
        if n == VIEWPORT {
            return;
        }
        f.declare_method(a, "getBaseline", BASELINE);
        f.declare_method(a, "getBaselineResizeBehavior", RESIZE);
        return;
    }
    if n == SEP {
        for k in ["getMinimumSize", "getPreferredSize", "getMaximumSize"] {
            f.declare_method(a, k, button_ui::SIZE);
        }
    }
    f.interfaces
        .extend(["java/beans/PropertyChangeListener", t::SYNTH_UI].map(String::from));
    f.declare_field(PRIVATE, "style", synth::STYLE_REF);
    for k in ["installListeners", "uninstallListeners"] {
        f.declare_method(if n == SEP { a } else { p }, k, arg);
    }
    for k in ["paint", "update"] {
        f.declare_method(a, k, button_ui::PAINT);
    }
    f.declare_method(p, "paint", t::PAINT_CONTEXT);
    f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
    f.declare_method(a, "getContext", t::GET_CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "getContext", CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "updateStyle", arg);
    f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
}
