//! Rich text tables, including the legacy TableCell grid-location API.
use super::*;
use highlighter::view as v;
pub const TABLE: &str = "javax/swing/text/TableView";
pub const ROW: &str = "javax/swing/text/TableView$TableRow";
pub const CELL: &str = "javax/swing/text/TableView$TableCell";
pub const GRID: &str = "javax/swing/text/TableView$GridCell";
pub const OUTER: &str = "Ljavax/swing/text/TableView;";
pub const INIT: &str = "(Ljavax/swing/text/TableView;Ljavax/swing/text/Element;)V";
pub const NEW_ROW: &str = "(Ljavax/swing/text/Element;)Ljavax/swing/text/TableView$TableRow;";
pub const NEW_CELL: &str = "(Ljavax/swing/text/Element;)Ljavax/swing/text/TableView$TableCell;";
pub const POSITION: &str = "(ILjava/awt/Rectangle;)Ljavax/swing/text/View;";
pub const REQUIREMENTS: &str = "(ILjavax/swing/SizeRequirements;)Ljavax/swing/SizeRequirements;";
pub const REQUEST: &str = "Ljavax/swing/SizeRequirements;";
pub const COLUMNS: &str = "(I[I[I[Ljavax/swing/SizeRequirements;)V";
pub const LAYOUT: &str = "(II[I[I)V";
pub const SPAN: &str = "(Ljavax/swing/text/View;I)I";
/// Guest owners differ even where the layout operations are shared.
pub struct Classes {
    pub table: &'static str,
    pub row: &'static str,
    pub outer: &'static str,
    pub init: &'static str,
    pub create: &'static str,
}
pub fn classes(n: &str) -> Classes {
    use super::html_views::{TABLE_VIEW, table as h};
    if h::binding(n) {
        Classes {
            table: TABLE_VIEW,
            row: h::ROW,
            outer: h::OUTER,
            init: h::INIT,
            create: h::NEW_ROW,
        }
    } else {
        Classes {
            table: TABLE,
            row: ROW,
            outer: OUTER,
            init: INIT,
            create: NEW_ROW,
        }
    }
}
pub fn binding(n: &str) -> bool {
    matches!(n, TABLE | ROW | CELL | GRID)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let owners = classes(n);
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == GRID {
        f.access |= INTERFACE | ABSTRACT;
        f.access &= !PUBLIC;
    } else {
        f.super_class = Some(text_views::BOX_VIEW.into());
        f.declare_method(
            a,
            "<init>",
            if n == owners.table {
                text_views::INIT_VIEW
            } else {
                owners.init
            },
        );
        if n != owners.table {
            f.declare_field(FINAL | SYNTHETIC, "this$0", owners.outer);
        }
    }
    if matches!(n, CELL | GRID) {
        if n == CELL {
            f.interfaces.push(GRID.into());
            f.declare_field(0, "row", "I");
            f.declare_field(0, "col", "I");
        }
        for (k, d) in [
            ("getColumnCount", "()I"),
            ("getRowCount", "()I"),
            ("setGridLocation", "(II)V"),
            ("getGridRow", "()I"),
            ("getGridColumn", "()I"),
        ] {
            f.declare_method(if n == GRID { PUBLIC | ABSTRACT } else { a }, k, d);
        }
        return;
    }
    f.declare_method(a, "replace", v::REPLACE);
    f.declare_method(p, "getViewAtPosition", POSITION);
    f.declare_method(p, "layoutMinorAxis", LAYOUT);
    for key in ["getPreferredSpan", "getMinimumSpan", "getMaximumSpan"] {
        f.declare_method(a, key, v::AXIS);
    }
    if n == owners.table {
        if n == TABLE {
            f.access |= ABSTRACT;
            f.declare_method(p, "createTableCell", NEW_CELL);
        }
        f.declare_field(0, "totalColumnRequirements", REQUEST);
        f.declare_field(0, "columnRequirements", size::SIZE_ARRAY);
        for key in ["columnSpans", "columnOffsets"] {
            f.declare_field(0, key, "[I");
        }
        for (k, d) in [
            ("createTableRow", owners.create),
            ("forwardUpdate", v::FORWARD),
            ("layoutColumns", COLUMNS),
            ("calculateMinorAxisRequirements", REQUIREMENTS),
        ] {
            f.declare_method(p, k, d);
        }
        for (k, d) in [
            ("rowAt", v::CHILD),
            ("prepare", "(I)V"),
            ("column", "(III)V"),
            ("layoutGrid", "(I)V"),
        ] {
            f.declare_method(NATIVE, k, d);
        }
        f.declare_method(STATIC | NATIVE, "occupied", SPAN);
        f.declare_method(a, "setSize", "(FF)V");
    } else {
        f.declare_field(0, "row", "I");
        for key in ["starts", "limits"] {
            f.declare_field(0, key, "[I");
        }
        f.declare_method(NATIVE, "locate", "(IIII)V");
        f.declare_method(p, "calculateMajorAxisRequirements", REQUIREMENTS);
        f.declare_method(p, "layoutMajorAxis", LAYOUT);
        f.declare_method(a, "getResizeWeight", "(I)I");
    }
}
