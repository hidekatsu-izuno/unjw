use super::*;
pub const ACTIONS: &str = "javax/swing/plaf/basic/BasicTableUI$Actions";
pub const INIT: &str = "(Ljava/lang/String;I)V";
pub const INPUT_MAP: &str = "(I)Ljavax/swing/InputMap;";
pub const TABLE: &str = "(Ljavax/swing/JTable;)V";
pub const STOP: &str = "(Ljavax/swing/JTable;)Z";
pub const PAGE: &str = "(Ljavax/swing/JTable;III)I";
pub const SCROLL: &str = "(Ljavax/swing/JTable;II)V";
pub const PRESERVE: &str = "(Ljavax/swing/ListSelectionModel;I)V";
pub const TRAVERSE: &str = "(Ljavax/swing/JTable;Z)Z";
pub const START: &str = "(Ljavax/swing/JTable;Ljava/awt/event/ActionEvent;II)V";
pub fn handles(name: &str, key: &str) -> bool {
    name == ACTIONS
        || (name == table_ui::BASIC
            && matches!(
                key,
                "getInputMap" | "installKeyboardActions" | "uninstallKeyboardActions"
            ))
}
pub(super) fn declare(f: &mut Definition) {
    for k in ["installKeyboardActions", "uninstallKeyboardActions"] {
        f.declare_method(PROTECTED | NATIVE, k, "()V");
    }
    f.declare_method(NATIVE, "getInputMap", INPUT_MAP);
}
pub(super) fn action(f: &mut Definition) {
    f.access = 0;
    f.super_class = Some(action::ACTION.into());
    f.declare_field(PRIVATE | FINAL, "command", "I");
    f.declare_method(NATIVE, "<init>", INIT);
    f.declare_method(PUBLIC | NATIVE, "actionPerformed", button::ACTION_DESC);
    f.declare_method(PUBLIC | NATIVE, "accept", "(Ljava/lang/Object;)Z");
    for (k, d) in [
        ("traverse", TRAVERSE),
        ("stop", STOP),
        ("page", PAGE),
        ("scroll", SCROLL),
        ("preserve", PRESERVE),
        ("start", START),
        ("focusHeader", TABLE),
        ("cancel", TABLE),
    ] {
        f.declare_method(PRIVATE | STATIC | NATIVE, k, d);
    }
}
