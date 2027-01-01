//! Cascaded attributes of an HTML view.
use super::*;
pub const SET: &str = "javax/swing/text/html/StyleSheet$ViewAttributeSet";
pub const GET: &str = "(Ljavax/swing/text/View;)Ljavax/swing/text/AttributeSet;";
pub const INIT: &str = "(Ljavax/swing/text/html/StyleSheet;Ljavax/swing/text/View;)V";
pub const SHEET_TYPE: &str = "Ljavax/swing/text/html/StyleSheet;";
pub const TRANSLATE: &str = "(Ljavax/swing/text/AttributeSet;)Ljavax/swing/text/AttributeSet;";
pub const MAPPING: &[(&str, &str)] = &[
    ("FontFamily", "font-family"),
    ("FontSize", "font-size"),
    ("Bold", "font-weight"),
    ("Italic", "font-style"),
    ("Underline", "text-decoration"),
    ("StrikeThrough", "text-decoration"),
    ("Superscript", "vertical-align"),
    ("Subscript", "vertical-align"),
    ("Foreground", "color"),
    ("Background", "background-color"),
    ("FirstLineIndent", "text-indent"),
    ("LeftIndent", "margin-left"),
    ("RightIndent", "margin-right"),
    ("SpaceAbove", "margin-top"),
    ("SpaceBelow", "margin-bottom"),
    ("Alignment", "text-align"),
];
pub(super) fn declare(f: &mut Definition) {
    f.access &= !PUBLIC;
    f.super_class = Some(attributes::SIMPLE.into());
    f.declare_field(PRIVATE, "sheet", SHEET_TYPE);
    f.declare_field(PRIVATE, "host", highlighter::view::VIEW_TYPE);
    f.declare_method(NATIVE, "<init>", INIT);
    for (name, desc) in [
        ("getResolveParent", attributes::PARENT),
        ("getAttribute", attributes::GET),
        ("isDefined", attributes::BOOL),
    ] {
        f.declare_method(PUBLIC | NATIVE, name, desc);
    }
}
