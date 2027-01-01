use super::*;
pub const PRE: &str = "javax/swing/tree/DefaultMutableTreeNode$PreorderEnumeration";
pub const POST: &str = "javax/swing/tree/DefaultMutableTreeNode$PostorderEnumeration";
pub const BREADTH: &str = "javax/swing/tree/DefaultMutableTreeNode$BreadthFirstEnumeration";
pub const ROUTE: &str = "javax/swing/tree/DefaultMutableTreeNode$PathBetweenNodesEnumeration";
pub const ITER: &str = "java/util/Enumeration";
pub const ENUM_TYPE: &str = "Ljava/util/Enumeration;";
pub const ENUM: &str = "()Ljava/util/Enumeration;";
pub const NODE: &str = "Ljavax/swing/tree/TreeNode;";
pub const NEXT: &str = "()Ljavax/swing/tree/DefaultMutableTreeNode;";
pub const TEST: &str = "(Ljavax/swing/tree/TreeNode;)Z";
pub const RELATIVE: &str = "(Ljavax/swing/tree/TreeNode;)Ljavax/swing/tree/TreeNode;";
pub const RELATION: &str = "(Ljavax/swing/tree/DefaultMutableTreeNode;)Z";
pub const PATH: &str = "()[Ljavax/swing/tree/TreeNode;";
pub const PATH_TO_ROOT: &str = "(Ljavax/swing/tree/TreeNode;I)[Ljavax/swing/tree/TreeNode;";
pub const FROM: &str = "(Ljavax/swing/tree/TreeNode;)V";
pub const BETWEEN: &str = "(Ljavax/swing/tree/TreeNode;Ljavax/swing/tree/TreeNode;)V";
pub const VECTOR_TYPE: &str = "Ljava/util/Vector;";
pub const OBJ: &str = "()Ljava/lang/Object;";
const PUBLIC_API: &[(&str, &str)] = &[
    ("getRoot", PARENT),
    ("getDepth", "()I"),
    ("getLevel", "()I"),
    ("getPath", PATH),
    ("getUserObjectPath", "()[Ljava/lang/Object;"),
    ("getSiblingCount", "()I"),
    ("getLeafCount", "()I"),
    ("isNodeDescendant", RELATION),
    ("isNodeChild", TEST),
    ("isNodeSibling", TEST),
    ("isNodeRelated", RELATION),
    (
        "getSharedAncestor",
        "(Ljavax/swing/tree/DefaultMutableTreeNode;)Ljavax/swing/tree/TreeNode;",
    ),
    ("getFirstChild", PARENT),
    ("getLastChild", PARENT),
    ("getChildAfter", RELATIVE),
    ("getChildBefore", RELATIVE),
    ("getNextSibling", NEXT),
    ("getPreviousSibling", NEXT),
    ("getFirstLeaf", NEXT),
    ("getLastLeaf", NEXT),
    ("getNextLeaf", NEXT),
    ("getPreviousLeaf", NEXT),
    ("getNextNode", NEXT),
    ("getPreviousNode", NEXT),
    ("preorderEnumeration", ENUM),
    ("postorderEnumeration", ENUM),
    ("depthFirstEnumeration", ENUM),
    ("breadthFirstEnumeration", ENUM),
    (
        "pathFromAncestorEnumeration",
        "(Ljavax/swing/tree/TreeNode;)Ljava/util/Enumeration;",
    ),
    ("clone", OBJ),
];
pub fn binding(name: &str) -> bool {
    matches!(name, PRE | POST | BREADTH | ROUTE)
}
pub fn handles(name: &str, k: &str) -> bool {
    binding(name)
        || matches!(name, TREE | MUTABLE_NODE) && k == "getPathToRoot"
        || name == MUTABLE_NODE && (k == "<clinit>" || PUBLIC_API.iter().any(|&(key, _)| key == k))
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == MUTABLE_NODE || name == TREE {
        f.declare_method(PROTECTED | NATIVE, "getPathToRoot", PATH_TO_ROOT);
        if name == MUTABLE_NODE {
            f.declare_field(PUBLIC | STATIC | FINAL, "EMPTY_ENUMERATION", ENUM_TYPE);
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            for &(key, d) in PUBLIC_API {
                f.declare_method(a, key, d);
            }
        }
        return;
    }
    f.access = FINAL;
    f.interfaces.push(ITER.into());
    f.declare_method(a, "<init>", if name == ROUTE { BETWEEN } else { FROM });
    f.declare_method(a, "hasMoreElements", "()Z");
    f.declare_method(a, "nextElement", PARENT);
    f.declare_method(a | SYNTHETIC | BRIDGE, "nextElement", OBJ);
    if name == POST {
        f.declare_field(PRIVATE, "root", NODE);
        for key in ["children", "subtree"] {
            f.declare_field(PRIVATE, key, ENUM_TYPE);
        }
    } else {
        f.declare_field(PRIVATE | FINAL, "pending", VECTOR_TYPE);
    }
}
