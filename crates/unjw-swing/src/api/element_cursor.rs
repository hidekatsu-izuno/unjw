use super::*;
pub const ITER: &str = "javax/swing/text/ElementIterator";
pub const NODE: &str = "Ljavax/swing/text/Element;";
pub const ARRAY: &str = "[Ljavax/swing/text/Element;";
pub(super) fn declare(f: &mut Definition) {
    let a = PUBLIC | NATIVE;
    f.interfaces.push("java/lang/Cloneable".into());
    for (k, d) in [
        ("root", NODE),
        ("nodes", ARRAY),
        ("indices", "[I"),
        ("started", "Z"),
    ] {
        f.declare_field(PRIVATE, k, d);
    }
    for d in [
        "(Ljavax/swing/text/Document;)V",
        "(Ljavax/swing/text/Element;)V",
    ] {
        f.declare_method(a, "<init>", d);
    }
    f.declare_method(a | SYNCHRONIZED, "clone", "()Ljava/lang/Object;");
    f.declare_method(a, "depth", "()I");
    for k in ["first", "next", "previous", "current"] {
        f.declare_method(a, k, text::GET_ROOT);
    }
}
