use super::*;
pub const LINE: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Ljava/awt/Graphics;IIII)V";
pub const LINE_STYLE: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Ljava/awt/Graphics;IIIILjava/lang/Object;)V";
pub const LAYOUT: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/FontMetrics;Ljava/lang/String;Ljavax/swing/Icon;IIIILjava/awt/Rectangle;Ljava/awt/Rectangle;Ljava/awt/Rectangle;I)Ljava/lang/String;";
pub const SIZE: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Font;Ljava/lang/String;Ljavax/swing/Icon;IIIIII)Ljava/awt/Dimension;";
pub const WIDTH: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Font;Ljava/awt/FontMetrics;Ljava/lang/String;)I";
pub const TEXT: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;Ljava/lang/String;III)V";
pub const BOUNDS: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;Ljava/lang/String;Ljava/awt/Rectangle;I)V";
pub const LABEL: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;Ljava/lang/String;Ljavax/swing/Icon;IIIIIII)V";
pub const ICON_SIZE: &str = "(Ljavax/swing/Icon;Ljavax/swing/plaf/synth/SynthContext;)I";
pub const PAINT_ICON: &str =
    "(Ljavax/swing/Icon;Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;IIII)V";
pub const WRAPPER: &str = "javax/swing/plaf/synth/SynthGraphicsUtils$SynthIconWrapper";
pub const INIT: &str = "(Ljavax/swing/plaf/synth/SynthIcon;Ljavax/swing/plaf/synth/SynthContext;)V";
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == WRAPPER {
        f.access &= !PUBLIC;
        f.interfaces.push("javax/swing/Icon".into());
        f.declare_method(NATIVE, "<init>", INIT);
        f.declare_field(PRIVATE, "icon", "Ljavax/swing/plaf/synth/SynthIcon;");
        f.declare_field(PRIVATE, "context", "Ljavax/swing/plaf/synth/SynthContext;");
        f.declare_method(
            a,
            "paintIcon",
            "(Ljava/awt/Component;Ljava/awt/Graphics;II)V",
        );
        for k in ["getIconWidth", "getIconHeight"] {
            f.declare_method(a, k, "()I");
        }
        return;
    }
    for (k, d) in [
        ("<init>", "()V"),
        ("drawLine", LINE),
        ("drawLine", LINE_STYLE),
        ("layoutText", LAYOUT),
        ("computeStringWidth", WIDTH),
        (
            "getMaximumCharHeight",
            "(Ljavax/swing/plaf/synth/SynthContext;)I",
        ),
        ("getMinimumSize", SIZE),
        ("getPreferredSize", SIZE),
        ("getMaximumSize", SIZE),
        ("paintText", TEXT),
        ("paintText", BOUNDS),
        ("paintText", LABEL),
    ] {
        f.declare_method(a, k, d);
    }
    for (k, d) in [
        ("getIconWidth", ICON_SIZE),
        ("getIconHeight", ICON_SIZE),
        ("paintIcon", PAINT_ICON),
    ] {
        f.declare_method(a | STATIC, k, d);
    }
}
