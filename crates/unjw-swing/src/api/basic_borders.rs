//! BasicBorders constructors and BasicGraphicsUtils drawing methods.
use super::*;
pub mod strokes;
pub const FACTORY: &str = "javax/swing/plaf/basic/BasicBorders";
pub const GRAPHICS: &str = "javax/swing/plaf/basic/BasicGraphicsUtils";
pub const BUTTON: &str = "javax/swing/plaf/basic/BasicBorders$ButtonBorder";
pub const RADIO: &str = "javax/swing/plaf/basic/BasicBorders$RadioButtonBorder";
pub const TOGGLE: &str = "javax/swing/plaf/basic/BasicBorders$ToggleButtonBorder";
pub const ROLLOVER: &str = "javax/swing/plaf/basic/BasicBorders$RolloverButtonBorder";
pub const BAR: &str = "javax/swing/plaf/basic/BasicBorders$MenuBarBorder";
pub const FIELD: &str = "javax/swing/plaf/basic/BasicBorders$FieldBorder";
pub const DIVIDER: &str = "javax/swing/plaf/basic/BasicBorders$SplitPaneDividerBorder";
pub const INIT: &str = "(Ljava/awt/Color;Ljava/awt/Color;Ljava/awt/Color;Ljava/awt/Color;)V";
pub const COLORS: [&str; 4] = ["shadow", "darkShadow", "highlight", "lightHighlight"];
pub const TWO: [&str; 2] = ["shadow", "highlight"];
pub const ETCH: &str =
    "(Ljava/awt/Graphics;IIIILjava/awt/Color;Ljava/awt/Color;Ljava/awt/Color;Ljava/awt/Color;)V";
pub const BEZEL: &str =
    "(Ljava/awt/Graphics;IIIIZZLjava/awt/Color;Ljava/awt/Color;Ljava/awt/Color;Ljava/awt/Color;)V";
pub const STRING: &str = "(Ljava/awt/Graphics;Ljava/lang/String;III)V";
pub const INSETS: &str = "()Ljava/awt/Insets;";
pub const CLIP: &str =
    "(Ljavax/swing/JComponent;Ljava/awt/FontMetrics;Ljava/lang/String;I)Ljava/lang/String;";
pub const WIDTH: &str = "(Ljavax/swing/JComponent;Ljava/awt/FontMetrics;Ljava/lang/String;)F";
pub const GRAPHICS_API: &[(&str, &str)] = &[
    ("getGrooveInsets", INSETS),
    ("getEtchedInsets", INSETS),
    ("drawEtchedRect", ETCH),
    ("drawLoweredBezel", ETCH),
    ("drawBezel", BEZEL),
    (
        "drawGroove",
        "(Ljava/awt/Graphics;IIIILjava/awt/Color;Ljava/awt/Color;)V",
    ),
    ("drawDashedRect", "(Ljava/awt/Graphics;IIII)V"),
    (
        "getPreferredButtonSize",
        "(Ljavax/swing/AbstractButton;I)Ljava/awt/Dimension;",
    ),
    ("drawString", STRING),
    ("drawStringUnderlineCharAt", STRING),
    (
        "drawString",
        "(Ljavax/swing/JComponent;Ljava/awt/Graphics2D;Ljava/lang/String;FF)V",
    ),
    (
        "drawStringUnderlineCharAt",
        "(Ljavax/swing/JComponent;Ljava/awt/Graphics2D;Ljava/lang/String;IFF)V",
    ),
    ("getClippedString", CLIP),
    ("getStringWidth", WIDTH),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        FACTORY | GRAPHICS | BUTTON | TOGGLE | RADIO | ROLLOVER | BAR | FIELD | DIVIDER
    )
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == FACTORY {
        f.declare_method(a, "<init>", "()V");
        for suffix in [
            "Button",
            "RadioButton",
            "ToggleButton",
            "MenuBar",
            "SplitPane",
            "SplitPaneDivider",
            "TextField",
            "ProgressBar",
            "InternalFrame",
        ] {
            f.declare_method(
                a | STATIC,
                &format!("get{suffix}Border"),
                metal_borders::GET,
            );
        }
        return;
    }
    if n == GRAPHICS {
        f.declare_method(a, "<init>", "()V");
        for k in ["GROOVE_INSETS", "ETCHED_INSETS"] {
            f.declare_field(PRIVATE | STATIC, k, "Ljava/awt/Insets;");
        }
        for &(k, d) in GRAPHICS_API {
            f.declare_method(a | STATIC, k, d);
        }
        return;
    }
    let two = matches!(n, BAR | DIVIDER);
    f.declare_method(a, "<init>", if two { split::FRAME_INIT } else { INIT });
    f.declare_method(a, "paintBorder", resources::PAINT_EDGE);
    if !matches!(n, TOGGLE | RADIO | ROLLOVER) {
        f.interfaces.push(resources::RESOURCE.into());
        let names: &[&str] = if two { &TWO } else { &COLORS };
        for &key in names {
            f.declare_field(
                if two { PRIVATE } else { PROTECTED },
                key,
                split::COLOR_TYPE,
            );
        }
    }
    if n == DIVIDER {
        f.interfaces.push(resources::BORDER.into());
        f.declare_method(a, "getBorderInsets", resources::GET_INSETS);
        f.declare_method(a, "isBorderOpaque", "()Z");
        return;
    }
    f.super_class = Some(
        if matches!(n, TOGGLE | RADIO | ROLLOVER) {
            BUTTON
        } else {
            resources::ABSTRACT_BORDER
        }
        .into(),
    );
    if n != ROLLOVER {
        f.declare_method(a, "getBorderInsets", resources::FILL_INSETS);
    }
}
