use super::*;
pub const HASH: &str = "Ljava/awt/Color;";
pub const SIZE_TYPE: &str = "Ljava/awt/Dimension;";
pub const READ_SIZE: &str = "()Ljava/awt/Dimension;";
pub const LINE: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;III)V";
pub const DASH: &str = "(Ljava/awt/Graphics;III)V";
pub const CENTER: &str = "(Ljava/awt/Component;Ljava/awt/Graphics;Ljavax/swing/Icon;II)V";
pub const DROP_CHECK: &str = "(Ljavax/swing/JTree$DropLocation;)Z";
pub const DROP_RECT: &str = "(Ljavax/swing/JTree$DropLocation;)Ljava/awt/Rectangle;";
pub const PAINT_DROP: &str = "(Ljava/awt/Graphics;)V";
const METHODS: &[(&str, &str)] = &[
    ("isDropLine", DROP_CHECK),
    ("getDropLineRect", DROP_RECT),
    ("paintDropLine", PAINT_DROP),
    (
        "createDefaultCellRenderer",
        tree_widget::renderer::READ_RENDERER,
    ),
    ("createDefaultCellEditor", tree_widget::editing::READ_EDITOR),
    ("createCellRendererPane", "()Ljavax/swing/CellRendererPane;"),
    ("installComponents", "()V"),
    ("uninstallComponents", "()V"),
    ("getHashColor", "()Ljava/awt/Color;"),
    ("setHashColor", "(Ljava/awt/Color;)V"),
    ("getVerticalLegBuffer", "()I"),
    ("getHorizontalLegBuffer", "()I"),
    ("drawCentered", CENTER),
    ("drawDashedHorizontalLine", DASH),
    ("drawDashedVerticalLine", DASH),
    ("paintHorizontalLine", LINE),
    ("paintVerticalLine", LINE),
];
const PUBLIC_METHODS: &[(&str, &str)] = &[
    ("getBaseline", table_header::paint::BASELINE),
    (
        "getBaselineResizeBehavior",
        "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;",
    ),
    ("getPreferredMinSize", READ_SIZE),
    ("setPreferredMinSize", "(Ljava/awt/Dimension;)V"),
];
pub fn handles(k: &str) -> bool {
    METHODS.iter().chain(PUBLIC_METHODS).any(|&(n, _)| n == k) || k == "installLineDefaults"
}
pub(super) fn declare(f: &mut Definition) {
    f.declare_field(PROTECTED, "preferredMinSize", SIZE_TYPE);
    f.declare_field(PRIVATE, "hashColor", HASH);
    f.declare_field(PRIVATE, "lineTypeDashed", "Z");
    f.declare_method(PRIVATE | NATIVE, "installLineDefaults", "()V");
    for &(k, d) in METHODS {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
    for &(k, d) in PUBLIC_METHODS {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
