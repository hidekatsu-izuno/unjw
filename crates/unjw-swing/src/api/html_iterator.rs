//! HTMLDocument iteration over leaf ranges with matching HTML attributes.
use super::*;
pub const ITERATOR: &str = "javax/swing/text/html/HTMLDocument$Iterator";
pub const LEAF: &str = "javax/swing/text/html/HTMLDocument$LeafIterator";
pub const GET_ITERATOR: &str =
    "(Ljavax/swing/text/html/HTML$Tag;)Ljavax/swing/text/html/HTMLDocument$Iterator;";
pub const INIT: &str = "(Ljavax/swing/text/html/HTML$Tag;Ljavax/swing/text/Document;)V";
pub const POSITION: &str = "Ljavax/swing/text/ElementIterator;";
pub const STEP: &str = "(Ljavax/swing/text/ElementIterator;)V";
pub const GET_TAG: &str = "()Ljavax/swing/text/html/HTML$Tag;";
pub const ATTRS: &str = "()Ljavax/swing/text/AttributeSet;";
pub fn binding(n: &str) -> bool {
    matches!(n, ITERATOR | LEAF)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n) || (n == html_kit::DOC && k == "getIterator")
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let abstract_type = n == ITERATOR;
    if abstract_type {
        f.access |= ABSTRACT;
        f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
    } else {
        f.access &= !PUBLIC;
        f.super_class = Some(ITERATOR.into());
        f.declare_method(NATIVE, "<init>", INIT);
        f.declare_field(PRIVATE, "pos", POSITION);
        f.declare_field(PRIVATE, "endOffset", "I");
        f.declare_field(PRIVATE, "tag", html::TAG_TYPE);
        f.declare_method(NATIVE, "nextLeaf", STEP);
        f.declare_method(NATIVE, "setEndOffset", "()V");
    }
    for (k, d) in [
        ("getAttributes", ATTRS),
        ("getStartOffset", "()I"),
        ("getEndOffset", "()I"),
        ("next", "()V"),
        ("isValid", "()Z"),
        ("getTag", GET_TAG),
    ] {
        f.declare_method(PUBLIC | if abstract_type { ABSTRACT } else { NATIVE }, k, d);
    }
}
