//! Additional hooks declared by HTML views over their text-view parents.
use super::*;
use table::ROW;
pub const BOX_PAINTER: &str = "Ljavax/swing/text/html/StyleSheet$BoxPainter;";
pub const LIST_PAINTER: &str = "Ljavax/swing/text/html/StyleSheet$ListPainter;";
pub const ATTRIBUTES: &str = "Ljavax/swing/text/AttributeSet;";
const METHODS: &[(&[&str], u16, &str, &str)] = &[
    (
        &[BLOCK, PARA, ROW],
        PROTECTED,
        "calculateMinorAxisRequirements",
        text_table::REQUIREMENTS,
    ),
    (
        &[BLOCK],
        PROTECTED,
        "calculateMajorAxisRequirements",
        text_table::REQUIREMENTS,
    ),
    (&[BLOCK], PROTECTED, "layoutMinorAxis", text_table::LAYOUT),
    (&[BLOCK], PUBLIC, "modelToView", ONE_VIEW),
    (&[BLOCK, IMG, ROW], PUBLIC, "changedUpdate", v::UPDATE),
    (&[BLOCK], PUBLIC, "getMinimumSpan", v::AXIS),
    (&[BLOCK], PUBLIC, "getPreferredSpan", v::AXIS),
    (&[BLOCK, FORM], PUBLIC, "getMaximumSpan", v::AXIS),
    (&[BLOCK, PARA, IMG], PUBLIC, "setParent", v::SET_PARENT),
    (&[IMG], PUBLIC, "setSize", "(FF)V"),
    (
        &[INLINE],
        PUBLIC,
        "breakView",
        "(IIFF)Ljavax/swing/text/View;",
    ),
    (&[INLINE], PUBLIC, "insertUpdate", v::UPDATE),
    (&[INLINE, PARA], PUBLIC, "removeUpdate", v::UPDATE),
    (&[BLOCK, PARA, LIST, ROW], PUBLIC, "paint", tv::PAINT),
    (
        &[LIST, ROW],
        PROTECTED,
        "paintChild",
        tv::geometry::PAINT_CHILD,
    ),
    (
        &[LIST, ROW],
        PROTECTED,
        "setPropertiesFromAttributes",
        "()V",
    ),
    (&[ROW], PUBLIC, "getAttributes", tv::ATTR),
    (&[ROW], PUBLIC, "preferenceChanged", v::CHANGED),
];
pub fn handles(n: &str, k: &str) -> bool {
    n == ALT
        || n == IMG && matches!(k, "getAltView" | "getPreferredSpan" | "paint")
        || METHODS
            .iter()
            .any(|(names, _, key, _)| *key == k && names.contains(&n))
        || matches!(n, BLOCK | PARA | IMG | INLINE) && k == "getAttributes"
        || matches!(n, BLOCK | PARA | IMG) && k == "setPropertiesFromAttributes"
        || n == INLINE && k == "changedUpdate"
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if matches!(n, IMG | ALT) {
        image(f, n);
    }
    for &(names, access, key, sig) in METHODS {
        if names.contains(&n) {
            f.declare_method(access | NATIVE, key, sig);
        }
    }
    if matches!(n, BLOCK | PARA | ROW | IMG | INLINE) {
        f.declare_field(PRIVATE, "attr", ATTRIBUTES);
    }
    if matches!(n, BLOCK | PARA | ROW) {
        f.declare_field(PRIVATE, "painter", BOX_PAINTER);
    }
    if n == LIST {
        f.declare_field(PRIVATE, "listPainter", LIST_PAINTER);
    }
    if n == ROW {
        f.declare_field(PRIVATE, "multiRowCells", "Z");
    }
}
pub const ALT: &str = "javax/swing/text/html/ImageView$ImageLabelView";
pub const ALT_INIT: &str = "(Ljavax/swing/text/Element;Ljava/lang/String;)V";
fn image(f: &mut Definition, n: &str) {
    if n == IMG {
        f.declare_field(PRIVATE, "altView", v::VIEW_TYPE);
        f.declare_method(PRIVATE | NATIVE, "getAltView", v::PARENT);
        return;
    }
    f.access &= !PUBLIC;
    f.super_class = Some(INLINE.into());
    f.declare_field(PRIVATE, "text", "[C");
    f.declare_method(NATIVE, "<init>", ALT_INIT);
    for (k, d) in [
        ("reset", "(Ljava/lang/String;)V"),
        ("getText", "(II)Ljavax/swing/text/Segment;"),
        ("getStartOffset", "()I"),
        ("getEndOffset", "()I"),
        ("paint", tv::PAINT),
        ("breakView", "(IIFF)Ljavax/swing/text/View;"),
        ("getForeground", tv::COLOR),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
