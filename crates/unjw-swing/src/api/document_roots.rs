//! AbstractDocument's independent bidirectional root and mutable property dictionary.
use super::*;
pub const ROOT: &str = "javax/swing/text/AbstractDocument$BidiRootElement";
pub const RUN: &str = "javax/swing/text/AbstractDocument$BidiElement";
pub const ROOT_REF: &str = "Ljavax/swing/text/AbstractDocument$BidiRootElement;";
pub const DICT: &str = "Ljava/util/Dictionary;";
pub const GET_DICT: &str = "()Ljava/util/Dictionary;";
pub const ROOT_INIT: &str = "(Ljavax/swing/text/AbstractDocument;)V";
pub const RUN_INIT: &str = "(Ljavax/swing/text/AbstractDocument;Ljavax/swing/text/Element;III)V";
pub const NEW_RUN: &str = "(III)Ljavax/swing/text/Element;";
pub const NEW_ARRAY: &str = "(I)[Ljavax/swing/text/Element;";
pub fn binding(n: &str) -> bool {
    matches!(n, ROOT | RUN)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == text::BASE_DOC
            && matches!(
                k,
                "getDocumentProperties"
                    | "setDocumentProperties"
                    | "getRootElements"
                    | "getBidiRootElement"
                    | "refreshBidi"
                    | "makeBidiRun"
                    | "makeBidiArray"
                    | "bidiDirection"
            )
}
pub(super) fn document(f: &mut Definition) {
    f.declare_field(PRIVATE, "properties", DICT);
    f.declare_field(PRIVATE | TRANSIENT, "bidiRoot", ROOT_REF);
    for (k, d) in [
        ("getDocumentProperties", GET_DICT),
        ("setDocumentProperties", "(Ljava/util/Dictionary;)V"),
        ("getRootElements", "()[Ljavax/swing/text/Element;"),
        ("getBidiRootElement", text::GET_ROOT),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for (k, d) in [
        ("refreshBidi", "()V"),
        ("makeBidiRun", NEW_RUN),
        ("makeBidiArray", NEW_ARRAY),
        ("bidiDirection", "(I)I"),
    ] {
        f.declare_method(FINAL | NATIVE, k, d);
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    f.access = 0;
    f.super_class = Some(if n == ROOT { text::BRANCH } else { text::LEAF }.into());
    f.declare_method(
        NATIVE,
        "<init>",
        if n == ROOT { ROOT_INIT } else { RUN_INIT },
    );
    f.declare_method(PUBLIC | NATIVE, "getName", "()Ljava/lang/String;");
}
