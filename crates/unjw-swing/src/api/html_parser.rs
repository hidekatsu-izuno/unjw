//! Swing's public HTML parser entry point and receiver protocol.
use super::*;
pub const PARSER: &str = "javax/swing/text/html/HTMLEditorKit$Parser";
pub const DELEGATOR: &str = "javax/swing/text/html/parser/ParserDelegator";
pub const CALLBACK: &str = "javax/swing/text/html/HTMLEditorKit$ParserCallback";
pub const CHANGED: &str = "javax/swing/text/ChangedCharSetException";
pub const PARSE: &str = "(Ljava/io/Reader;Ljavax/swing/text/html/HTMLEditorKit$ParserCallback;Z)V";
pub const START: &str =
    "(Ljavax/swing/text/html/HTML$Tag;Ljavax/swing/text/MutableAttributeSet;I)V";
pub const END: &str = "(Ljavax/swing/text/html/HTML$Tag;I)V";
pub const TEXT: &str = "([CI)V";
pub const ERROR: &str = "(Ljava/lang/String;I)V";
pub const EOL: &str = "(Ljava/lang/String;)V";
pub const INIT_CHANGED: &str = "(Ljava/lang/String;Z)V";
pub const DISPATCH: &str = "(Ljavax/swing/text/html/HTMLEditorKit$ParserCallback;II[C[CLjavax/swing/text/MutableAttributeSet;)Ljavax/swing/text/MutableAttributeSet;";
pub fn binding(n: &str) -> bool {
    matches!(n, PARSER | DELEGATOR | CALLBACK | CHANGED)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n != CHANGED {
        f.declare_method(
            if n == PARSER { PROTECTED | NATIVE } else { a },
            "<init>",
            "()V",
        );
    }
    match n {
        PARSER => {
            f.access |= ABSTRACT;
            f.declare_method(PUBLIC | ABSTRACT, "parse", PARSE);
        }
        DELEGATOR => {
            f.super_class = Some(PARSER.into());
            f.interfaces.push("java/io/Serializable".into());
            f.declare_method(a, "parse", PARSE);
            f.declare_method(STATIC | NATIVE, "dispatch", DISPATCH);
            f.declare_method(PROTECTED | STATIC | NATIVE, "setDefaultDTD", "()V");
            f.declare_method(PROTECTED|STATIC|NATIVE,"createDTD","(Ljavax/swing/text/html/parser/DTD;Ljava/lang/String;)Ljavax/swing/text/html/parser/DTD;");
        }
        CALLBACK => {
            f.declare_field(PUBLIC | STATIC | FINAL, "IMPLIED", "Ljava/lang/Object;");
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            for (k, d) in [
                ("flush", "()V"),
                ("handleText", TEXT),
                ("handleComment", TEXT),
                ("handleStartTag", START),
                ("handleEndTag", END),
                ("handleSimpleTag", START),
                ("handleError", ERROR),
                ("handleEndOfLineString", EOL),
            ] {
                f.declare_method(a, k, d);
            }
        }
        CHANGED => {
            f.super_class = Some("java/io/IOException".into());
            f.declare_field(PRIVATE, "spec", "Ljava/lang/String;");
            f.declare_field(PRIVATE, "key", "Z");
            f.declare_method(a, "<init>", INIT_CHANGED);
            f.declare_method(a, "getCharSetSpec", "()Ljava/lang/String;");
            f.declare_method(a, "keyEqualsCharSet", "()Z");
        }
        _ => unreachable!(),
    }
}
