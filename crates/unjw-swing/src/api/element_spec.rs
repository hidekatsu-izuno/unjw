//! Element descriptions used by styled document readers and undoable edits.
use super::*;
use super::{
    attributes::{PARENT, SET},
    element_cursor::NODE,
    undo::BASE_EDIT,
};
pub const SPEC: &str = "javax/swing/text/DefaultStyledDocument$ElementSpec";
pub const CHANGE: &str = "javax/swing/text/DefaultStyledDocument$AttributeUndoableEdit";
pub const STYLE_CHANGE: &str = "javax/swing/text/DefaultStyledDocument$StyleChangeUndoableEdit";
pub const ABSTRACT: &str = "Ljavax/swing/text/AbstractDocument$AbstractElement;";
pub const STYLE: &str = "Ljavax/swing/text/Style;";
pub fn binding(n: &str) -> bool {
    matches!(n, SPEC | CHANGE | STYLE_CHANGE)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == SPEC {
        for (i, key) in [
            "StartTagType",
            "EndTagType",
            "ContentType",
            "JoinPreviousDirection",
            "JoinNextDirection",
            "OriginateDirection",
            "JoinFractureDirection",
        ]
        .iter()
        .enumerate()
        {
            let value = f.literal(Literal::Integer(i as i32 + 1));
            f.declare_field(PUBLIC | STATIC | FINAL, key, "S");
            f.fields.last_mut().unwrap().constant = Some(value);
        }
        for (key, ty) in [
            ("attr", SET),
            ("type", "S"),
            ("len", "I"),
            ("direction", "S"),
            ("offs", "I"),
            ("data", "[C"),
        ] {
            f.declare_field(PRIVATE, key, ty);
        }
        for (k, d) in [
            ("<init>", "(Ljavax/swing/text/AttributeSet;S)V"),
            ("<init>", "(Ljavax/swing/text/AttributeSet;SI)V"),
            ("<init>", "(Ljavax/swing/text/AttributeSet;S[CII)V"),
            ("setType", "(S)V"),
            ("getType", "()S"),
            ("setDirection", "(S)V"),
            ("getDirection", "()S"),
            ("getArray", "()[C"),
            ("getAttributes", PARENT),
            ("getOffset", "()I"),
            ("getLength", "()I"),
            ("toString", "()Ljava/lang/String;"),
        ] {
            f.declare_method(a, k, d);
        }
    } else {
        f.super_class = Some(BASE_EDIT.into());
        if n == CHANGE {
            for (k, d) in [
                ("element", NODE),
                ("newAttributes", SET),
                ("copy", SET),
                ("isReplacing", "Z"),
            ] {
                f.declare_field(PROTECTED, k, d);
            }
            f.declare_method(
                a,
                "<init>",
                "(Ljavax/swing/text/Element;Ljavax/swing/text/AttributeSet;Z)V",
            );
        } else {
            f.access = 0;
            for (k, d) in [
                ("element", ABSTRACT),
                ("newStyle", STYLE),
                ("oldStyle", SET),
            ] {
                f.declare_field(PROTECTED, k, d);
            }
            f.declare_method(
                a,
                "<init>",
                "(Ljavax/swing/text/AbstractDocument$AbstractElement;Ljavax/swing/text/Style;)V",
            );
        }
        for k in ["undo", "redo"] {
            f.declare_method(a, k, "()V");
        }
    }
}
