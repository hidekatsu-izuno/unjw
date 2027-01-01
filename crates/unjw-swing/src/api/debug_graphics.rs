//! Diagnostic graphics decorators and per-component switches.
use super::*;
pub const DEBUG: &str = "javax/swing/DebugGraphics";
pub const GRAPHICS: &str = "java/awt/Graphics";
pub const G: &str = "Ljava/awt/Graphics;";
pub const CTOR: &str = "(Ljava/awt/Graphics;)V";
pub const INIT: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V";
pub const COLOR: &str = "Ljava/awt/Color;";
pub const OUTPUT: &str = "Ljava/io/PrintStream;";
pub const OPTIONS: &[(&str, &str, &str)] = &[
    ("flashColor", "setFlashColor", COLOR),
    ("flashTime", "setFlashTime", "I"),
    ("flashCount", "setFlashCount", "I"),
    ("logStream", "setLogStream", OUTPUT),
];
const COMPONENT: &[(&str, &str)] = &[
    ("getGraphics", "()Ljava/awt/Graphics;"),
    ("getDebugGraphicsOptions", "()I"),
    ("setDebugGraphicsOptions", "(I)V"),
    ("isPaintingTile", "()Z"),
];
pub fn handles(n: &str, k: &str) -> bool {
    n == DEBUG
        || n == component::COMPONENT
            && (k == "shouldDebugGraphics" || COMPONENT.iter().any(|p| p.0 == k))
}
pub(super) fn component(f: &mut Definition) {
    f.declare_field(PRIVATE | TRANSIENT, "debugOptions", "I");
    f.declare_method(NATIVE, "shouldDebugGraphics", "()I");
    for &(k, d) in COMPONENT {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
pub(super) fn declare(f: &mut Definition) {
    f.super_class = Some(GRAPHICS.into());
    f.declare_field(PRIVATE, "graphics", G);
    f.declare_field(PRIVATE, "debugOptions", "I");
    f.declare_field(PRIVATE, "graphicsID", "I");
    f.declare_field(STATIC | PRIVATE, "nextID", "I");
    for (k, v) in [
        ("LOG_OPTION", 1),
        ("FLASH_OPTION", 2),
        ("BUFFERED_OPTION", 4),
        ("NONE_OPTION", -1),
    ] {
        let val = f.literal(Literal::Integer(v));
        f.declare_field(PUBLIC | STATIC | FINAL, k, "I");
        f.fields.last_mut().unwrap().constant = Some(val);
    }
    let a = PUBLIC | NATIVE;
    f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
    for &(key, setter, sig) in OPTIONS {
        f.declare_field(PRIVATE | STATIC, key, sig);
        f.declare_method(a | STATIC, key, &format!("(){sig}"));
        f.declare_method(a | STATIC, setter, &format!("({sig})V"));
    }
    for (k, d) in [
        ("<init>", "()V"),
        ("<init>", CTOR),
        ("<init>", INIT),
        ("create", "()Ljava/awt/Graphics;"),
        ("create", "(IIII)Ljava/awt/Graphics;"),
        ("setDebugOptions", "(I)V"),
        ("getDebugOptions", "()I"),
        ("isDrawingBuffer", "()Z"),
        ("setFont", "(Ljava/awt/Font;)V"),
        ("getFont", "()Ljava/awt/Font;"),
        ("setColor", "(Ljava/awt/Color;)V"),
        ("getColor", "()Ljava/awt/Color;"),
        ("getFontMetrics", "()Ljava/awt/FontMetrics;"),
        ("getFontMetrics", "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"),
        ("translate", "(II)V"),
        ("setPaintMode", "()V"),
        ("setXORMode", "(Ljava/awt/Color;)V"),
        ("getClipBounds", "()Ljava/awt/Rectangle;"),
        ("clipRect", "(IIII)V"),
        ("setClip", "(IIII)V"),
        ("getClip", "()Ljava/awt/Shape;"),
        ("setClip", "(Ljava/awt/Shape;)V"),
        ("drawRect", "(IIII)V"),
        ("fillRect", "(IIII)V"),
        ("clearRect", "(IIII)V"),
        ("drawRoundRect", "(IIIIII)V"),
        ("fillRoundRect", "(IIIIII)V"),
        ("drawLine", "(IIII)V"),
        ("draw3DRect", "(IIIIZ)V"),
        ("fill3DRect", "(IIIIZ)V"),
        ("drawOval", "(IIII)V"),
        ("fillOval", "(IIII)V"),
        ("drawArc", "(IIIIII)V"),
        ("fillArc", "(IIIIII)V"),
        ("drawPolyline", "([I[II)V"),
        ("drawPolygon", "([I[II)V"),
        ("fillPolygon", "([I[II)V"),
        ("drawString", "(Ljava/lang/String;II)V"),
        ("drawString", "(Ljava/text/AttributedCharacterIterator;II)V"),
        ("drawBytes", "([BIIII)V"),
        ("drawChars", "([CIIII)V"),
        ("copyArea", "(IIIIII)V"),
        ("dispose", "()V"),
    ] {
        f.declare_method(a, k, d);
    }
    for coords in ["II", "IIII", "IIIIIIII"] {
        for color in ["", COLOR] {
            f.declare_method(
                a,
                "drawImage",
                &format!("(Ljava/awt/Image;{coords}{color}Ljava/awt/image/ImageObserver;)Z"),
            );
        }
    }
}
