use super::*;
pub const VERTICAL: &str =
    "(Ljava/awt/Graphics;Ljava/awt/Rectangle;Ljava/awt/Insets;Ljavax/swing/tree/TreePath;)V";
pub const CACHE: &str = "Ljava/util/Hashtable;";
pub fn handles(k: &str) -> bool {
    matches!(
        k,
        "paintHorizontalPartOfLeg" | "paintVerticalPartOfLeg" | "paintLegs" | "initLegs"
    )
}
pub(super) fn declare(f: &mut Definition) {
    f.declare_field(PROTECTED, "drawingCache", CACHE);
    f.declare_field(PRIVATE, "paintLines", "Z");
    f.declare_method(PROTECTED | NATIVE, "paintHorizontalPartOfLeg", ROW_PAINT);
    f.declare_method(PROTECTED | NATIVE, "paintVerticalPartOfLeg", VERTICAL);
    f.declare_method(PRIVATE | NATIVE, "paintLegs", ROW_PAINT);
    f.declare_method(PRIVATE | NATIVE, "initLegs", "()V");
}
