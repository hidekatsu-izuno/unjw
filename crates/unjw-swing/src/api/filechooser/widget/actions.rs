//! BasicFileChooserUI actions are ordinary guest AbstractAction subclasses.
use super::*;
pub const ACTION_TYPE: &str = "Ljavax/swing/Action;";
pub const GET_ACTION: &str = "()Ljavax/swing/Action;";
pub const GLOB: &str = "javax/swing/plaf/basic/BasicFileChooserUI$GlobFilter";
pub const NEW: &str = "javax/swing/plaf/basic/BasicFileChooserUI$NewFolderAction";
pub const HOME: &str = "javax/swing/plaf/basic/BasicFileChooserUI$GoHomeAction";
pub const UP: &str = "javax/swing/plaf/basic/BasicFileChooserUI$ChangeToParentDirectoryAction";
pub const ACCEPT: &str = "javax/swing/plaf/basic/BasicFileChooserUI$ApproveSelectionAction";
pub const CANCEL: &str = "javax/swing/plaf/basic/BasicFileChooserUI$CancelSelectionAction";
pub const UPDATE: &str = "javax/swing/plaf/basic/BasicFileChooserUI$UpdateAction";
pub const ACTIONS: &[(&str, &str, &str, Option<&str>)] = &[
    (
        NEW,
        "getNewFolderAction",
        "newFolderAction",
        Some("New Folder"),
    ),
    (HOME, "getGoHomeAction", "goHomeAction", Some("Go Home")),
    (
        UP,
        "getChangeToParentDirectoryAction",
        "changeToParentDirectoryAction",
        Some("Go Up"),
    ),
    (
        ACCEPT,
        "getApproveSelectionAction",
        "approveSelectionAction",
        Some("approveSelection"),
    ),
    (
        CANCEL,
        "getCancelSelectionAction",
        "cancelSelectionAction",
        None,
    ),
    (UPDATE, "getUpdateAction", "updateAction", None),
];
pub fn binding(name: &str) -> bool {
    name == GLOB || ACTIONS.iter().any(|&(class, ..)| name == class)
}
pub(super) fn declare(f: &mut Definition, name: &str) -> bool {
    if name == GLOB {
        f.access &= !PUBLIC;
        f.super_class = Some(FILTER.into());
        f.declare_field(PRIVATE, "globPattern", TEXT);
        f.declare_method(NATIVE, "<init>", "()V");
        f.declare_method(PUBLIC | NATIVE, "setPattern", SET_TEXT);
        f.declare_method(PUBLIC | NATIVE, "accept", FILE_TEST);
        f.declare_method(PUBLIC | NATIVE, "getDescription", GET_TEXT);
        return true;
    }
    if name == BASIC {
        f.declare_field(PRIVATE, "globFilter", FILTER_TYPE);
        f.declare_field(PRIVATE, "actualFileFilter", FILTER_TYPE);
        f.declare_method(NATIVE, "resetGlobFilter", "()V");
        f.declare_method(NATIVE, "applyGlobFilter", FILE_TEST);
        f.declare_field(0, "readOnly", "Z");
        for &(_, get, key, _) in ACTIONS {
            f.declare_field(PRIVATE, key, ACTION_TYPE);
            f.declare_method(PUBLIC | NATIVE, get, GET_ACTION);
        }
        return false;
    }
    if !binding(name) {
        return false;
    }
    f.super_class = Some(action::ACTION.into());
    f.declare_field(
        FINAL | SYNTHETIC,
        "this$0",
        "Ljavax/swing/plaf/basic/BasicFileChooserUI;",
    );
    f.declare_method(PROTECTED | NATIVE, "<init>", UI_ARG);
    f.declare_method(PUBLIC | NATIVE, "actionPerformed", button::ACTION_DESC);
    true
}
