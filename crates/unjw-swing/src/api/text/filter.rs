use super::*;

pub const FILTER: &str = "javax/swing/text/DocumentFilter";
pub const BYPASS: &str = "javax/swing/text/DocumentFilter$FilterBypass";
pub const DEFAULT_BYPASS: &str = "javax/swing/text/AbstractDocument$DefaultFilterBypass";
pub const FILTER_DESC: &str = "Ljavax/swing/text/DocumentFilter;";
pub const BYPASS_DESC: &str = "Ljavax/swing/text/DocumentFilter$FilterBypass;";
pub const DOC_DESC: &str = "Ljavax/swing/text/AbstractDocument;";
pub const GET_FILTER: &str = "()Ljavax/swing/text/DocumentFilter;";
pub const GET_BYPASS: &str = "()Ljavax/swing/text/DocumentFilter$FilterBypass;";
pub const INIT_BYPASS: &str = "(Ljavax/swing/text/AbstractDocument;)V";
pub const NEWLINES: &str = "(Ljava/lang/String;)Ljava/lang/String;";

pub fn binding(name: &str) -> bool {
    matches!(name, FILTER | BYPASS | DEFAULT_BYPASS)
}

pub fn callback(d: &str) -> String {
    format!("({BYPASS_DESC}{}", &d[1..])
}

pub(super) fn declare(f: &mut Definition, name: &str) {
    let access = match name {
        FILTER => {
            f.declare_method(PUBLIC | NATIVE, "<init>", "()V");
            PUBLIC | NATIVE
        }
        BYPASS => {
            f.access |= ABSTRACT;
            f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
            PUBLIC | ABSTRACT
        }
        DEFAULT_BYPASS => {
            f.access &= !PUBLIC;
            f.super_class = Some(BYPASS.into());
            f.declare_field(PRIVATE | FINAL, "document", DOC_DESC);
            f.declare_method(NATIVE, "<init>", INIT_BYPASS);
            PUBLIC | NATIVE
        }
        _ => unreachable!(),
    };
    if name != FILTER {
        f.declare_method(access, "getDocument", GET_DOC);
    }
    for (key, d) in [
        ("insertString", INSERT_TEXT),
        ("remove", "(II)V"),
        ("replace", REPLACE),
    ] {
        if name == FILTER {
            f.declare_method(access, key, &callback(d));
        } else {
            f.declare_method(access, key, d);
        }
    }
}

pub(super) fn document(f: &mut Definition) {
    f.declare_field(PRIVATE, "documentFilter", FILTER_DESC);
    f.declare_field(PRIVATE | TRANSIENT, "filterBypass", BYPASS_DESC);
    f.declare_method(PUBLIC | NATIVE, "getDocumentFilter", GET_FILTER);
    f.declare_method(
        PUBLIC | NATIVE,
        "setDocumentFilter",
        "(Ljavax/swing/text/DocumentFilter;)V",
    );
    f.declare_method(PRIVATE | NATIVE, "getFilterBypass", GET_BYPASS);
    f.declare_method(FINAL | NATIVE, "handleInsertString", INSERT_TEXT);
    f.declare_method(FINAL | NATIVE, "handleRemove", "(II)V");
}
