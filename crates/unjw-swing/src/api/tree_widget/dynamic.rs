use super::*;
pub const DYNAMIC: &str = "javax/swing/JTree$DynamicUtilTreeNode";
pub const CREATE_MODEL: &str = "(Ljava/lang/Object;)Ljavax/swing/tree/TreeModel;";
pub const CREATE_CHILDREN: &str = "(Ljavax/swing/tree/DefaultMutableTreeNode;Ljava/lang/Object;)V";
pub const ADD_CHILD: &str =
    "(Ljavax/swing/tree/DefaultMutableTreeNode;Ljava/lang/Object;Ljava/lang/Object;)V";
pub const NODE_INIT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
const CONSTRUCTORS: [&str; 3] = [
    "([Ljava/lang/Object;)V",
    "(Ljava/util/Vector;)V",
    "(Ljava/util/Hashtable;)V",
];
pub fn constructor(d: &str) -> bool {
    CONSTRUCTORS.contains(&d)
}
pub(super) fn tree(f: &mut Definition) {
    for d in CONSTRUCTORS {
        f.declare_method(PUBLIC | NATIVE, "<init>", d);
    }
    f.declare_method(PROTECTED | STATIC | NATIVE, "createTreeModel", CREATE_MODEL);
}
pub(super) fn node(f: &mut Definition) {
    f.super_class = Some(tree::MUTABLE_NODE.into());
    for (key, d) in [
        ("hasChildren", "Z"),
        ("loadedChildren", "Z"),
        ("childValue", "Ljava/lang/Object;"),
    ] {
        f.declare_field(PROTECTED, key, d);
    }
    f.declare_method(PUBLIC | STATIC | NATIVE, "createChildren", CREATE_CHILDREN);
    f.declare_method(PRIVATE | STATIC | NATIVE, "addChild", ADD_CHILD);
    f.declare_method(PROTECTED | NATIVE, "loadChildren", "()V");
    for (key, d) in [
        ("<init>", NODE_INIT),
        ("isLeaf", "()Z"),
        ("getChildCount", "()I"),
        ("getChildAt", tree::CHILD),
        ("children", "()Ljava/util/Enumeration;"),
    ] {
        f.declare_method(PUBLIC | NATIVE, key, d);
    }
}
