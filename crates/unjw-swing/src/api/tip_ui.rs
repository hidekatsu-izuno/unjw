//! Plain text tooltip delegates.
use super::*;
pub const BASIC: &str = "javax/swing/plaf/basic/BasicToolTipUI";
pub const METAL: &str = "javax/swing/plaf/metal/MetalToolTipUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthToolTipUI";
pub const UI: &str = "javax/swing/plaf/ToolTipUI";
pub const INSTALL: &str = "(Ljavax/swing/JComponent;)V";
pub const SIZE: &str = "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;";
pub const PAINT: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V";
pub const TIP_TYPE: &str = "Ljavax/swing/JToolTip;";
pub fn binding(name: &str) -> bool {
    matches!(name, BASIC | METAL | SYNTH)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    laf::declare(f, name);
    let a = PUBLIC | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    if name != SYNTH {
        f.declare_field(STATIC, "sharedInstance", &format!("L{name};"));
        f.declare_method(a, "installUI", INSTALL);
        f.declare_method(a, "uninstallUI", INSTALL);
    }
    if name == BASIC {
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
        f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
        for key in [
            "installDefaults",
            "uninstallDefaults",
            "installListeners",
            "uninstallListeners",
        ] {
            f.declare_method(PROTECTED | NATIVE, key, INSTALL);
        }
        for key in ["getMinimumSize", "getMaximumSize"] {
            f.declare_method(a, key, SIZE);
        }
    }
    if name == METAL {
        let pad = f.literal(Literal::Integer(
            crate::plaf::metal::MetalToolTipUI::PAD_SPACE_BETWEEN_STRINGS,
        ));
        f.declare_field(PUBLIC | STATIC | FINAL, "padSpaceBetweenStrings", "I");
        f.fields.last_mut().unwrap().constant = Some(pad);
        f.declare_field(PRIVATE, "tip", TIP_TYPE);
        f.declare_method(PROTECTED | NATIVE, "isAcceleratorHidden", "()Z");
        f.declare_method(a, "getAcceleratorString", laf::GET_TEXT);
    }
    f.declare_method(a, "paint", PAINT);
    f.declare_method(a, "getPreferredSize", SIZE);
}
