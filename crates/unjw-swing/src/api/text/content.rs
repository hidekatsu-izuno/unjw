//! AbstractDocument.Content and its UTF-16 implementations.
use super::*;
pub mod document;
pub const CONTENT: &str = "javax/swing/text/AbstractDocument$Content";
pub const GAP: &str = "javax/swing/text/GapContent";
pub const FLAT: &str = "javax/swing/text/StringContent";
pub const VECTOR: &str = "javax/swing/text/GapVector";
pub const GAP_MARK: &str = "javax/swing/text/GapContent$StickyPosition";
pub const FLAT_MARK: &str = "javax/swing/text/StringContent$StickyPosition";
pub const GAP_INSERT: &str = "javax/swing/text/GapContent$InsertUndo";
pub const GAP_REMOVE: &str = "javax/swing/text/GapContent$RemoveUndo";
pub const FLAT_INSERT: &str = "javax/swing/text/StringContent$InsertUndo";
pub const FLAT_REMOVE: &str = "javax/swing/text/StringContent$RemoveUndo";
pub const SAVED: &str = "javax/swing/text/UnjwContentPosition";
pub const INSERT: &str = "(ILjava/lang/String;)Ljavax/swing/undo/UndoableEdit;";
pub const REMOVE: &str = "(II)Ljavax/swing/undo/UndoableEdit;";
pub const READ_CHARS: &str = "(IILjavax/swing/text/Segment;)V";
pub const ALTER: &str = "(II[CI)V";
pub const CONTENT_TYPE: &str = "Ljavax/swing/text/AbstractDocument$Content;";
pub const ARRAY: &str = "[C";
pub const CAPTURE: &str = "(Ljava/util/Vector;II)Ljava/util/Vector;";
pub const RESTORE: &str = "(Ljava/util/Vector;)V";
pub const RESTORE_GAP: &str = "(Ljava/util/Vector;II)V";
pub const LIST: &str = "Ljava/util/Vector;";
pub const INIT: &str =
    "(Ljavax/swing/text/AbstractDocument$Content;ILjava/lang/String;Ljava/util/Vector;)V";
pub const STRING_TYPE: &str = "Ljava/lang/String;";

pub fn binding(name: &str) -> bool {
    matches!(
        name,
        CONTENT
            | GAP
            | FLAT
            | VECTOR
            | GAP_MARK
            | FLAT_MARK
            | GAP_INSERT
            | GAP_REMOVE
            | FLAT_INSERT
            | FLAT_REMOVE
            | SAVED
    )
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if name == FLAT {
        f.access |= FINAL;
    }
    if name == SAVED {
        f.access &= !PUBLIC;
        f.declare_field(0, "offset", "I");
        f.declare_field(0, "position", OBJ);
        f.declare_field(0, "next", OBJ);
        return;
    }
    if matches!(name, GAP_MARK | FLAT_MARK) {
        f.access &= !PUBLIC;
        f.access |= FINAL;
        f.interfaces.push(POSITION.into());
        f.declare_field(0, "offset", "I");
        f.declare_method(a, "getOffset", "()I");
        f.declare_method(a, "toString", "()Ljava/lang/String;");
        return;
    }
    if matches!(name, GAP_INSERT | FLAT_INSERT | GAP_REMOVE | FLAT_REMOVE) {
        f.access &= !PUBLIC;
        f.super_class = Some(crate::api::undo::BASE_EDIT.into());
        f.declare_field(PRIVATE, "content", CONTENT_TYPE);
        f.declare_field(PRIVATE, "offset", "I");
        f.declare_field(PRIVATE, "text", STRING_TYPE);
        f.declare_field(PRIVATE, "positions", LIST);
        f.declare_method(NATIVE, "<init>", INIT);
        for key in ["undo", "redo"] {
            f.declare_method(a, key, "()V");
        }
        return;
    }
    if name == VECTOR {
        f.access = (f.access & !PUBLIC) | ABSTRACT;
        f.interfaces.push("java/io/Serializable".into());
        f.declare_method(NATIVE, "<init>", "()V");
        f.declare_method(
            PROTECTED | ABSTRACT,
            "allocateArray",
            "(I)Ljava/lang/Object;",
        );
        f.declare_method(PROTECTED | ABSTRACT, "getArrayLength", "()I");
        return;
    }
    if name == CONTENT {
        f.access |= ABSTRACT | INTERFACE;
    }
    for (key, desc) in [
        ("length", "()I"),
        ("getString", READ),
        ("getChars", READ_CHARS),
        ("insertString", INSERT),
        ("remove", REMOVE),
        ("createPosition", CREATE_POS),
    ] {
        f.declare_method(
            if name == CONTENT {
                PUBLIC | ABSTRACT
            } else {
                a
            },
            key,
            desc,
        );
    }
    if name == CONTENT {
        return;
    }
    f.interfaces
        .extend([CONTENT.into(), "java/io/Serializable".into()]);
    f.declare_field(PRIVATE, "data", ARRAY);
    f.declare_field(PRIVATE, "start", "I");
    f.declare_field(PRIVATE, "end", "I");
    f.declare_field(PRIVATE, "marks", OBJ);
    f.declare_method(a, "<init>", "()V");
    f.declare_method(a, "<init>", "(I)V");
    f.declare_method(PRIVATE | NATIVE, "change", ALTER);
    f.declare_method(p, "getPositionsInRange", CAPTURE);
    f.declare_method(
        p,
        "updateUndoPositions",
        if name == GAP { RESTORE_GAP } else { RESTORE },
    );
    if name == GAP {
        f.super_class = Some(VECTOR.into());
        f.declare_method(p, "allocateArray", "(I)Ljava/lang/Object;");
        f.declare_method(p, "getArrayLength", "()I");
        f.declare_method(p | FINAL, "getArray", "()Ljava/lang/Object;");
        for key in ["getGapStart", "getGapEnd"] {
            f.declare_method(p | FINAL, key, "()I");
        }
        for key in ["shiftGap", "shiftEnd", "shiftGapStartDown", "shiftGapEndUp"] {
            f.declare_method(p, key, "(I)V");
        }
        f.declare_method(p, "resetMarksAtZero", "()V");
        f.declare_method(p, "replace", "(IILjava/lang/Object;I)V");
    }
}
