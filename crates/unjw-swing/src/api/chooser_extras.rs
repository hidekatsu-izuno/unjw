use super::*;
pub const COLOR: &str = colorchooser::CHOOSER;
pub const FILE: &str = filechooser::widget::CHOOSER;
pub const OPEN: &str = "(Ljava/awt/Component;Ljava/lang/String;Ljava/awt/Color;)Ljava/awt/Color;";
pub const ALPHA: &str = "(Ljava/awt/Component;Ljava/lang/String;Ljava/awt/Color;Z)Ljava/awt/Color;";
pub const CREATE: &str = "(Ljava/awt/Component;Ljava/lang/String;ZLjavax/swing/JColorChooser;Ljava/awt/event/ActionListener;Ljava/awt/event/ActionListener;)Ljavax/swing/JDialog;";
pub const CHILDREN: &str = "(Ljava/awt/Container;Z)V";
pub fn handles(n: &str, k: &str) -> bool {
    n == COLOR && matches!(k, "paramString" | "showDialog" | "createDialog")
        || n == FILE && matches!(k, "paramString" | "setEnabled" | "setChildrenEnabled")
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !matches!(n, COLOR | FILE) {
        return;
    }
    f.declare_field(PROTECTED, "accessibleContext", icon::CONTEXT);
    f.declare_method(PROTECTED | NATIVE, "paramString", "()Ljava/lang/String;");
    if n == FILE {
        f.declare_method(PUBLIC | NATIVE, "setEnabled", "(Z)V");
        f.declare_method(PRIVATE | NATIVE | STATIC, "setChildrenEnabled", CHILDREN);
    } else {
        for (k, d) in [
            ("showDialog", OPEN),
            ("showDialog", ALPHA),
            ("createDialog", CREATE),
        ] {
            f.declare_method(PUBLIC | NATIVE | STATIC, k, d);
        }
    }
}
