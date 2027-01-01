//! Measurement, document boundary and visual row methods of text.Utilities.
use super::*;
pub const UTILS: &str = "javax/swing/text/Utilities";
pub const POSITION: &str = "(Ljavax/swing/text/JTextComponent;I)I";
pub const PARAGRAPH: &str = "(Ljavax/swing/text/JTextComponent;I)Ljavax/swing/text/Element;";
pub const VIEW: &str = "(I)Ljava/awt/geom/Rectangle2D;";
pub const OFFSET: &str =
    "(Ljavax/swing/text/Segment;Ljava/awt/FontMetrics;IILjavax/swing/text/TabExpander;IZ)I";
pub const FLOAT_OFFSET: &str =
    "(Ljavax/swing/text/Segment;Ljava/awt/FontMetrics;FFLjavax/swing/text/TabExpander;IZ)I";
pub const MEASURE: &str = "(Ljava/awt/FontMetrics;[CIIZ)F";
pub const BOUNDARY: &str = "(Ljava/lang/String;)Ljava/lang/String;";
pub fn binding(n: &str, k: &str) -> bool {
    n == UTILS || n == text::TEXT_COMPONENT && k == "modelToView2D"
}
pub(super) fn component(f: &mut Definition) {
    f.declare_method(PUBLIC | NATIVE, "modelToView2D", VIEW);
}
pub(super) fn declare(f: &mut Definition, _: &str) {
    f.declare_method(PUBLIC | NATIVE, "<init>", "()V");
    let a = PUBLIC | NATIVE | STATIC | FINAL;
    f.declare_method(a, "getParagraphElement", PARAGRAPH);
    for k in [
        "getWordStart",
        "getWordEnd",
        "getPreviousWord",
        "getNextWord",
        "getRowStart",
        "getRowEnd",
    ] {
        f.declare_method(a, k, POSITION);
    }
    for k in ["getPositionAbove", "getPositionBelow"] {
        for d in [
            "(Ljavax/swing/text/JTextComponent;II)I",
            "(Ljavax/swing/text/JTextComponent;IF)I",
        ] {
            f.declare_method(a, k, d);
        }
    }
    for (k, d) in [
        (
            "drawTabbedText",
            "(Ljavax/swing/text/Segment;IILjava/awt/Graphics;Ljavax/swing/text/TabExpander;I)I",
        ),
        (
            "drawTabbedText",
            "(Ljavax/swing/text/Segment;FFLjava/awt/Graphics2D;Ljavax/swing/text/TabExpander;I)F",
        ),
        (
            "getTabbedTextWidth",
            "(Ljavax/swing/text/Segment;Ljava/awt/FontMetrics;ILjavax/swing/text/TabExpander;I)I",
        ),
        (
            "getTabbedTextWidth",
            "(Ljavax/swing/text/Segment;Ljava/awt/FontMetrics;FLjavax/swing/text/TabExpander;I)F",
        ),
        (
            "getTabbedTextOffset",
            "(Ljavax/swing/text/Segment;Ljava/awt/FontMetrics;IILjavax/swing/text/TabExpander;I)I",
        ),
        ("getTabbedTextOffset", OFFSET),
        ("getTabbedTextOffset", FLOAT_OFFSET),
        (
            "getBreakLocation",
            "(Ljavax/swing/text/Segment;Ljava/awt/FontMetrics;IILjavax/swing/text/TabExpander;I)I",
        ),
        (
            "getBreakLocation",
            "(Ljavax/swing/text/Segment;Ljava/awt/FontMetrics;FFLjavax/swing/text/TabExpander;I)I",
        ),
    ] {
        f.declare_method(a, k, d);
    }
    f.declare_method(PRIVATE | NATIVE | STATIC, "measure", MEASURE);
    f.declare_method(PRIVATE | NATIVE | STATIC, "wordSegment", BOUNDARY);
}
