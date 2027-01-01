//! HTML editor and document. The parser and style sheet are replaceable.
use super::editor_kit::{MIME, READ, WRITE};
use super::*;
pub const KIT: &str = "javax/swing/text/html/HTMLEditorKit";
pub const DOC: &str = "javax/swing/text/html/HTMLDocument";
pub const SHEET: &str = "javax/swing/text/html/StyleSheet";
pub const SS: &str = "Ljavax/swing/text/html/StyleSheet;";
pub const GET_SS: &str = "()Ljavax/swing/text/html/StyleSheet;";
pub const SET_SS: &str = "(Ljavax/swing/text/html/StyleSheet;)V";
pub const PARSER: &str = "Ljavax/swing/text/html/HTMLEditorKit$Parser;";
pub const DELEGATE: &str = "javax/swing/text/html/parser/ParserDelegator";
pub const GET_PARSER: &str = "()Ljavax/swing/text/html/HTMLEditorKit$Parser;";
pub const SET_PARSER: &str = "(Ljavax/swing/text/html/HTMLEditorKit$Parser;)V";
pub const URL: &str = "Ljava/net/URL;";
pub const SET_BASE: &str = "(Ljava/net/URL;)V";
pub const CURSOR: &str = "Ljava/awt/Cursor;";
pub const WITH_DATA: &str =
    "(Ljavax/swing/text/AbstractDocument$Content;Ljavax/swing/text/html/StyleSheet;)V";
pub const CALLBACK: &str = "javax/swing/text/html/HTMLEditorKit$ParserCallback";
pub const READER: &str = "javax/swing/text/html/HTMLDocument$HTMLReader";
pub const INSERT_HTML: &str =
    "(Ljavax/swing/text/html/HTMLDocument;ILjava/lang/String;IILjavax/swing/text/html/HTML$Tag;)V";
pub const READ_INSERT: &str =
    "(Ljavax/swing/text/html/HTMLDocument;IIILjavax/swing/text/html/HTML$Tag;)V";
pub const GET_INSERT: &str =
    "(IIILjavax/swing/text/html/HTML$Tag;)Ljavax/swing/text/html/HTMLEditorKit$ParserCallback;";
pub const READ_INIT: &str = "(Ljavax/swing/text/html/HTMLDocument;I)V";
pub const GET_READER: &str = "(I)Ljavax/swing/text/html/HTMLEditorKit$ParserCallback;";
pub const TAG: &str = "Ljavax/swing/text/html/HTML$Tag;";
pub const START: &str =
    "(Ljavax/swing/text/html/HTML$Tag;Ljavax/swing/text/MutableAttributeSet;I)V";
