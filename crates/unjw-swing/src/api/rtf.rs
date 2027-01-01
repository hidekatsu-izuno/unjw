//! Public entry point for the Rust RTF reader and generator.
use super::*;
use super::{
    attributes::{PAINT, STR},
    editor_kit::{MIME, READ, STYLED, WRITE},
};
use crate::text::style::StyleConstants::{self, *};
pub const KIT: &str = "javax/swing/text/rtf/RTFEditorKit";
pub const DOC: &str = "javax/swing/text/StyledDocument";
pub const MAKE: &str = "()Ljavax/swing/text/MutableAttributeSet;";
pub const PUT: &str = "(Ljavax/swing/text/MutableAttributeSet;II[C)V";
pub const QUERY: &str = "(Ljavax/swing/text/AttributeSet;I)I";
pub const FAMILY: &str = "(Ljavax/swing/text/AttributeSet;)[C";
pub const PROPS: &[(&str, &str, StyleConstants)] = &[
    ("FontFamily", STR, FontFamily),
    ("FontSize", "I", FontSize),
    ("Bold", "Z", Bold),
    ("Italic", "Z", Italic),
    ("Underline", "Z", Underline),
    ("StrikeThrough", "Z", StrikeThrough),
    ("Foreground", PAINT, Foreground),
    ("Background", PAINT, Background),
    ("Alignment", "I", Alignment),
    ("LeftIndent", "F", LeftIndent),
    ("RightIndent", "F", RightIndent),
    ("FirstLineIndent", "F", FirstLineIndent),
    ("SpaceAbove", "F", SpaceAbove),
    ("SpaceBelow", "F", SpaceBelow),
];
pub const PARAGRAPH: usize = 8;
pub fn binding(n: &str) -> bool {
    n == KIT
}
pub(super) fn declare(f: &mut Definition, _: &str) {
    f.super_class = Some(STYLED.into());
    for (k, d) in [
        ("<init>", "()V"),
        ("getContentType", MIME),
        ("read", READ),
        ("write", WRITE),
        (
            "read",
            "(Ljava/io/InputStream;Ljavax/swing/text/Document;I)V",
        ),
        (
            "write",
            "(Ljava/io/OutputStream;Ljavax/swing/text/Document;II)V",
        ),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for (k, d) in [
        ("attributes", MAKE),
        ("attribute", PUT),
        ("query", QUERY),
        ("family", FAMILY),
    ] {
        f.declare_method(NATIVE | FINAL, k, d);
    }
}
