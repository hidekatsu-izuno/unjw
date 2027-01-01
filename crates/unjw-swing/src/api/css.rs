//! CSS property identities and StyleSheet's public typography and rule API.
use super::*;
pub mod box_painter;
pub mod conversion;
pub mod list_painter;
pub mod view;
pub const CSS: &str = "javax/swing/text/html/CSS";
pub const KEY: &str = "javax/swing/text/html/CSS$Attribute";
pub const VALUE: &str = "javax/swing/text/html/CSS$Value";
pub const SHEET: &str = "javax/swing/text/html/StyleSheet";
pub const KEY_TYPE: &str = "Ljavax/swing/text/html/CSS$Attribute;";
pub const VALUE_TYPE: &str = "Ljavax/swing/text/html/CSS$Value;";
pub const KEYS_TYPE: &str = "[Ljavax/swing/text/html/CSS$Attribute;";
pub const SHEETS: &str = "[Ljavax/swing/text/html/StyleSheet;";
pub const SHEET_ARG: &str = "(Ljavax/swing/text/html/StyleSheet;)V";
pub const GET_KEY: &str = "(Ljava/lang/String;)Ljavax/swing/text/html/CSS$Attribute;";
pub const GET_VALUE: &str = "(Ljava/lang/String;)Ljavax/swing/text/html/CSS$Value;";
pub const ADD_CSS: &str = "(Ljavax/swing/text/MutableAttributeSet;Ljavax/swing/text/html/CSS$Attribute;Ljava/lang/String;)V";
pub const ADD_HTML: &str = "(Ljavax/swing/text/MutableAttributeSet;Ljavax/swing/text/html/CSS$Attribute;Ljava/lang/String;)Z";
pub const GET_DECL: &str = "(Ljava/lang/String;)Ljavax/swing/text/AttributeSet;";
pub const GET_COLOR: &str = "(Ljava/lang/String;)Ljava/awt/Color;";
pub const URL: &str = "Ljava/net/URL;";
pub const STRING: &str = "Ljava/lang/String;";
pub const ARG: &str = "(Ljava/lang/String;)V";
pub const GET_TEXT: &str = "()Ljava/lang/String;";
pub const RULE_ELEMENT: &str =
    "(Ljavax/swing/text/html/HTML$Tag;Ljavax/swing/text/Element;)Ljavax/swing/text/Style;";
