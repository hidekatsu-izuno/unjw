//! HTML tables share column placement with text tables but have their
//! own BoxView hierarchy and a local factory for row and cell elements.
use super::*;
pub const ROW: &str = "javax/swing/text/html/TableView$RowView";
pub const CELL: &str = "javax/swing/text/html/TableView$CellView";
pub const OUTER: &str = "Ljavax/swing/text/html/TableView;";
pub const INIT: &str = "(Ljavax/swing/text/html/TableView;Ljavax/swing/text/Element;)V";
pub const NEW_ROW: &str = "(Ljavax/swing/text/Element;)Ljavax/swing/text/html/TableView$RowView;";
pub const GET_FACTORY: &str = "()Ljavax/swing/text/ViewFactory;";
pub const OCCUPIED: &str = "(Ljavax/swing/text/View;)I";
pub fn binding(n: &str) -> bool {
    matches!(n, ROW | CELL | TABLE_VIEW)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == CELL {
        f.access &= !PUBLIC;
        f.super_class = Some(BLOCK.into());
        f.declare_method(a, "<init>", tv::INIT_VIEW);
        return;
    }
    text_table::declare(f, n);
    f.declare_method(p, "getStyleSheet", html_kit::GET_SS);
    if n == TABLE_VIEW {
        f.access &= !PUBLIC;
        f.interfaces.push(v::FACTORY.into());
        for (k, d) in [
            ("getViewFactory", GET_FACTORY),
            ("create", tv::CREATE),
            ("getColumnCount", "()I"),
            ("getColumnSpan", "(I)I"),
            ("getRowCount", "()I"),
            ("getRowSpan", "(I)I"),
            ("getMultiRowSpan", "(II)I"),
        ] {
            f.declare_method(a, k, d);
        }
        for (k, d) in [
            ("getColumnsOccupied", OCCUPIED),
            ("getRowsOccupied", OCCUPIED),
            ("invalidateGrid", "()V"),
        ] {
            f.declare_method(p, k, d);
        }
        for k in ["insertUpdate", "removeUpdate"] {
            f.declare_method(a, k, v::UPDATE);
        }
        f.declare_method(NATIVE, "cellSpacing", "()I");
        f.declare_method(NATIVE, "borderSize", "()I");
    }
}
