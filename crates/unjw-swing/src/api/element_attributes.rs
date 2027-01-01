//! Document locking and the AttributeSet and TreeNode views of elements.
use super::{
    attributes::{self as attr, SET},
    text::*,
    *,
};
pub const ERROR: &str = "javax/swing/text/StateInvariantError";
pub const THREAD: &str = "Ljava/lang/Thread;";
pub const WRITER: &str = "()Ljava/lang/Thread;";
pub const CTX: &str = "()Ljavax/swing/text/AbstractDocument$AttributeContext;";
pub const CHILD: &str = "(I)Ljavax/swing/tree/TreeNode;";
pub const ATTR_METHODS: [(&str, &str); 9] = [
    ("isDefined", attr::BOOL),
    ("getAttributeCount", "()I"),
    ("getAttribute", attr::GET),
    ("getAttributeNames", attr::NAMES),
    ("copyAttributes", attr::PARENT),
    ("getResolveParent", attr::PARENT),
    ("isEqual", attr::HAS),
    ("containsAttribute", attr::CONTAINS),
    ("containsAttributes", attr::HAS),
];
pub fn binding(n: &str) -> bool {
    n == ERROR
}
pub fn handles(n: &str, k: &str) -> bool {
    match n {
        ERROR => true,
        BASE_DOC => matches!(
            k,
            "getAttributeContext"
                | "getCurrentWriter"
                | "readLock"
                | "writeLock"
                | "readUnlock"
                | "writeUnlock"
                | "render"
        ),
        ABSTRACT_ELEMENT => !matches!(k, "dump" | "getDocument" | "getParentElement"),
        LEAF | BRANCH => matches!(k, "getAllowsChildren" | "children"),
        _ => false,
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    match n {
        ERROR => {
            f.access = 0;
            f.super_class = Some("java/lang/Error".into());
            f.declare_method(a, "<init>", "(Ljava/lang/String;)V");
        }
        BASE_DOC => {
            f.declare_field(PRIVATE, "writer", THREAD);
            f.declare_field(PRIVATE, "notifyingListeners", "Z");
            for k in ["readers", "writers"] {
                f.declare_field(PRIVATE, k, "I");
            }
            f.declare_method(PROTECTED | NATIVE | FINAL, "getAttributeContext", CTX);
            f.declare_method(
                PROTECTED | NATIVE | FINAL | SYNCHRONIZED,
                "getCurrentWriter",
                WRITER,
            );
            for k in ["writeLock", "writeUnlock", "readLock", "readUnlock"] {
                f.declare_method(
                    (if k.starts_with("read") {
                        PUBLIC
                    } else {
                        PROTECTED
                    }) | NATIVE
                        | FINAL
                        | SYNCHRONIZED,
                    k,
                    "()V",
                );
            }
        }
        ABSTRACT_ELEMENT => {
            f.interfaces
                .extend([attr::MUT, "javax/swing/tree/TreeNode"].map(String::from));
            f.declare_field(0, "attributes", SET);
            for (k, d) in ATTR_METHODS.into_iter().chain(style_context::OPS).chain([
                ("setResolveParent", attr::ALL),
                ("getAttributes", attr::PARENT),
                ("getChildAt", CHILD),
                ("getChildCount", "()I"),
                ("getParent", "()Ljavax/swing/tree/TreeNode;"),
                ("getIndex", "(Ljavax/swing/tree/TreeNode;)I"),
            ]) {
                f.declare_method(a, k, d);
            }
        }
        _ => {}
    }
    if matches!(n, ABSTRACT_ELEMENT | LEAF | BRANCH) {
        super::html_structure::extend(f, n);
        let access = if n == ABSTRACT_ELEMENT {
            PUBLIC | ABSTRACT
        } else {
            a
        };
        f.declare_method(access, "getAllowsChildren", "()Z");
        f.declare_method(access, "children", attr::NAMES);
    }
}