pub const LOAD: &str = "(Ljava/io/Reader;Ljava/net/URL;)V";
// The order here is observable through CSS.getAllAttributeKeys(). Empty
// strings represent properties without an initial value.
pub const KEYS: &[(&str, &str, bool)] = &[
    ("background", "", false),
    ("background-attachment", "scroll", false),
    ("background-color", "transparent", false),
    ("background-image", "none", false),
    ("background-position", "0% 0%", false),
    ("background-repeat", "repeat", false),
    ("border", "", false),
    ("border-bottom", "", false),
    ("border-bottom-width", "medium", false),
    ("border-color", "", false),
    ("border-left", "", false),
    ("border-left-width", "medium", false),
    ("border-right", "", false),
    ("border-right-width", "medium", false),
    ("border-style", "none", false),
    ("border-top", "", false),
    ("border-top-width", "medium", false),
    ("border-width", "medium", false),
    ("border-top-style", "none", false),
    ("border-right-style", "none", false),
    ("border-bottom-style", "none", false),
    ("border-left-style", "none", false),
    ("border-top-color", "", false),
    ("border-right-color", "", false),
    ("border-bottom-color", "", false),
    ("border-left-color", "", false),
    ("clear", "none", false),
    ("color", "black", true),
    ("display", "block", false),
    ("float", "none", false),
    ("font", "", true),
    ("font-family", "", true),
    ("font-size", "medium", true),
    ("font-style", "normal", true),
    ("font-variant", "normal", true),
    ("font-weight", "normal", true),
    ("height", "auto", false),
    ("letter-spacing", "normal", true),
    ("line-height", "normal", true),
    ("list-style", "", true),
    ("list-style-image", "none", true),
    ("list-style-position", "outside", true),
    ("list-style-type", "disc", true),
    ("margin", "", false),
    ("margin-bottom", "0", false),
    ("margin-left", "0", false),
    ("margin-right", "0", false),
    ("margin-top", "0", false),
    ("padding", "", false),
    ("padding-bottom", "0", false),
    ("padding-left", "0", false),
    ("padding-right", "0", false),
    ("padding-top", "0", false),
    ("text-align", "", true),
    ("text-decoration", "none", true),
    ("text-indent", "0", true),
    ("text-transform", "none", true),
    ("vertical-align", "baseline", false),
    ("word-spacing", "normal", true),
    ("white-space", "normal", true),
    ("width", "auto", false),
    ("border-spacing", "0", true),
    ("caption-side", "left", true),
    ("margin-left-ltr", "-2147483648", false),
    ("margin-left-rtl", "-2147483648", false),
    ("margin-right-ltr", "-2147483648", false),
    ("margin-right-rtl", "-2147483648", false),
];
pub const VALUES: &[&str] = &[
    "inherited",
    "none",
    "hidden",
    "dotted",
    "dashed",
    "solid",
    "double",
    "groove",
    "ridge",
    "inset",
    "outset",
    "disc",
    "circle",
    "square",
    "decimal",
    "lower-roman",
    "upper-roman",
    "lower-alpha",
    "upper-alpha",
    "no-repeat",
    "repeat",
    "repeat-x",
    "repeat-y",
    "scroll",
    "fixed",
];
pub fn member(name: &str) -> String {
    let key = name.to_ascii_uppercase().replace('-', "_");
    if matches!(
        name,
        "no-repeat" | "repeat" | "repeat-x" | "repeat-y" | "scroll" | "fixed"
    ) {
        format!("BACKGROUND_{key}")
    } else {
        key
    }
}
pub fn binding(name: &str) -> bool {
    conversion::binding(name)
        || matches!(
            name,
            CSS | KEY | VALUE | SHEET | list_painter::LIST | box_painter::BOX | view::SET
        )
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    match name {
        conversion::SMALL | conversion::LARGE => conversion::declare(f, name),
        box_painter::BOX => box_painter::declare(f),
        list_painter::LIST => list_painter::declare(f),
        view::SET => view::declare(f),
        KEY | VALUE => {
            f.access |= FINAL;
            if name == VALUE {
                f.access &= !PUBLIC;
            }
            f.declare_field(PRIVATE, "name", STRING);
            f.declare_method(a, "toString", GET_TEXT);
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            if name == KEY {
                f.declare_field(PRIVATE, "inherited", "Z");
                f.declare_field(PRIVATE, "defaultValue", STRING);
                f.declare_method(a, "getDefaultValue", GET_TEXT);
                f.declare_method(a, "isInherited", "()Z");
                for &(key, _, _) in KEYS {
                    let visibility = if matches!(key, "border-spacing" | "caption-side")
                        || key.ends_with("-rtl")
                        || key.ends_with("-ltr")
                    {
                        0
                    } else {
                        PUBLIC
                    };
                    f.declare_field(visibility | STATIC | FINAL, &member(key), KEY_TYPE);
                }
            } else {
                for value in VALUES {
                    f.declare_field(STATIC | FINAL, &member(value), VALUE_TYPE);
                }
            }
        }
        CSS => {
            f.interfaces.push("java/io/Serializable".into());
            f.declare_method(a, "<init>", "()V");
            f.declare_method(
                a | STATIC,
                "getAllAttributeKeys",
                "()[Ljavax/swing/text/html/CSS$Attribute;",
            );
            f.declare_method(a | STATIC | FINAL, "getAttribute", GET_KEY);
            f.declare_method(NATIVE | STATIC | FINAL, "getValue", GET_VALUE);
        }
        SHEET => {
            f.super_class = Some(style_context::CONTEXT.into());
            conversion::declare(f, name);
            f.declare_field(PRIVATE, "base", URL);
            f.declare_field(PRIVATE, "baseSize", "I");
            f.declare_field(PRIVATE, "rules", STRING);
            f.declare_field(PRIVATE, "linked", "Ljava/util/Vector;");
            f.declare_field(PRIVATE, "selectors", "Ljava/util/Vector;");
            f.declare_field(PRIVATE, "resolving", "Z");
            for (key, desc) in [
                ("<init>", "()V"),
                ("setBase", "(Ljava/net/URL;)V"),
                ("getBase", "()Ljava/net/URL;"),
                ("addRule", ARG),
                ("getDeclaration", GET_DECL),
                ("getRule", style_context::GET_STYLE),
                ("getRule", RULE_ELEMENT),
                ("loadRules", LOAD),
                ("addStyleSheet", SHEET_ARG),
                ("removeStyleSheet", SHEET_ARG),
                ("getStyleSheets", "()[Ljavax/swing/text/html/StyleSheet;"),
                ("stringToColor", GET_COLOR),
                ("addCSSAttribute", ADD_CSS),
                ("addCSSAttributeFromHTML", ADD_HTML),
                ("setBaseFontSize", "(I)V"),
                ("setBaseFontSize", ARG),
                ("getPointSize", "(I)F"),
                ("getPointSize", "(Ljava/lang/String;)F"),
                ("getForeground", style_context::COLOR_GET),
                ("getBackground", style_context::COLOR_GET),
                ("getFont", style_context::SET_FONT),
                ("getBoxPainter", box_painter::GET_BOX),
                ("getListPainter", list_painter::GET_LIST),
                ("removeStyle", ARG),
                ("importStyleSheet", "(Ljava/net/URL;)V"),
                ("getViewAttributes", view::GET),
                (
                    "translateHTMLToCSS",
                    "(Ljavax/swing/text/AttributeSet;)Ljavax/swing/text/AttributeSet;",
                ),
            ] {
                f.declare_method(a, key, desc);
            }
            f.declare_method(a | STATIC, "getIndexOfSize", "(F)I");
        }
        _ => unreachable!(),
    }
}
