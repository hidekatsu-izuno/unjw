//! Metal border factories and the border classes exposed to applications.
use super::*;
use resources::{ABSTRACT_BORDER, EDGE, EMPTY_BORDER, FILL_INSETS, PAINT_EDGE, RESOURCE};
pub const FACTORY: &str = "javax/swing/plaf/metal/MetalBorders";
pub const BUTTON: &str = "javax/swing/plaf/metal/MetalBorders$ButtonBorder";
pub const TOGGLE: &str = "javax/swing/plaf/metal/MetalBorders$ToggleButtonBorder";
pub const ROLLOVER: &str = "javax/swing/plaf/metal/MetalBorders$RolloverButtonBorder";
pub const FLUSH: &str = "javax/swing/plaf/metal/MetalBorders$Flush3DBorder";
pub const FIELD: &str = "javax/swing/plaf/metal/MetalBorders$TextFieldBorder";
pub const FRAME: &str = "javax/swing/plaf/metal/MetalBorders$InternalFrameBorder";
pub const PALETTE: &str = "javax/swing/plaf/metal/MetalBorders$PaletteBorder";
pub const OPTION: &str = "javax/swing/plaf/metal/MetalBorders$OptionDialogBorder";
pub const BAR: &str = "javax/swing/plaf/metal/MetalBorders$MenuBarBorder";
pub const ITEM: &str = "javax/swing/plaf/metal/MetalBorders$MenuItemBorder";
pub const POPUP: &str = "javax/swing/plaf/metal/MetalBorders$PopupMenuBorder";
pub const TOOLBAR: &str = "javax/swing/plaf/metal/MetalBorders$ToolBarBorder";
pub const HEADER: &str = "javax/swing/plaf/metal/MetalBorders$TableHeaderBorder";
pub const ROLL_MARGIN: &str = "javax/swing/plaf/metal/MetalBorders$RolloverMarginBorder";
pub const MARGIN: &str = "javax/swing/plaf/basic/BasicBorders$MarginBorder";
pub const FACTORIES: &[(&str, &str, &str)] = &[
    ("getButtonBorder", "buttonBorder", BUTTON),
    ("getToggleButtonBorder", "toggleButtonBorder", TOGGLE),
    ("getTextBorder", "textBorder", FLUSH),
    ("getTextFieldBorder", "textFieldBorder", FIELD),
];
pub const GET: &str = "()Ljavax/swing/border/Border;";
pub const RGB: &str = "(I)Ljava/awt/Color;";
pub const KINDS: &[&str] = &[
    BUTTON, TOGGLE, ROLLOVER, FLUSH, FIELD, FRAME, PALETTE, OPTION, BAR, ITEM, POPUP, TOOLBAR,
    HEADER,
];
pub const ENABLED: i32 = 1;
pub const ARMED: i32 = 2;
pub const PRESSED: i32 = 4;
pub const SELECTED: i32 = 8;
pub const HOVER: i32 = 16;
pub const DEFAULT: i32 = 32;
pub const IN_TOOLBAR: i32 = 64;
pub const HORIZONTAL: i32 = 128;
pub const FLOATABLE: i32 = 256;
pub const RTL: i32 = 512;
pub const ADJACENT: i32 = 1024;
pub const RESIZABLE: i32 = 2048;
pub const EDITABLE: i32 = 4096;
pub const TOP: i32 = 8192;
pub const MENU: i32 = 16384;
pub fn binding(n: &str) -> bool {
    matches!(n, FACTORY | MARGIN | ROLL_MARGIN) || KINDS.contains(&n)
}
pub fn border_insets(n: &str) -> Option<[i32; 4]> {
    Some(match n {
        BUTTON => [3; 4],
        ITEM => [2; 4],
        BAR => [1, 0, 1, 0],
        POPUP => [3, 1, 2, 1],
        _ => return None,
    })
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let s = STATIC | NATIVE;
    f.declare_method(a, "<init>", "()V");
    if n == FACTORY {
        for &(k, field, _) in FACTORIES {
            f.declare_method(a | STATIC, k, GET);
            f.declare_field(PRIVATE | STATIC, field, EDGE);
        }
        f.declare_method(a | STATIC, "getDesktopIconBorder", GET);
        for k in ["getToolBarRolloverBorder", "getToolBarNonrolloverBorder"] {
            f.declare_method(s, k, GET);
        }
        f.declare_method(s, "color", RGB);
        return;
    }
    f.super_class = Some(
        match n {
            FIELD => FLUSH,
            TOGGLE | ROLLOVER => BUTTON,
            ROLL_MARGIN => EMPTY_BORDER,
            _ => ABSTRACT_BORDER,
        }
        .into(),
    );
    if !matches!(n, FIELD | TOGGLE | ROLLOVER | ROLL_MARGIN) {
        f.interfaces.push(RESOURCE.into());
    }
    if n == TOOLBAR {
        f.interfaces.push("javax/swing/SwingConstants".into());
    }
    if border_insets(n).is_some() {
        f.declare_field(PROTECTED | STATIC, "borderInsets", "Ljava/awt/Insets;");
        f.declare_method(s, "<clinit>", "()V");
    }
    if n == HEADER {
        f.declare_field(PROTECTED, "editorBorderInsets", "Ljava/awt/Insets;");
    }
    if !matches!(n, FIELD | TOGGLE | ROLLOVER) {
        f.declare_method(a, "getBorderInsets", FILL_INSETS);
    }
    if !matches!(n, MARGIN | ROLL_MARGIN) {
        f.declare_method(a, "paintBorder", PAINT_EDGE);
    }
}
