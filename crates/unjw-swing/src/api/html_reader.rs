//! HTMLReader extension hooks. Each action belongs to a specific guest reader.
use super::*;
use html_kit::READER;
pub const FIXED: &str = "javax/swing/text/html/HTMLDocument$FixedLengthDocument";
pub const AREA: &str = "javax/swing/text/html/TextAreaDocument";
pub const ACTION: &str = "javax/swing/text/html/HTMLDocument$HTMLReader$TagAction";
pub const BLOCK: &str = "javax/swing/text/html/HTMLDocument$HTMLReader$BlockAction";
pub const PARA: &str = "javax/swing/text/html/HTMLDocument$HTMLReader$ParagraphAction";
pub const CONVERT: &str = "javax/swing/text/html/HTMLDocument$HTMLReader$ConvertAction";
pub const ANCHOR: &str = "javax/swing/text/html/HTMLDocument$HTMLReader$AnchorAction";
pub const CHARACTER: &str = "javax/swing/text/html/HTMLDocument$HTMLReader$CharacterAction";
pub const PRE: &str = "javax/swing/text/html/HTMLDocument$HTMLReader$PreAction";
pub const SPECIAL: &str = "javax/swing/text/html/HTMLDocument$HTMLReader$SpecialAction";
pub const HIDDEN: &str = "javax/swing/text/html/HTMLDocument$HTMLReader$HiddenAction";
pub const FORM: &str = "javax/swing/text/html/HTMLDocument$HTMLReader$FormAction";
pub const INDEX: &str = "javax/swing/text/html/HTMLDocument$HTMLReader$IsindexAction";
pub const OWNER: &str = "Ljavax/swing/text/html/HTMLDocument$HTMLReader;";
pub const INIT: &str = "(Ljavax/swing/text/html/HTMLDocument$HTMLReader;)V";
pub const START: &str = "(Ljavax/swing/text/html/HTML$Tag;Ljavax/swing/text/MutableAttributeSet;)V";
pub const END: &str = "(Ljavax/swing/text/html/HTML$Tag;)V";
pub const REGISTER: &str =
    "(Ljavax/swing/text/html/HTML$Tag;Ljavax/swing/text/html/HTMLDocument$HTMLReader$TagAction;)V";
pub const MUTABLE: &str = "Ljavax/swing/text/MutableAttributeSet;";
pub const VECTOR: &str = "Ljava/util/Vector;";
pub const TABLE: &str = "Ljava/util/Hashtable;";
pub const OPTION: &str = "Ljavax/swing/text/html/Option;";
pub const GET_DOC: &str = "()Ljavax/swing/text/html/HTMLDocument;";
pub const TAGS: &[(&str, &str)] = &[
    (
        BLOCK,
        "BLOCKQUOTE BODY CAPTION CENTER DD DIR DIV DL FORM FRAMESET HEAD HTML LI MENU NOFRAMES OL TABLE TD TH TR UL",
    ),
    (PARA, "DT H1 H2 H3 H4 H5 H6 P"),
    (
        CHARACTER,
        "ADDRESS BASEFONT BIG CITE CODE DFN EM KBD NOBR SAMP SMALL SPAN STRONG TT VAR",
    ),
    (CONVERT, "B FONT I S STRIKE SUB SUP U"),
    (ANCHOR, "A"),
    (PRE, "PRE"),
    (SPECIAL, "BR FRAME HR IMG OBJECT"),
    (FORM, "INPUT OPTION SELECT TEXTAREA"),
    (HIDDEN, "APPLET LINK META SCRIPT"),
    (INDEX, "ISINDEX"),
];
pub const HOOKS: &[(&str, &str)] = &[
    ("registerTag", REGISTER),
    ("pushCharacterStyle", "()V"),
    ("popCharacterStyle", "()V"),
    ("blockOpen", START),
    ("blockClose", END),
    ("addSpecialElement", START),
    ("addContent", "([CII)V"),
    ("addContent", "([CIIZ)V"),
    ("preContent", "([C)V"),
    ("textAreaContent", "([C)V"),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        CONVERT
            | ANCHOR
            | FIXED
            | AREA
            | ACTION
            | BLOCK
            | PARA
            | CHARACTER
            | PRE
            | SPECIAL
            | HIDDEN
            | FORM
            | INDEX
    )
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == READER
            && (HOOKS.iter().any(|&(key, _)| k == key)
                || matches!(
                    k,
                    "initializeTagActions"
                        | "handleStartTag"
                        | "handleEndTag"
                        | "handleSimpleTag"
                        | "handleText"
                        | "handleComment"
                        | "ownerDocument"
                ))
}
pub(super) fn reader(f: &mut Definition) {
    for (k, d) in [
        ("tagMap", TABLE),
        ("styleStack", VECTOR),
        ("inParagraph", "Z"),
        ("inPre", "Z"),
        ("impliedP", "Z"),
        ("depth", "I"),
        ("lastWasNewline", "Z"),
        ("closing", "Z"),
        ("finished", "Z"),
        ("emptyAnchor", "Z"),
        ("styleAttributes", attributes::SET),
        ("textAreaDocument", "Ljavax/swing/text/PlainDocument;"),
        ("option", OPTION),
        ("radioGroups", TABLE),
        ("selectModel", "Ljava/lang/Object;"),
    ] {
        f.declare_field(0, k, d);
    }
    f.declare_field(PROTECTED, "parseBuffer", VECTOR);
    f.declare_field(PROTECTED, "charAttr", MUTABLE);
    f.declare_method(PUBLIC | NATIVE, "handleComment", "([CI)V");
    for &(k, d) in HOOKS {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
    for (k, d) in [
        ("initializeTagActions", "()V"),
        ("appendStart", html_kit::START),
        ("appendSimple", html_kit::START),
        ("appendEnd", html_kit::STOP),
        ("appendText", "([CI)V"),
        ("ownerDocument", GET_DOC),
    ] {
        f.declare_method(FINAL | NATIVE, k, d);
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if matches!(n, FIXED | AREA) {
        f.super_class = Some(text::PLAIN.into());
        if n == FIXED {
            f.declare_field(PRIVATE, "maxLength", "I");
            f.declare_method(PUBLIC | NATIVE, "<init>", "(I)V");
            f.declare_method(PUBLIC | NATIVE, "insertString", text::INSERT_TEXT);
        } else {
            f.declare_field(0, "initialText", "Ljava/lang/String;");
            for k in ["<init>", "reset", "storeInitialText"] {
                f.declare_method(NATIVE, k, "()V");
            }
        }
        return;
    }
    f.declare_method(PUBLIC | NATIVE, "<init>", INIT);
    if n == ACTION {
        f.declare_field(FINAL, "reader", OWNER);
    } else {
        f.super_class = Some(
            match n {
                PARA | PRE => BLOCK,
                FORM => SPECIAL,
                CONVERT | ANCHOR => CHARACTER,
                _ => ACTION,
            }
            .into(),
        );
    }
    f.declare_method(PUBLIC | NATIVE, "start", START);
    if !matches!(n, SPECIAL | INDEX) {
        f.declare_method(PUBLIC | NATIVE, "end", END);
    }
}
