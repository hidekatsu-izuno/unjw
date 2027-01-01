//! AccessibleHTML's element wrappers and the compiler bridges that expose
//! public context methods inherited from a non-public base class.
use super::*;
use editor_kit::access as a;
pub const TEXT: &str = "javax/swing/text/html/AccessibleHTML$TextElementInfo";
pub const ICON: &str = "javax/swing/text/html/AccessibleHTML$IconElementInfo";
pub const TABLE: &str = "javax/swing/text/html/AccessibleHTML$TableElementInfo";
pub const CELL: &str = "javax/swing/text/html/AccessibleHTML$TableElementInfo$TableCellElementInfo";
pub const CELL_INIT: &str = "(Ljavax/swing/text/html/AccessibleHTML$TableElementInfo;Ljavax/swing/text/Element;Ljavax/swing/text/html/AccessibleHTML$ElementInfo;Z)V";
pub const ACCESS: &str = "Ljavax/swing/text/html/AccessibleHTML;";
pub const HEAD: &str = "Ljavax/swing/text/html/AccessibleHTML$TableElementInfo$TableAccessibleContext$AccessibleHeadersTable;";
pub const ADD: &str =
    "(Ljavax/swing/text/html/AccessibleHTML$TableElementInfo$TableCellElementInfo;I)V";
pub const CELLS: &str = "Ljava/util/HashMap;";
pub fn binding(n: &str) -> bool {
    matches!(n, TEXT | ICON | TABLE | CELL)
}
pub fn owner(n: &str) -> Option<&'static str> {
    match n {
        html_nodes::TEXT => Some(TEXT),
        html_nodes::ICON => Some(ICON),
        html_table_access::TABLE => Some(TABLE),
        _ => None,
    }
}
pub fn init(n: &str) -> String {
    format!("(L{n};{})V", html_component::INFO_REF)
}
pub fn handles(n: &str, k: &str, d: &str) -> bool {
    binding(n)
        || owner(n).is_some() && k == "<init>" && d != a::CHILD_INIT
        || matches!(n, html_table_access::TABLE | html_table_access::HEAD)
            && matches!(k, "addRowHeader" | "addHeader" | "headerExtent")
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    f.access = 0;
    f.super_class = Some(html_component::INFO.into());
    if n == CELL {
        f.declare_field(0, "header", "Z");
        f.declare_method(NATIVE, "<init>", CELL_INIT);
        f.declare_method(PUBLIC | NATIVE, "isHeaderCell", "()Z");
        for k in ["getRowCount", "getColumnCount"] {
            f.declare_method(PUBLIC | NATIVE, k, "()I");
        }
    } else {
        f.interfaces.push("javax/accessibility/Accessible".into());
        f.declare_field(PRIVATE, "context", icon::CONTEXT);
        f.declare_method(NATIVE, "<init>", html_component::PARENT);
        f.declare_method(
            PUBLIC | NATIVE,
            "getAccessibleContext",
            accessible::CONTEXT_GET,
        );
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if n == html_table_access::HEAD {
        f.declare_field(0, "cells", CELLS);
        f.declare_method(PUBLIC | NATIVE, "addHeader", ADD);
        f.declare_method(NATIVE, "headerExtent", "(II)I");
        return;
    }
    let Some(outer) = owner(n) else { return };
    f.declare_method(PUBLIC | NATIVE, "<init>", &init(outer));
    if n == html_nodes::ICON {
        return;
    }
    if n == html_table_access::TABLE {
        f.declare_field(0, "rowHeadersTable", HEAD);
        f.declare_method(PUBLIC | NATIVE, "addRowHeader", ADD);
    }
    let bridge = PUBLIC | NATIVE | 0x1040;
    let mut members = Definition::new();
    html_component::extend(&mut members);
    for method in members.methods {
        if method.name != "<init>" && method.access & PUBLIC != 0 {
            f.declare_method(bridge, &method.name, &method.descriptor);
        }
    }
    for (k, d) in [
        ("getAccessibleContext", accessible::CONTEXT_GET),
        ("getAccessibleAt", a::HIT_TEST),
    ] {
        f.declare_method(bridge, k, d);
    }
    if n == html_nodes::TEXT {
        for (k, d) in [
            ("getAccessibleChild", a::CHILD_GET),
            ("getAccessibleChildrenCount", "()I"),
            ("getAccessibleIndexInParent", "()I"),
        ] {
            f.declare_method(bridge, k, d);
        }
    }
}
