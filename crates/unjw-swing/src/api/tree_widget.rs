pub mod access;
pub mod changes;
pub mod default_editor;
pub mod dynamic;
pub mod editing;
pub mod geometry;
pub mod renderer;
pub mod support;
use super::*;
use tree_selection::{FIRE, GET_PATH, GET_PATHS, MAP_ROWS, MAPPER, PATH_LISTENER};
pub const EXPAND_VETO: &str = "javax/swing/tree/ExpandVetoException";
pub const VETO_TYPE: &str = "Ljavax/swing/event/TreeExpansionEvent;";
pub const ADAPTER: &str = "javax/swing/JTree$PathAdapter";
pub const ADAPTER_TYPE: &str = "Ljavax/swing/JTree$PathAdapter;";
pub const ADAPTER_CTOR: &str = "(Ljavax/swing/JTree;)V";
pub const TREE_TYPE: &str = "Ljavax/swing/JTree;";
pub const SELECTION_TYPE: &str = "Ljavax/swing/tree/TreeSelectionModel;";
pub const GET_SELECTION: &str = "()Ljavax/swing/tree/TreeSelectionModel;";
pub const SET_SELECTION: &str = "(Ljavax/swing/tree/TreeSelectionModel;)V";
pub const PATH_ARG: &str = "(Ljavax/swing/tree/TreePath;)V";
pub const PATHS_ARG: &str = "([Ljavax/swing/tree/TreePath;)V";
pub const CHECK: &str = "(Ljavax/swing/tree/TreePath;)Z";
pub const ROW: &str = "(Ljavax/swing/tree/TreePath;)I";
pub const AT: &str = "(I)Ljavax/swing/tree/TreePath;";
pub const FROM_NODE: &str = "(Ljava/lang/Object;)Ljavax/swing/tree/TreePath;";
pub const SET_STATE: &str = "(Ljavax/swing/tree/TreePath;Z)V";
pub const BEFORE: &str = "(Ljavax/swing/tree/TreePath;Z)Z";
pub const BETWEEN: &str = "(II)[Ljavax/swing/tree/TreePath;";
pub const EXPAND_LISTENER: &str = "javax/swing/event/TreeExpansionListener";
pub const WILL_LISTENER: &str = "javax/swing/event/TreeWillExpandListener";
pub const TREE_API: &str = "javax/swing/tree/TreeModel";
pub const STATE_TYPE: &str = "Ljava/util/Hashtable;";
pub fn binding(name: &str) -> bool {
    matches!(
        name,
        dynamic::DYNAMIC | EXPAND_VETO | ADAPTER | changes::HANDLER | renderer::LABEL_RENDERER
    ) || default_editor::binding(name)
        || support::binding(name)
        || access::binding(name)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    if access::binding(name) {
        return access::declare(f, name);
    }
    if support::binding(name) {
        return support::declare(f, name);
    }
    if name == dynamic::DYNAMIC {
        return dynamic::node(f);
    }
    if name == EXPAND_VETO {
        f.super_class = Some("java/lang/Exception".into());
        f.declare_field(PROTECTED, "event", VETO_TYPE);
        f.declare_method(
            PUBLIC | NATIVE,
            "<init>",
            "(Ljavax/swing/event/TreeExpansionEvent;)V",
        );
        f.declare_method(
            PUBLIC | NATIVE,
            "<init>",
            "(Ljavax/swing/event/TreeExpansionEvent;Ljava/lang/String;)V",
        );
        return;
    }
    if name == renderer::LABEL_RENDERER {
        return renderer::label(f);
    }
    if default_editor::binding(name) {
        return default_editor::declare(f, name);
    }
    if name == changes::HANDLER {
        return changes::handler(f);
    }
    f.interfaces.extend([MAPPER.into(), PATH_LISTENER.into()]);
    editing::adapter(f);
    f.declare_field(FINAL, "tree", TREE_TYPE);
    f.declare_method(NATIVE, "<init>", ADAPTER_CTOR);
    f.declare_method(PUBLIC | NATIVE, "getRowsForPaths", MAP_ROWS);
    f.declare_method(PUBLIC | NATIVE, "valueChanged", FIRE);
}
pub(super) fn tree(f: &mut Definition) {
    super::tree_ui::tree(f);
    changes::tree(f);
    dynamic::tree(f);
    editing::tree(f);
    renderer::tree(f);
    geometry::tree(f);
    support::tree(f);
    table_access::accessor(f);
    let a = PUBLIC | NATIVE;
    f.declare_field(PRIVATE, "adapter", ADAPTER_TYPE);
    f.declare_field(PRIVATE, "expandedState", STATE_TYPE);
    f.declare_field(PROTECTED, "selectionModel", SELECTION_TYPE);
    for key in ["anchorPath", "leadPath"] {
        f.declare_field(PRIVATE, key, path::PATH_TYPE);
    }
    for (field, k, ty) in [
        ("expandsSelectedPaths", "ExpandsSelectedPaths", "Z"),
        ("scrollsOnExpand", "ScrollsOnExpand", "Z"),
        ("toggleClickCount", "ToggleClickCount", "I"),
        ("visibleRowCount", "VisibleRowCount", "I"),
        ("showsRootHandles", "ShowsRootHandles", "Z"),
    ] {
        f.declare_field(PROTECTED, field, ty);
        f.declare_method(a, &format!("set{k}"), &format!("({ty})V"));
        f.declare_method(a, &format!("get{k}"), &format!("(){ty}"));
    }
    f.declare_method(PRIVATE | STATIC | NATIVE, "rootPath", FROM_NODE);
    f.declare_method(NATIVE, "restoreRoot", "()V");
    for (k, d) in [
        ("initPaths", "()V"),
        ("beforeExpansion", BEFORE),
        ("afterExpansion", SET_STATE),
    ] {
        f.declare_method(PRIVATE | NATIVE, k, d);
    }
    for (k, d) in [
        ("setExpandedState", SET_STATE),
        ("clearToggledPaths", "()V"),
        ("getPathBetweenRows", BETWEEN),
        ("fireValueChanged", FIRE),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
    for (k, d) in [
        ("getRowCount", "()I"),
        ("getPathForRow", AT),
        ("getRowForPath", ROW),
        ("isExpanded", CHECK),
        ("isExpanded", "(I)Z"),
        ("isCollapsed", CHECK),
        ("isCollapsed", "(I)Z"),
        ("isVisible", CHECK),
        ("makeVisible", PATH_ARG),
        ("hasBeenExpanded", CHECK),
        ("expandRow", "(I)V"),
        ("expandPath", PATH_ARG),
        ("collapseRow", "(I)V"),
        ("collapsePath", PATH_ARG),
        ("getSelectionModel", GET_SELECTION),
        ("setSelectionModel", SET_SELECTION),
        ("getSelectionCount", "()I"),
        ("isSelectionEmpty", "()Z"),
        ("clearSelection", "()V"),
        ("getSelectionPath", GET_PATH),
        ("getSelectionPaths", GET_PATHS),
        ("getSelectionRows", "()[I"),
        ("getLeadSelectionPath", GET_PATH),
        ("getAnchorSelectionPath", GET_PATH),
        ("setLeadSelectionPath", PATH_ARG),
        ("setAnchorSelectionPath", PATH_ARG),
        ("getMinSelectionRow", "()I"),
        ("getMaxSelectionRow", "()I"),
        ("getLeadSelectionRow", "()I"),
        ("isRowSelected", "(I)Z"),
        ("isPathSelected", CHECK),
        ("getLastSelectedPathComponent", "()Ljava/lang/Object;"),
        ("fireTreeExpanded", PATH_ARG),
        ("fireTreeCollapsed", PATH_ARG),
        ("fireTreeWillExpand", PATH_ARG),
        ("fireTreeWillCollapse", PATH_ARG),
    ] {
        f.declare_method(a, k, d);
    }
    for op in ["set", "add", "remove"] {
        for (suffix, d) in [
            ("Path", PATH_ARG),
            ("Paths", PATHS_ARG),
            ("Row", "(I)V"),
            ("Rows", "([I)V"),
            ("Interval", "(II)V"),
        ] {
            f.declare_method(a, &format!("{op}Selection{suffix}"), d);
        }
    }
    for ty in [PATH_LISTENER, EXPAND_LISTENER, WILL_LISTENER] {
        let name = ty.rsplit('/').next().unwrap();
        for op in ["add", "remove"] {
            f.declare_method(a, &format!("{op}{name}"), &format!("(L{ty};)V"));
        }
        f.declare_method(a, &format!("get{name}s"), &format!("()[L{ty};"));
    }
}
