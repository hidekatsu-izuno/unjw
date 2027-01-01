//! Active input method support for Swing text components.
use super::*;
pub const HANDLER: &str = "javax/swing/text/JTextComponent$InputMethodRequestsHandler";
pub const HANDLER_REF: &str = "Ljavax/swing/text/JTextComponent$InputMethodRequestsHandler;";
pub const REQUESTS: &str = "java/awt/im/InputMethodRequests";
pub const GET_REQUESTS: &str = "()Ljava/awt/im/InputMethodRequests;";
pub const PROCESS: &str = "(Ljava/awt/event/InputMethodEvent;)V";
pub const OWNER: &str = "Ljavax/swing/text/JTextComponent;";
pub const SELECT: &str =
    "([Ljava/text/AttributedCharacterIterator$Attribute;)Ljava/text/AttributedCharacterIterator;";
pub const COMMITTED: &str =
    "(II[Ljava/text/AttributedCharacterIterator$Attribute;)Ljava/text/AttributedCharacterIterator;";
pub const LOCATION: &str = "(Ljava/awt/font/TextHitInfo;)Ljava/awt/Rectangle;";
pub const OFFSET: &str = "(II)Ljava/awt/font/TextHitInfo;";
pub const POSITION_REF: &str = "Ljavax/swing/text/Position;";
pub const DOC_CHANGE: &str = "(Ljavax/swing/text/Document;Ljavax/swing/text/Document;)V";
const METHODS: &[(&str, &str, u16)] = &[
    (
        "addInputMethodListener",
        "(Ljava/awt/event/InputMethodListener;)V",
        PUBLIC,
    ),
    ("getInputMethodRequests", GET_REQUESTS, PUBLIC),
    ("processInputMethodEvent", PROCESS, PROTECTED),
    ("saveComposedText", "(I)Z", PROTECTED),
    ("restoreComposedText", "()V", PROTECTED),
    ("imeDocumentChanged", DOC_CHANGE, FINAL),
    ("dispatchCommittedText", "(Ljava/lang/String;)V", FINAL),
];
pub fn handles(n: &str, k: &str) -> bool {
    n == HANDLER || n == text::TEXT_COMPONENT && METHODS.iter().any(|p| p.0 == k)
}
pub(super) fn component(f: &mut Definition) {
    f.declare_field(TRANSIENT, "imeHandler", HANDLER_REF);
    for &(k, d, a) in METHODS {
        f.declare_method(a | NATIVE, k, d);
    }
}
pub(super) fn declare(f: &mut Definition) {
    f.interfaces
        .extend([REQUESTS.into(), text::DOC_LISTENER.into()]);
    for (k, d) in [
        ("owner", OWNER),
        ("composed", "Ljava/lang/String;"),
        ("attributes", attributes::SET),
        ("start", POSITION_REF),
        ("end", POSITION_REF),
        ("lastStart", POSITION_REF),
        ("lastEnd", POSITION_REF),
    ] {
        f.declare_field(0, k, d);
    }
    for (k, d) in [
        ("getCommittedText", COMMITTED),
        ("getSelectedText", SELECT),
        ("cancelLatestCommittedText", SELECT),
        ("getCommittedTextLength", "()I"),
        ("getInsertPositionOffset", "()I"),
        ("getLocationOffset", OFFSET),
        ("getTextLocation", LOCATION),
        ("insertUpdate", text::CALLBACK),
        ("removeUpdate", text::CALLBACK),
        ("changedUpdate", text::CALLBACK),
        ("replaceInputMethodText", PROCESS),
        ("moveInputMethodCaret", PROCESS),
        ("save", "(I)Z"),
        ("restore", "()V"),
        ("startOffset", "()I"),
        ("endOffset", "()I"),
        ("resetComposition", "()V"),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
