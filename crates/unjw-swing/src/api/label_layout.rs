use super::*;
pub const PLAIN: &str = "(Ljava/awt/FontMetrics;Ljava/lang/String;Ljavax/swing/Icon;IIIILjava/awt/Rectangle;Ljava/awt/Rectangle;Ljava/awt/Rectangle;I)Ljava/lang/String;";
pub const WITH_COMPONENT: &str = "(Ljavax/swing/JComponent;Ljava/awt/FontMetrics;Ljava/lang/String;Ljavax/swing/Icon;IIIILjava/awt/Rectangle;Ljava/awt/Rectangle;Ljava/awt/Rectangle;I)Ljava/lang/String;";
pub const PREFIX: &str = "(Ljava/lang/String;I)Ljava/lang/String;";
pub(super) fn declare(f: &mut Definition) {
    for desc in [PLAIN, WITH_COMPONENT] {
        f.declare_method(PUBLIC | STATIC | NATIVE, "layoutCompoundLabel", desc);
    }
    f.declare_method(PRIVATE | STATIC | NATIVE, "clippedText", PREFIX);
}
