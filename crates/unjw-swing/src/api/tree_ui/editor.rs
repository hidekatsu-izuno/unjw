use super::*;
use tree_widget::{editing as edit, renderer as render};
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicTreeUI$CellEditorHandler";
pub const COMPLETE: &str = "(ZZZ)V";
pub const CREATE: &str = "()Ljavax/swing/event/CellEditorListener;";
pub const CHANGED: &str = "(Ljava/awt/Component;Ljavax/swing/tree/TreePath;I)V";
pub const COMP: &str = "Ljava/awt/Component;";
const METHODS: &[(&str, &str)] = &[
    ("createCellEditorListener", CREATE),
    ("completeEditing", "()V"),
    ("completeEditing", COMPLETE),
    ("updateRenderer", "()V"),
    ("updateCellEditor", "()V"),
    ("setCellRenderer", render::SET_RENDERER),
    ("setCellEditor", edit::SET_EDITOR),
    ("setEditable", "(Z)V"),
];
pub fn handles(n: &str, k: &str) -> bool {
    n == HANDLER
        || n == BASIC
            && (METHODS.iter().any(|&(name, _)| name == k)
                || matches!(
                    k,
                    "$tree$editorChanged" | "installTreeEditor" | "uninstallTreeEditor"
                ))
}
pub(super) fn tree(f: &mut Definition) {
    f.declare_method(
        PUBLIC | NATIVE | SYNTHETIC | FINAL,
        "$tree$editorCallback",
        edit::EDIT_CALLBACK,
    );
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == HANDLER {
        f.declare_field(FINAL | SYNTHETIC, "this$0", mouse::OWNER);
        f.interfaces.push(edit::OBSERVER.into());
        f.declare_method(PUBLIC | NATIVE, "<init>", mouse::CTOR);
        for k in ["editingStopped", "editingCanceled"] {
            f.declare_method(PUBLIC | NATIVE, k, edit::CHANGE);
        }
        return;
    }
    for (key, d) in [
        ("editingPath", path::PATH_TYPE),
        ("currentCellRenderer", render::RENDERER_TYPE),
        ("cellEditor", edit::EDITOR_TYPE),
        ("createdCellEditor", "Z"),
        ("createdRenderer", "Z"),
        ("editorHasDifferentSize", "Z"),
        ("stopEditingInCompleteEditing", "Z"),
    ] {
        f.declare_field(PROTECTED, key, d);
    }
    for &(k, d) in METHODS {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
    f.declare_method(
        PUBLIC | NATIVE | SYNTHETIC | FINAL,
        "$tree$editorChanged",
        CHANGED,
    );
    for k in ["installTreeEditor", "uninstallTreeEditor"] {
        f.declare_method(PRIVATE | NATIVE, k, "()V");
    }
}
