//! Color chooser UI ownership and public delegate hooks.
use super::*;
use colorchooser as cc;
pub const TRANSFER: &str = "javax/swing/plaf/basic/BasicColorChooserUI$ColorTransferHandler";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicColorChooserUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthColorChooserUI";
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicColorChooserUI$PropertyHandler";
pub const OUTER: &str = "Ljavax/swing/plaf/basic/BasicColorChooserUI;";
pub const INIT: &str = "(Ljavax/swing/plaf/basic/BasicColorChooserUI;)V";
pub const PROP: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub const MAKE: &str = "()Ljava/beans/PropertyChangeListener;";
pub const CHANGE: &str = "Ljavax/swing/event/ChangeListener;";
pub const PANEL: &str = "Ljavax/swing/JPanel;";
pub const TABS: &str = "Ljavax/swing/JTabbedPane;";
pub const COMPONENT: &str = "Ljavax/swing/JComponent;";
pub fn binding(n: &str) -> bool {
    matches!(n, HANDLER | TRANSFER)
}
pub fn handles(n: &str, k: &str) -> bool {
    matches!(n, HANDLER | TRANSFER) || matches!(n, BASIC | SYNTH) && k != "<init>"
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == TRANSFER {
        f.super_class = Some(transfer::HANDLER.into());
        f.interfaces.push(resources::RESOURCE.into());
        f.declare_method(NATIVE, "<init>", "()V");
        return;
    }
    f.interfaces
        .push("java/beans/PropertyChangeListener".into());
    f.declare_field(FINAL | SYNTHETIC, "this$0", OUTER);
    f.declare_method(PUBLIC | NATIVE, "<init>", INIT);
    f.declare_method(PUBLIC | NATIVE, "propertyChange", PROP);
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !matches!(n, BASIC | SYNTH) {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    f.declare_method(p, "createDefaultChoosers", cc::GET_PANELS);
    for k in [
        "installDefaults",
        "uninstallDefaults",
        "installListeners",
        "uninstallListeners",
    ] {
        f.declare_method(p, k, "()V");
    }
    if n == SYNTH {
        use text_views::themes as t;
        f.interfaces.extend([
            t::SYNTH_UI.into(),
            "java/beans/PropertyChangeListener".into(),
        ]);
        f.declare_field(PRIVATE, "style", synth::STYLE_REF);
        f.declare_method(PRIVATE | NATIVE, "updateStyle", button_ui::UI_ARG);
        f.declare_method(PRIVATE | NATIVE, "getContext", panel_ui::CONTEXT);
        f.declare_method(a, "getContext", t::GET_CONTEXT);
        f.declare_method(a, "propertyChange", PROP);
        f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
        f.declare_method(p, "paint", t::PAINT_CONTEXT);
        for k in ["paint", "update"] {
            f.declare_method(a, k, button_ui::PAINT);
        }
        return;
    }
    for (key, ty) in [
        ("chooser", cc::CHOOSER_API),
        ("defaultChoosers", cc::PANELS),
        ("previewListener", CHANGE),
        ("propertyChangeListener", cc::PROPERTY_LISTENER),
    ] {
        f.declare_field(PROTECTED, key, ty);
    }
    for (key, ty) in [
        ("singlePanel", PANEL),
        ("previewPanelHolder", PANEL),
        ("previewPanel", COMPONENT),
        ("tabbedPane", TABS),
    ] {
        f.declare_field(0, key, ty);
    }
    for k in ["installUI", "uninstallUI"] {
        f.declare_method(a, k, button_ui::UI_ARG);
    }
    for k in [
        "installPreviewPanel",
        "uninstallPreviewPanel",
        "uninstallDefaultChoosers",
    ] {
        f.declare_method(p, k, "()V");
    }
    f.declare_method(p, "createPropertyChangeListener", MAKE);
    f.declare_method(NATIVE, "panelsChanged", PROP);
}
