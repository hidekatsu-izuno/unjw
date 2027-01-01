//! XML image resources and the application-facing SynthPainter dispatcher.
use super::*;
pub const LAZY: &str = "javax/swing/plaf/synth/SynthParser$LazyImageIcon";
pub const DELEGATE: &str = "javax/swing/plaf/synth/ParsedSynthStyle$DelegatingPainter";
pub const IMAGE: &str = "javax/swing/plaf/synth/ImagePainter";
pub const CLASS: &str = "Ljava/lang/Class;";
pub const URL: &str = "Ljava/net/URL;";
pub const NEW_ICON: &str = "(Ljava/net/URL;)V";
pub const NEW_PAINTER: &str = "(Ljavax/swing/ImageIcon;IIII)V";
pub const SET_DEST: &str = "(IIIII)V";
pub const PAINT: &str = "(Ljava/awt/Graphics;IIII)V";
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    match n {
        LAZY => {
            f.super_class = Some(icon::IMAGE_ICON.into());
            f.interfaces.push(resources::RESOURCE.into());
            f.declare_field(PRIVATE, "location", URL);
            f.declare_method(a, "<init>", NEW_ICON);
            f.declare_method(
                a,
                "paintIcon",
                "(Ljava/awt/Component;Ljava/awt/Graphics;II)V",
            );
            f.declare_method(a, "getIconWidth", "()I");
            f.declare_method(a, "getIconHeight", "()I");
            f.declare_method(a, "getImage", "()Ljava/awt/Image;");
        }
        IMAGE => {
            f.super_class = Some(PAINTER.into());
            f.declare_field(PRIVATE, "icon", icon::ICON_TYPE);
            f.declare_field(PRIVATE, "params", "[I");
            f.declare_method(a, "<init>", NEW_PAINTER);
            f.declare_method(a, "configure", SET_DEST);
            f.declare_method(a, "paintImage", PAINT);
        }
        DELEGATE => {
            super::declare(f, PAINTER);
            f.access = PUBLIC | FINAL;
            f.super_class = Some(PAINTER.into());
            f.methods.retain(|m| m.name != "<init>");
            f.declare_method(a, "<init>", "()V");
        }
        _ => unreachable!(),
    }
}
