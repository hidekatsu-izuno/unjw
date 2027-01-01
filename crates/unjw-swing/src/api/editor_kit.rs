//! Editor kits provide replaceable Document, Reader, Writer and Action APIs.
use super::*;
pub const KIT: &str = "javax/swing/text/EditorKit";
pub const DEFAULT: &str = "javax/swing/text/DefaultEditorKit";
pub const STYLED: &str = "javax/swing/text/StyledEditorKit";
pub const PANE: &str = "javax/swing/JEditorPane";
pub const RICH: &str = "javax/swing/JTextPane";
pub const INSTALL: &str = "(Ljavax/swing/JEditorPane;)V";
pub const READ: &str = "(Ljava/io/Reader;Ljavax/swing/text/Document;I)V";
pub const WRITE: &str = "(Ljava/io/Writer;Ljavax/swing/text/Document;II)V";
pub const INPUT: &str = "()Ljavax/swing/text/MutableAttributeSet;";
pub const INPUT_SET: &str = "Ljavax/swing/text/MutableAttributeSet;";
pub const ACTIONS: &str = "()[Ljavax/swing/Action;";
pub const FACTORY: &str = "()Ljavax/swing/text/ViewFactory;";
pub const COPY: &str = "(Ljavax/swing/text/Element;Ljavax/swing/text/MutableAttributeSet;)V";
pub const MIME: &str = "()Ljava/lang/String;";
pub const RUN: &str = "()Ljavax/swing/text/Element;";
pub const KIT_TYPE: &str = "Ljavax/swing/text/EditorKit;";
pub const GET_KIT: &str = "()Ljavax/swing/text/EditorKit;";
pub const SET_KIT: &str = "(Ljavax/swing/text/EditorKit;)V";
pub const EOL: &str = crate::text::editor::DefaultEditorKit::END_OF_LINE_STRING_PROPERTY;
pub fn binding(n: &str) -> bool {
    if access::handles(n) {
        return true;
    }
    matches!(
        n,
        KIT | DEFAULT | STYLED | PANE | RICH | pane::PLAIN_KIT | page::LOADER | page::INSTALL
    )
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if access::handles(n) {
        return access::declare(f, n);
    }
    if matches!(n, page::LOADER | page::INSTALL) {
        return page::declare_task(f, n);
    }
    if matches!(n, PANE | RICH | pane::PLAIN_KIT) {
        return pane::declare(f, n);
    }
    let a = PUBLIC | NATIVE;
    f.declare_method(a, "<init>", "()V");
    if n == KIT {
        f.access |= ABSTRACT;
        f.interfaces
            .extend(["java/lang/Cloneable".into(), "java/io/Serializable".into()]);
    } else {
        f.super_class = Some(if n == STYLED { DEFAULT } else { KIT }.into());
    }
    if n != DEFAULT {
        f.declare_method(a, "clone", "()Ljava/lang/Object;");
        for k in ["install", "deinstall"] {
            f.declare_method(a, k, INSTALL);
        }
    }
    if n == STYLED {
        f.declare_field(PRIVATE, "inputAttributes", INPUT_SET);
        f.declare_field(0, "currentRun", element_cursor::NODE);
        f.declare_field(0, "currentParagraph", element_cursor::NODE);
        f.declare_method(a, "getInputAttributes", INPUT);
        f.declare_method(a, "getCharacterAttributeRun", RUN);
        f.declare_method(PROTECTED | NATIVE, "createInputAttributes", COPY);
    } else if n == DEFAULT {
        for &(key, value) in NAMES {
            string_constant(f, PUBLIC, key, value);
        }
        f.declare_method(NATIVE, "getInputAttributes", INPUT);
    }
    let access = if n == KIT { PUBLIC | ABSTRACT } else { a };
    for (k, d) in [
        ("getViewFactory", FACTORY),
        ("getActions", ACTIONS),
        ("createDefaultDocument", text::GET_DOC),
    ] {
        f.declare_method(access, k, d);
    }
    if n != STYLED {
        for (k, d) in [
            ("getContentType", MIME),
            ("createCaret", "()Ljavax/swing/text/Caret;"),
            ("read", READ),
            ("write", WRITE),
            (
                "read",
                "(Ljava/io/InputStream;Ljavax/swing/text/Document;I)V",
            ),
            (
                "write",
                "(Ljava/io/OutputStream;Ljavax/swing/text/Document;II)V",
            ),
        ] {
            f.declare_method(access, k, d);
        }
    }
}
pub mod access;
pub mod page;
pub mod pane;
pub mod registry;
pub const NAMES: &[(&str, &str)] = &[
    ("EndOfLineStringProperty", "__EndOfLine__"),
    ("insertContentAction", "insert-content"),
    ("insertBreakAction", "insert-break"),
    ("insertTabAction", "insert-tab"),
    ("deletePrevCharAction", "delete-previous"),
    ("deleteNextCharAction", "delete-next"),
    ("deleteNextWordAction", "delete-next-word"),
    ("deletePrevWordAction", "delete-previous-word"),
    ("readOnlyAction", "set-read-only"),
    ("writableAction", "set-writable"),
    ("cutAction", "cut-to-clipboard"),
    ("copyAction", "copy-to-clipboard"),
    ("pasteAction", "paste-from-clipboard"),
    ("beepAction", "beep"),
    ("pageUpAction", "page-up"),
    ("pageDownAction", "page-down"),
    ("forwardAction", "caret-forward"),
    ("backwardAction", "caret-backward"),
    ("selectionForwardAction", "selection-forward"),
    ("selectionBackwardAction", "selection-backward"),
    ("upAction", "caret-up"),
    ("downAction", "caret-down"),
    ("selectionUpAction", "selection-up"),
    ("selectionDownAction", "selection-down"),
    ("beginWordAction", "caret-begin-word"),
    ("endWordAction", "caret-end-word"),
    ("selectionBeginWordAction", "selection-begin-word"),
    ("selectionEndWordAction", "selection-end-word"),
    ("previousWordAction", "caret-previous-word"),
    ("nextWordAction", "caret-next-word"),
    ("selectionPreviousWordAction", "selection-previous-word"),
    ("selectionNextWordAction", "selection-next-word"),
    ("beginLineAction", "caret-begin-line"),
    ("endLineAction", "caret-end-line"),
    ("beginLineUpAction", "caret-begin-line-and-up"),
    ("endLineDownAction", "caret-end-line-and-down"),
    ("selectionBeginLineAction", "selection-begin-line"),
    ("selectionEndLineAction", "selection-end-line"),
    ("beginParagraphAction", "caret-begin-paragraph"),
    ("endParagraphAction", "caret-end-paragraph"),
    ("selectionBeginParagraphAction", "selection-begin-paragraph"),
    ("selectionEndParagraphAction", "selection-end-paragraph"),
    ("beginAction", "caret-begin"),
    ("endAction", "caret-end"),
    ("selectionBeginAction", "selection-begin"),
    ("selectionEndAction", "selection-end"),
    ("selectWordAction", "select-word"),
    ("selectLineAction", "select-line"),
    ("selectParagraphAction", "select-paragraph"),
    ("selectAllAction", "select-all"),
    ("defaultKeyTypedAction", "default-typed"),
];
