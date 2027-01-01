//! Built-in painter wrappers. The numeric artwork ID selects the Rust painter.
use super::*;
pub const BUILTIN: &str = "javax/swing/plaf/nimbus/NimbusDefaults$RegionPainter";
pub const ICON: &str = "javax/swing/plaf/nimbus/NimbusIcon";
pub const CONTEXT_SIZE: &str = "(Ljavax/swing/plaf/synth/SynthContext;)I";
pub const PLAIN_ICON: &str = "(Ljava/awt/Component;Ljava/awt/Graphics;II)V";
pub const RENDER: &str = "(ILjava/awt/Graphics;Ljava/awt/Component;IIIII)V";
pub(super) fn declare(f: &mut Definition, n: &str) {
    f.access = FINAL;
    f.declare_field(PRIVATE | FINAL, "artwork", "I");
    if n == BUILTIN {
        f.super_class = Some(region::BASE.into());
        f.declare_method(NATIVE, "<init>", "(I)V");
        f.declare_method(STATIC | NATIVE, "render", RENDER);
        f.declare_method(PROTECTED | NATIVE, "doPaint", region::BODY);
        f.declare_method(PROTECTED | NATIVE, "getPaintContext", region::GET_CTX);
    } else {
        f.interfaces.extend([
            "javax/swing/plaf/synth/SynthIcon".into(),
            resources::RESOURCE.into(),
        ]);
        f.declare_field(PRIVATE | FINAL, "width", "I");
        f.declare_field(PRIVATE | FINAL, "height", "I");
        f.declare_method(NATIVE, "<init>", "(III)V");
        for k in ["getIconWidth", "getIconHeight"] {
            f.declare_method(PUBLIC | NATIVE, k, CONTEXT_SIZE);
            f.declare_method(PUBLIC | NATIVE, k, "()I");
        }
        for sig in [PLAIN_ICON, s::PAINT_BOUNDARY] {
            f.declare_method(PUBLIC | NATIVE, "paintIcon", sig);
        }
    }
}
