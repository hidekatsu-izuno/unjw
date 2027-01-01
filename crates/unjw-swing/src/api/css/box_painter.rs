//! CSS box geometry stores margins and border widths at construction;
//! padding is resolved against the view's own attributes at layout time.
use super::*;
pub const BOX: &str = "javax/swing/text/html/StyleSheet$BoxPainter";
pub const GET_BOX: &str =
    "(Ljavax/swing/text/AttributeSet;)Ljavax/swing/text/html/StyleSheet$BoxPainter;";
pub const INSET: &str = "(ILjavax/swing/text/View;)F";
pub const PAINT: &str = "(Ljava/awt/Graphics;FFFFLjavax/swing/text/View;)V";
pub const INIT: &str = "(Ljavax/swing/text/AttributeSet;Ljavax/swing/text/html/CSS;Ljavax/swing/text/html/StyleSheet;)V";
pub const SIDES: [&str; 4] = ["top", "left", "bottom", "right"];
pub const COLOR: &str = "Ljava/awt/Color;";
pub(super) fn declare(f: &mut Definition) {
    f.access |= FINAL;
    f.interfaces.push("java/io/Serializable".into());
    for side in SIDES {
        f.declare_field(PRIVATE, &format!("{side}Margin"), "F");
        f.declare_field(PRIVATE, &format!("{side}Width"), "I");
        f.declare_field(PRIVATE, &format!("{side}Color"), COLOR);
    }
    f.declare_field(PRIVATE, "bg", COLOR);
    f.declare_method(NATIVE, "<init>", INIT);
    f.declare_method(PUBLIC | NATIVE, "getInset", INSET);
    f.declare_method(PUBLIC | NATIVE, "paint", PAINT);
}
