//! List decorations. The counter is computed from the current HTML elements.
use super::*;
pub const LIST: &str = "javax/swing/text/html/StyleSheet$ListPainter";
pub const GET_LIST: &str =
    "(Ljavax/swing/text/AttributeSet;)Ljavax/swing/text/html/StyleSheet$ListPainter;";
pub const INIT: &str = "(Ljavax/swing/text/AttributeSet;Ljavax/swing/text/html/StyleSheet;)V";
pub const PAINT: &str = "(Ljava/awt/Graphics;FFFFLjavax/swing/text/View;I)V";
pub const INDEX: &str = "(Ljavax/swing/text/View;I)I";
pub(super) fn declare(f: &mut Definition) {
    f.access |= FINAL;
    f.interfaces.push("java/io/Serializable".into());
    f.declare_field(PRIVATE, "type", STRING);
    f.declare_field(PRIVATE, "image", icon::ICON_TYPE);
    f.declare_field(PRIVATE, "sheet", view::SHEET_TYPE);
    f.declare_method(NATIVE, "<init>", INIT);
    f.declare_method(PUBLIC | NATIVE, "paint", PAINT);
    f.declare_method(PRIVATE | NATIVE, "getRenderIndex", INDEX);
}
