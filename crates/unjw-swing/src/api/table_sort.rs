use super::*;
pub const GET: &str = "()Ljavax/swing/RowSorter;";
pub const SET: &str = "(Ljavax/swing/RowSorter;)V";
pub const SORT_TYPE: &str = "Ljavax/swing/RowSorter;";
pub const NOTIFY_MODEL: &str = "(Ljavax/swing/event/TableModelEvent;)[I";
pub const CHANGE: &str = "(Ljavax/swing/event/RowSorterEvent;Ljavax/swing/event/TableModelEvent;)V";
pub const RESTORE: &str = "([I)V";
pub const SELECT: &str = "Ljavax/swing/ListSelectionModel;";
pub const LISTEN: &str = "(Ljavax/swing/event/RowSorterListener;)V";
pub const MODEL: &str = "()Ljavax/swing/table/TableModel;";
const METHODS: &[(&str, &str)] = &[
    ("getRowCount", "()I"),
    ("convertRowIndexToModel", "(I)I"),
    ("convertRowIndexToView", "(I)I"),
    ("getAutoCreateRowSorter", "()Z"),
    ("setAutoCreateRowSorter", "(Z)V"),
    ("getUpdateSelectionOnSort", "()Z"),
    ("setUpdateSelectionOnSort", "(Z)V"),
    ("getRowSorter", GET),
    ("setRowSorter", SET),
    ("sorterChanged", sorter::NOTIFY),
];
const PRIVATE_METHODS: &[(&str, &str)] = &[
    ("processSortChange", CHANGE),
    ("notifyRowSorter", NOTIFY_MODEL),
    ("restoreSortedSelection", RESTORE),
    ("installRowSorter", "()V"),
];
pub fn handles(key: &str) -> bool {
    METHODS
        .iter()
        .chain(PRIVATE_METHODS)
        .any(|&(k, _)| k == key)
}
pub(super) fn declare(f: &mut Definition) {
    f.interfaces.push(sorter::SORT_LISTENER.into());
    f.declare_field(PRIVATE, "rowSorter", SORT_TYPE);
    f.declare_field(PRIVATE, "savedModelRows", "[I");
    for key in [
        "autoCreateRowSorter",
        "updateSelectionOnSort",
        "syncingSorter",
    ] {
        f.declare_field(PRIVATE, key, "Z");
    }
    for &(k, d) in METHODS {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for &(k, d) in PRIVATE_METHODS {
        f.declare_method(PRIVATE | NATIVE, k, d);
    }
}
