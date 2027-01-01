//! JTable and JTableHeader accessibility contracts.
use super::*;
use super::{accessible as ax, table_header as h};
pub const GRID: &str = "javax/swing/JTable$AccessibleJTable";
pub const HEAD: &str = "javax/swing/table/JTableHeader$AccessibleJTableHeader";
pub const CELL: &str = "javax/swing/JTable$AccessibleJTable$AccessibleJTableCell";
pub const ENTRY: &str =
    "javax/swing/table/JTableHeader$AccessibleJTableHeader$AccessibleJTableHeaderEntry";
pub const CHANGE: &str = "javax/swing/JTable$AccessibleJTable$AccessibleJTableModelChange";
pub const BAR: &str = "javax/swing/JTable$AccessibleJTable$AccessibleTableHeader";
pub const BAR_CELL: &str = "javax/swing/JTable$AccessibleJTable$AccessibleJTableHeaderCell";
pub const CELL_INIT: &str = "(Ljavax/swing/JTable$AccessibleJTable;Ljavax/swing/JTable;III)V";
pub const ENTRY_INIT: &str = "(Ljavax/swing/table/JTableHeader$AccessibleJTableHeader;ILjavax/swing/table/JTableHeader;Ljavax/swing/JTable;)V";
pub const CHANGE_INIT: &str = "(Ljavax/swing/JTable$AccessibleJTable;IIIII)V";
pub const BAR_INIT: &str =
    "(Ljavax/swing/JTable$AccessibleJTable;Ljavax/swing/table/JTableHeader;)V";
