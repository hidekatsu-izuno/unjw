use super::*;
pub(crate) const TABLE: &str = "javax/swing/table/DefaultTableModel";
pub(crate) const TABLE_BASE: &str = "javax/swing/table/AbstractTableModel";
pub(crate) const TABLE_EVENT: &str = "javax/swing/event/TableModelEvent";
pub(crate) const TABLE_LISTENER: &str = "javax/swing/event/TableModelListener";
pub(crate) const TABLE_ARRAY: &str = "[Ljavax/swing/event/TableModelListener;";
pub(crate) const TABLE_NODE: &str = "javax/swing/table/UnjwListener";
pub(crate) const CHANGED: &str = "(Ljavax/swing/event/TableModelEvent;)V";
pub(crate) const INIT: &str = "(Ljavax/swing/table/TableModel;IIII)V";
const MODEL: &str = "javax/swing/table/TableModel";
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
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
            f.declare_field(PRIVATE | TRANSIENT, "listeners", "Ljava/lang/Object;");
            for (key, desc) in [
                ("<init>", "()V"),
                (
                    "getTableModelListeners",
                    "()[Ljavax/swing/event/TableModelListener;",
                ),
                (
                    "getListeners",
                    "(Ljava/lang/Class;)[Ljava/util/EventListener;",
                ),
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
            f.super_class = Some(TABLE_BASE.into());
            f.declare_field(PRIVATE, "cells", "[Ljava/lang/Object;");
            for key in ["rows", "columns"] {
                f.declare_field(PRIVATE, key, "I");
            }
            for (key, desc) in [
                ("<init>", "()V"),
                ("<init>", "(II)V"),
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
        f.declare_method(access, "isCellEditable", "(II)Z");
        f.declare_method(access, "setValueAt", "(Ljava/lang/Object;II)V");
    }
    true
}
