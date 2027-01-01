//! The Metal line-style extension to BasicTreeUI.
use super::*;
pub const LISTENER: &str = "javax/swing/plaf/metal/MetalTreeUI$LineListener";
pub const OWNER: &str = "Ljavax/swing/plaf/metal/MetalTreeUI;";
pub const INIT: &str = "(Ljavax/swing/plaf/metal/MetalTreeUI;)V";
pub const FIELD: &str = "Ljava/beans/PropertyChangeListener;";
pub const DECODE: &str = "(Ljava/lang/Object;)V";
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == LISTENER {
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
        f.declare_field(SYNTHETIC | FINAL, "this$0", OWNER);
        f.declare_method(NATIVE, "<init>", INIT);
        f.declare_method(PUBLIC | NATIVE, "propertyChange", state::PROP_EVENT);
        return;
    }
    f.declare_field(PRIVATE, "lineStyle", "I");
    f.declare_field(PRIVATE, "lineStyleListener", FIELD);
    for (k, d) in [
        ("installUI", INSTALL),
        ("uninstallUI", INSTALL),
        ("paint", PAINT),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for (k, d) in [
        ("getHorizontalLegBuffer", "()I"),
        ("decodeLineStyle", DECODE),
        ("isLocationInExpandControl", "(IIII)Z"),
        ("paintHorizontalSeparators", PAINT),
        ("paintVerticalPartOfLeg", legs::VERTICAL),
        ("paintHorizontalPartOfLeg", ROW_PAINT),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
}
