//! Desktop actions retained as extension points by BasicDesktopPaneUI.
use super::*;
pub const ACTIONS: &str = "javax/swing/plaf/basic/BasicDesktopPaneUI$Actions";
pub const INIT: &str = "(Ljavax/swing/plaf/basic/BasicDesktopPaneUI;Ljava/lang/String;I)V";
pub const OPEN: &str = "javax/swing/plaf/basic/BasicDesktopPaneUI$OpenAction";
pub const CLOSE_ACTION: &str = "javax/swing/plaf/basic/BasicDesktopPaneUI$CloseAction";
pub const MINIMIZE: &str = "javax/swing/plaf/basic/BasicDesktopPaneUI$MinimizeAction";
pub const MAXIMIZE: &str = "javax/swing/plaf/basic/BasicDesktopPaneUI$MaximizeAction";
pub const NAVIGATE: &str = "javax/swing/plaf/basic/BasicDesktopPaneUI$NavigateAction";
pub const NESTED_ACTIONS: [&str; 5] = [OPEN, CLOSE_ACTION, MINIMIZE, MAXIMIZE, NAVIGATE];
pub const HOOKS: [&str; 4] = [
    "installKeyboardActions",
    "uninstallKeyboardActions",
    "registerKeyboardActions",
    "unregisterKeyboardActions",
];
pub fn binding(n: &str) -> bool {
    n == ACTIONS || NESTED_ACTIONS.contains(&n)
}
pub(in crate::api::frame) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == BASIC {
        for k in [
            "closeKey",
            "maximizeKey",
            "minimizeKey",
            "navigateKey",
            "navigateKey2",
        ] {
            f.declare_field(PROTECTED, k, "Ljavax/swing/KeyStroke;");
        }
        f.declare_field(PRIVATE, "operation", "I");
        f.declare_field(PRIVATE, "sourceFrame", TYPE);
        for k in HOOKS {
            f.declare_method(p, k, "()V");
        }
        f.declare_method(a, "paint", tree_ui::PAINT);
        f.declare_method(NATIVE, "perform", "(Ljavax/swing/JDesktopPane;I)V");
        f.declare_method(NATIVE, "transform", "(Ljavax/swing/JInternalFrame;I)V");
        return;
    }
    if n == SYNTH {
        super::super::super::synth_views::extend(f, n);
        for k in ["installDesktopManager", "uninstallDesktopManager"] {
            f.declare_method(p, k, "()V");
        }
        return;
    }
    f.super_class = Some(action::ACTION.into());
    f.declare_field(FINAL | SYNTHETIC, "this$0", UI_TYPE);
    f.declare_field(PRIVATE, "command", "I");
    if n == ACTIONS {
        f.declare_method(NATIVE, "<init>", INIT);
        f.declare_method(a, "accept", "(Ljava/lang/Object;)Z");
    } else {
        f.declare_method(p, "<init>", UI_CTOR);
        f.declare_method(a, "isEnabled", "()Z");
    }
    f.declare_method(a, "actionPerformed", button::ACTION_DESC);
}
