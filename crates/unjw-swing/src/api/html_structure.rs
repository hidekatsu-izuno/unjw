//! Block and run elements expose the parsed HTML to document clients.
use super::*;
use super::{
    element_cursor::NODE,
    html_kit::{DOC, READER},
    text::{BRANCH, ELEMENT_ARRAY, GET_LINE, GET_ROOT, LEAF},
};
pub const BLOCK: &str = "javax/swing/text/html/HTMLDocument$BlockElement";
pub const RUN: &str = "javax/swing/text/html/HTMLDocument$RunElement";
pub const RECORDS: &str = "Ljava/util/ArrayList;";
pub const RECORD: &str = "(ILjava/lang/Object;Ljavax/swing/text/AttributeSet;I)V";
pub const BUILD: &str = "(Ljava/util/ArrayList;)V";
pub const CREATE: &str =
    "(Ljavax/swing/text/Element;Ljavax/swing/text/AttributeSet;IIIIII)Ljavax/swing/text/Element;";
pub const INLINE: &str = "(Ljavax/swing/text/Element;ILjavax/swing/text/AttributeSet;)V";
pub const TAG_AT: &str = "(I)Ljavax/swing/text/html/HTML$Tag;";
pub const INIT_BLOCK: &str = "(Ljavax/swing/text/html/HTMLDocument;Ljavax/swing/text/Element;Ljavax/swing/text/AttributeSet;)V";
pub const INIT_RUN: &str = "(Ljavax/swing/text/html/HTMLDocument;Ljavax/swing/text/Element;Ljavax/swing/text/AttributeSet;II)V";
pub const INIT_BRANCH: &str = "(Ljavax/swing/text/AbstractDocument;Ljavax/swing/text/Element;Ljavax/swing/text/AttributeSet;)V";
pub const INIT_LEAF: &str = "(Ljavax/swing/text/AbstractDocument;Ljavax/swing/text/Element;Ljavax/swing/text/AttributeSet;II)V";
pub fn binding(n: &str) -> bool {
    matches!(n, BLOCK | RUN)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || match n {
            DOC => matches!(
                k,
                "buildTree"
                    | "createHtmlElement"
                    | "applyInline"
                    | "tagAt"
                    | "getDefaultRootElement"
                    | "getCharacterElement"
                    | "getParagraphElement"
            ),
            READER => k == "record",
            BRANCH | LEAF | text::ABSTRACT_ELEMENT => k == "<init>",
            _ => false,
        }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if n == DOC {
        f.declare_field(PRIVATE, "htmlRoot", NODE);
        for (key, desc) in [
            ("buildTree", BUILD),
            ("createHtmlElement", CREATE),
            ("applyInline", INLINE),
            ("tagAt", TAG_AT),
        ] {
            f.declare_method(FINAL | NATIVE, key, desc);
        }
        for (key, desc) in [
            ("getDefaultRootElement", GET_ROOT),
            ("getCharacterElement", GET_LINE),
            ("getParagraphElement", GET_LINE),
        ] {
            f.declare_method(PUBLIC | NATIVE, key, desc);
        }
    } else if n == READER {
        f.declare_field(0, "records", RECORDS);
        f.declare_method(FINAL | NATIVE, "record", RECORD);
    } else {
        f.declare_method(
            PUBLIC | NATIVE,
            "<init>",
            if n == LEAF { INIT_LEAF } else { INIT_BRANCH },
        );
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    f.super_class = Some(if n == BLOCK { BRANCH } else { LEAF }.into());
    f.declare_method(a, "<init>", if n == BLOCK { INIT_BLOCK } else { INIT_RUN });
    if n == BLOCK {
        for key in ["from", "to"] {
            f.declare_field(0, key, "I");
        }
    }
    f.declare_method(a, "getResolveParent", attributes::PARENT);
    f.declare_field(0, "localAttributes", attributes::SET);
    f.declare_method(a, "getName", "()Ljava/lang/String;");
    if n == BLOCK {
        for key in ["getStartOffset", "getEndOffset"] {
            f.declare_method(a, key, "()I");
        }
        f.declare_field(0, "elements", ELEMENT_ARRAY);
        for (key, d) in [
            ("getElementCount", "()I"),
            ("getElementIndex", "(I)I"),
            ("getElement", GET_LINE),
        ] {
            f.declare_method(a, key, d);
        }
    }
}
