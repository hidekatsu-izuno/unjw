use super::*;
pub const SELECT_PAINTER: &str = "()Ljavax/swing/text/Highlighter$HighlightPainter;";
pub const RECT_ARG: &str = "(Ljava/awt/Rectangle;)V";
pub const MOUSE_ARG: &str = "(Ljava/awt/event/MouseEvent;)V";
pub(super) fn declare(f: &mut Definition) {
    f.declare_field(PRIVATE, "selectionTag", "Ljava/lang/Object;");
    f.declare_field(PRIVATE, "shouldHandleRelease", "Z");
    f.declare_method(NATIVE | FINAL, "refreshSelection", "()V");
    f.declare_method(PROTECTED | NATIVE | FINAL, "repaint", "()V");
    for (k, d) in [
        ("getSelectionPainter", SELECT_PAINTER),
        ("damage", RECT_ARG),
        ("adjustVisibility", RECT_ARG),
        ("moveCaret", MOUSE_ARG),
        ("positionCaret", MOUSE_ARG),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
}
