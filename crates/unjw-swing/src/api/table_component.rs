use super::*;
pub const LIST: &str = "javax/swing/JList$DropLocation";
pub const TREE: &str = "javax/swing/JTree$DropLocation";
pub const PATH: &str = "Ljavax/swing/tree/TreePath;";
pub fn location(ty: &str) -> &'static str {
    match ty {
        views::TREE => "Ljavax/swing/JTree$DropLocation;",
        jlist::WIDGET => "Ljavax/swing/JList$DropLocation;",
        _ => LOCATION_TY,
    }
}
pub(super) fn drop_target(f: &mut Definition, ty: &str) {
    let a = PUBLIC | NATIVE;
    let d = location(ty);
    f.declare_field(PRIVATE | TRANSIENT, "dropLocation", d);
    f.declare_method(a | FINAL, "getDropLocation", &format!("(){d}"));
    if ty == views::TREE {
        f.declare_field(PRIVATE, "dropMode", DROP_TYPE);
        f.declare_field(PRIVATE, "dragEnabled", "Z");
        for &(k, d) in &DROP_METHODS[..2] {
            f.declare_method(a | FINAL, k, d);
        }
        f.declare_method(a, "getDragEnabled", "()Z");
        f.declare_method(a, "setDragEnabled", "(Z)V");
    }
}
pub const DROP: &str = "javax/swing/TransferHandler$DropLocation";
pub const LOCATION: &str = "javax/swing/JTable$DropLocation";
pub const LOCATION_TY: &str = "Ljavax/swing/JTable$DropLocation;";
pub const POINT: &str = "(Ljava/awt/Point;)V";
pub const GET_POINT: &str = "()Ljava/awt/Point;";
pub const POINT_TY: &str = "Ljava/awt/Point;";
pub const DROP_CTOR: &str = "(Ljava/awt/Point;IIZZ)V";
pub const DROP_MODE: &str = "javax/swing/DropMode";
pub const DROP_TYPE: &str = "Ljavax/swing/DropMode;";
pub const TOOL_TIP: &str = "(Ljava/awt/event/MouseEvent;)Ljava/lang/String;";
pub const AT: &str = "(Ljava/awt/Point;)I";
pub const TIP_AT: &str = "(Ljava/awt/Component;Ljava/awt/event/MouseEvent;II)Ljava/lang/String;";
pub const PREPARE: &str = "(Ljavax/swing/table/TableCellRenderer;II)Ljava/awt/Component;";
pub const GET_PANE: &str = "()Ljavax/swing/JScrollPane;";
pub const PANE_CTOR: &str = "(Ljavax/swing/JTable;)Ljavax/swing/JScrollPane;";
pub const RESOURCE: &str = "(Ljava/lang/Object;)Z";
pub const COLOR: &str = "Ljava/awt/Color;";
pub const GRID: [&str; 2] = ["showHorizontalLines", "showVerticalLines"];
const METHODS: &[(&str, &str)] = &[
    ("getGridColor", "()Ljava/awt/Color;"),
    ("setGridColor", "(Ljava/awt/Color;)V"),
    ("setShowHorizontalLines", "(Z)V"),
    ("getShowHorizontalLines", "()Z"),
    ("setShowVerticalLines", "(Z)V"),
    ("getShowVerticalLines", "()Z"),
    ("setShowGrid", "(Z)V"),
    ("getDragEnabled", "()Z"),
    ("setDragEnabled", "(Z)V"),
    ("getToolTipText", TOOL_TIP),
    ("addNotify", "()V"),
    ("removeNotify", "()V"),
];
const PROTECTED_METHODS: &[&str] = &[
    "initializeLocalVars",
    "configureEnclosingScrollPane",
    "unconfigureEnclosingScrollPane",
];
const PRIVATE_METHODS: &[(&str, &str)] = &[
    ("rendererTip", TIP_AT),
    ("enclosingPane", GET_PANE),
    ("configureEnclosingScrollPaneUI", "()V"),
];
const DROP_METHODS: &[(&str, &str)] = &[
    ("getDropMode", "()Ljavax/swing/DropMode;"),
    ("setDropMode", "(Ljavax/swing/DropMode;)V"),
    ("getDropLocation", "()Ljavax/swing/JTable$DropLocation;"),
];
pub fn nested(name: &str) -> bool {
    matches!(name, DROP | LOCATION | LIST | TREE)
}
pub fn handles(owner: &str, key: &str) -> bool {
    nested(owner)
        || owner == jlist::WIDGET && key == "getDropLocation"
        || owner == views::TREE
            && matches!(
                key,
                "getDragEnabled"
                    | "setDragEnabled"
                    | "getDropMode"
                    | "setDropMode"
                    | "getDropLocation"
            )
        || owner == views::TABLE
            && (METHODS
                .iter()
                .chain(DROP_METHODS)
                .chain(PRIVATE_METHODS)
                .any(|&(k, _)| k == key)
                || PROTECTED_METHODS.contains(&key)
                || matches!(key, "createScrollPaneForTable" | "isPaneResource"))
}
pub(super) fn table(f: &mut Definition) {
    for name in GRID {
        f.declare_field(PROTECTED, name, "Z");
    }
    f.declare_field(PROTECTED, "gridColor", COLOR);
    f.declare_field(PRIVATE, "dropMode", DROP_TYPE);
    f.declare_field(PRIVATE | TRANSIENT, "dropLocation", LOCATION_TY);
    f.declare_field(PRIVATE, "dragEnabled", "Z");
    for &(k, d) in METHODS {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for &k in PROTECTED_METHODS {
        f.declare_method(PROTECTED | NATIVE, k, "()V");
    }
    for &(k, d) in PRIVATE_METHODS {
        f.declare_method(PRIVATE | NATIVE, k, d);
    }
    for &(k, d) in DROP_METHODS {
        f.declare_method(PUBLIC | NATIVE | FINAL, k, d);
    }
    f.declare_method(
        PUBLIC | STATIC | NATIVE,
        "createScrollPaneForTable",
        PANE_CTOR,
    );
    f.declare_method(PRIVATE | STATIC | NATIVE, "isPaneResource", RESOURCE);
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    f.declare_method(a, "toString", "()Ljava/lang/String;");
    if name == DROP {
        f.declare_field(PRIVATE | FINAL, "dropPoint", POINT_TY);
        f.declare_method(PROTECTED | NATIVE, "<init>", POINT);
        f.declare_method(a | FINAL, "getDropPoint", GET_POINT);
    } else {
        f.access |= FINAL;
        f.super_class = Some(DROP.into());
        let (ctor, fields): (&str, &[(&str, &str, &str)]) = match name {
            TREE => (
                "(Ljava/awt/Point;Ljavax/swing/tree/TreePath;I)V",
                &[("path", "getPath", PATH), ("index", "getChildIndex", "I")],
            ),
            LIST => (
                "(Ljava/awt/Point;IZ)V",
                &[("index", "getIndex", "I"), ("isInsert", "isInsert", "Z")],
            ),
            _ => (
                DROP_CTOR,
                &[
                    ("row", "getRow", "I"),
                    ("col", "getColumn", "I"),
                    ("isInsertRow", "isInsertRow", "Z"),
                    ("isInsertCol", "isInsertColumn", "Z"),
                ],
            ),
        };
        f.declare_method(PRIVATE | NATIVE, "<init>", ctor);
        for &(key, k, d) in fields {
            f.declare_field(PRIVATE | FINAL, key, d);
            f.declare_method(a, k, &format!("(){d}"));
        }
    }
}
