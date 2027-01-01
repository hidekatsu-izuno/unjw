use super::*;
pub mod printing;
pub mod renderer;
pub const ARRAY_MODEL: &str = "javax/swing/JTable$1";
pub const ARRAY_CTOR: &str = "([[Ljava/lang/Object;[Ljava/lang/Object;)V";
pub const TABLE: &str = "javax/swing/JTable";
pub const TREE: &str = "javax/swing/JTree";
pub const CONVERT: &str = "(Ljava/lang/Object;ZZZIZ)Ljava/lang/String;";
pub const RENDERER_AT: &str = "(II)Ljavax/swing/table/TableCellRenderer;";
pub const RENDER: &str = "(Ljavax/swing/JTable;Ljava/lang/Object;ZZII)Ljava/awt/Component;";
pub const DEFAULT_RENDERER: &str = "javax/swing/table/DefaultTableCellRenderer";
pub const RESOURCE: &str = "javax/swing/table/DefaultTableCellRenderer$UIResource";
pub const TABLE_MODEL: &str = "javax/swing/table/TableModel";
pub const MODEL: &str = "Ljavax/swing/table/TableModel;";
pub const COLUMNS_TYPE: &str = "Ljavax/swing/table/TableColumnModel;";
pub const SET_MODEL: &str = "(Ljavax/swing/table/TableModel;)V";
pub const TREE_MODEL: &str = "Ljavax/swing/tree/TreeModel;";
pub const SET_TREE: &str = "(Ljavax/swing/tree/TreeModel;)V";
pub const GET_TREE: &str = "()Ljavax/swing/tree/TreeModel;";
pub const NEW_NODE: &str = "(Ljava/lang/String;)Ljavax/swing/tree/DefaultMutableTreeNode;";
pub const NEW_COLUMN: &str = "(I)Ljavax/swing/table/TableColumn;";
pub const GET_RENDERER: &str = "(Ljava/lang/Class;)Ljavax/swing/table/TableCellRenderer;";
pub const SET_RENDERER: &str = "(Ljava/lang/Class;Ljavax/swing/table/TableCellRenderer;)V";
pub fn binding(name: &str) -> bool {
    matches!(
        name,
        TABLE
            | TREE
            | DEFAULT_RENDERER
            | RESOURCE
            | ARRAY_MODEL
            | renderer::COLUMN_HEADER
            | printing::PRINTABLE
    )
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == printing::PRINTABLE {
        return printing::declare(f, name);
    }
    if name == renderer::COLUMN_HEADER {
        return renderer::declare(f, name);
    }
    if name == ARRAY_MODEL {
        f.access = FINAL;
        f.super_class = Some(table::TABLE_BASE.into());
        f.declare_field(FINAL, "rows", "[[Ljava/lang/Object;");
        f.declare_field(FINAL, "names", "[Ljava/lang/Object;");
        f.declare_method(NATIVE, "<init>", ARRAY_CTOR);
        for (key, d) in [
            ("getColumnName", "(I)Ljava/lang/String;"),
            ("getRowCount", "()I"),
            ("getColumnCount", "()I"),
            ("getValueAt", "(II)Ljava/lang/Object;"),
            ("setValueAt", "(Ljava/lang/Object;II)V"),
            ("isCellEditable", "(II)Z"),
        ] {
            f.declare_method(a, key, d);
        }
        return;
    }
    f.declare_method(a, "<init>", "()V");
    if name == RESOURCE {
        f.super_class = Some(DEFAULT_RENDERER.into());
        f.interfaces.push("javax/swing/plaf/UIResource".into());
        return;
    }
    if name == DEFAULT_RENDERER {
        renderer::declare(f, name);
        f.super_class = Some(component::LABEL.into());
        f.interfaces
            .extend([column::RENDERER.into(), "java/io/Serializable".into()]);
        for name in ["Foreground", "Background"] {
            f.declare_field(PRIVATE, &format!("unselected{name}"), "Ljava/awt/Color;");
            f.declare_method(a, &format!("set{name}"), "(Ljava/awt/Color;)V");
        }
        f.declare_method(a, "getTableCellRendererComponent", RENDER);
        f.declare_method(PROTECTED | NATIVE, "setValue", "(Ljava/lang/Object;)V");
        return;
    }
    f.super_class = Some(component::COMPONENT.into());
    f.declare_method(a, "getUIClassID", "()Ljava/lang/String;");
    if name == TREE {
        super::table_component::drop_target(f, TREE);
        tree_widget::tree(f);
        f.declare_field(PROTECTED, "treeModel", TREE_MODEL);
        f.declare_field(PROTECTED, "rootVisible", "Z");
        f.declare_field(PROTECTED, "editable", "Z");
        f.declare_method(PROTECTED | STATIC | NATIVE, "getDefaultTreeModel", GET_TREE);
        f.declare_method(PRIVATE | STATIC | NATIVE, "newNode", NEW_NODE);
        for (k, d) in [
            ("<init>", SET_TREE),
            ("<init>", "(Ljavax/swing/tree/TreeNode;)V"),
            ("<init>", "(Ljavax/swing/tree/TreeNode;Z)V"),
            ("convertValueToText", CONVERT),
            ("getModel", GET_TREE),
            ("setModel", SET_TREE),
            ("isEditable", "()Z"),
            ("setEditable", "(Z)V"),
            ("isRootVisible", "()Z"),
            ("setRootVisible", "(Z)V"),
        ] {
            f.declare_method(a, k, d);
        }
    } else {
        f.declare_method(PROTECTED | NATIVE, "processKeyBinding", keyboard::BINDING);
        f.declare_method(PROTECTED | NATIVE, "paramString", "()Ljava/lang/String;");
        printing::declare(f, name);
        table_methods(f);
        f.declare_method(PRIVATE | STATIC | NATIVE, "newColumn", NEW_COLUMN);
        f.declare_field(PROTECTED, "dataModel", MODEL);
        f.declare_field(PROTECTED, "columnModel", COLUMNS_TYPE);
        f.declare_field(
            PROTECTED | TRANSIENT,
            "defaultRenderersByColumnClass",
            "Ljava/util/Hashtable;",
        );
        for (k, d) in [
            ("<init>", SET_MODEL),
            ("<init>", ARRAY_CTOR),
            ("<init>", "(Ljava/util/Vector;Ljava/util/Vector;)V"),
            ("<init>", "(II)V"),
            ("getModel", "()Ljavax/swing/table/TableModel;"),
            ("setModel", SET_MODEL),
            ("getColumnModel", "()Ljavax/swing/table/TableColumnModel;"),
            ("getColumnCount", "()I"),
            ("getColumnName", "(I)Ljava/lang/String;"),
            ("getColumnClass", "(I)Ljava/lang/Class;"),
            ("convertColumnIndexToModel", "(I)I"),
            ("getValueAt", "(II)Ljava/lang/Object;"),
            ("setValueAt", "(Ljava/lang/Object;II)V"),
            ("isCellEditable", "(II)Z"),
            ("getCellRenderer", RENDERER_AT),
            ("getDefaultRenderer", GET_RENDERER),
            ("setDefaultRenderer", SET_RENDERER),
            ("createDefaultColumnsFromModel", "()V"),
        ] {
            f.declare_method(a, k, d);
        }
    }
}
pub const GET_SELECTION: &str = "()Ljavax/swing/ListSelectionModel;";
pub const SET_SELECTION: &str = "(Ljavax/swing/ListSelectionModel;)V";
pub const GET_COLUMNS: &str = "()Ljavax/swing/table/TableColumnModel;";
pub const SET_COLUMNS: &str = "(Ljavax/swing/table/TableColumnModel;)V";
pub const MODEL_COLUMNS: &str =
    "(Ljavax/swing/table/TableModel;Ljavax/swing/table/TableColumnModel;)V";
