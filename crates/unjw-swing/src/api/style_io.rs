//! StyleContext attribute persistence and the static attribute key registry.
use super::*;
pub const READ: &str = "(Ljava/io/ObjectInputStream;Ljavax/swing/text/MutableAttributeSet;)V";
pub const WRITE: &str = "(Ljava/io/ObjectOutputStream;Ljavax/swing/text/AttributeSet;)V";
pub const REGISTER: &str = "(Ljava/lang/Object;)V";
pub const STATIC_KEY: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
pub const OBJECT: &str = "(Ljava/io/ObjectOutputStream;Ljava/lang/Object;Z)V";
const METHODS: &[(&str, &str)] = &[
    ("readAttributeSet", READ),
    ("writeAttributeSet", WRITE),
    ("registerStaticAttributeKey", REGISTER),
    ("getStaticAttribute", STATIC_KEY),
    ("getStaticAttributeKey", STATIC_KEY),
];
pub fn handles(n: &str, k: &str) -> bool {
    n == style_context::CONTEXT
        && (METHODS.iter().any(|m| m.0 == k)
            || matches!(
                k,
                "readAttributes"
                    | "writeAttributes"
                    | "toString"
                    | "writeAttributeObject"
                    | "<clinit>"
            ))
}
pub(super) fn extend(f: &mut Definition) {
    for k in ["freezeKeyMap", "thawKeyMap"] {
        f.declare_field(STATIC | PRIVATE, k, style_context::MAP);
    }
    f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
    f.declare_method(STATIC | PRIVATE | NATIVE, "writeAttributeObject", OBJECT);
    for &(k, d) in METHODS {
        f.declare_method(PUBLIC | STATIC | NATIVE, k, d);
    }
    for (k, d) in [
        ("readAttributes", READ),
        ("writeAttributes", WRITE),
        ("toString", "()Ljava/lang/String;"),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
