//! Table sorting uses a tintable arrow and a placeholder of matching size.
use super::*;
pub const ICON: &str = "javax/swing/internal/icon/SortArrowIcon";
pub const EMPTY: &str = "javax/swing/internal/table/DefaultTableCellHeaderRenderer$EmptyIcon";
pub const HOLDER: &str = "Ljavax/swing/internal/table/DefaultTableCellHeaderRenderer$EmptyIcon;";
pub const COLOR: &str = "(ZLjava/awt/Color;)V";
pub const KEY: &str = "(ZLjava/lang/String;)V";
pub const DRAW: &str = "(Ljava/awt/Component;Ljava/awt/Graphics;II)V";
pub fn binding(n: &str) -> bool {
    matches!(n, ICON | EMPTY)
}
pub(in crate::api) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == HEADER_RENDERER {
        f.declare_field(PRIVATE, "sortArrow", component::ICON_TYPE);
        f.declare_field(PRIVATE, "emptyIcon", HOLDER);
        f.declare_method(a, "paintComponent", "(Ljava/awt/Graphics;)V");
        return;
    }
    f.interfaces
        .extend([resources::ICON.into(), "java/io/Serializable".into()]);
    if n == ICON {
        f.interfaces.push(resources::RESOURCE.into());
        f.declare_field(PRIVATE, "ascending", "Z");
        f.declare_field(PRIVATE, "color", "Ljava/awt/Color;");
        f.declare_field(PRIVATE, "colorKey", "Ljava/lang/String;");
        f.declare_method(a, "<init>", COLOR);
        f.declare_method(a, "<init>", KEY);
    } else {
        f.declare_field(0, "width", "I");
        f.declare_field(0, "height", "I");
        f.declare_method(NATIVE, "<init>", "()V");
    }
    f.declare_method(a, "getIconHeight", "()I");
    f.declare_method(a, "getIconWidth", "()I");
    f.declare_method(a, "paintIcon", DRAW);
}
