//! Text UI notification bridge. Keep the document listener separate from
//! the public UI so it can be detached independently during UI replacement.
use super::*;
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicTextUI$UpdateHandler";
pub const TYPE: &str = "Ljavax/swing/plaf/basic/BasicTextUI$UpdateHandler;";
pub const PROPERTY: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub const DOC_UPDATE: &str = "(Ljavax/swing/event/DocumentEvent;)V";
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == HANDLER {
        f.access &= !PUBLIC;
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
        f.interfaces
            .push("javax/swing/event/DocumentListener".into());
        f.interfaces.push("javax/swing/plaf/UIResource".into());
        f.declare_field(FINAL | SYNTHETIC, "this$0", delegates::UI_TYPE);
        f.declare_field(PRIVATE, "i18n", "Z");
        f.declare_method(NATIVE, "<init>", delegates::ROOT_INIT);
        f.declare_method(PUBLIC | NATIVE | FINAL, "propertyChange", PROPERTY);
        for k in ["insertUpdate", "removeUpdate", "changedUpdate"] {
            f.declare_method(PUBLIC | NATIVE | FINAL, k, DOC_UPDATE);
        }
        return;
    }
    if n == flow::BASIC_UI {
        f.declare_field(PRIVATE, "handler", TYPE);
        f.declare_field(PRIVATE, "caretMargin", "I");
        for key in ["attachHandler", "detachHandler"] {
            f.declare_method(PRIVATE | NATIVE, key, "()V");
        }
        f.declare_method(
            PROTECTED | NATIVE,
            "createKeymap",
            "()Ljavax/swing/text/Keymap;",
        );
        for key in [
            "installDefaults",
            "uninstallDefaults",
            "installKeyboardActions",
            "uninstallKeyboardActions",
            "installListeners",
            "uninstallListeners",
        ] {
            f.declare_method(PROTECTED | NATIVE, key, "()V");
        }
    }
    f.declare_method(PROTECTED | NATIVE, "propertyChange", PROPERTY);
}
