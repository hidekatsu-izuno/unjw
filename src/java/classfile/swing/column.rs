use super::*;
pub(crate) const COLUMN: &str = "javax/swing/table/TableColumn";
pub(crate) const COLUMNS: &str = "javax/swing/table/DefaultTableColumnModel";
pub(crate) const COLUMN_MODEL: &str = "javax/swing/table/TableColumnModel";
pub(crate) const COLUMN_EVENT: &str = "javax/swing/event/TableColumnModelEvent";
pub(crate) const COLUMN_LISTENER: &str = "javax/swing/event/TableColumnModelListener";
pub(crate) const COLUMN_CHANGE: &str = "(Ljavax/swing/event/TableColumnModelEvent;)V";
pub(crate) const COLUMN_INIT: &str = "(Ljavax/swing/table/TableColumnModel;II)V";
pub(crate) const RENDERER: &str = "javax/swing/table/TableCellRenderer";
pub(crate) const EDITOR: &str = "javax/swing/table/TableCellEditor";
pub(crate) const CELL: &str = "javax/swing/CellEditor";
pub(crate) const PROPS: &str = "java/beans/PropertyChangeSupport";
pub(crate) const PROPS_TY: &str = "Ljava/beans/PropertyChangeSupport;";
pub(crate) const PROPERTY_CALLBACK: &str = "(Ljava/beans/PropertyChangeListener;)V";
pub(crate) const PROPERTY_LIST: &str = "()[Ljava/beans/PropertyChangeListener;";
pub(crate) const WIDTHS: [&str; 4] = ["width", "preferredWidth", "minWidth", "maxWidth"];
pub(crate) const COLUMN_PROPERTIES: [(&str, &str, &str); 11] = [
    ("ModelIndex", "modelIndex", "I"),
    ("Identifier", "identifier", "Ljava/lang/Object;"),
    ("HeaderValue", "headerValue", "Ljava/lang/Object;"),
    (
        "HeaderRenderer",
        "headerRenderer",
        "Ljavax/swing/table/TableCellRenderer;",
    ),
    (
        "CellRenderer",
        "cellRenderer",
        "Ljavax/swing/table/TableCellRenderer;",
    ),
    (
        "CellEditor",
        "cellEditor",
        "Ljavax/swing/table/TableCellEditor;",
    ),
    ("Resizable", "isResizable", "Z"),
    ("Width", "width", "I"),
    ("PreferredWidth", "preferredWidth", "I"),
    ("MinWidth", "minWidth", "I"),
    ("MaxWidth", "maxWidth", "I"),
];
pub(crate) const SELECT_TY: &str = "Ljavax/swing/ListSelectionModel;";
pub(crate) const COL_GET: &str = "(I)Ljavax/swing/table/TableColumn;";
pub(crate) const COL_ARG: &str = "(Ljavax/swing/table/TableColumn;)V";
pub(crate) fn binding(name: &str) -> bool {
    matches!(name, COLUMN | COLUMNS)
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let a = if matches!(name, COLUMN_MODEL | RENDERER | EDITOR | CELL) {
        f.access |= INTERFACE | ABSTRACT;
        PUBLIC | ABSTRACT
    } else {
        PUBLIC | NATIVE
    };
    match name {
        COLUMN => {
            for (k, v) in [
                ("COLUMN_WIDTH_PROPERTY", "columWidth"),
                ("HEADER_VALUE_PROPERTY", "headerValue"),
                ("HEADER_RENDERER_PROPERTY", "headerRenderer"),
                ("CELL_RENDERER_PROPERTY", "cellRenderer"),
            ] {
                string_constant(f, PUBLIC, k, v);
            }
            f.interfaces.push("java/io/Serializable".into());
            for desc in [
                "()V",
                "(I)V",
                "(II)V",
                "(IILjavax/swing/table/TableCellRenderer;Ljavax/swing/table/TableCellEditor;)V",
            ] {
                f.declare_method(a, "<init>", desc);
            }
            for (base, prop, ty) in COLUMN_PROPERTIES {
                f.declare_field(
                    if prop == "preferredWidth" {
                        PRIVATE
                    } else {
                        PROTECTED
                    },
                    prop,
                    ty,
                );
                f.declare_method(a, &format!("get{base}"), &format!("(){ty}"));
                f.declare_method(a, &format!("set{base}"), &format!("({ty})V"));
            }
            f.declare_field(PRIVATE, "changeSupport", PROPS_TY);
            f.declare_field(PROTECTED | TRANSIENT, "resizedPostingDisableCount", "I");
            for k in ["disableResizedPosting", "enableResizedPosting"] {
                f.declare_method(a, k, "()V");
            }
            for k in ["addPropertyChangeListener", "removePropertyChangeListener"] {
                f.declare_method(a, k, PROPERTY_CALLBACK);
            }
            f.declare_method(a, "getPropertyChangeListeners", PROPERTY_LIST);
        }
        CELL => {
            for (key, desc) in [
                ("getCellEditorValue", "()Ljava/lang/Object;"),
                ("isCellEditable", "(Ljava/util/EventObject;)Z"),
                ("shouldSelectCell", "(Ljava/util/EventObject;)Z"),
                ("stopCellEditing", "()Z"),
                ("cancelCellEditing", "()V"),
                (
                    "addCellEditorListener",
                    "(Ljavax/swing/event/CellEditorListener;)V",
                ),
                (
                    "removeCellEditorListener",
                    "(Ljavax/swing/event/CellEditorListener;)V",
                ),
            ] {
                f.declare_method(a, key, desc);
            }
        }
        EDITOR => {
            f.interfaces.push(CELL.into());
            f.declare_method(
                a,
                "getTableCellEditorComponent",
                "(Ljavax/swing/JTable;Ljava/lang/Object;ZII)Ljava/awt/Component;",
            );
        }
        RENDERER => f.declare_method(
            a,
            "getTableCellRendererComponent",
            "(Ljavax/swing/JTable;Ljava/lang/Object;ZZII)Ljava/awt/Component;",
        ),
        COLUMN_MODEL | COLUMNS => {
            if name == COLUMNS {
                f.interfaces.extend([
                    COLUMN_MODEL.into(),
                    "javax/swing/event/ListSelectionListener".into(),
                    "java/beans/PropertyChangeListener".into(),
                    "java/io/Serializable".into(),
                ]);
                for (prop, ty) in [
                    ("tableColumns", "Ljava/util/Vector;"),
                    ("selectionModel", SELECT_TY),
                    ("columnMargin", "I"),
                    ("columnSelectionAllowed", "Z"),
                    ("listenerList", "Ljavax/swing/event/EventListenerList;"),
                    ("totalColumnWidth", "I"),
                ] {
                    f.declare_field(PROTECTED, prop, ty);
                }
                f.declare_field(
                    PROTECTED | TRANSIENT,
                    "changeEvent",
                    "Ljavax/swing/event/ChangeEvent;",
                );
                f.declare_method(a, "<init>", "()V");
                for (key, desc) in [
                    (
                        "getColumnModelListeners",
                        "()[Ljavax/swing/event/TableColumnModelListener;",
                    ),
                    (
                        "getListeners",
                        "(Ljava/lang/Class;)[Ljava/util/EventListener;",
                    ),
                    ("propertyChange", "(Ljava/beans/PropertyChangeEvent;)V"),
                    ("valueChanged", selection::CHANGED_DESC),
                ] {
                    f.declare_method(a, key, desc);
                }
                for (key, desc) in [
                    ("fireColumnAdded", COLUMN_CHANGE),
                    ("fireColumnRemoved", COLUMN_CHANGE),
                    ("fireColumnMoved", COLUMN_CHANGE),
                    ("fireColumnMarginChanged", "()V"),
                    ("fireColumnSelectionChanged", selection::CHANGED_DESC),
                    ("createSelectionModel", "()Ljavax/swing/ListSelectionModel;"),
                    ("recalcWidthCache", "()V"),
                ] {
                    f.declare_method(PROTECTED | NATIVE, key, desc);
                }
            }
            for (key, desc) in [
                ("addColumn", COL_ARG),
                ("removeColumn", COL_ARG),
                ("moveColumn", "(II)V"),
                ("setColumnMargin", "(I)V"),
                ("getColumnCount", "()I"),
                ("getColumns", "()Ljava/util/Enumeration;"),
                ("getColumnIndex", "(Ljava/lang/Object;)I"),
                ("getColumn", COL_GET),
                ("getColumnMargin", "()I"),
                ("getColumnIndexAtX", "(I)I"),
                ("getTotalColumnWidth", "()I"),
                ("setSelectionModel", "(Ljavax/swing/ListSelectionModel;)V"),
                ("getSelectionModel", "()Ljavax/swing/ListSelectionModel;"),
                ("setColumnSelectionAllowed", "(Z)V"),
                ("getColumnSelectionAllowed", "()Z"),
                ("getSelectedColumns", "()[I"),
                ("getSelectedColumnCount", "()I"),
                (
                    "addColumnModelListener",
                    "(Ljavax/swing/event/TableColumnModelListener;)V",
                ),
                (
                    "removeColumnModelListener",
                    "(Ljavax/swing/event/TableColumnModelListener;)V",
                ),
            ] {
                f.declare_method(a, key, desc);
            }
        }
        _ => return false,
    }
    true
}
