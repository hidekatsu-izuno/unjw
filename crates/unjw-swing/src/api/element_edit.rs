//! Structural edits retain the actual child arrays across undo and redo.
use super::*;
use text::{BRANCH, ELEMENT_ARRAY, GET_LINE, GET_ROOT, LEAF};
pub const EDIT: &str = "javax/swing/text/AbstractDocument$ElementEdit";
pub const CTOR: &str =
    "(Ljavax/swing/text/Element;I[Ljavax/swing/text/Element;[Ljavax/swing/text/Element;)V";
pub const CHANGES: &str = "()[Ljavax/swing/text/Element;";
pub const FIELDS: [(&str, &str, &str); 4] = [
    ("e", "Ljavax/swing/text/Element;", "getElement"),
    ("index", "I", "getIndex"),
    ("removed", ELEMENT_ARRAY, "getChildrenRemoved"),
    ("added", ELEMENT_ARRAY, "getChildrenAdded"),
];
pub fn binding(n: &str) -> bool {
    n == EDIT
}
pub fn handles(n: &str, k: &str) -> bool {
    n == EDIT
        || n == BRANCH && matches!(k, "replace" | "positionToElement")
        || matches!(n, BRANCH | LEAF) && k == "toString"
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == BRANCH {
        f.declare_method(a, "replace", styled::CHANGED);
        f.declare_method(a, "positionToElement", GET_LINE);
    }
    if matches!(n, BRANCH | LEAF) {
        f.declare_method(a, "toString", "()Ljava/lang/String;");
    }
}
pub(super) fn declare(f: &mut Definition, _: &str) {
    f.super_class = Some(undo::BASE_EDIT.into());
    f.interfaces.push(text::ELEMENT_CHANGE.into());
    for (key, sig, getter) in FIELDS {
        f.declare_field(PRIVATE, key, sig);
        f.declare_method(
            PUBLIC | NATIVE,
            getter,
            match key {
                "index" => "()I",
                "e" => GET_ROOT,
                _ => CHANGES,
            },
        );
    }
    for (key, sig) in [("<init>", CTOR), ("undo", "()V"), ("redo", "()V")] {
        f.declare_method(PUBLIC | NATIVE, key, sig);
    }
}
