//! Stateful DTD parser hooks, including the extension points used by DocumentParser.
use super::*;
pub const RAW: &str = "javax/swing/text/html/parser/Parser";
pub const DOC: &str = "javax/swing/text/html/parser/DocumentParser";
pub const CTOR: &str = "(Ljavax/swing/text/html/parser/DTD;)V";
pub const DTD_REF: &str = "Ljavax/swing/text/html/parser/DTD;";
pub const ATTR_REF: &str = "Ljavax/swing/text/SimpleAttributeSet;";
pub const CB_REF: &str = "Ljavax/swing/text/html/HTMLEditorKit$ParserCallback;";
pub const TAG_PARAM: &str = "(Ljavax/swing/text/html/parser/TagElement;)V";
pub const MAKE: &str =
    "(Ljavax/swing/text/html/parser/Element;Z)Ljavax/swing/text/html/parser/TagElement;";
pub const MAKE_SIMPLE: &str =
    "(Ljavax/swing/text/html/parser/Element;)Ljavax/swing/text/html/parser/TagElement;";
pub const ELEM_PARAM: &str = "(Ljavax/swing/text/html/parser/Element;)V";
pub const TAG_CTOR: &str = "(Ljavax/swing/text/html/parser/Element;Z)V";
pub const GET_ATTR: &str = "()Ljavax/swing/text/SimpleAttributeSet;";
pub const INPUT: &str = "(Ljava/io/Reader;)V";
pub const ERROR: &str = "(ILjava/lang/String;)V";
pub const STACK: &str = "Ljava/util/Stack;";
pub const DISPATCH: &str = "(Ljavax/swing/text/html/parser/Parser;II[C[CLjavax/swing/text/MutableAttributeSet;)Ljavax/swing/text/MutableAttributeSet;";
pub const ERRORS: [&str; 4] = [
    "(Ljava/lang/String;)V",
    "(Ljava/lang/String;Ljava/lang/String;)V",
    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
];
pub fn binding(name: &str) -> bool {
    matches!(name, RAW | DOC)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let p = PROTECTED | NATIVE;
    f.declare_method(PUBLIC | NATIVE, "<init>", CTOR);
    for (key, sig) in [
        ("handleStartTag", TAG_PARAM),
        ("handleEmptyTag", TAG_PARAM),
        ("handleEndTag", TAG_PARAM),
        ("handleText", "([C)V"),
        ("handleComment", "([C)V"),
        ("handleError", ERROR),
    ] {
        f.declare_method(p, key, sig);
    }
    if n == DOC {
        f.super_class = Some(RAW.into());
        f.declare_method(PUBLIC | NATIVE, "parse", html_parser::PARSE);
        return;
    }
    f.interfaces.push(dtd::CONSTANTS.into());
    f.declare_field(PROTECTED, "dtd", DTD_REF);
    f.declare_field(PROTECTED, "strict", "Z");
    for (key, sig) in [
        ("attributes", ATTR_REF),
        ("callback", CB_REF),
        ("ignore", "Z"),
        ("line", "I"),
        ("pos", "I"),
        ("stack", STACK),
        ("seenHtml", "Z"),
        ("seenHead", "Z"),
        ("seenBody", "Z"),
        ("title", "Z"),
        ("markup", dtd::S),
    ] {
        f.declare_field(0, key, sig);
    }
    for (key, sig) in [
        ("getCurrentLine", "()I"),
        ("getCurrentPos", "()I"),
        ("getAttributes", GET_ATTR),
        ("flushAttributes", "()V"),
        ("makeTag", MAKE),
        ("makeTag", MAKE_SIMPLE),
        ("handleTitle", "([C)V"),
        ("handleEOFInComment", "()V"),
        ("startTag", TAG_PARAM),
        ("endTag", "(Z)V"),
        ("markFirstTime", ELEM_PARAM),
        ("parseMarkupDeclarations", "(Ljava/lang/StringBuffer;)Z"),
    ] {
        f.declare_method(p, key, sig);
    }
    for sig in ERRORS {
        f.declare_method(p, "error", sig);
    }
    f.declare_method(PUBLIC | NATIVE, "parse", INPUT);
    f.declare_method(PUBLIC | NATIVE, "parseDTDMarkup", dtd::TO_STRING);
    f.declare_method(STATIC | NATIVE, "dispatch", DISPATCH);
}
