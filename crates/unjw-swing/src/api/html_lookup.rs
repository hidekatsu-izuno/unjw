//! Search the HTML element tree by ID or by an arbitrary key and value.
use super::*;
pub const BY_ID: &str = "(Ljava/lang/String;)Ljavax/swing/text/Element;";
pub const BY_ATTRIBUTE: &str =
    "(Ljavax/swing/text/Element;Ljava/lang/Object;Ljava/lang/Object;)Ljavax/swing/text/Element;";
pub fn handles(class: &str, name: &str) -> bool {
    class == html_kit::DOC && name == "getElement"
}
pub(super) fn document(f: &mut Definition) {
    for descriptor in [BY_ID, BY_ATTRIBUTE] {
        f.declare_method(PUBLIC | NATIVE, "getElement", descriptor);
    }
}
