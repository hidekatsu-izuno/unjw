use super::*;
pub mod navigation;
pub const TREE: &str = "javax/swing/tree/DefaultTreeModel";
pub const MUTABLE_NODE: &str = "javax/swing/tree/DefaultMutableTreeNode";
pub const TREE_NODE: &str = "javax/swing/tree/TreeNode";
pub const MUTABLE: &str = "javax/swing/tree/MutableTreeNode";
pub const PARENT: &str = "()Ljavax/swing/tree/TreeNode;";
pub const CHILD: &str = "(I)Ljavax/swing/tree/TreeNode;";
pub const INDEX: &str = "(Ljavax/swing/tree/TreeNode;)I";
pub const NODE_ARG: &str = "(Ljavax/swing/tree/MutableTreeNode;)V";
pub const INSERT: &str = "(Ljavax/swing/tree/MutableTreeNode;I)V";
const MODEL: &str = "javax/swing/tree/TreeModel";
pub(super) fn declare(f: &mut Definition, name: &str) -> bool {
    if navigation::binding(name) {
        navigation::declare(f, name);
        return true;
    }
    if matches!(name, MUTABLE_NODE | TREE) {
        navigation::declare(f, name);
    }
    let access = match name {
        MODEL | TREE_NODE | MUTABLE => {
            f.access |= ABSTRACT | INTERFACE;
            PUBLIC | ABSTRACT
        }
        TREE | MUTABLE_NODE => {
            f.interfaces.push("java/io/Serializable".into());
            PUBLIC | NATIVE
        }
        _ => return false,
    };
    if name == MUTABLE {
        f.interfaces.push(TREE_NODE.into());
    }
    if name == MUTABLE_NODE {
        f.interfaces
            .extend([MUTABLE.into(), "java/lang/Cloneable".into()]);
        for (key, desc) in [
            ("parent", "Ljavax/swing/tree/MutableTreeNode;"),
            ("children", "Ljava/util/Vector;"),
            ("userObject", "Ljava/lang/Object;"),
            ("allowsChildren", "Z"),
        ] {
            f.declare_field(PROTECTED, key, desc);
        }
        for (key, desc) in [
            ("<init>", "()V"),
            ("<init>", "(Ljava/lang/Object;)V"),
            ("<init>", "(Ljava/lang/Object;Z)V"),
            ("getUserObject", "()Ljava/lang/Object;"),
            ("toString", "()Ljava/lang/String;"),
            ("add", NODE_ARG),
            ("isRoot", "()Z"),
            ("isNodeAncestor", "(Ljavax/swing/tree/TreeNode;)Z"),
            ("removeAllChildren", "()V"),
            ("setAllowsChildren", "(Z)V"),
        ] {
            f.declare_method(access, key, desc);
        }
    }
    if matches!(name, TREE_NODE | MUTABLE_NODE) {
        for (key, desc) in [
            ("getParent", PARENT),
            ("getChildAt", CHILD),
            ("getChildCount", "()I"),
            ("getIndex", INDEX),
            ("isLeaf", "()Z"),
            ("getAllowsChildren", "()Z"),
            ("children", "()Ljava/util/Enumeration;"),
        ] {
            f.declare_method(access, key, desc);
        }
    }
    if matches!(name, MUTABLE | MUTABLE_NODE) {
        for (key, desc) in [
            ("setParent", NODE_ARG),
            ("setUserObject", "(Ljava/lang/Object;)V"),
            ("removeFromParent", "()V"),
            ("remove", NODE_ARG),
            ("remove", "(I)V"),
            ("insert", INSERT),
        ] {
            f.declare_method(access, key, desc);
        }
    }
    if name == TREE {
        f.interfaces.push(MODEL.into());
        f.declare_field(PROTECTED, "root", "Ljavax/swing/tree/TreeNode;");
        f.declare_field(PROTECTED, "asksAllowsChildren", "Z");
        for (key, desc) in [
            ("<init>", "(Ljavax/swing/tree/TreeNode;)V"),
            ("<init>", "(Ljavax/swing/tree/TreeNode;Z)V"),
            ("setRoot", "(Ljavax/swing/tree/TreeNode;)V"),
            ("asksAllowsChildren", "()Z"),
            ("setAsksAllowsChildren", "(Z)V"),
            (
                "insertNodeInto",
                "(Ljavax/swing/tree/MutableTreeNode;Ljavax/swing/tree/MutableTreeNode;I)V",
            ),
            ("removeNodeFromParent", NODE_ARG),
        ] {
            f.declare_method(access, key, desc);
        }
    }
    if matches!(name, TREE | MODEL) {
        super::path::model(f, access);
        for (key, desc) in [
            ("getRoot", "()Ljava/lang/Object;"),
            ("getChild", "(Ljava/lang/Object;I)Ljava/lang/Object;"),
            ("getChildCount", "(Ljava/lang/Object;)I"),
            ("getIndexOfChild", "(Ljava/lang/Object;Ljava/lang/Object;)I"),
            ("isLeaf", "(Ljava/lang/Object;)Z"),
        ] {
            f.declare_method(access, key, desc);
        }
    }
    true
}
