//! Public AbstractRegionPainter hooks for application-defined Nimbus artwork.
use super::*;
pub const BASE: &str = "javax/swing/plaf/nimbus/AbstractRegionPainter";
pub const CTX: &str = "javax/swing/plaf/nimbus/AbstractRegionPainter$PaintContext";
pub const CTX_TYPE: &str = "Ljavax/swing/plaf/nimbus/AbstractRegionPainter$PaintContext;";
pub const GET_CTX: &str = "()Ljavax/swing/plaf/nimbus/AbstractRegionPainter$PaintContext;";
pub const SHORT: &str = "(Ljava/awt/Insets;Ljava/awt/Dimension;Z)V";
pub const LONG: &str = "(Ljava/awt/Insets;Ljava/awt/Dimension;ZLjavax/swing/plaf/nimbus/AbstractRegionPainter$PaintContext$CacheMode;DD)V";
pub const PAINT: &str = "(Ljava/awt/Graphics2D;Ljavax/swing/JComponent;II)V";
pub const BODY: &str = "(Ljava/awt/Graphics2D;Ljavax/swing/JComponent;II[Ljava/lang/Object;)V";
pub const CONFIGURE: &str = "(Ljava/awt/Graphics2D;)V";
pub const EXTENDED: &str = "(Ljavax/swing/JComponent;)[Ljava/lang/Object;";
pub const SETTING: &str = "(Ljava/lang/String;FFFI)Ljava/awt/Color;";
pub const COMPONENT_COLOR: &str =
    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/awt/Color;FFI)Ljava/awt/Color;";
pub const LINEAR: &str = "(FFFF[F[Ljava/awt/Color;)Ljava/awt/LinearGradientPaint;";
pub const RADIAL: &str = "(FFF[F[Ljava/awt/Color;)Ljava/awt/RadialGradientPaint;";
pub const DIM: &str = "Ljava/awt/Dimension;";
pub const INSETS: &str = "Ljava/awt/Insets;";
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == CTX {
        for sig in [SHORT, LONG] {
            f.declare_method(PUBLIC | NATIVE, "<init>", sig)
        }
        for (key, sig) in [("insets", INSETS), ("canvas", DIM), ("inverted", "Z")] {
            f.declare_field(FINAL, key, sig)
        }
        return;
    }
    f.access |= ABSTRACT;
    f.interfaces.push("javax/swing/Painter".into());
    for (key, sig) in [
        ("ctx", CTX_TYPE),
        ("width", "I"),
        ("height", "I"),
        ("scale", "F"),
    ] {
        f.declare_field(PRIVATE, key, sig)
    }
    f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
    f.declare_method(PUBLIC | NATIVE | FINAL, "paint", PAINT);
    f.declare_method(
        PUBLIC | NATIVE | BRIDGE | SYNTHETIC,
        "paint",
        "(Ljava/awt/Graphics2D;Ljava/lang/Object;II)V",
    );
    f.declare_method(PROTECTED | ABSTRACT, "doPaint", BODY);
    f.declare_method(PROTECTED | ABSTRACT, "getPaintContext", GET_CTX);
    f.declare_method(PROTECTED | NATIVE, "getExtendedCacheKeys", EXTENDED);
    f.declare_method(PROTECTED | NATIVE, "configureGraphics", CONFIGURE);
    for (key, sig) in [
        ("decodeX", "(F)F"),
        ("decodeY", "(F)F"),
        ("decodeAnchorX", "(FF)F"),
        ("decodeAnchorY", "(FF)F"),
        ("decodeColor", SETTING),
        ("decodeColor", MIX),
        ("decodeGradient", LINEAR),
        ("decodeRadialGradient", RADIAL),
        ("getComponentColor", COMPONENT_COLOR),
    ] {
        f.declare_method(PROTECTED | FINAL | NATIVE, key, sig);
    }
}
