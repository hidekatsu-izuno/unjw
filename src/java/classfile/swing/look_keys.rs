use super::*;

pub(crate) const BINDING: &str = "javax/swing/text/JTextComponent$KeyBinding";
pub(crate) const ARRAY: &str = "[Ljavax/swing/text/JTextComponent$KeyBinding;";
pub(crate) const CTOR: &str = "(Ljavax/swing/KeyStroke;Ljava/lang/String;)V";
pub(crate) const LOAD: &str = "(Ljavax/swing/InputMap;[Ljava/lang/Object;)V";
pub(super) fn declare(f: &mut ClassFile) {
    f.declare_field(PUBLIC, "key", "Ljavax/swing/KeyStroke;");
    f.declare_field(PUBLIC, "actionName", "Ljava/lang/String;");
    f.declare_method(PUBLIC | NATIVE, "<init>", CTOR);
}
pub(super) fn methods(f: &mut ClassFile) {
    f.declare_method(
        PUBLIC | NATIVE,
        "provideErrorFeedback",
        "(Ljava/awt/Component;)V",
    );
    for (k, d) in [
        (
            "makeKeyBindings",
            "([Ljava/lang/Object;)[Ljavax/swing/text/JTextComponent$KeyBinding;",
        ),
        ("loadKeyBindings", LOAD),
        (
            "makeInputMap",
            "([Ljava/lang/Object;)Ljavax/swing/InputMap;",
        ),
        (
            "makeComponentInputMap",
            "(Ljavax/swing/JComponent;[Ljava/lang/Object;)Ljavax/swing/ComponentInputMap;",
        ),
        (
            "getDesktopPropertyValue",
            "(Ljava/lang/String;Ljava/lang/Object;)Ljava/lang/Object;",
        ),
    ] {
        f.declare_method(PUBLIC | NATIVE | STATIC, k, d);
    }
    f.declare_method(PUBLIC | NATIVE, "toString", "()Ljava/lang/String;");
}
