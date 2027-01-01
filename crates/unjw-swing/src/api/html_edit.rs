use super::html_kit::{DOC, READER};
use super::*;
pub const ACTIONS: [&str; 6] = [
    "setInnerHTML",
    "setOuterHTML",
    "insertAfterStart",
    "insertBeforeEnd",
    "insertBeforeStart",
    "insertAfterEnd",
];
pub const INSERT: &str =
    "(Ljavax/swing/text/html/HTMLDocument$HTMLReader;ILjavax/swing/text/html/HTML$Tag;II)V";
pub const APPLY: &str = "(Ljavax/swing/text/Element;Ljava/lang/String;I)V";
pub const REPLAY: &str = "(ILjava/lang/Object;Ljavax/swing/text/AttributeSet;)V";
pub fn handles(n: &str, k: &str) -> bool {
    n == DOC && (ACTIONS.contains(&k) || matches!(k, "editHtml" | "insertFragment"))
        || n == READER && matches!(k, "replayHtml" | "htmlChars")
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if n == DOC {
        f.declare_field(PRIVATE, "sourceRecords", html_structure::RECORDS);
        f.declare_method(FINAL | NATIVE, "insertFragment", INSERT);
        f.declare_method(FINAL | NATIVE, "editHtml", APPLY);
        for k in ACTIONS {
            f.declare_method(
                PUBLIC | NATIVE,
                k,
                "(Ljavax/swing/text/Element;Ljava/lang/String;)V",
            );
        }
    } else if n == READER {
        f.declare_method(FINAL | NATIVE, "replayHtml", REPLAY);
        f.declare_method(FINAL | NATIVE, "htmlChars", "()[C");
    }
}