pub const STOP: &str = "(Ljavax/swing/text/html/HTML$Tag;I)V";
pub fn binding(n: &str) -> bool {
    matches!(n, KIT | DOC | READER)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n != KIT {
        super::html_edit::extend(f, n);
        super::html_structure::extend(f, n);
    }
    if n == DOC {
        super::html_event::document(f);
        super::html_lookup::document(f);
        f.declare_method(a, "getIterator", super::html_iterator::GET_ITERATOR);
    }
    if n == READER {
        super::html_reader::reader(f);
        f.super_class = Some(CALLBACK.into());
        f.declare_field(PRIVATE, "doc", "Ljavax/swing/text/html/HTMLDocument;");
        f.declare_field(PRIVATE, "fragment", "Z");
        f.declare_field(PRIVATE, "insertTag", TAG);
        f.declare_field(PRIVATE, "popDepth", "I");
        f.declare_field(PRIVATE, "pushDepth", "I");
        f.declare_field(PRIVATE, "position", "I");
        f.declare_field(PRIVATE, "text", "Ljava/lang/StringBuilder;");
        f.declare_field(PRIVATE, "state", "I");
        for (k, d) in [
            ("<init>", READ_INSERT),
            ("<init>", READ_INIT),
            ("handleText", "([CI)V"),
            ("handleStartTag", START),
            ("handleSimpleTag", START),
            ("handleEndTag", STOP),
            ("flush", "()V"),
            ("handleEndOfLineString", "(Ljava/lang/String;)V"),
        ] {
            f.declare_method(a, k, d);
        }
        return;
    }
    f.declare_method(a, "<init>", "()V");
    f.declare_method(a, "getStyleSheet", GET_SS);
    if n == KIT {
        f.super_class = Some(editor_kit::STYLED.into());
        f.interfaces.push("javax/accessibility/Accessible".into());
        for &(k, v) in CONSTANTS {
            string_constant(f, PUBLIC, k, v);
        }
        f.declare_field(STATIC | PRIVATE, "sharedStyles", SS);
        f.declare_field(
            STATIC | PRIVATE,
            "defaultFactory",
            "Ljavax/swing/text/ViewFactory;",
        );
        f.declare_method(a, "getViewFactory", "()Ljavax/swing/text/ViewFactory;");
        f.declare_field(STATIC | PRIVATE, "defaultParser", PARSER);
        f.declare_field(PRIVATE, "auto", "Z");
        for name in ["DefaultCursor", "LinkCursor"] {
            f.declare_field(PRIVATE, name, CURSOR);
            f.declare_method(a, &format!("get{name}"), "()Ljava/awt/Cursor;");
            f.declare_method(a, &format!("set{name}"), "(Ljava/awt/Cursor;)V");
        }
        super::html_actions::kit(f);
        super::editor_kit::access::kit(f);
        f.declare_method(a, "insertHTML", INSERT_HTML);
        f.declare_method(PROTECTED | NATIVE, "getParser", GET_PARSER);
        for (k, d) in [
            ("getContentType", MIME),
            ("read", READ),
            ("write", WRITE),
            ("createDefaultDocument", text::GET_DOC),
            ("setStyleSheet", SET_SS),
            ("isAutoFormSubmission", "()Z"),
            ("setAutoFormSubmission", "(Z)V"),
        ] {
            f.declare_method(a, k, d);
        }
    } else {
        f.super_class = Some(styled::DOC.into());
        f.declare_field(PRIVATE, "base", URL);
        f.declare_field(PRIVATE, "css", SS);
        f.declare_field(PRIVATE, "parser", PARSER);
        f.declare_field(PRIVATE, "preservesUnknownTags", "Z");
        string_constant(f, PUBLIC, "AdditionalComments", "AdditionalComments");
        for (k, d) in [
            ("<init>", SET_SS),
            ("<init>", WITH_DATA),
            ("getBase", "()Ljava/net/URL;"),
            ("setBase", SET_BASE),
            ("getReader", GET_INSERT),
            ("getReader", GET_READER),
            ("setParser", SET_PARSER),
            ("getParser", GET_PARSER),
            ("setPreservesUnknownTags", "(Z)V"),
            ("getPreservesUnknownTags", "()Z"),
            ("setTokenThreshold", "(I)V"),
            ("getTokenThreshold", "()I"),
        ] {
            f.declare_method(a, k, d);
        }
    }
}
const CONSTANTS: &[(&str, &str)] = &[
    ("DEFAULT_CSS", "default.css"),
    ("BOLD_ACTION", "html-bold-action"),
    ("ITALIC_ACTION", "html-italic-action"),
    ("PARA_INDENT_LEFT", "html-para-indent-left"),
    ("PARA_INDENT_RIGHT", "html-para-indent-right"),
    ("FONT_CHANGE_BIGGER", "html-font-bigger"),
    ("FONT_CHANGE_SMALLER", "html-font-smaller"),
    ("COLOR_ACTION", "html-color-action"),
    ("LOGICAL_STYLE_ACTION", "html-logical-style-action"),
    ("IMG_ALIGN_TOP", "html-image-align-top"),
    ("IMG_ALIGN_MIDDLE", "html-image-align-middle"),
    ("IMG_ALIGN_BOTTOM", "html-image-align-bottom"),
    ("IMG_BORDER", "html-image-border"),
];
