use super::*;
pub const HANDLER: &str = "javax/swing/JTree$TreeModelHandler";
pub const HANDLER_TYPE: &str = "Ljavax/swing/event/TreeModelListener;";
pub const CREATE_HANDLER: &str = "()Ljavax/swing/event/TreeModelListener;";
pub const MODEL_UPDATE: &str = "(Ljavax/swing/event/TreeModelEvent;I)V";
pub const RESTORE: &str = "(Ljavax/swing/tree/TreePath;ZZ)V";
pub const REMOVE_BELOW: &str = "(Ljavax/swing/tree/TreePath;Z)Z";
pub const ENUMERATE: &str = "(Ljavax/swing/tree/TreePath;)Ljava/util/Enumeration;";
pub const REMOVE_TOGGLED: &str = "(Ljava/util/Enumeration;)V";
pub fn binding_key(k: &str) -> bool {
    matches!(
        k,
        "createTreeModelListener"
            | "getDescendantToggledPaths"
            | "getExpandedDescendants"
            | "removeDescendantToggledPaths"
            | "removeDescendantSelectedPaths"
            | "modelUpdated"
            | "restoreParent"
            | "setModel"
    )
}
pub(super) fn handler(f: &mut Definition) {
    f.interfaces.push(path::TREE_LISTENER.into());
    f.declare_field(FINAL, "tree", TREE_TYPE);
    f.declare_method(PROTECTED | NATIVE, "<init>", ADAPTER_CTOR);
    for (_, k) in path::FIRES {
        f.declare_method(PUBLIC | NATIVE, k, path::CALLBACK);
    }
}
pub(super) fn tree(f: &mut Definition) {
    f.declare_field(PROTECTED, "treeModelListener", HANDLER_TYPE);
    f.declare_method(NATIVE, "modelUpdated", MODEL_UPDATE);
    f.declare_method(PRIVATE | NATIVE, "restoreParent", RESTORE);
    f.declare_method(PUBLIC | NATIVE, "getExpandedDescendants", ENUMERATE);
    for (k, d) in [
        ("createTreeModelListener", CREATE_HANDLER),
        ("getDescendantToggledPaths", ENUMERATE),
        ("removeDescendantToggledPaths", REMOVE_TOGGLED),
        ("removeDescendantSelectedPaths", REMOVE_BELOW),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
}
