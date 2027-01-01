//! Content-taking constructors and the protected accessor share the same
//! instance with the document, including application-provided implementations.
use super::*;
pub const CONTEXT_TYPE: &str = "Ljavax/swing/text/AbstractDocument$AttributeContext;";
pub const INIT_CONTEXT: &str = "(Ljavax/swing/text/AbstractDocument$Content;Ljavax/swing/text/AbstractDocument$AttributeContext;)V";
pub const INIT_DOC: &str = "(Ljavax/swing/text/AbstractDocument$Content;)V";
pub const GET_CONTENT: &str = "()Ljavax/swing/text/AbstractDocument$Content;";
pub(in super::super) fn declare(f: &mut Definition, name: &str) {
    match name {
        BASE_DOC => {
            f.declare_field(PRIVATE, "attributeContext", CONTEXT_TYPE);
            f.declare_method(PROTECTED | NATIVE, "<init>", INIT_CONTEXT);
            f.declare_field(PRIVATE, "data", CONTENT_TYPE);
            f.declare_field(PRIVATE | TRANSIENT, "dataExposed", "Z");
            f.declare_method(PROTECTED | NATIVE, "<init>", INIT_DOC);
            f.declare_method(PROTECTED | FINAL | NATIVE, "getContent", GET_CONTENT);
        }
        PLAIN => f.declare_method(PUBLIC | NATIVE, "<init>", INIT_DOC),
        EVENT_IMPL => f.declare_field(0, "contentEdit", crate::api::undo::EDIT_TYPE),
        _ => {}
    }
}
