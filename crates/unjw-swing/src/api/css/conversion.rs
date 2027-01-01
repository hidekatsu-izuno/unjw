//! StyleSheet uses conversion sets so callers can query either CSS keys
//! or their StyleConstants counterparts.
use super::*;
pub const SMALL: &str = "javax/swing/text/html/StyleSheet$SmallConversionSet";
pub const LARGE: &str = "javax/swing/text/html/StyleSheet$LargeConversionSet";
pub const INIT: &str = "(Ljavax/swing/text/html/StyleSheet;Ljavax/swing/text/AttributeSet;)V";
pub fn binding(n: &str) -> bool {
    matches!(n, SMALL | LARGE)
}
pub fn operation(k: &str) -> bool {
    matches!(
        k,
        "addAttributes"
            | "addAttribute"
            | "removeAttributes"
            | "removeAttribute"
            | "createSmallAttributeSet"
            | "createLargeAttributeSet"
    )
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == SHEET {
        for (k, d) in style_context::OPS {
            f.declare_method(PUBLIC | NATIVE, k, &style_context::edit(d));
        }
        f.declare_method(
            PROTECTED | NATIVE,
            "createSmallAttributeSet",
            style_context::SMALL_CREATE,
        );
        f.declare_method(
            PROTECTED | NATIVE,
            "createLargeAttributeSet",
            style_context::LARGE_CREATE,
        );
        return;
    }
    f.access &= !PUBLIC;
    f.super_class = Some(
        if n == SMALL {
            style_context::SMALL
        } else {
            attributes::SIMPLE
        }
        .into(),
    );
    f.declare_field(PRIVATE, "sheet", view::SHEET_TYPE);
    f.declare_method(PUBLIC | NATIVE, "<init>", INIT);
    for (k, d) in [
        ("getAttribute", attributes::GET),
        ("isDefined", attributes::BOOL),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
