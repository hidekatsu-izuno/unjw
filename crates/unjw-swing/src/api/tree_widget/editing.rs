use super::*;
pub const EDITOR_API: &str = "javax/swing/tree/TreeCellEditor";
pub const EDITOR_TYPE: &str = "Ljavax/swing/tree/TreeCellEditor;";
pub const READ_EDITOR: &str = "()Ljavax/swing/tree/TreeCellEditor;";
pub const SET_EDITOR: &str = "(Ljavax/swing/tree/TreeCellEditor;)V";
pub const PREPARE: &str =
    "(Ljavax/swing/tree/TreeCellEditor;Ljavax/swing/tree/TreePath;I)Ljava/awt/Component;";
pub const INSTALL: &str =
    "(Ljavax/swing/tree/TreeCellEditor;Ljavax/swing/tree/TreePath;Ljava/awt/Component;I)V";
pub const FINISH: &str = "(Ljavax/swing/tree/TreePath;I)V";
pub const OBSERVER: &str = "javax/swing/event/CellEditorListener";
pub const CHANGE: &str = "(Ljavax/swing/event/ChangeEvent;)V";
pub const MOUSE_EDIT: &str = "(Ljavax/swing/tree/TreePath;Ljava/awt/event/MouseEvent;)Z";
pub const EDIT_TEST: &str = "(Ljavax/swing/tree/TreeCellEditor;Ljava/util/EventObject;Z)Z";
pub const EDIT_CALLBACK: &str = "(I)V";
pub fn binding_key(k: &str) -> bool {
    matches!(
        k,
        "setEditable"
            | "getCellEditor"
            | "setCellEditor"
            | "getInvokesStopCellEditing"
            | "setInvokesStopCellEditing"
            | "isPathEditable"
            | "isEditing"
            | "getEditingPath"
            | "startEditingAtPath"
            | "startMouseEditing"
            | "testEditor"
            | "stopEditing"
            | "cancelEditing"
            | "preparePathEditor"
            | "attachPathEditor"
            | "finishPathEditor"
            | "editorCallback"
            | "selectEditingRow"
            | "activeEditingPath"
            | "activeEditorComponent"
    )
}
pub(super) fn adapter(f: &mut Definition) {
    f.interfaces.push(OBSERVER.into());
    f.declare_method(PUBLIC | NATIVE, "editingStopped", CHANGE);
    f.declare_method(PUBLIC | NATIVE, "editingCanceled", CHANGE);
}
pub(super) fn tree(f: &mut Definition) {
    f.declare_field(PROTECTED, "cellEditor", EDITOR_TYPE);
    f.declare_field(PROTECTED, "invokesStopCellEditing", "Z");
    f.declare_field(PRIVATE, "editingPath", path::PATH_TYPE);
    f.declare_field(PRIVATE, "editingComponent", "Ljava/awt/Component;");
    f.declare_field(PRIVATE, "selectingEditor", "Z");
    for (k, d) in [
        ("getCellEditor", READ_EDITOR),
        ("setCellEditor", SET_EDITOR),
        ("getInvokesStopCellEditing", "()Z"),
        ("setInvokesStopCellEditing", "(Z)V"),
        ("isPathEditable", CHECK),
        ("isEditing", "()Z"),
        ("getEditingPath", GET_PATH),
        ("startEditingAtPath", PATH_ARG),
        ("stopEditing", "()Z"),
        ("cancelEditing", "()V"),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    f.declare_method(NATIVE, "editorCallback", EDIT_CALLBACK);
    f.declare_method(
        PUBLIC | NATIVE | FINAL | SYNTHETIC,
        "$tree$startMouseEditing",
        MOUSE_EDIT,
    );
    f.declare_method(PRIVATE | STATIC | NATIVE, "testEditor", EDIT_TEST);
    for (k, d) in [
        ("preparePathEditor", PREPARE),
        ("attachPathEditor", INSTALL),
        ("finishPathEditor", FINISH),
        ("selectEditingRow", "(I)V"),
        ("activeEditingPath", GET_PATH),
    ] {
        f.declare_method(PRIVATE | NATIVE, k, d);
    }
}