pub const BAR_CELL_INIT: &str = "(Ljavax/swing/JTable$AccessibleJTable;IILjavax/swing/table/JTableHeader;Ljava/awt/Component;)V";
pub const CTX: &str = "javax/accessibility/AccessibleContext";
pub const ACCESSIBLE: &str = "javax/accessibility/Accessible";
pub const ACCESS_TYPE: &str = "Ljavax/accessibility/Accessible;";
pub const ACCESS_ARRAY: &str = "[Ljavax/accessibility/Accessible;";
pub const GET_ACCESS: &str = "()Ljavax/accessibility/Accessible;";
pub const CHILD: &str = "(I)Ljavax/accessibility/Accessible;";
pub const DESC_SET: &str = "(ILjavax/accessibility/Accessible;)V";
pub const AT: &str = "(II)Ljavax/accessibility/Accessible;";
pub const GET_TABLE: &str = "()Ljavax/accessibility/AccessibleTable;";
pub const SET_TABLE: &str = "(Ljavax/accessibility/AccessibleTable;)V";
pub const GET_SEL: &str = "()Ljavax/accessibility/AccessibleSelection;";
pub const GET_AWT: &str = "()Ljava/awt/Component;";
pub const GET_AC: &str = "()Ljavax/accessibility/AccessibleComponent;";
pub const CHANGE_FIELDS: [&str; 5] = ["type", "firstRow", "lastRow", "firstColumn", "lastColumn"];
pub const EVENT: &str = "(Ljavax/swing/event/ChangeEvent;)V";
pub const LISTEN: &str = "javax/swing/event/CellEditorListener";
pub fn binding(n: &str) -> bool {
    matches!(n, GRID | HEAD | CELL | ENTRY | CHANGE | BAR | BAR_CELL)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n) || matches!(n, views::TABLE | h::HEADER) && k == "getAccessibleContext"
}
pub(super) fn accessor(f: &mut Definition) {
    if !f.interfaces.iter().any(|x| x == ACCESSIBLE) {
        f.interfaces.push(ACCESSIBLE.into());
    }
    f.declare_method(PUBLIC | NATIVE, "getAccessibleContext", ax::CONTEXT_GET);
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == CHANGE {
        f.interfaces
            .push("javax/accessibility/AccessibleTableModelChange".into());
        f.declare_method(PROTECTED | NATIVE, "<init>", CHANGE_INIT);
        for (key, get) in CHANGE_FIELDS.into_iter().zip([
            "getType",
            "getFirstRow",
            "getLastRow",
            "getFirstColumn",
            "getLastColumn",
        ]) {
            f.declare_field(PROTECTED, key, "I");
            f.declare_method(a, get, "()I");
        }
        return;
    }
    if matches!(n, CELL | ENTRY | BAR_CELL) {
        f.super_class = Some(CTX.into());
        f.interfaces.extend([
            ACCESSIBLE.into(),
            "javax/accessibility/AccessibleComponent".into(),
        ]);
        f.declare_method(
            a,
            "<init>",
            match n {
                CELL => CELL_INIT,
                ENTRY => ENTRY_INIT,
                _ => BAR_CELL_INIT,
            },
        );
        for (k, t) in [
            ("table", h::TABLE_TYPE),
            ("header", h::HEADER_TYPE),
            ("row", "I"),
            ("column", "I"),
            ("index", "I"),
            ("renderer", "Ljava/awt/Component;"),
        ] {
            f.declare_field(PRIVATE, k, t);
        }
        f.declare_method(
            PROTECTED | NATIVE,
            "getCurrentAccessibleContext",
            ax::CONTEXT_GET,
        );
        f.declare_method(PROTECTED | NATIVE, "getCurrentComponent", GET_AWT);
        for &(k, d) in jlist::DELEGATED.iter().chain(jlist::APPEARANCE) {
            if k != "getAccessibleIcon" {
                f.declare_method(a, k, d);
            }
        }
        for (k, d) in [
            ("getAccessibleContext", ax::CONTEXT_GET),
            ("getAccessibleStateSet", jlist::STATES),
            ("getAccessibleIndexInParent", "()I"),
            (
                "getAccessibleAction",
                "()Ljavax/accessibility/AccessibleAction;",
            ),
            ("getAccessibleComponent", GET_AC),
            ("getAccessibleAt", jlist::HIT),
            ("isVisible", "()Z"),
            ("setVisible", "(Z)V"),
            ("isShowing", "()Z"),
            ("getLocationOnScreen", "()Ljava/awt/Point;"),
            ("getLocation", "()Ljava/awt/Point;"),
            ("setLocation", "(Ljava/awt/Point;)V"),
            ("getBounds", "()Ljava/awt/Rectangle;"),
            ("getSize", "()Ljava/awt/Dimension;"),
        ] {
            f.declare_method(a, k, d);
        }
        if n != ENTRY {
            f.declare_method(a, "getAccessibleParent", GET_ACCESS);
        }
        return;
    }
    if n == BAR {
        f.interfaces
            .push("javax/accessibility/AccessibleTable".into());
        f.declare_method(NATIVE, "<init>", BAR_INIT);
        f.declare_field(0, "grid", "Ljavax/swing/JTable$AccessibleJTable;");
        f.declare_field(0, "header", h::HEADER_TYPE);
    } else {
        f.super_class = Some(ax::BASE_CONTEXT.into());
        f.declare_method(
            PROTECTED | NATIVE,
            "<init>",
            if n == GRID {
                h::SET_TABLE
            } else {
                h::SET_HEADER
            },
        );
        f.declare_field(
            PRIVATE,
            "owner",
            if n == GRID {
                h::TABLE_TYPE
            } else {
                h::HEADER_TYPE
            },
        );
        for (k, d) in [
            ("getAccessibleRole", ax::ROLE_GET),
            ("getAccessibleAt", jlist::HIT),
            ("getAccessibleChildrenCount", "()I"),
            ("getAccessibleChild", CHILD),
        ] {
            f.declare_method(a, k, d);
        }
        if n == HEAD {
            return;
        }
        f.interfaces.extend(
            [
                "javax/accessibility/AccessibleSelection",
                selection::SELECTION_LISTENER,
                table::TABLE_LISTENER,
                column::COLUMN_LISTENER,
                LISTEN,
                "java/beans/PropertyChangeListener",
                "javax/accessibility/AccessibleExtendedTable",
            ]
            .map(String::from),
        );
        for (k, t) in [
            ("caption", ACCESS_TYPE),
            ("summary", ACCESS_TYPE),
            ("rowDescription", ACCESS_ARRAY),
            ("columnDescription", ACCESS_ARRAY),
            ("previousFocusedRow", "I"),
            ("previousFocusedCol", "I"),
        ] {
            f.declare_field(PRIVATE, k, t);
        }
        for (k, d) in [
            ("getAccessibleTable", GET_TABLE),
            ("getAccessibleSelection", GET_SEL),
            ("getAccessibleSelectionCount", "()I"),
            ("getAccessibleSelection", CHILD),
            ("isAccessibleChildSelected", "(I)Z"),
            ("addAccessibleSelection", "(I)V"),
            ("removeAccessibleSelection", "(I)V"),
            ("clearAccessibleSelection", "()V"),
            ("selectAllAccessibleSelection", "()V"),
            ("getAccessibleRow", "(I)I"),
            ("getAccessibleColumn", "(I)I"),
            ("getAccessibleIndex", "(II)I"),
            ("getAccessibleRowAtIndex", "(I)I"),
            ("getAccessibleColumnAtIndex", "(I)I"),
            ("getAccessibleIndexAt", "(II)I"),
            ("propertyChange", "(Ljava/beans/PropertyChangeEvent;)V"),
            ("valueChanged", selection::CHANGED_DESC),
            ("columnSelectionChanged", selection::CHANGED_DESC),
            ("editingStopped", EVENT),
            ("editingCanceled", EVENT),
            ("columnMarginChanged", EVENT),
        ] {
            f.declare_method(a, k, d);
        }
        for k in ["columnAdded", "columnRemoved", "columnMoved"] {
            f.declare_method(a, k, column::COLUMN_CHANGE);
        }
        for k in ["tableChanged", "tableRowsInserted", "tableRowsDeleted"] {
            f.declare_method(a, k, table::CHANGED);
        }
    }
    table_methods(f);
}
pub(super) fn table_methods(f: &mut Definition) {
    let a = PUBLIC | NATIVE;
    for (k, d) in [
        ("getAccessibleCaption", GET_ACCESS),
        (
            "setAccessibleCaption",
            "(Ljavax/accessibility/Accessible;)V",
        ),
        ("getAccessibleSummary", GET_ACCESS),
        (
            "setAccessibleSummary",
            "(Ljavax/accessibility/Accessible;)V",
        ),
        ("getAccessibleRowCount", "()I"),
        ("getAccessibleColumnCount", "()I"),
        ("getAccessibleAt", AT),
        ("getAccessibleRowExtentAt", "(II)I"),
        ("getAccessibleColumnExtentAt", "(II)I"),
        ("getAccessibleRowHeader", GET_TABLE),
        ("setAccessibleRowHeader", SET_TABLE),
        ("getAccessibleColumnHeader", GET_TABLE),
        ("setAccessibleColumnHeader", SET_TABLE),
        ("getAccessibleRowDescription", CHILD),
        ("setAccessibleRowDescription", DESC_SET),
        ("getAccessibleColumnDescription", CHILD),
        ("setAccessibleColumnDescription", DESC_SET),
        ("isAccessibleSelected", "(II)Z"),
        ("isAccessibleRowSelected", "(I)Z"),
        ("isAccessibleColumnSelected", "(I)Z"),
        ("getSelectedAccessibleRows", "()[I"),
        ("getSelectedAccessibleColumns", "()[I"),
    ] {
        f.declare_method(a, k, d);
    }
}
