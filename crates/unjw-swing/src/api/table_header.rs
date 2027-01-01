//! Table header declarations and the methods on JTable which own its header.
use super::*;
pub mod mouse;
pub mod paint;
pub const HEADER: &str = "javax/swing/table/JTableHeader";
pub const UI: &str = "javax/swing/plaf/TableHeaderUI";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicTableHeaderUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthTableHeaderUI";
pub const HEADER_RENDERER: &str = "javax/swing/internal/table/DefaultTableCellHeaderRenderer";
pub const HEADER_TYPE: &str = "Ljavax/swing/table/JTableHeader;";
pub const GET_HEADER: &str = "()Ljavax/swing/table/JTableHeader;";
pub const SET_HEADER: &str = "(Ljavax/swing/table/JTableHeader;)V";
pub const TABLE_TYPE: &str = "Ljavax/swing/JTable;";
pub const SET_TABLE: &str = "(Ljavax/swing/JTable;)V";
pub const GET_TABLE: &str = "()Ljavax/swing/JTable;";
pub const GET_UI: &str = "()Ljavax/swing/plaf/TableHeaderUI;";
pub const SET_UI: &str = "(Ljavax/swing/plaf/TableHeaderUI;)V";
pub const GET_RENDERER: &str = "()Ljavax/swing/table/TableCellRenderer;";
pub const SET_RENDERER: &str = "(Ljavax/swing/table/TableCellRenderer;)V";
pub const GET_COLUMN: &str = "()Ljavax/swing/table/TableColumn;";
pub const COLUMN_TYPE: &str = "Ljavax/swing/table/TableColumn;";
pub const RENDERER_TYPE: &str = "Ljavax/swing/table/TableCellRenderer;";
pub const HEADER_RECT: &str = "(I)Ljava/awt/Rectangle;";
pub const TOOL_TIP: &str = "(Ljava/awt/event/MouseEvent;)Ljava/lang/String;";
pub const PROPERTIES: [(&str, &str, &str); 8] = [
    ("Table", "table", TABLE_TYPE),
    ("ReorderingAllowed", "reorderingAllowed", "Z"),
    ("ResizingAllowed", "resizingAllowed", "Z"),
    ("UpdateTableInRealTime", "updateTableInRealTime", "Z"),
    ("ResizingColumn", "resizingColumn", COLUMN_TYPE),
    ("DraggedColumn", "draggedColumn", COLUMN_TYPE),
    ("DraggedDistance", "draggedDistance", "I"),
    ("DefaultRenderer", "defaultRenderer", RENDERER_TYPE),
];
pub fn binding(name: &str) -> bool {
    matches!(name, HEADER | HEADER_RENDERER) || paint::binding(name) || mouse::binding(name)
}
const TABLE_METHODS: [(&str, &str, u16); 6] = [
    ("getTableHeader", GET_HEADER, PUBLIC),
    ("setTableHeader", SET_HEADER, PUBLIC),
    ("createDefaultTableHeader", GET_HEADER, PROTECTED),
    ("syncTableHeader", views::SET_COLUMNS, PRIVATE),
    ("getAutoResizeMode", "()I", PUBLIC),
    ("setAutoResizeMode", "(I)V", PUBLIC),
];
pub fn table_method(key: &str) -> bool {
    TABLE_METHODS.iter().any(|&(k, _, _)| k == key)
}
pub(super) fn table(f: &mut Definition) {
    f.declare_field(PROTECTED, "tableHeader", HEADER_TYPE);
    f.declare_field(PROTECTED, "autoResizeMode", "I");
    for (k, d, access) in TABLE_METHODS {
        f.declare_method(access | NATIVE, k, d);
    }
    for (id, key) in [
        "AUTO_RESIZE_OFF",
        "AUTO_RESIZE_NEXT_COLUMN",
        "AUTO_RESIZE_SUBSEQUENT_COLUMNS",
        "AUTO_RESIZE_LAST_COLUMN",
        "AUTO_RESIZE_ALL_COLUMNS",
    ]
    .iter()
    .enumerate()
    {
        let literal = f.literal(Literal::Integer(id as i32));
        f.declare_field(PUBLIC | STATIC | FINAL, key, "I");
        f.fields.last_mut().unwrap().constant = Some(literal);
    }
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    if mouse::binding(name) {
        return mouse::extend(f, name);
    }
    if matches!(name, BASIC | SYNTH) {
        mouse::extend(f, name);
    }
    if paint::binding(name) {
        return paint::declare(f, name);
    }
    let a = PUBLIC | NATIVE;
    f.declare_method(a, "<init>", "()V");
    if name == HEADER_RENDERER {
        paint::arrow::declare(f, name);
        f.declare_field(PRIVATE, "horizontalTextPositionSet", "Z");
        f.declare_method(a, "getTableCellRendererComponent", views::RENDER);
        f.declare_method(a, "setHorizontalTextPosition", "(I)V");
        f.declare_method(a | STATIC, "getColumnSortOrder", paint::SORT_ORDER);
        f.super_class = Some(views::DEFAULT_RENDERER.into());
        f.interfaces.push("javax/swing/plaf/UIResource".into());
        return;
    }
    f.declare_method(PROTECTED | NATIVE, "paramString", "()Ljava/lang/String;");
    f.declare_method(a, "getPreferredSize", "()Ljava/awt/Dimension;");
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces
        .extend([column::COLUMN_LISTENER, "javax/accessibility/Accessible"].map(String::from));
    f.declare_field(PROTECTED, "columnModel", views::COLUMNS_TYPE);
    f.declare_field(PRIVATE | TRANSIENT, "updateInProgress", "Z");
    for (prop, key, ty) in PROPERTIES {
        let access = match key {
            "draggedColumn" | "draggedDistance" | "resizingColumn" => PROTECTED | TRANSIENT,
            "defaultRenderer" => PRIVATE,
            _ => PROTECTED,
        };
        f.declare_field(access, key, ty);
        f.declare_method(a, &format!("get{prop}"), &format!("(){ty}"));
        f.declare_method(a, &format!("set{prop}"), &format!("({ty})V"));
    }
    for (k, d) in [
        ("<init>", views::SET_COLUMNS),
        ("getColumnModel", views::GET_COLUMNS),
        ("setColumnModel", views::SET_COLUMNS),
        ("columnAtPoint", "(Ljava/awt/Point;)I"),
        ("getHeaderRect", HEADER_RECT),
        ("getToolTipText", TOOL_TIP),
        ("getUI", GET_UI),
        ("setUI", SET_UI),
        ("getUIClassID", "()Ljava/lang/String;"),
        ("updateUI", "()V"),
        ("columnAdded", column::COLUMN_CHANGE),
        ("columnRemoved", column::COLUMN_CHANGE),
        ("columnMoved", column::COLUMN_CHANGE),
        ("columnMarginChanged", "(Ljavax/swing/event/ChangeEvent;)V"),
        ("columnSelectionChanged", selection::CHANGED_DESC),
        ("resizeAndRepaint", "()V"),
    ] {
        f.declare_method(a, k, d);
    }
    f.declare_method(
        a | BRIDGE | SYNTHETIC,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
    for (k, d) in [
        ("createDefaultColumnModel", views::GET_COLUMNS),
        ("createDefaultRenderer", GET_RENDERER),
        ("initializeLocalVars", "()V"),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
}
