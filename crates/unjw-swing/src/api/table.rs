use super::*;
pub const TABLE: &str = "javax/swing/table/DefaultTableModel";
pub const TABLE_BASE: &str = "javax/swing/table/AbstractTableModel";
pub const TABLE_EVENT: &str = "javax/swing/event/TableModelEvent";
pub const TABLE_LISTENER: &str = "javax/swing/event/TableModelListener";
pub const TABLE_ARRAY: &str = "[Ljavax/swing/event/TableModelListener;";
pub const TABLE_NODE: &str = "javax/swing/table/UnjwListener";
pub const CHANGED: &str = "(Ljavax/swing/event/TableModelEvent;)V";
pub const INIT: &str = "(Ljavax/swing/table/TableModel;IIII)V";
const MODEL: &str = "javax/swing/table/TableModel";
pub(super) fn declare(f: &mut Definition, name: &str) -> bool {
    let access = if matches!(name, MODEL | TABLE_LISTENER) {
        f.access |= ABSTRACT | INTERFACE;
        PUBLIC | ABSTRACT
    } else {
        PUBLIC | NATIVE
    };
    match name {
        MODEL => {}
        TABLE_BASE => {
            f.access |= ABSTRACT;
            f.interfaces
                .extend([MODEL.into(), "java/io/Serializable".into()]);
            f.declare_field(PROTECTED, "listenerList", component_events::LISTENER_TYPE);
            f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
            for (key, desc) in [
                (
                    "getTableModelListeners",
                    "()[Ljavax/swing/event/TableModelListener;",
                ),
                (
                    "getListeners",
                    "(Ljava/lang/Class;)[Ljava/util/EventListener;",
                ),
                ("findColumn", "(Ljava/lang/String;)I"),
                ("fireTableChanged", CHANGED),
                ("fireTableCellUpdated", "(II)V"),
                ("fireTableRowsUpdated", "(II)V"),
                ("fireTableRowsInserted", "(II)V"),
                ("fireTableRowsDeleted", "(II)V"),
                ("fireTableDataChanged", "()V"),
                ("fireTableStructureChanged", "()V"),
            ] {
                f.declare_method(access, key, desc);
            }
        }
        TABLE => {
            f.interfaces.push("java/io/Serializable".into());
            f.super_class = Some(TABLE_BASE.into());
            for key in ["dataVector", "columnIdentifiers"] {
                f.declare_field(PROTECTED, key, "Ljava/util/Vector;");
            }
            for d in [
                "([Ljava/lang/Object;)Ljava/util/Vector;",
                "([[Ljava/lang/Object;)Ljava/util/Vector;",
            ] {
                f.declare_method(PROTECTED | STATIC | NATIVE, "convertToVector", d);
            }
            f.declare_method(PRIVATE | NATIVE, "normalizeRows", "(II)V");
            for (key, desc) in [
                ("<init>", "(Ljava/util/Vector;I)V"),
                ("<init>", "(Ljava/util/Vector;Ljava/util/Vector;)V"),
                ("setDataVector", "(Ljava/util/Vector;Ljava/util/Vector;)V"),
                ("getDataVector", "()Ljava/util/Vector;"),
                ("newRowsAdded", CHANGED),
                ("newDataAvailable", CHANGED),
                ("rowsRemoved", CHANGED),
                ("addRow", "(Ljava/util/Vector;)V"),
                ("insertRow", "(ILjava/util/Vector;)V"),
                ("addColumn", "(Ljava/lang/Object;Ljava/util/Vector;)V"),
                ("setColumnIdentifiers", "(Ljava/util/Vector;)V"),
                ("<init>", "()V"),
                ("<init>", "(II)V"),
                ("<init>", "([Ljava/lang/Object;I)V"),
                ("<init>", "([[Ljava/lang/Object;[Ljava/lang/Object;)V"),
                (
                    "setDataVector",
                    "([[Ljava/lang/Object;[Ljava/lang/Object;)V",
                ),
                ("setColumnIdentifiers", "([Ljava/lang/Object;)V"),
                ("addColumn", "(Ljava/lang/Object;)V"),
                ("addColumn", "(Ljava/lang/Object;[Ljava/lang/Object;)V"),
                ("setRowCount", "(I)V"),
                ("setNumRows", "(I)V"),
                ("setColumnCount", "(I)V"),
                ("addRow", "([Ljava/lang/Object;)V"),
                ("insertRow", "(I[Ljava/lang/Object;)V"),
                ("removeRow", "(I)V"),
                ("moveRow", "(III)V"),
            ] {
                f.declare_method(access, key, desc);
            }
        }
        TABLE_LISTENER => {
            f.interfaces.push("java/util/EventListener".into());
            f.declare_method(access, "tableChanged", CHANGED);
        }
        TABLE_EVENT => {
            f.super_class = Some("java/util/EventObject".into());
            for desc in [
                "(Ljavax/swing/table/TableModel;)V",
                "(Ljavax/swing/table/TableModel;I)V",
                "(Ljavax/swing/table/TableModel;II)V",
                "(Ljavax/swing/table/TableModel;III)V",
                INIT,
            ] {
                f.declare_method(access, "<init>", desc);
            }
            for (key, getter) in [
                ("firstRow", "getFirstRow"),
                ("lastRow", "getLastRow"),
                ("column", "getColumn"),
                ("type", "getType"),
            ] {
                f.declare_field(PROTECTED, key, "I");
                f.declare_method(access, getter, "()I");
            }
        }
        _ => return false,
    }
    if matches!(name, MODEL | TABLE_BASE) {
        f.declare_method(access, "getColumnClass", "(I)Ljava/lang/Class;");
        for key in ["addTableModelListener", "removeTableModelListener"] {
            f.declare_method(access, key, "(Ljavax/swing/event/TableModelListener;)V");
        }
    }
    if matches!(name, MODEL | TABLE) {
        for (key, desc) in [
            ("getRowCount", "()I"),
            ("getColumnCount", "()I"),
            ("getValueAt", "(II)Ljava/lang/Object;"),
        ] {
            f.declare_method(access, key, desc);
        }
    }
    if matches!(name, MODEL | TABLE | TABLE_BASE) {
        f.declare_method(access, "getColumnName", "(I)Ljava/lang/String;");
        f.declare_method(access, "isCellEditable", "(II)Z");
        f.declare_method(access, "setValueAt", "(Ljava/lang/Object;II)V");
    }
    true
}
