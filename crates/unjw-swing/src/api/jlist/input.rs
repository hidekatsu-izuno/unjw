use super::*;
pub mod events;
pub const ACTIONS: &str = "javax/swing/plaf/basic/BasicListUI$Actions";
pub const INIT: &str = "(Ljava/lang/String;I)V";
pub const INPUT_MAP: &str = "(I)Ljavax/swing/InputMap;";
pub const EVENT_STATE: &str = "(Ljavax/swing/JList;Ljava/lang/Object;III)I";
pub const APPLY: &str = "(Ljavax/swing/JList;Ljava/lang/Object;IIIII)I";
pub fn handles(owner: &str, name: &str) -> bool {
    owner == ACTIONS
        || (owner == BASIC
            && matches!(
                name,
                "applyInput"
                    | "selectNextIndex"
                    | "selectPreviousIndex"
                    | "getInputMap"
                    | "installKeyboardActions"
                    | "uninstallKeyboardActions"
            ))
}
pub(in super::super) fn basic(f: &mut Definition) {
    super::delegate::declare(f, BASIC);
    events::basic(f);
    f.declare_field(PRIVATE, "columnCount", "I");
    f.declare_field(PROTECTED, "list", LTYPE);
    for name in [
        "selectNextIndex",
        "selectPreviousIndex",
        "installKeyboardActions",
        "uninstallKeyboardActions",
    ] {
        f.declare_method(PROTECTED | NATIVE, name, "()V");
    }
    f.declare_method(NATIVE, "getInputMap", INPUT_MAP);
    f.declare_method(STATIC | NATIVE, "applyInput", APPLY);
}
pub(super) fn action(f: &mut Definition) {
    f.super_class = Some(action::ACTION.into());
    f.declare_field(PRIVATE, "command", "I");
    f.declare_method(NATIVE, "<init>", INIT);
    f.declare_method(PUBLIC | NATIVE, "actionPerformed", button::ACTION_DESC);
    f.declare_method(PUBLIC | NATIVE, "accept", "(Ljava/lang/Object;)Z");
}
