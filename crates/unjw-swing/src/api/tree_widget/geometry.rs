use super::*;
pub const GET_BOUNDS: &str = "(Ljavax/swing/tree/TreePath;)Ljava/awt/Rectangle;";
pub const ROW_BOUNDS: &str = "(I)Ljava/awt/Rectangle;";
pub const FIND_PATH: &str = "(II)Ljavax/swing/tree/TreePath;";
pub const MEASURE: &str = "(Ljavax/swing/tree/TreePath;I)Ljava/awt/Dimension;";
pub fn binding_key(k: &str) -> bool {
    matches!(
        k,
        "setRowHeight"
            | "getRowHeight"
            | "isFixedRowHeight"
            | "getPathBounds"
            | "getRowBounds"
            | "measureRowBounds"
            | "getPathForLocation"
            | "getRowForLocation"
            | "getClosestPathForLocation"
            | "getClosestRowForLocation"
            | "scrollPathToVisible"
            | "scrollRowToVisible"
            | "measurePath"
    )
}
pub(super) fn tree(f: &mut Definition) {
    f.declare_field(PROTECTED, "rowHeight", "I");
    f.declare_method(PRIVATE | NATIVE, "measurePath", MEASURE);
    f.declare_method(PRIVATE | NATIVE, "measureRowBounds", ROW_BOUNDS);
    for (k, d) in [
        ("getRowHeight", "()I"),
        ("setRowHeight", "(I)V"),
        ("isFixedRowHeight", "()Z"),
        ("getPathBounds", GET_BOUNDS),
        ("getRowBounds", ROW_BOUNDS),
        ("getClosestPathForLocation", FIND_PATH),
        ("getPathForLocation", FIND_PATH),
        ("getClosestRowForLocation", "(II)I"),
        ("getRowForLocation", "(II)I"),
        ("scrollPathToVisible", PATH_ARG),
        ("scrollRowToVisible", "(I)V"),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
