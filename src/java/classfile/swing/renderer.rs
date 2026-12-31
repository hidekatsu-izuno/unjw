use super::*;
pub(crate) const PANE: &str = "javax/swing/CellRendererPane";
pub(crate) const AWT: &str = "java/awt/Component";
pub(crate) const CONTAINER: &str = "java/awt/Container";
pub(crate) const GRAPHICS: &str = "java/awt/Graphics";
pub(crate) const RECT: &str =
    "(Ljava/awt/Graphics;Ljava/awt/Component;Ljava/awt/Container;Ljava/awt/Rectangle;)V";
pub(crate) const COORDS: &str =
    "(Ljava/awt/Graphics;Ljava/awt/Component;Ljava/awt/Container;IIII)V";
pub(crate) const VALIDATE: &str =
    "(Ljava/awt/Graphics;Ljava/awt/Component;Ljava/awt/Container;IIIIZ)V";
pub(crate) const CLEAR: &str = "(Ljava/awt/Graphics;Ljava/awt/Container;IIII)V";
pub(super) fn declare(f: &mut ClassFile) {
    f.declare_method(
        PRIVATE | NATIVE,
        "attachRenderer",
        "(Ljava/awt/Component;)V",
    );
    f.declare_method(PRIVATE | NATIVE, "clearBackground", CLEAR);
    f.super_class = Some(CONTAINER.into());
    f.interfaces.push("javax/accessibility/Accessible".into());
    for (key, desc) in [
        ("<init>", "()V"),
        ("invalidate", "()V"),
        ("paint", "(Ljava/awt/Graphics;)V"),
        ("update", "(Ljava/awt/Graphics;)V"),
        ("paintComponent", RECT),
        ("paintComponent", COORDS),
        ("paintComponent", VALIDATE),
    ] {
        f.declare_method(PUBLIC | NATIVE, key, desc);
    }
    f.declare_method(
        PROTECTED | NATIVE,
        "addImpl",
        "(Ljava/awt/Component;Ljava/lang/Object;I)V",
    );
}
