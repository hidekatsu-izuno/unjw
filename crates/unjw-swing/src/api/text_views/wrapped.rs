//! Plain text with one child per document element and visual soft breaks.
use super::*;
pub const WRAPPED: &str = "javax/swing/text/WrappedPlainView";
pub const LINE: &str = "javax/swing/text/WrappedPlainView$WrappedLine";
pub const WITH_WORDS: &str = "(Ljavax/swing/text/Element;Z)V";
pub const LOAD: &str = "(Ljavax/swing/text/ViewFactory;)V";
pub const DRAW_LINE: &str = "(IILjava/awt/Graphics;II)V";
pub const DRAW_FP_LINE: &str = "(IILjava/awt/Graphics2D;FF)V";
pub const DRAW_FP_TEXT: &str = "(Ljava/awt/Graphics2D;FFII)F";
pub const DRAW_TEXT: &str = "(Ljava/awt/Graphics;IIII)I";
pub const BUFFER: &str = "()Ljavax/swing/text/Segment;";
pub const SEG: &str = "Ljavax/swing/text/Segment;";
pub const METRICS_TYPE: &str = "Ljava/awt/FontMetrics;";
pub fn binding(n: &str) -> bool {
    matches!(n, WRAPPED | LINE)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == LINE {
        f.access &= !PUBLIC;
        f.super_class = Some(highlighter::VIEW.into());
        f.declare_method(NATIVE, "<init>", INIT_VIEW);
        for (k, d) in [
            ("paint", PAINT),
            ("getPreferredSpan", v::AXIS),
            ("modelToView", ONE_VIEW),
            ("viewToModel", v::TO_MODEL),
        ] {
            f.declare_method(a, k, d);
        }
        return;
    }
    f.super_class = Some(BOX_VIEW.into());
    f.interfaces.push(TAB.into());
    for (k, d) in [
        ("wordWrap", "Z"),
        ("metrics", METRICS_TYPE),
        ("lineBuffer", SEG),
        ("tabBase", "I"),
        ("tabSize", "F"),
    ] {
        f.declare_field(0, k, d);
    }
    for (k, d) in [
        ("<init>", INIT_VIEW),
        ("<init>", WITH_WORDS),
        ("nextTabStop", EXPAND),
        ("setSize", "(FF)V"),
        ("paint", PAINT),
        ("getPreferredSpan", v::AXIS),
        ("getMinimumSpan", v::AXIS),
        ("getMaximumSpan", v::AXIS),
        ("insertUpdate", v::UPDATE),
        ("removeUpdate", v::UPDATE),
        ("changedUpdate", v::UPDATE),
    ] {
        f.declare_method(a, k, d);
    }
    f.declare_method(FINAL | NATIVE, "updateMetrics", "()V");
    f.declare_method(PROTECTED | FINAL | NATIVE, "getLineBuffer", BUFFER);
    for (k, d) in [
        ("getTabSize", "()I"),
        ("calculateBreakPosition", "(II)I"),
        ("loadChildren", LOAD),
        ("drawLine", DRAW_LINE),
        ("drawLine", DRAW_FP_LINE),
        ("drawSelectedText", DRAW_FP_TEXT),
        ("drawUnselectedText", DRAW_FP_TEXT),
        ("drawSelectedText", DRAW_TEXT),
        ("drawUnselectedText", DRAW_TEXT),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
}
