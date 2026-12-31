use super::*;
pub const PANE: &str = "javax/swing/CellRendererPane";
pub const AWT: &str = "java/awt/Component";
pub const CONTAINER: &str = "java/awt/Container";
pub const GRAPHICS: &str = "java/awt/Graphics";
pub const RECT: &str =
    "(Ljava/awt/Graphics;Ljava/awt/Component;Ljava/awt/Container;Ljava/awt/Rectangle;)V";
pub const COORDS: &str = "(Ljava/awt/Graphics;Ljava/awt/Component;Ljava/awt/Container;IIII)V";
pub const VALIDATE: &str = "(Ljava/awt/Graphics;Ljava/awt/Component;Ljava/awt/Container;IIIIZ)V";
pub const CLEAR: &str = "(Ljava/awt/Graphics;Ljava/awt/Container;IIII)V";
pub(super) fn declare(f: &mut Definition) {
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
