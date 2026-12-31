use super::*;
pub(crate) const STYLE: &str = "javax/swing/LayoutStyle";
pub(crate) const STYLE_TYPE: &str = "Ljavax/swing/LayoutStyle;";
pub(crate) const DEFAULT: &str = "javax/swing/internal/DefaultLayoutStyle";
pub(crate) const METAL_STYLE: &str = "javax/swing/plaf/metal/MetalLookAndFeel$MetalLayoutStyle";
pub(crate) const GET: &str = "()Ljavax/swing/LayoutStyle;";
pub(crate) const GAP: &str = "(Ljavax/swing/JComponent;Ljavax/swing/JComponent;Ljavax/swing/LayoutStyle$ComponentPlacement;ILjava/awt/Container;)I";
pub(crate) const CONTAINER: &str = "(Ljavax/swing/JComponent;ILjava/awt/Container;)I";
pub(crate) fn binding(name: &str) -> bool {
    matches!(name, STYLE | DEFAULT | METAL_STYLE)
}
pub(super) fn declare(f: &mut ClassFile, name: &str) {
    if name == STYLE {
        f.access |= ABSTRACT;
        f.declare_field(PRIVATE | STATIC, "override", STYLE_TYPE);
        f.declare_method(
            PUBLIC | STATIC | NATIVE,
            "setInstance",
            "(Ljavax/swing/LayoutStyle;)V",
        );
        f.declare_method(PUBLIC | STATIC | NATIVE, "getInstance", GET);
    } else {
        f.super_class = Some(if name == METAL_STYLE { DEFAULT } else { STYLE }.into());
    }
    f.declare_method(PUBLIC | NATIVE, "<init>", "()V");
    let a = if name == STYLE {
        PUBLIC | ABSTRACT
    } else {
        PUBLIC | NATIVE
    };
    f.declare_method(a, "getPreferredGap", GAP);
    f.declare_method(a, "getContainerGap", CONTAINER);
}
