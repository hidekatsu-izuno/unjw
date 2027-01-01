use super::*;
pub const FIELD_EDITOR: &str = "Ljavax/swing/table/TableCellEditor;";
pub const CURRENT: &str = "()Ljavax/swing/table/TableCellEditor;";
pub const EDITOR_AT: &str = "(II)Ljavax/swing/table/TableCellEditor;";
pub const SET_EDITOR: &str = "(Ljavax/swing/table/TableCellEditor;)V";
pub const DEFAULT_EDITOR: &str = "(Ljava/lang/Class;)Ljavax/swing/table/TableCellEditor;";
pub const REGISTER_EDITOR: &str = "(Ljava/lang/Class;Ljavax/swing/table/TableCellEditor;)V";
pub const EDIT: &str = "(IILjava/util/EventObject;)Z";
pub const PREPARE: &str = "(Ljavax/swing/table/TableCellEditor;II)Ljava/awt/Component;";
pub const INSTALL: &str = "(Ljavax/swing/table/TableCellEditor;Ljava/awt/Component;II)V";
pub const RECT: &str = "(IIZ)Ljava/awt/Rectangle;";
pub const COMPONENT_READ: &str = "()Ljava/awt/Component;";
pub const COMPONENT_TYPE: &str = "Ljava/awt/Component;";
pub const MODEL: &str = "Ljavax/swing/SizeSequence;";
pub const REGISTRY: &str = "defaultEditorsByColumnClass";
pub const MAP_TYPE: &str = "Ljava/util/Hashtable;";
pub const GENERIC: &str = "javax/swing/JTable$GenericEditor";
pub const NUMERIC: &str = "javax/swing/JTable$NumberEditor";
pub const BOOLEAN: &str = "javax/swing/JTable$BooleanEditor";
pub const LISTEN: &str = "(Ljavax/swing/event/CellEditorListener;)V";
pub const CHANGED: &str = "(Ljavax/swing/event/ChangeEvent;)V";
const PUBLIC_METHODS: &[(&str, &str)] = &[
    ("setDefaultEditor", REGISTER_EDITOR),
    ("getDefaultEditor", DEFAULT_EDITOR),
    ("setSurrendersFocusOnKeystroke", "(Z)V"),
    ("getSurrendersFocusOnKeystroke", "()Z"),
    ("editCellAt", "(II)Z"),
    ("editCellAt", EDIT),
    ("isEditing", "()Z"),
    ("getEditorComponent", COMPONENT_READ),
    ("getEditingColumn", "()I"),
    ("getEditingRow", "()I"),
    ("editingStopped", CHANGED),
    ("editingCanceled", CHANGED),
    ("setCellEditor", SET_EDITOR),
    ("getCellEditor", CURRENT),
    ("getCellEditor", EDITOR_AT),
    ("setEditingRow", "(I)V"),
    ("setEditingColumn", "(I)V"),
    ("prepareEditor", PREPARE),
    ("removeEditor", "()V"),
    ("setEnabled", "(Z)V"),
    ("getCellRect", RECT),
    ("rowAtPoint", "(Ljava/awt/Point;)I"),
    ("columnAtPoint", "(Ljava/awt/Point;)I"),
    ("setRowHeight", "(I)V"),
    ("setRowHeight", "(II)V"),
    ("getRowHeight", "()I"),
    ("getRowHeight", "(I)I"),
    ("getRowMargin", "()I"),
    ("setRowMargin", "(I)V"),
    ("setIntercellSpacing", "(Ljava/awt/Dimension;)V"),
    ("getIntercellSpacing", "()Ljava/awt/Dimension;"),
];
const PRIVATE_METHODS: &[(&str, &str)] = &[
    ("installCellEditor", INSTALL),
    ("detachCellEditor", "()V"),
    ("finishActiveEditor", "()V"),
    ("acceptsEditPoint", EDIT),
    ("updateEditingRows", table::CHANGED),
    ("cancelActiveEditor", "()V"),
    ("getRowModel", "()Ljavax/swing/SizeSequence;"),
];
pub fn handles(key: &str) -> bool {
    key == "createDefaultEditors"
        || PUBLIC_METHODS
            .iter()
            .chain(PRIVATE_METHODS)
            .any(|&(k, _)| k == key)
}
pub(super) fn declare(f: &mut Definition) {
    f.interfaces
        .push("javax/swing/event/CellEditorListener".into());
    f.declare_field(PROTECTED | TRANSIENT, REGISTRY, MAP_TYPE);
    f.declare_field(PROTECTED | TRANSIENT, "editorComp", COMPONENT_TYPE);
    f.declare_field(PROTECTED | TRANSIENT, "cellEditor", FIELD_EDITOR);
    for key in ["editingRow", "editingColumn", "rowHeight", "rowMargin"] {
        f.declare_field(PROTECTED, key, "I");
    }
    f.declare_field(PRIVATE, "rowModel", MODEL);
    f.declare_field(PRIVATE, "surrendersFocusOnKeystroke", "Z");
    f.declare_method(PROTECTED | NATIVE, "createDefaultEditors", "()V");
    for &(k, d) in PUBLIC_METHODS {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for &(k, d) in PRIVATE_METHODS {
        f.declare_method(PRIVATE | NATIVE, k, d);
    }
}
pub fn nested(name: &str) -> bool {
    matches!(name, GENERIC | NUMERIC | BOOLEAN)
}
pub(super) fn declare_nested(f: &mut Definition, name: &str) {
    f.access = 0;
    f.super_class = Some(
        if name == NUMERIC {
            GENERIC
        } else {
            editor::DEFAULT
        }
        .into(),
    );
    f.declare_method(PUBLIC | NATIVE, "<init>", "()V");
    if name == GENERIC {
        f.declare_field(PRIVATE, "value", "Ljava/lang/Object;");
        f.declare_field(PRIVATE, "valueKind", "I");
        f.declare_method(PUBLIC | NATIVE, "getCellEditorValue", editor::READ_VALUE);
        f.declare_method(PUBLIC | NATIVE, "stopCellEditing", "()Z");
        f.declare_method(
            PUBLIC | NATIVE,
            "getTableCellEditorComponent",
            editor::FROM_TABLE,
        );
    }
}
