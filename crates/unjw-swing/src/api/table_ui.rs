//! Typed JTable delegates and callbacks into the application.
use super::*;
pub mod listeners;
pub mod mouse;
pub const BASIC: &str = "javax/swing/plaf/basic/BasicTableUI";
pub const UI: &str = "javax/swing/plaf/TableUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthTableUI";
pub const GET_UI: &str = "()Ljavax/swing/plaf/TableUI;";
pub const SET_UI: &str = "(Ljavax/swing/plaf/TableUI;)V";
pub const DRAW: &str = "(Ljava/awt/Graphics;IIIIII)V";
pub fn binding(name: &str) -> bool {
    matches!(
        name,
        BASIC | SYNTH | mouse::HANDLER | listeners::FOCUS | listeners::KEY
    )
}
pub fn table_method(name: &str) -> bool {
    matches!(name, "getUI" | "setUI" | "updateUI" | "refreshRenderer")
}
pub(super) fn table(f: &mut Definition) {
    f.declare_field(PRIVATE, "updateInProgress", "Z");
    f.declare_method(PRIVATE | NATIVE, "refreshRenderer", "(Ljava/lang/Object;)V");
    for (k, d) in [("getUI", GET_UI), ("setUI", SET_UI), ("updateUI", "()V")] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    f.declare_method(
        PUBLIC | NATIVE | BRIDGE | SYNTHETIC,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    use table_header::paint as sig;
    if matches!(name, listeners::FOCUS | listeners::KEY) {
        return listeners::handler(f, name);
    }
    if name == mouse::HANDLER {
        return mouse::handler(f);
    }
    laf::declare(f, name);
    f.declare_method(PUBLIC | STATIC | NATIVE, "createUI", laf::GET_UI);
    f.declare_method(PROTECTED | NATIVE, "installDefaults", "()V");
    if name == SYNTH {
        super::synth_views::extend(f, name);
        f.declare_method(PROTECTED | NATIVE, "uninstallDefaults", "()V");
        f.declare_field(PRIVATE, "showHorizLines", "Z");
        f.declare_field(PRIVATE, "showVertLines", "Z");
        return;
    }
    super::table_keys::declare(f);
    mouse::basic(f);
    listeners::basic(f);
    f.declare_field(PROTECTED, "table", table_header::TABLE_TYPE);
    f.declare_field(PROTECTED, "rendererPane", sig::RENDERER_PANE);
    f.declare_method(PROTECTED | NATIVE, "uninstallDefaults", "()V");
    for (k, d) in [
        ("installUI", sig::INSTALL),
        ("uninstallUI", sig::INSTALL),
        ("paint", sig::PAINT),
        ("getBaseline", sig::BASELINE),
        (
            "getBaselineResizeBehavior",
            "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;",
        ),
        ("getMinimumSize", sig::SIZE),
        ("getPreferredSize", sig::SIZE),
        ("getMaximumSize", sig::SIZE),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    f.declare_method(PRIVATE | NATIVE, "drawCell", DRAW);
    f.declare_method(PRIVATE | NATIVE, "indexAt", "(III)I");
}
