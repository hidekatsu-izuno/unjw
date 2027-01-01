//! The mutable Synth style, its state records and regex associations.
use super::*;
pub const INFO: &str = "javax/swing/internal/plaf/synth/DefaultSynthStyle$StateInfo";
pub const ASSOC: &str = "javax/swing/internal/plaf/synth/StyleAssociation";
pub const STATES: &str = "[Ljavax/swing/internal/plaf/synth/DefaultSynthStyle$StateInfo;";
pub const STATE: &str = "Ljavax/swing/internal/plaf/synth/DefaultSynthStyle$StateInfo;";
pub const STYLE_DESC: &str = "Ljavax/swing/internal/plaf/synth/DefaultSynthStyle;";
pub const DATA: &str = "Ljava/util/Map;";
pub const FONT: &str = "Ljava/awt/Font;";
pub const COLORS_REF: &str = "[Ljava/awt/Color;";
pub const INSETS: &str = "Ljava/awt/Insets;";
pub const GRAPHICS_REF: &str = "Ljavax/swing/plaf/synth/SynthGraphicsUtils;";
pub const PAINTER_REF: &str = "Ljavax/swing/plaf/synth/SynthPainter;";
pub const PATTERN: &str = "Ljava/util/regex/Pattern;";
pub const ASSOC_CTOR: &str = "(Ljava/lang/String;Ljavax/swing/plaf/synth/SynthStyle;I)V";
pub const CTOR_STYLE: &str = "(Ljava/awt/Insets;Z[Ljavax/swing/internal/plaf/synth/DefaultSynthStyle$StateInfo;Ljava/util/Map;)V";
pub const CTOR_INFO: &str = "(ILjava/awt/Font;[Ljava/awt/Color;)V";
pub const MATCH: &str = "(I)Ljavax/swing/internal/plaf/synth/DefaultSynthStyle$StateInfo;";
pub const FONT_FOR: &str =
    "(Ljavax/swing/JComponent;Ljavax/swing/plaf/synth/Region;I)Ljava/awt/Font;";
pub const COLOR_FOR: &str = "(Ljavax/swing/JComponent;Ljavax/swing/plaf/synth/Region;ILjavax/swing/plaf/synth/ColorType;)Ljava/awt/Color;";
pub const GET_DATA: &str = "()Ljava/util/Map;";
pub const READ_COLOR: &str = "(Ljavax/swing/plaf/synth/ColorType;)Ljava/awt/Color;";
pub const GET_GRAPHICS: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;)Ljavax/swing/plaf/synth/SynthGraphicsUtils;";
pub const FIELDS: [(&str, &str, &str); 7] = [
    ("font", "Font", FONT),
    ("data", "Data", DATA),
    ("states", "StateInfo", STATES),
    ("opaque", "Opaque", "Z"),
    ("insets", "Insets", INSETS),
    ("synthGraphics", "GraphicsUtils", GRAPHICS_REF),
    ("painter", "Painter", PAINTER_REF),
];
pub const INFO_FIELDS: [(&str, &str, &str); 4] = [
    FIELDS[0],
    FIELDS[1],
    ("state", "ComponentState", "I"),
    ("colors", "Colors", COLORS_REF),
];
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == ASSOC {
        for (k, d) in [("style", STYLE_REF), ("pattern", PATTERN), ("id", "I")] {
            f.declare_field(PRIVATE, k, d);
        }
        f.declare_method(PRIVATE | NATIVE, "<init>", ASSOC_CTOR);
        for arg in ["", "I"] {
            f.declare_method(a|STATIC,"createStyleAssociation",&format!("(Ljava/lang/String;Ljavax/swing/plaf/synth/SynthStyle;{arg})Ljavax/swing/internal/plaf/synth/StyleAssociation;"));
        }
        f.declare_method(a, "getID", "()I");
        f.declare_method(a, "getText", "()Ljava/lang/String;");
        f.declare_method(a, "getStyle", GET_STYLE);
        f.declare_method(a | SYNCHRONIZED, "matches", "(Ljava/lang/CharSequence;)Z");
        return;
    }
    let info = n == INFO;
    let ty = if info { STATE } else { STYLE_DESC };
    let fields = if info { &INFO_FIELDS[..] } else { &FIELDS[..] };
    for &(k, method, d) in fields {
        f.declare_field(PRIVATE, k, d);
        f.declare_method(a, &format!("set{method}"), &format!("({d})V"));
        if info || matches!(k, "data" | "states") {
            f.declare_method(a, &format!("get{method}"), &format!("(){d}"));
        }
    }
    f.declare_method(a, "<init>", &format!("({ty})V"));
    f.declare_method(a, "clone", "()Ljava/lang/Object;");
    f.declare_method(a, "toString", "()Ljava/lang/String;");
    f.declare_method(a, "addTo", &format!("({ty}){ty}"));
    if info {
        f.declare_method(a, "<init>", "()V");
        f.declare_method(a, "<init>", CTOR_INFO);
        f.declare_method(a, "getColor", READ_COLOR);
    } else {
        f.interfaces.push("java/lang/Cloneable".into());
        f.declare_method(a, "<init>", CTOR_STYLE);
        for (k, d) in [
            ("getColor", GET_COLOR),
            ("getColor", COLOR_FOR),
            ("getFont", GET_FONT),
            ("getFont", FONT_FOR),
            ("getStateInfo", MATCH),
            ("getDefaultValue", READ),
            ("getGraphicsUtils", GET_GRAPHICS),
        ] {
            f.declare_method(a, k, d);
        }
        f.declare_method(PROTECTED | NATIVE, "getFontForState", FONT_FOR);
        f.declare_method(PROTECTED | NATIVE, "getColorForState", COLOR_FOR);
    }
}
