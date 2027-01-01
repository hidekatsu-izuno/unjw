//! Accessible HTML text on labels and buttons.
use super::*;
use accessible::{ACCESS_BUTTON, ACCESS_LABEL};
pub const BOUNDS: &str = "(I)Ljava/awt/Rectangle;";
const METHODS: &[(&str, &str)] = &[
    ("getAtIndex", "(II)Ljava/lang/String;"),
    ("getBeforeIndex", "(II)Ljava/lang/String;"),
    ("getAfterIndex", "(II)Ljava/lang/String;"),
    ("getIndexAtPoint", "(Ljava/awt/Point;)I"),
    ("getCharacterBounds", BOUNDS),
    (
        "getCharacterAttribute",
        "(I)Ljavax/swing/text/AttributeSet;",
    ),
];
pub fn handles(n: &str, k: &str) -> bool {
    matches!(n, ACCESS_BUTTON | ACCESS_LABEL)
        && (k == "getCharCount" || METHODS.iter().any(|&(s, _)| s == k))
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if matches!(n, ACCESS_BUTTON | ACCESS_LABEL) {
        for &(k, d) in METHODS {
            f.declare_method(PUBLIC | NATIVE, k, d);
        }
    }
}
