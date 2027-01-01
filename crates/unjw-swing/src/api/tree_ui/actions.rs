//! Public inner classes retained for applications subclassing BasicTreeUI.
use super::*;
pub const STEP: &str = "javax/swing/plaf/basic/BasicTreeUI$TreeIncrementAction";
pub const EDGE: &str = "javax/swing/plaf/basic/BasicTreeUI$TreeHomeAction";
pub const PAGE: &str = "javax/swing/plaf/basic/BasicTreeUI$TreePageAction";
pub const TRAVERSE: &str = "javax/swing/plaf/basic/BasicTreeUI$TreeTraverseAction";
pub const TOGGLE: &str = "javax/swing/plaf/basic/BasicTreeUI$TreeToggleAction";
pub const CANCEL: &str = "javax/swing/plaf/basic/BasicTreeUI$TreeCancelEditingAction";
pub const OWNER: &str = "Ljavax/swing/plaf/basic/BasicTreeUI;";
pub const RUN: &str = "(Ljavax/swing/JTree;I)V";
pub fn accepts(n: &str) -> bool {
    matches!(n, STEP | EDGE | PAGE | TRAVERSE | TOGGLE | CANCEL)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    f.super_class = Some(action::ACTION.into());
    f.declare_field(FINAL, "this$0", OWNER);
    let direction = if matches!(n, TOGGLE | CANCEL) {
        ""
    } else {
        f.declare_field(PROTECTED, "direction", "I");
        "I"
    };
    let a = PUBLIC | NATIVE;
    f.declare_method(
        a,
        "<init>",
        &format!("({OWNER}{direction}Ljava/lang/String;)V"),
    );
    f.declare_method(a, "actionPerformed", button::ACTION_DESC);
    f.declare_method(a, "isEnabled", "()Z");
}
