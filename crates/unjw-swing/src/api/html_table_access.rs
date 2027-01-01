//! Accessible tables use live HTML elements so selections and spans reflect edits.
use super::*;
use editor_kit::access as a;
pub const TABLE: &str =
    "javax/swing/text/html/AccessibleHTML$TableElementInfo$TableAccessibleContext";
pub const HEAD: &str = "javax/swing/text/html/AccessibleHTML$TableElementInfo$TableAccessibleContext$AccessibleHeadersTable";
pub const OWNER: &str =
    "Ljavax/swing/text/html/AccessibleHTML$TableElementInfo$TableAccessibleContext;";
pub const INIT_HEAD: &str =
    "(Ljavax/swing/text/html/AccessibleHTML$TableElementInfo$TableAccessibleContext;)V";
pub const QUERY: &str = "(III[I)Ljavax/swing/text/Element;";
pub fn binding(n: &str) -> bool {
    matches!(n, TABLE | HEAD)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    super::html_info::extend(f, n);
    let p = PUBLIC | NATIVE;
    f.interfaces
        .push("javax/accessibility/AccessibleTable".into());
    table_access::table_methods(f);
    if n == HEAD {
        f.declare_field(0, "owner", OWNER);
        f.declare_method(PROTECTED | NATIVE, "<init>", INIT_HEAD);
        return;
    }
    f.super_class = Some(a::CHILD.into());
    f.declare_method(NATIVE, "<init>", a::CHILD_INIT);
    f.declare_method(NATIVE, "query", QUERY);
    for (k, d) in [
        ("getAccessibleName", editor_kit::MIME),
        ("getAccessibleDescription", editor_kit::MIME),
        ("getAccessibleRole", accessible::ROLE_GET),
        ("getAccessibleIndexInParent", "()I"),
        ("getAccessibleChildrenCount", "()I"),
        ("getAccessibleChild", a::CHILD_GET),
        ("getAccessibleTable", table_access::GET_TABLE),
        ("getAccessibleRow", "(I)I"),
        ("getAccessibleColumn", "(I)I"),
        ("getAccessibleIndex", "(II)I"),
        ("getAccessibleRowHeader", "(I)Ljava/lang/String;"),
        ("getAccessibleColumnHeader", "(I)Ljava/lang/String;"),
    ] {
        f.declare_method(p, k, d);
    }
}
