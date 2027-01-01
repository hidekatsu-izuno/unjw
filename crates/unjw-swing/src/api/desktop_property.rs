//! Per-desktop active values and platform key maps shared by look and feels.
use super::*;
pub const DESKTOP: &str = "javax/swing/internal/plaf/DesktopProperty";
pub const GTK: &str = "javax/swing/internal/plaf/GTKKeybindings";
pub const WINDOWS: &str = "javax/swing/internal/plaf/WindowsKeybindings";
pub const UPDATE: &str = "javax/swing/internal/plaf/DesktopProperty$Updater";
pub const LISTENER: &str = "javax/swing/internal/plaf/DesktopProperty$WeakPCL";
pub const OWNER: &str = "Ljavax/swing/internal/plaf/DesktopProperty;";
pub const TASK: &str = "(Ljavax/swing/internal/plaf/DesktopProperty;)V";
pub const CHANGE: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub const REGISTER: &str = "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V";
pub const INIT: &str = "(Ljava/lang/String;Ljava/lang/Object;)V";
pub const LAF: &str = "Ljavax/swing/LookAndFeel;";
pub const INVALIDATE: &str = "(Ljavax/swing/LookAndFeel;)V";
pub const OBJ: &str = "Ljava/lang/Object;";
pub const VALUE: &str = "()Ljava/lang/Object;";
pub const CONFIGURE: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
pub const STRING: &str = "Ljava/lang/String;";
pub const GET_KEY: &str = "()Ljava/lang/String;";
pub fn binding(n: &str) -> bool {
    matches!(n, DESKTOP | GTK | WINDOWS | UPDATE | LISTENER)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        GTK | WINDOWS => {
            f.declare_method(a, "<init>", "()V");
            f.declare_method(
                a | STATIC,
                "installKeybindings",
                "(Ljavax/swing/UIDefaults;)V",
            );
        }
        UPDATE => {
            f.interfaces.push("java/lang/Runnable".into());
            f.declare_field(PRIVATE, "owner", OWNER);
            f.declare_method(NATIVE, "<init>", TASK);
            f.declare_method(a, "run", "()V");
        }
        LISTENER => {
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            f.declare_field(PRIVATE, "target", "Ljava/lang/ref/WeakReference;");
            f.declare_field(PRIVATE, "key", STRING);
            f.declare_field(PRIVATE, "laf", LAF);
            f.declare_method(NATIVE, "<init>", TASK);
            f.declare_method(a, "propertyChange", CHANGE);
            f.declare_method(NATIVE, "expired", "()Z");
            f.declare_method(NATIVE, "dispose", "()V");
        }
        _ => {
            f.interfaces.push(defaults::ACTIVE.into());
            f.declare_field(STATIC, "pending", "Z");
            f.declare_field(STATIC, "listeners", "Ljava/util/ArrayList;");
            f.declare_method(
                STATIC | PRIVATE | NATIVE,
                "updateWindowUI",
                "(Ljava/awt/Window;)V",
            );
            f.declare_field(PRIVATE, "key", STRING);
            f.declare_field(PRIVATE, "fallback", OBJ);
            f.declare_field(PRIVATE, "value", OBJ);
            f.declare_field(PRIVATE, "listening", "Z");
            f.declare_method(a, "<init>", INIT);
            f.declare_method(a | STATIC, "flushUnreferencedProperties", "()V");
            f.declare_method(a, "createValue", defaults::CREATE);
            f.declare_method(a, "invalidate", "()V");
            f.declare_method(a, "invalidate", INVALIDATE);
            for (k, d) in [
                ("updateAllUIs", "()V"),
                ("updateUI", "()V"),
                ("getValueFromDesktop", VALUE),
                ("getDefaultValue", VALUE),
                ("configureValue", CONFIGURE),
                ("getKey", GET_KEY),
            ] {
                f.declare_method(p, k, d);
            }
        }
    }
}
