//! BasicTreeUI's layout cache and model observer factories.
use super::{tree_widget as tree, *};
pub const CACHE_TYPE: &str = "Ljavax/swing/tree/AbstractLayoutCache;";
pub const PROPERTY: &str = "javax/swing/plaf/basic/BasicTreeUI$PropertyChangeHandler";
pub const MODEL_PROPERTY: &str =
    "javax/swing/plaf/basic/BasicTreeUI$SelectionModelPropertyChangeHandler";
pub const MODEL: &str = "javax/swing/plaf/basic/BasicTreeUI$TreeModelHandler";
pub const SELECTION: &str = "javax/swing/plaf/basic/BasicTreeUI$TreeSelectionHandler";
pub const EXPANSION: &str = "javax/swing/plaf/basic/BasicTreeUI$TreeExpansionHandler";
pub const PROP_EVENT: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub const OBSERVERS: [(&str, &str, &str, &str); 5] = [
    (
        PROPERTY,
        "propertyChangeListener",
        "PropertyChangeListener",
        "java/beans/PropertyChangeListener",
    ),
    (
        MODEL_PROPERTY,
        "selectionModelPropertyChangeListener",
        "SelectionModelPropertyChangeListener",
        "java/beans/PropertyChangeListener",
    ),
    (
        MODEL,
        "treeModelListener",
        "TreeModelListener",
        path::TREE_LISTENER,
    ),
    (
        SELECTION,
        "treeSelectionListener",
        "TreeSelectionListener",
        tree_selection::PATH_LISTENER,
    ),
    (
        EXPANSION,
        "treeExpansionListener",
        "TreeExpansionListener",
        tree::EXPAND_LISTENER,
    ),
];
const METHODS: &[(&str, &str)] = &[
    ("completeUIInstall", "()V"),
    ("completeUIUninstall", "()V"),
    ("prepareForUIInstall", "()V"),
    ("prepareForUIUninstall", "()V"),
    ("configureLayoutCache", "()V"),
    ("updateCachedPreferredSize", "()V"),
    ("setModel", tree_cache::SET_MODEL),
    ("setSelectionModel", tree::SET_SELECTION),
    ("setLargeModel", "(Z)V"),
    ("setRootVisible", "(Z)V"),
    ("setShowsRootHandles", "(Z)V"),
    ("setRowHeight", "(I)V"),
    ("pathWasExpanded", tree::PATH_ARG),
    ("pathWasCollapsed", tree::PATH_ARG),
    ("updateExpandedDescendants", tree::PATH_ARG),
    ("updateLayoutCacheExpandedNodes", "()V"),
];
pub fn binding(n: &str) -> bool {
    OBSERVERS.iter().any(|&(ty, _, _, _)| ty == n)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == BASIC
            && (matches!(k, "installObservers" | "uninstallObservers" | "syncRoot")
                || METHODS.iter().any(|&(key, _)| k == key)
                || k.strip_prefix("create")
                    .is_some_and(|suffix| OBSERVERS.iter().any(|&(_, _, s, _)| s == suffix)))
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n != BASIC {
        let a = PUBLIC | NATIVE;
        f.interfaces
            .push(OBSERVERS.iter().find(|item| item.0 == n).unwrap().3.into());
        f.declare_method(a, "<init>", mouse::CTOR);
        f.declare_field(FINAL | SYNTHETIC, "this$0", mouse::OWNER);
        match n {
            PROPERTY | MODEL_PROPERTY => f.declare_method(a, "propertyChange", PROP_EVENT),
            MODEL => {
                for (_, key) in path::FIRES {
                    f.declare_method(a, key, path::CALLBACK);
                }
            }
            SELECTION => f.declare_method(a, "valueChanged", tree_selection::FIRE),
            _ => {
                for key in ["treeExpanded", "treeCollapsed"] {
                    f.declare_method(a, key, "(Ljavax/swing/event/TreeExpansionEvent;)V");
                }
            }
        }
        return;
    }
    for (field, desc) in [
        ("largeModel", "Z"),
        ("lastSelectedRow", "I"),
        ("nodeDimensions", tree_cache::DIM_TYPE),
        ("preferredSize", appearance::SIZE_TYPE),
        ("treeModel", tree_cache::MODEL_TYPE),
        ("treeSelectionModel", tree::SELECTION_TYPE),
        ("treeState", CACHE_TYPE),
    ] {
        f.declare_field(PROTECTED, field, desc);
    }
    for (_, field, suffix, ty) in OBSERVERS {
        f.declare_field(PRIVATE, field, &format!("L{ty};"));
        f.declare_method(
            PROTECTED | NATIVE,
            &format!("create{suffix}"),
            &format!("()L{ty};"),
        );
    }
    for &(k, d) in METHODS {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
    for k in ["installObservers", "uninstallObservers", "syncRoot"] {
        f.declare_method(PRIVATE | NATIVE, k, "()V");
    }
    f.declare_method(PRIVATE | NATIVE, "measureTree", appearance::READ_SIZE);
}
