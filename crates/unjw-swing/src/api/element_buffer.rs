//! Styled document element specifications and application-overridable factories.
use super::*;
use element_cursor::NODE;
use styled::DOC;
use text::BASE_DOC;
pub const SECTION_CTOR: &str = "(Ljavax/swing/text/DefaultStyledDocument;)V";
pub const BUFFER: &str = "javax/swing/text/DefaultStyledDocument$ElementBuffer";
pub const BUFFER_REF: &str = "Ljavax/swing/text/DefaultStyledDocument$ElementBuffer;";
pub const OWNER: &str = "Ljavax/swing/text/DefaultStyledDocument;";
pub const SPECS: &str = "[Ljavax/swing/text/DefaultStyledDocument$ElementSpec;";
pub const CTOR: &str = "(Ljavax/swing/text/DefaultStyledDocument;Ljavax/swing/text/Element;)V";
pub const MAKE_BRANCH: &str =
    "(Ljavax/swing/text/Element;Ljavax/swing/text/AttributeSet;)Ljavax/swing/text/Element;";
pub const MAKE_LEAF: &str =
    "(Ljavax/swing/text/Element;Ljavax/swing/text/AttributeSet;II)Ljavax/swing/text/Element;";
pub const ROOT: &str = "()Ljavax/swing/text/AbstractDocument$AbstractElement;";
pub const CLONE: &str =
    "(Ljavax/swing/text/Element;Ljavax/swing/text/Element;)Ljavax/swing/text/Element;";
pub const INSERT: &str = "(II[Ljavax/swing/text/DefaultStyledDocument$ElementSpec;Ljavax/swing/text/AbstractDocument$DefaultDocumentEvent;)V";
pub const CHANGE: &str = "(IILjavax/swing/text/AbstractDocument$DefaultDocumentEvent;)V";
pub const FROM_SPECS: &str = "([Ljavax/swing/text/DefaultStyledDocument$ElementSpec;)V";
pub const INSERT_SPECS: &str = "(I[Ljavax/swing/text/DefaultStyledDocument$ElementSpec;)V";
pub const WITH_TEXT: &str = "(ILjava/lang/String;Ljavax/swing/text/AttributeSet;[Ljavax/swing/text/DefaultStyledDocument$ElementSpec;)V";
pub fn binding(n: &str) -> bool {
    n == BUFFER
}
pub fn handles(n: &str, k: &str) -> bool {
    n == BUFFER
        || n == styled::SECTION && k == "<init>"
        || n == BASE_DOC && matches!(k, "createLeafElement" | "createBranchElement")
        || n == DOC
            && matches!(
                k,
                "createDefaultRoot"
                    | "createRunRoot"
                    | "insert"
                    | "create"
                    | "insertSpecs"
                    | "applyElementSpecs"
            )
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let p = PROTECTED | NATIVE;
    if n == styled::SECTION {
        f.declare_method(PUBLIC | NATIVE, "<init>", SECTION_CTOR);
    }
    if n == BASE_DOC {
        f.declare_method(p, "createLeafElement", MAKE_LEAF);
        f.declare_method(p, "createBranchElement", MAKE_BRANCH);
        f.declare_method(FINAL | NATIVE, "handleElementSpecs", WITH_TEXT);
    } else if n == DOC {
        f.declare_method(FINAL | NATIVE, "applyElementSpecs", INSERT);
        f.declare_field(PROTECTED, "buffer", BUFFER_REF);
        f.declare_method(p, "createDefaultRoot", ROOT);
        f.declare_method(p | 0x1000, "createRunRoot", ROOT);
        f.declare_method(p, "insert", INSERT_SPECS);
        f.declare_method(p, "create", FROM_SPECS);
        f.declare_method(FINAL | NATIVE, "insertSpecs", INSERT_SPECS);
    }
}
pub(super) fn declare(f: &mut Definition, _: &str) {
    f.interfaces.push("java/io/Serializable".into());
    for (key, sig) in [
        ("document", OWNER),
        ("root", NODE),
        ("offset", "I"),
        ("length", "I"),
        ("event", styled::EVENT),
    ] {
        f.declare_field(PRIVATE, key, sig);
    }
    for (key, sig) in [
        ("<init>", CTOR),
        ("getRootElement", text::GET_ROOT),
        ("insert", INSERT),
        ("remove", CHANGE),
        ("change", CHANGE),
        ("clone", CLONE),
    ] {
        f.declare_method(PUBLIC | NATIVE, key, sig);
    }
    for (key, sig) in [
        ("insertUpdate", FROM_SPECS),
        ("removeUpdate", "()V"),
        ("changeUpdate", "()V"),
    ] {
        f.declare_method(PROTECTED | NATIVE, key, sig);
    }
}
