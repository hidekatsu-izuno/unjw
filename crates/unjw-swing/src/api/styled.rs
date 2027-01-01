//! Styled document public surface and its paragraph and character elements.
use super::*;
use super::{
    attributes::NAMES,
    style_context::{ADD_STYLE, COLOR_GET, CT, GET_STYLE, SET_FONT},
    text::{BASE_DOC, BRANCH, GET_LINE, GET_ROOT, LEAF},
};
pub const DOC: &str = "javax/swing/text/DefaultStyledDocument";
pub const SECTION: &str = "javax/swing/text/DefaultStyledDocument$SectionElement";
pub const PARA: &str = "javax/swing/text/DefaultStyledDocument$Paragraph";
pub const RUN: &str = "javax/swing/text/DefaultStyledDocument$Run";
pub const SET_ATTR: &str = "(IILjavax/swing/text/AttributeSet;Z)V";
pub const LOGICAL: &str = "(ILjavax/swing/text/Style;)V";
pub const GET_LOGICAL: &str = "(I)Ljavax/swing/text/Style;";
pub const EVENT: &str = "Ljavax/swing/text/AbstractDocument$DefaultDocumentEvent;";
pub const SWAP: &str = "(Ljavax/swing/text/AbstractDocument$DefaultDocumentEvent;)V";
pub const REINSERT: &str = "(I[CLjavax/swing/text/AbstractDocument$DefaultDocumentEvent;)V";
pub const DELETE: &str = "(IILjavax/swing/text/AbstractDocument$DefaultDocumentEvent;)V";
pub const CHANGED: &str = "(II[Ljavax/swing/text/Element;)V";
pub const SNAPSHOT: &str = "()[Ljavax/swing/text/Element;";
pub const INSERT: &str = "(IIILjavax/swing/text/AttributeSet;Z[C)V";
pub const CREATE: &str =
    "(Ljavax/swing/text/Element;Ljavax/swing/text/AttributeSet;IIII)Ljavax/swing/text/Element;";
pub const MERGE: &str = "(Ljavax/swing/text/AttributeSet;Ljavax/swing/text/AttributeSet;Z)Ljavax/swing/text/AttributeSet;";
pub const DELEGATE: [(&str, &str); 7] = [
    ("addStyle", ADD_STYLE),
    ("getStyle", GET_STYLE),
    ("removeStyle", "(Ljava/lang/String;)V"),
    ("getStyleNames", NAMES),
    ("getFont", SET_FONT),
    ("getForeground", COLOR_GET),
    ("getBackground", COLOR_GET),
];
pub fn binding(name: &str) -> bool {
    matches!(name, DOC | SECTION | PARA | RUN)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    element_buffer::extend(f, name);
    if name == DOC {
        style_listeners::declare(f, name);
        f.declare_method(PROTECTED | NATIVE, "insertUpdate", text::INSERT_UPDATE);
        f.declare_method(PROTECTED | NATIVE, "removeUpdate", text::REMOVE_UPDATE);
    }
    if name != DOC {
        f.super_class = Some(if name == RUN { LEAF } else { BRANCH }.into());
        if name != SECTION {
            f.access = FINAL;
        }
        for key in ["from", "to"] {
            f.declare_field(0, key, "I");
        }
        if name != RUN {
            f.declare_field(0, "elements", text::ELEMENT_ARRAY);
            f.declare_method(a, "getElement", GET_LINE);
            f.declare_method(a, "getElementCount", "()I");
            f.declare_method(a, "getElementIndex", "(I)I");
        }
        for key in ["getStartOffset", "getEndOffset"] {
            f.declare_method(a, key, "()I");
        }
        if name == SECTION {
            f.declare_method(a, "getName", "()Ljava/lang/String;");
        }
        return;
    }
    f.super_class = Some(BASE_DOC.into());
    f.interfaces.push("javax/swing/text/StyledDocument".into());
    f.declare_field(PRIVATE, "styles", CT);
    f.declare_field(PRIVATE, "section", element_cursor::NODE);
    let size = f.literal(Literal::Integer(4096));
    f.declare_field(PUBLIC | STATIC | FINAL, "BUFFER_SIZE_DEFAULT", "I");
    f.fields.last_mut().unwrap().constant = Some(size);
    for (k, d) in DELEGATE.into_iter().chain([
        ("<init>", "()V"),
        ("<init>", "(Ljavax/swing/text/StyleContext;)V"),
        (
            "<init>",
            "(Ljavax/swing/text/AbstractDocument$Content;Ljavax/swing/text/StyleContext;)V",
        ),
        ("removeElement", "(Ljavax/swing/text/Element;)V"),
        ("getDefaultRootElement", GET_ROOT),
        ("getParagraphElement", GET_LINE),
        ("getCharacterElement", GET_LINE),
        ("getLogicalStyle", GET_LOGICAL),
        ("setLogicalStyle", LOGICAL),
        ("setCharacterAttributes", SET_ATTR),
        ("setParagraphAttributes", SET_ATTR),
    ]) {
        f.declare_method(a, k, d);
    }
    for (k, d) in [
        ("createNode", CREATE),
        ("mergeStyles", MERGE),
        ("updateRuns", INSERT),
        ("changed", CHANGED),
        ("snapshot", SNAPSHOT),
        ("swapRuns", SWAP),
    ] {
        f.declare_method(FINAL | NATIVE, k, d);
    }
}
