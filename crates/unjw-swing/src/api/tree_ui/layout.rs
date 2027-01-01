//! BasicTreeUI's protected layout methods and renderer-backed node dimensions.
use super::*;
pub const NODE: &str = "javax/swing/plaf/basic/BasicTreeUI$NodeDimensionsHandler";
pub const READ_CACHE: &str = "()Ljavax/swing/tree/AbstractLayoutCache;";
pub const LAST: &str = "(Ljavax/swing/tree/TreePath;)Ljavax/swing/tree/TreePath;";
const METHODS: &[(&str, &str)] = &[
    ("createLayoutCache", READ_CACHE),
    ("createNodeDimensions", tree_cache::GET_DIM),
    ("getRowHeight", "()I"),
    ("getShowsRootHandles", "()Z"),
    ("isRootVisible", "()Z"),
    ("isEditable", "()Z"),
    ("isLargeModel", "()Z"),
    ("getCellEditor", tree_widget::editing::READ_EDITOR),
    ("getCellRenderer", tree_widget::renderer::READ_RENDERER),
    ("getSelectionModel", tree_widget::GET_SELECTION),
    ("getModel", tree_cache::GET_MODEL),
    ("isLeaf", "(I)Z"),
    ("getLastChildPath", LAST),
    ("ensureRowsAreVisible", "(II)V"),
    ("getLeadSelectionRow", "()I"),
    ("updateLeadSelectionRow", "()V"),
    ("updateDepthOffset", "()V"),
];
pub fn handles(n: &str, k: &str) -> bool {
    n == NODE || n == BASIC && METHODS.iter().any(|&(name, _)| name == k)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == NODE {
        f.super_class = Some(tree_cache::DIMENSIONS.into());
        f.declare_field(FINAL | SYNTHETIC, "this$0", mouse::OWNER);
        f.declare_method(PUBLIC | NATIVE, "<init>", mouse::CTOR);
        f.declare_method(PUBLIC | NATIVE, "getNodeDimensions", tree_cache::MEASURE);
        f.declare_method(PROTECTED | NATIVE, "getRowX", "(II)I");
    } else {
        f.declare_field(PROTECTED, "depthOffset", "I");
        f.declare_field(PROTECTED, "editingComponent", "Ljava/awt/Component;");
        f.declare_field(PROTECTED, "editingRow", "I");
        f.declare_field(PRIVATE, "leadRow", "I");
        for &(k, d) in METHODS {
            f.declare_method(PROTECTED | NATIVE, k, d);
        }
    }
}
