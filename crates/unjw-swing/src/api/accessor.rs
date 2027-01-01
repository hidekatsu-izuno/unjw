//! Package bridges for drop state and Swing's bundled resources.
use super::*;
pub const ACCESS: &str = "javax/swing/internal/SwingAccessor";
pub const TEXT: &str = "javax/swing/internal/SwingAccessor$JTextComponentAccessor";
pub const BUNDLE: &str = "javax/swing/internal/SwingAccessor$UIDefaultsAccessor";
pub const TEXT_IMPL: &str = "javax/swing/text/JTextComponent$DropAccessor";
pub const BUNDLE_IMPL: &str = "javax/swing/UIDefaults$BundleAccessor";
pub const TEXT_REF: &str = "Ljavax/swing/internal/SwingAccessor$JTextComponentAccessor;";
pub const BUNDLE_REF: &str = "Ljavax/swing/internal/SwingAccessor$UIDefaultsAccessor;";
pub const ADD: &str = "(Ljavax/swing/UIDefaults;Ljava/lang/String;)V";
pub const POINT: &str =
    "(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;)Ljavax/swing/TransferHandler$DropLocation;";
pub const SET: &str = "(Ljavax/swing/text/JTextComponent;Ljavax/swing/TransferHandler$DropLocation;Ljava/lang/Object;Z)Ljava/lang/Object;";
pub const DROP_AT: &str = "(Ljava/awt/Point;)Ljavax/swing/text/JTextComponent$DropLocation;";
pub const APPLY: &str =
    "(Ljavax/swing/TransferHandler$DropLocation;Ljava/lang/Object;Z)Ljava/lang/Object;";
pub const THREAD: &str = "Ljava/lang/ThreadLocal;";
pub fn binding(n: &str) -> bool {
    matches!(n, ACCESS | TEXT | BUNDLE | TEXT_IMPL | BUNDLE_IMPL)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || matches!(n, laf::DEFAULTS | text::TEXT_COMPONENT) && k == "<clinit>"
        || n == text::TEXT_COMPONENT && matches!(k, "dropLocationForPoint" | "setDropLocation")
}
pub(super) fn component(f: &mut Definition) {
    f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
    f.declare_method(NATIVE, "dropLocationForPoint", DROP_AT);
    f.declare_method(NATIVE, "setDropLocation", APPLY);
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == ACCESS {
        f.access |= FINAL;
        f.declare_field(PRIVATE | STATIC | FINAL, "tlObj", THREAD);
        f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
        let a = PUBLIC | STATIC | NATIVE;
        f.declare_method(a, "getAllowHTMLObject", "()Ljava/lang/Boolean;");
        f.declare_method(a, "setAllowHTMLObject", "(Ljava/lang/Boolean;)V");
        for (key, d) in [
            ("JTextComponentAccessor", TEXT_REF),
            ("UIDefaultsAccessor", BUNDLE_REF),
        ] {
            f.declare_field(PRIVATE | STATIC, key, d);
            f.declare_method(a, &format!("get{key}"), &format!("(){d}"));
            f.declare_method(a, &format!("set{key}"), &format!("({d})V"));
        }
        return;
    }
    let text = matches!(n, TEXT | TEXT_IMPL);
    let a = if matches!(n, TEXT | BUNDLE) {
        f.access |= INTERFACE | ABSTRACT;
        PUBLIC | ABSTRACT
    } else {
        f.access = FINAL | SYNTHETIC;
        f.interfaces.push(if text { TEXT } else { BUNDLE }.into());
        f.declare_method(NATIVE, "<init>", "()V");
        PUBLIC | NATIVE
    };
    if text {
        f.declare_method(a, "dropLocationForPoint", POINT);
        f.declare_method(a, "setDropLocation", SET);
    } else {
        f.declare_method(a, "addInternalBundle", ADD);
    }
}
