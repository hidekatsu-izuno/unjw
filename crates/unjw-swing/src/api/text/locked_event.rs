//! Undo listeners receive the locking wrapper. Ordinary document listeners
//! continue to receive the original DefaultDocumentEvent.
use super::*;
pub const WRAPPER: &str = "javax/swing/text/AbstractDocument$DefaultDocumentEventUndoableWrapper";
pub const WRAP: &str = "(Ljavax/swing/text/AbstractDocument;Ljavax/swing/event/UndoableEditEvent;)Ljavax/swing/event/UndoableEditEvent;";
pub const INIT: &str = "(Ljavax/swing/text/AbstractDocument;Ljavax/swing/text/AbstractDocument$DefaultDocumentEvent;)V";
pub const SOURCE: &str = "Ljavax/swing/text/AbstractDocument$DefaultDocumentEvent;";
pub(super) fn declare(f: &mut Definition) {
    f.access = 0;
    f.super_class = Some(EVENT_IMPL.into());
    f.interfaces
        .extend([undo::EDIT.into(), text_print::support::LOCK.into()]);
    f.declare_field(FINAL, "dde", SOURCE);
    let a = PUBLIC | NATIVE;
    f.declare_method(a, "<init>", INIT);
    f.declare_method(STATIC | NATIVE, "wrap", WRAP);
    for k in ["undo", "redo", "die", "lockEdit", "unlockEdit"] {
        f.declare_method(a, k, "()V");
    }
    for k in ["canUndo", "canRedo", "isSignificant"] {
        f.declare_method(a, k, "()Z");
    }
    for k in ["addEdit", "replaceEdit"] {
        f.declare_method(a, k, undo::ADD_EDIT);
    }
    for k in [
        "getPresentationName",
        "getUndoPresentationName",
        "getRedoPresentationName",
    ] {
        f.declare_method(a, k, "()Ljava/lang/String;");
    }
}
