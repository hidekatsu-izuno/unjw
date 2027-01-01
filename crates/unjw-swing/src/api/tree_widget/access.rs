use super::*;
use crate::api::{accessible as ax, table_access as a};
pub const ROOT: &str = "javax/swing/JTree$AccessibleJTree";
pub const NODE: &str = "javax/swing/JTree$AccessibleJTree$AccessibleJTreeNode";
pub const ROOT_TYPE: &str = "Ljavax/swing/JTree$AccessibleJTree;";
pub const INIT: &str = "(Ljavax/swing/JTree$AccessibleJTree;Ljavax/swing/JTree;Ljavax/swing/tree/TreePath;Ljavax/accessibility/Accessible;)V";
pub const ACTION: &str = "javax/accessibility/AccessibleAction";
pub const ACTION_GET: &str = "()Ljavax/accessibility/AccessibleAction;";
pub const POINT: &str = "()Ljava/awt/Point;";
pub const ACTIVE: &str = "(Ljavax/swing/tree/TreePath;Ljavax/swing/tree/TreePath;)V";
pub fn binding(n: &str) -> bool {
    matches!(n, ROOT | NODE)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let public = PUBLIC | NATIVE;
    f.interfaces
        .push("javax/accessibility/AccessibleSelection".into());
    f.declare_field(PRIVATE | FINAL, "tree", TREE_TYPE);
    f.declare_method(NATIVE, "getChildTreePath", AT);
    for (k, d) in [
        ("getAccessibleAt", jlist::HIT),
        ("getAccessibleIndexInParent", "()I"),
        ("getAccessibleSelectionCount", "()I"),
        ("getAccessibleSelection", a::CHILD),
        ("isAccessibleChildSelected", "(I)Z"),
        ("addAccessibleSelection", "(I)V"),
        ("removeAccessibleSelection", "(I)V"),
        ("clearAccessibleSelection", "()V"),
        ("selectAllAccessibleSelection", "()V"),
    ] {
        f.declare_method(public, k, d);
    }
    if n == ROOT {
        f.super_class = Some(ax::BASE_CONTEXT.into());
        f.interfaces
            .extend([PATH_LISTENER, path::TREE_LISTENER, EXPAND_LISTENER].map(String::from));
        f.declare_method(public, "<init>", ADAPTER_CTOR);
        f.declare_method(NATIVE, "fireActiveDescendantPropertyChange", ACTIVE);
        for (k, d) in [
            ("getAccessibleChildrenCount", "()I"),
            ("getAccessibleChild", a::CHILD),
            ("getAccessibleRole", ax::ROLE_GET),
            ("getAccessibleSelection", a::GET_SEL),
            ("valueChanged", FIRE),
            ("treeCollapsed", "(Ljavax/swing/event/TreeExpansionEvent;)V"),
            ("treeExpanded", "(Ljavax/swing/event/TreeExpansionEvent;)V"),
            ("fireVisibleDataPropertyChange", "()V"),
        ] {
            f.declare_method(public, k, d);
        }
        for (_, k) in path::FIRES {
            f.declare_method(public, k, path::CALLBACK);
        }
    } else {
        f.super_class = Some(a::CTX.into());
        f.interfaces.extend(
            [
                a::ACCESSIBLE,
                "javax/accessibility/AccessibleComponent",
                ACTION,
            ]
            .map(String::from),
        );
        for (k, t) in [
            ("outer", ROOT_TYPE),
            ("treeModel", views::TREE_MODEL),
            ("path", path::PATH_TYPE),
            ("obj", "Ljava/lang/Object;"),
            ("isLeaf", "Z"),
            ("parent", a::ACCESS_TYPE),
        ] {
            f.declare_field(PRIVATE, k, t);
        }
        f.declare_method(public, "<init>", INIT);
        f.declare_method(NATIVE, "getCurrentComponent", a::GET_AWT);
        f.declare_method(NATIVE, "getCurrentAccessibleContext", ax::CONTEXT_GET);
        f.declare_method(PROTECTED | NATIVE, "getLocationInJTree", POINT);
        for &(k, d) in jlist::DELEGATED.iter().chain(jlist::APPEARANCE) {
            if k != "getAccessibleIcon" {
                f.declare_method(public, k, d);
            }
        }
        for (k, d) in [
            ("getAccessibleContext", ax::CONTEXT_GET),
            ("getAccessibleStateSet", jlist::STATES),
            ("getAccessibleComponent", a::GET_AC),
            ("getAccessibleParent", a::GET_ACCESS),
            ("getAccessibleAction", ACTION_GET),
            ("getAccessibleActionCount", "()I"),
            ("getAccessibleActionDescription", "(I)Ljava/lang/String;"),
            ("doAccessibleAction", "(I)Z"),
            ("isVisible", "()Z"),
            ("isShowing", "()Z"),
            ("setVisible", "(Z)V"),
            ("getBounds", "()Ljava/awt/Rectangle;"),
            ("getLocation", POINT),
            ("getLocationOnScreen", POINT),
            ("setLocation", "(Ljava/awt/Point;)V"),
            ("getSize", "()Ljava/awt/Dimension;"),
        ] {
            f.declare_method(public, k, d);
        }
    }
}
