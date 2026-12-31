use super::*;
pub(crate) const PATH: &str = "javax/swing/tree/TreePath";
pub(crate) const PATH_TYPE: &str = "Ljavax/swing/tree/TreePath;";
pub(crate) const TREE_EVENT: &str = "javax/swing/event/TreeModelEvent";
pub(crate) const TREE_LISTENER: &str = "javax/swing/event/TreeModelListener";
pub(crate) const TREE_ARRAY: &str = "[Ljavax/swing/event/TreeModelListener;";
pub(crate) const TREE_HELPER: &str = "javax/swing/tree/UnjwListener";
pub(crate) const CALLBACK: &str = "(Ljavax/swing/event/TreeModelEvent;)V";
pub(crate) const FIRES: [(&str, &str); 4] = [
    ("fireTreeNodesChanged", "treeNodesChanged"),
    ("fireTreeNodesInserted", "treeNodesInserted"),
    ("fireTreeNodesRemoved", "treeNodesRemoved"),
    ("fireTreeStructureChanged", "treeStructureChanged"),
];
pub(crate) const FIRE: &str = "(Ljava/lang/Object;[Ljava/lang/Object;[I[Ljava/lang/Object;)V";
pub(crate) const ROOT_PATH: &str = "(Ljavax/swing/tree/TreeNode;)[Ljavax/swing/tree/TreeNode;";
pub(crate) const SINGLE_NODE: &str = "(Ljavax/swing/tree/TreeNode;)V";
pub(crate) const NODES: &str = "(Ljavax/swing/tree/TreeNode;[I)V";
pub(crate) const REMOVED: &str = "(Ljavax/swing/tree/TreeNode;[I[Ljava/lang/Object;)V";
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let access = PUBLIC | NATIVE;
    match name {
        PATH => {
            f.interfaces.push("java/io/Serializable".into());
            f.declare_field(PRIVATE, "parentPath", PATH_TYPE);
            f.declare_field(PRIVATE, "lastPathComponent", "Ljava/lang/Object;");
            for desc in [
                "()V",
                "(Ljavax/swing/tree/TreePath;Ljava/lang/Object;)V",
                "([Ljava/lang/Object;I)V",
            ] {
                f.declare_method(PROTECTED | NATIVE, "<init>", desc);
            }
            for (name, desc) in [
                ("<init>", "([Ljava/lang/Object;)V"),
                ("<init>", "(Ljava/lang/Object;)V"),
                ("getPath", "()[Ljava/lang/Object;"),
                ("getLastPathComponent", "()Ljava/lang/Object;"),
                ("getPathCount", "()I"),
                ("getPathComponent", "(I)Ljava/lang/Object;"),
                ("equals", "(Ljava/lang/Object;)Z"),
                ("hashCode", "()I"),
                ("isDescendant", "(Ljavax/swing/tree/TreePath;)Z"),
                (
                    "pathByAddingChild",
                    "(Ljava/lang/Object;)Ljavax/swing/tree/TreePath;",
                ),
                ("getParentPath", "()Ljavax/swing/tree/TreePath;"),
                ("toString", "()Ljava/lang/String;"),
            ] {
                f.declare_method(access, name, desc);
            }
        }
        TREE_LISTENER => {
            f.access |= INTERFACE | ABSTRACT;
            f.interfaces.push("java/util/EventListener".into());
            for (_, key) in FIRES {
                f.declare_method(PUBLIC | ABSTRACT, key, CALLBACK);
            }
        }
        TREE_EVENT => {
            f.declare_method(access, "toString", "()Ljava/lang/String;");
            f.super_class = Some("java/util/EventObject".into());
            for (field, ty) in [
                ("path", PATH_TYPE),
                ("childIndices", "[I"),
                ("children", "[Ljava/lang/Object;"),
            ] {
                f.declare_field(PROTECTED, field, ty);
            }
            for desc in [
                FIRE,
                "(Ljava/lang/Object;[Ljava/lang/Object;)V",
                "(Ljava/lang/Object;Ljavax/swing/tree/TreePath;)V",
                "(Ljava/lang/Object;Ljavax/swing/tree/TreePath;[I[Ljava/lang/Object;)V",
            ] {
                f.declare_method(access, "<init>", desc);
            }
            for (key, desc) in [
                ("getTreePath", "()Ljavax/swing/tree/TreePath;"),
                ("getPath", "()[Ljava/lang/Object;"),
                ("getChildIndices", "()[I"),
                ("getChildren", "()[Ljava/lang/Object;"),
            ] {
                f.declare_method(access, key, desc);
            }
        }
        _ => return false,
    }
    true
}
pub(super) fn model(f: &mut ClassFile, access: u16) {
    for key in ["addTreeModelListener", "removeTreeModelListener"] {
        f.declare_method(access, key, "(Ljavax/swing/event/TreeModelListener;)V");
    }
    f.declare_method(
        access,
        "valueForPathChanged",
        "(Ljavax/swing/tree/TreePath;Ljava/lang/Object;)V",
    );
    if access & NATIVE == 0 {
        return;
    }
    f.declare_field(PRIVATE | TRANSIENT, "listeners", "Ljava/lang/Object;");
    for (key, desc) in [
        (
            "getTreeModelListeners",
            "()[Ljavax/swing/event/TreeModelListener;",
        ),
        (
            "getListeners",
            "(Ljava/lang/Class;)[Ljava/util/EventListener;",
        ),
        ("getPathToRoot", ROOT_PATH),
        ("nodeChanged", SINGLE_NODE),
        ("nodesChanged", NODES),
        ("nodesWereInserted", NODES),
        ("nodesWereRemoved", REMOVED),
        ("nodeStructureChanged", SINGLE_NODE),
        ("reload", "()V"),
        ("reload", SINGLE_NODE),
    ] {
        f.declare_method(access, key, desc);
    }
    for (key, _) in FIRES {
        f.declare_method(PROTECTED | NATIVE, key, FIRE);
    }
}
