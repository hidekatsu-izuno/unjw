//! Basic, Metal and Synth frame decorations.
use super::*;
pub const POST: &str = "javax/swing/plaf/basic/BasicInternalFrameTitlePane$ClosingEvent";
pub const TITLE: &str = "javax/swing/plaf/basic/BasicInternalFrameTitlePane";
pub const METAL_TITLE: &str = "javax/swing/plaf/metal/MetalInternalFrameTitlePane";
pub const SYNTH_TITLE: &str = "javax/swing/plaf/synth/SynthInternalFrameTitlePane";
pub const TYPE: &str = "Ljavax/swing/plaf/basic/BasicInternalFrameTitlePane;";
pub const INIT: &str = "(Ljavax/swing/plaf/basic/BasicInternalFrameTitlePane;)V";
pub const PROPERTY: &str =
    "javax/swing/plaf/basic/BasicInternalFrameTitlePane$PropertyChangeHandler";
pub const LAYOUT: &str = "javax/swing/plaf/basic/BasicInternalFrameTitlePane$TitlePaneLayout";
pub const BAR: &str = "javax/swing/plaf/basic/BasicInternalFrameTitlePane$SystemMenuBar";
pub const MENU_REF: &str = "Ljavax/swing/JMenu;";
pub const BAR_REF: &str = "Ljavax/swing/JMenuBar;";
pub const BUTTON_REF: &str = "Ljavax/swing/JButton;";
pub const ACTION_REF: &str = "Ljavax/swing/Action;";
pub const COLOR_REF: &str = "Ljava/awt/Color;";
pub const GRAPHICS: &str = "(Ljava/awt/Graphics;)V";
pub const GET_TITLE: &str = "(Ljava/lang/String;Ljava/awt/FontMetrics;I)Ljava/lang/String;";
pub const BUTTONS: [(&str, &str, &str); 3] = [
    ("iconButton", "iconifyAction", "isIconifiable"),
    ("maxButton", "maximizeAction", "isMaximizable"),
    ("closeButton", "closeAction", "isClosable"),
];
pub const ACTIONS: [(&str, &str, &str, &str); 6] = [
    (
        "javax/swing/plaf/basic/BasicInternalFrameTitlePane$CloseAction",
        "closeAction",
        "CLOSE_CMD",
        "close",
    ),
    (
        "javax/swing/plaf/basic/BasicInternalFrameTitlePane$IconifyAction",
        "iconifyAction",
        "ICONIFY_CMD",
        "minimize",
    ),
    (
        "javax/swing/plaf/basic/BasicInternalFrameTitlePane$MaximizeAction",
        "maximizeAction",
        "MAXIMIZE_CMD",
        "maximize",
    ),
    (
        "javax/swing/plaf/basic/BasicInternalFrameTitlePane$RestoreAction",
        "restoreAction",
        "RESTORE_CMD",
        "restore",
    ),
    (
        "javax/swing/plaf/basic/BasicInternalFrameTitlePane$MoveAction",
        "moveAction",
        "MOVE_CMD",
        "move",
    ),
    (
        "javax/swing/plaf/basic/BasicInternalFrameTitlePane$SizeAction",
        "sizeAction",
        "SIZE_CMD",
        "size",
    ),
];
pub const COLORS: [(&str, &str); 4] = [
    ("selectedTitleColor", "activeTitleBackground"),
    ("selectedTextColor", "activeTitleForeground"),
    ("notSelectedTitleColor", "inactiveTitleBackground"),
    ("notSelectedTextColor", "inactiveTitleForeground"),
];
pub const ICONS: [(&str, &str); 4] = [
    ("maxIcon", "maximizeIcon"),
    ("minIcon", "minimizeIcon"),
    ("iconIcon", "iconifyIcon"),
    ("closeIcon", "closeIcon"),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        TITLE | METAL_TITLE | SYNTH_TITLE | PROPERTY | LAYOUT | BAR | POST
    ) || ACTIONS.iter().any(|i| i.0 == n)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == POST {
        f.interfaces.push("java/lang/Runnable".into());
        f.declare_field(PRIVATE, "frame", desk::TYPE);
        f.declare_method(NATIVE, "<init>", desk::ARG);
        f.declare_method(a, "run", "()V");
        return;
    }
    if !matches!(n, TITLE | METAL_TITLE | SYNTH_TITLE) {
        f.declare_field(FINAL | SYNTHETIC, "this$0", TYPE);
        f.declare_method(a, "<init>", INIT);
        match n {
            PROPERTY => {
                f.interfaces
                    .push("java/beans/PropertyChangeListener".into());
                f.declare_method(a, "propertyChange", PROP);
            }
            LAYOUT => layout(f),
            BAR => {
                f.super_class = Some("javax/swing/JMenuBar".into());
                for (k, d) in [
                    ("isFocusTraversable", "()Z"),
                    ("requestFocus", "()V"),
                    ("paint", GRAPHICS),
                    ("isOpaque", "()Z"),
                ] {
                    f.declare_method(a, k, d);
                }
            }
            _ => {
                f.super_class = Some(action::ACTION.into());
                f.declare_method(a, "actionPerformed", button::ACTION_DESC);
            }
        }
        return;
    }
    f.super_class = Some(
        if n == TITLE {
            component::COMPONENT
        } else {
            TITLE
        }
        .into(),
    );
    f.declare_method(a, "<init>", desk::ARG);
    f.declare_method(a, "paintComponent", GRAPHICS);
    if n != SYNTH_TITLE {
        f.declare_method(p, "paletteHeight", "()I");
    }
    for k in [
        "installDefaults",
        "uninstallDefaults",
        "addSubComponents",
        "assembleSystemMenu",
        "showSystemMenu",
    ] {
        f.declare_method(p, k, "()V");
    }
    f.declare_method(p, "createLayout", GET_LAYOUT);
    if n == SYNTH_TITLE {
        f.access &= !PUBLIC;
        f.declare_field(PROTECTED, "systemPopupMenu", "Ljavax/swing/JPopupMenu;");
        f.declare_field(PROTECTED, "menuButton", BUTTON_REF);
        f.declare_method(a, "getUIClassID", "()Ljava/lang/String;");
        f.declare_method(p, "addSystemMenuItems", "(Ljavax/swing/JPopupMenu;)V");
        return;
    }
    f.declare_method(p, "createPropertyChangeListener", desk::CREATE_PCL);
    f.declare_method(p, "createButtons", "()V");
    f.declare_method(p, "addSystemMenuItems", "(Ljavax/swing/JMenu;)V");
    if n == METAL_TITLE {
        for (k, t) in [
            ("isPalette", "Z"),
            ("paletteCloseIcon", component::ICON_TYPE),
            ("paletteTitleHeight", "I"),
        ] {
            f.declare_field(PROTECTED, k, t);
        }
        for (k, d) in [
            ("addNotify", "()V"),
            ("paintPalette", GRAPHICS),
            ("setPalette", "(Z)V"),
        ] {
            f.declare_method(a, k, d);
        }
        return;
    }
    f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
    for (_, key, cmd, _) in ACTIONS {
        f.declare_field(PROTECTED, key, ACTION_REF);
        f.declare_field(PROTECTED | STATIC | FINAL, cmd, "Ljava/lang/String;");
    }
    for (k, _, _) in BUTTONS {
        f.declare_field(PROTECTED, k, BUTTON_REF);
    }
    for (k, _) in COLORS {
        f.declare_field(PROTECTED, k, COLOR_REF);
    }
    for (k, _) in ICONS {
        f.declare_field(PROTECTED, k, component::ICON_TYPE);
    }
    for (k, t) in [
        ("menuBar", BAR_REF),
        ("windowMenu", MENU_REF),
        ("frame", desk::TYPE),
        ("propertyChangeListener", desk::PCL),
    ] {
        f.declare_field(PROTECTED, k, t);
    }
    for k in [
        "installTitlePane",
        "createActions",
        "installListeners",
        "uninstallListeners",
        "setButtonIcons",
        "enableActions",
    ] {
        f.declare_method(p, k, "()V");
    }
    for (k, d) in [
        ("createSystemMenu", "()Ljavax/swing/JMenu;"),
        ("createSystemMenuBar", "()Ljavax/swing/JMenuBar;"),
        ("paintTitleBackground", GRAPHICS),
        ("getTitle", GET_TITLE),
        ("postClosingEvent", desk::ARG),
    ] {
        f.declare_method(p, k, d);
    }
}
