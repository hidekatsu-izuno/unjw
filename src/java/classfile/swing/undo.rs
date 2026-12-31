use super::*;
pub(crate) const EDIT: &str = "javax/swing/undo/UndoableEdit";
pub(crate) const BASE_EDIT: &str = "javax/swing/undo/AbstractUndoableEdit";
pub(crate) const COMPOUND: &str = "javax/swing/undo/CompoundEdit";
pub(crate) const HISTORY: &str = "javax/swing/undo/UndoManager";
pub(crate) const NO_UNDO: &str = "javax/swing/undo/CannotUndoException";
pub(crate) const NO_REDO: &str = "javax/swing/undo/CannotRedoException";
pub(crate) const UNDO_EVENT: &str = "javax/swing/event/UndoableEditEvent";
pub(crate) const UNDO_LISTENER: &str = "javax/swing/event/UndoableEditListener";
pub(crate) const UNDO_ARRAY: &str = "[Ljavax/swing/event/UndoableEditListener;";
pub(crate) const UNDO_CALLBACK: &str = "(Ljavax/swing/event/UndoableEditEvent;)V";
pub(crate) const UNDO_INIT: &str = "(Ljava/lang/Object;Ljavax/swing/undo/UndoableEdit;)V";
pub(crate) const EDIT_TYPE: &str = "Ljavax/swing/undo/UndoableEdit;";
pub(crate) const GET_EDIT: &str = "()Ljavax/swing/undo/UndoableEdit;";
pub(crate) const ADD_EDIT: &str = "(Ljavax/swing/undo/UndoableEdit;)Z";
pub(crate) const EDITS: &str = "Ljava/util/Vector;";
pub(crate) const SUPPORT: &str = "javax/swing/undo/UndoableEditSupport";
pub(crate) const STATE_EDIT: &str = "javax/swing/undo/StateEdit";
pub(crate) const STATEFUL: &str = "javax/swing/undo/StateEditable";
pub(crate) const STATE_INIT: &str = "(Ljavax/swing/undo/StateEditable;Ljava/lang/String;)V";
pub(crate) const POST_EDIT: &str = "(Ljavax/swing/undo/UndoableEdit;)V";
pub(crate) const COMPOUND_TYPE: &str = "Ljavax/swing/undo/CompoundEdit;";
pub(crate) const STATE_TARGET: &str = "Ljavax/swing/undo/StateEditable;";
pub(crate) const STATE_MAP: &str = "Ljava/util/Hashtable;";
pub(crate) const STATE_CALL: &str = "(Ljava/util/Hashtable;)V";
pub(crate) const CREATE_GROUP: &str = "()Ljavax/swing/undo/CompoundEdit;";
pub(crate) const GET_UNDO_LISTENERS: &str = "()[Ljavax/swing/event/UndoableEditListener;";
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        SUPPORT | STATE_EDIT | BASE_EDIT | COMPOUND | HISTORY | NO_UNDO | NO_REDO | UNDO_EVENT
    )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let a = if matches!(name, EDIT | STATEFUL | UNDO_LISTENER) {
        f.access |= INTERFACE | ABSTRACT;
        PUBLIC | ABSTRACT
    } else {
        PUBLIC | NATIVE
    };
    if matches!(name, BASE_EDIT | HISTORY | COMPOUND | SUPPORT) {
        f.declare_method(a, "toString", "()Ljava/lang/String;");
    }
    match name {
        SUPPORT => {
            for (k, d) in [
                ("realSource", "Ljava/lang/Object;"),
                ("listeners", "Ljava/util/Vector;"),
                ("updateLevel", "I"),
                ("compoundEdit", COMPOUND_TYPE),
            ] {
                f.declare_field(PROTECTED, k, d);
            }
            for (k, d) in [
                ("<init>", "()V"),
                ("<init>", "(Ljava/lang/Object;)V"),
                (
                    "addUndoableEditListener",
                    "(Ljavax/swing/event/UndoableEditListener;)V",
                ),
                (
                    "removeUndoableEditListener",
                    "(Ljavax/swing/event/UndoableEditListener;)V",
                ),
                ("getUndoableEditListeners", GET_UNDO_LISTENERS),
                ("beginUpdate", "()V"),
                ("endUpdate", "()V"),
                ("getUpdateLevel", "()I"),
                ("postEdit", POST_EDIT),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(PROTECTED | NATIVE, "_postEdit", POST_EDIT);
            f.declare_method(PROTECTED | NATIVE, "createCompoundEdit", CREATE_GROUP);
        }
        STATEFUL => {
            string_constant(
                f,
                PUBLIC,
                "RCSID",
                "$Id: StateEditable.java,v 1.2 1997/09/08 19:39:08 marklin Exp $",
            );
            f.declare_method(a, "storeState", STATE_CALL);
            f.declare_method(a, "restoreState", STATE_CALL);
        }
        STATE_EDIT => {
            string_constant(
                f,
                PROTECTED,
                "RCSID",
                "$Id: StateEdit.java,v 1.6 1997/10/01 20:05:51 sandipc Exp $",
            );
            f.super_class = Some(BASE_EDIT.into());
            for (k, d) in [
                ("object", STATE_TARGET),
                ("preState", STATE_MAP),
                ("postState", STATE_MAP),
                ("undoRedoName", "Ljava/lang/String;"),
            ] {
                f.declare_field(PROTECTED, k, d);
            }
            for (k, d) in [
                ("<init>", "(Ljavax/swing/undo/StateEditable;)V"),
                ("<init>", STATE_INIT),
                ("getPresentationName", "()Ljava/lang/String;"),
                ("end", "()V"),
                ("undo", "()V"),
                ("redo", "()V"),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(PROTECTED | NATIVE, "init", STATE_INIT);
            f.declare_method(PROTECTED | NATIVE, "removeRedundantState", "()V");
        }
        UNDO_LISTENER => {
            f.interfaces.push("java/util/EventListener".into());
            f.declare_method(a, "undoableEditHappened", UNDO_CALLBACK);
        }
        UNDO_EVENT => {
            f.super_class = Some("java/util/EventObject".into());
            f.declare_field(PRIVATE, "edit", EDIT_TYPE);
            f.declare_method(a, "<init>", UNDO_INIT);
            f.declare_method(a, "getEdit", GET_EDIT);
        }
        NO_UNDO | NO_REDO => {
            f.super_class = Some("java/lang/RuntimeException".into());
            f.declare_method(a, "<init>", "()V");
        }
        EDIT | BASE_EDIT | COMPOUND | HISTORY => {
            for key in [
                "getPresentationName",
                "getUndoPresentationName",
                "getRedoPresentationName",
            ] {
                if name != HISTORY || key != "getPresentationName" {
                    f.declare_method(a, key, "()Ljava/lang/String;");
                }
            }
            if name == HISTORY {
                f.declare_method(a, "getUndoOrRedoPresentationName", "()Ljava/lang/String;");
            }
            if name != EDIT {
                f.declare_method(a, "<init>", "()V");
            }
            if name == BASE_EDIT {
                string_constant(f, PROTECTED, "UndoName", "Undo");
                string_constant(f, PROTECTED, "RedoName", "Redo");
                f.interfaces
                    .extend([EDIT.into(), "java/io/Serializable".into()]);
                for k in ["dead", "undone"] {
                    f.declare_field(0, k, "Z");
                }
            }
            if matches!(name, BASE_EDIT | EDIT) {
                f.declare_method(a, "replaceEdit", ADD_EDIT);
            }
            if name == COMPOUND {
                f.super_class = Some(BASE_EDIT.into());
                f.declare_field(PROTECTED, "edits", EDITS);
                f.declare_field(0, "cursor", "I");
                f.declare_field(0, "limit", "I");
                f.declare_field(0, "closed", "Z");
                f.declare_method(a, "end", "()V");
                f.declare_method(a, "isInProgress", "()Z");
                f.declare_method(PROTECTED | NATIVE, "lastEdit", GET_EDIT);
            }
            if name == HISTORY {
                f.super_class = Some(COMPOUND.into());
                f.interfaces.push(UNDO_LISTENER.into());
                for (k, d) in [
                    ("undoableEditHappened", UNDO_CALLBACK),
                    ("getLimit", "()I"),
                    ("setLimit", "(I)V"),
                    ("discardAllEdits", "()V"),
                    ("undoOrRedo", "()V"),
                    ("canUndoOrRedo", "()Z"),
                ] {
                    f.declare_method(a, k, d);
                }
                f.declare_method(a, "end", "()V");
                for (key, desc) in [
                    ("undoTo", POST_EDIT),
                    ("redoTo", POST_EDIT),
                    ("trimEdits", "(II)V"),
                    ("trimForLimit", "()V"),
                ] {
                    f.declare_method(PROTECTED | NATIVE, key, desc);
                }
                for k in ["editToBeUndone", "editToBeRedone"] {
                    f.declare_method(PROTECTED | NATIVE, k, GET_EDIT);
                }
            }
            for (k, d) in [
                ("canUndo", "()Z"),
                ("canRedo", "()Z"),
                ("undo", "()V"),
                ("redo", "()V"),
                ("die", "()V"),
                ("isSignificant", "()Z"),
                ("addEdit", ADD_EDIT),
            ] {
                f.declare_method(a, k, d);
            }
        }
        _ => return false,
    }
    true
}