pub const MODEL_COLUMNS_SELECTION: &str = "(Ljavax/swing/table/TableModel;Ljavax/swing/table/TableColumnModel;Ljavax/swing/ListSelectionModel;)V";
pub const SHARED: &str = "(Ljavax/swing/event/TableModelListener;)Z";
pub const COLUMN_BY_ID: &str = "(Ljava/lang/Object;)Ljavax/swing/table/TableColumn;";
fn table_methods(f: &mut Definition) {
    super::table_component::table(f);
    super::table_ui::table(f);
    table_edit::declare(f);
    table_renderers::declare(f);
    table_sort::declare(f);
    table_layout::declare(f);
    f.declare_method(
        PUBLIC | NATIVE,
        "prepareRenderer",
        "(Ljavax/swing/table/TableCellRenderer;II)Ljava/awt/Component;",
    );
    for name in ["Foreground", "Background"] {
        f.declare_field(PROTECTED, &format!("selection{name}"), "Ljava/awt/Color;");
        f.declare_method(
            PUBLIC | NATIVE,
            &format!("setSelection{name}"),
            "(Ljava/awt/Color;)V",
        );
        f.declare_method(
            PUBLIC | NATIVE,
            &format!("getSelection{name}"),
            "()Ljava/awt/Color;",
        );
    }
    table_header::table(f);
    f.interfaces.extend(
        [
            table::TABLE_LISTENER,
            column::COLUMN_LISTENER,
            selection::SELECTION_LISTENER,
        ]
        .map(String::from),
    );
    f.declare_field(PROTECTED, "selectionModel", column::SELECT_TY);
    for k in [
        "autoCreateColumnsFromModel",
        "rowSelectionAllowed",
        "cellSelectionEnabled",
    ] {
        f.declare_field(PROTECTED, k, "Z");
    }
    for (k, d) in [
        ("sharesSelection", SHARED),
        ("adjustsRowSelection", "()Z"),
        ("clearSelectionAndLeadAnchor", "()V"),
    ] {
        f.declare_method(PRIVATE | NATIVE, k, d);
    }
    for (k, d) in [
        ("createDefaultColumnModel", GET_COLUMNS),
        ("createDefaultSelectionModel", GET_SELECTION),
        ("createDefaultDataModel", "()Ljavax/swing/table/TableModel;"),
        ("resizeAndRepaint", "()V"),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
    let a = PUBLIC | NATIVE;
    for (k, d) in [
        ("<init>", MODEL_COLUMNS),
        ("<init>", MODEL_COLUMNS_SELECTION),
        ("setColumnModel", SET_COLUMNS),
        ("getSelectionModel", GET_SELECTION),
        ("setSelectionModel", SET_SELECTION),
        ("tableChanged", table::CHANGED),
        ("valueChanged", selection::CHANGED_DESC),
        ("columnSelectionChanged", selection::CHANGED_DESC),
        ("columnAdded", column::COLUMN_CHANGE),
        ("columnRemoved", column::COLUMN_CHANGE),
        ("columnMoved", column::COLUMN_CHANGE),
        ("columnMarginChanged", "(Ljavax/swing/event/ChangeEvent;)V"),
        ("addColumn", column::COL_ARG),
        ("removeColumn", column::COL_ARG),
        ("moveColumn", "(II)V"),
        ("getColumn", COLUMN_BY_ID),
        ("convertColumnIndexToView", "(I)I"),
        ("selectAll", "()V"),
        ("clearSelection", "()V"),
        ("setSelectionMode", "(I)V"),
        ("changeSelection", "(IIZZ)V"),
        ("isCellSelected", "(II)Z"),
    ] {
        f.declare_method(a, k, d);
    }
    for prop in [
        "RowSelectionAllowed",
        "ColumnSelectionAllowed",
        "CellSelectionEnabled",
        "AutoCreateColumnsFromModel",
    ] {
        f.declare_method(a, &format!("get{prop}"), "()Z");
        f.declare_method(a, &format!("set{prop}"), "(Z)V");
    }
    for axis in ["Row", "Column"] {
        f.declare_method(a, &format!("getSelected{axis}"), "()I");
        f.declare_method(a, &format!("getSelected{axis}s"), "()[I");
        f.declare_method(a, &format!("getSelected{axis}Count"), "()I");
        f.declare_method(a, &format!("is{axis}Selected"), "(I)Z");
        for op in ["set", "add", "remove"] {
            f.declare_method(a, &format!("{op}{axis}SelectionInterval"), "(II)V");
        }
    }
}
