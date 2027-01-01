use super::*;
use super::{
    attributes::{PAINT, STR},
    text_actions::{ARRAY, INIT, PERFORM, TEXT_ACTION},
};
pub const BASE: &str = "javax/swing/text/StyledEditorKit$StyledTextAction";
pub const FAMILY: &str = "javax/swing/text/StyledEditorKit$FontFamilyAction";
pub const SIZE: &str = "javax/swing/text/StyledEditorKit$FontSizeAction";
pub const ALIGN: &str = "javax/swing/text/StyledEditorKit$AlignmentAction";
pub const COLOR: &str = "javax/swing/text/StyledEditorKit$ForegroundAction";
pub const BOLD: &str = "javax/swing/text/StyledEditorKit$BoldAction";
pub const ITALIC: &str = "javax/swing/text/StyledEditorKit$ItalicAction";
pub const UNDERLINE: &str = "javax/swing/text/StyledEditorKit$UnderlineAction";
pub const BREAK: &str = "javax/swing/text/StyledEditorKit$StyledInsertBreakAction";
pub const GET_EDITOR: &str = "(Ljava/awt/event/ActionEvent;)Ljavax/swing/JEditorPane;";
pub const DOC: &str = "(Ljavax/swing/JEditorPane;)Ljavax/swing/text/StyledDocument;";
pub const GET_STYLE_KIT: &str = "(Ljavax/swing/JEditorPane;)Ljavax/swing/text/StyledEditorKit;";
pub const APPLY: &str = "(Ljavax/swing/JEditorPane;Ljavax/swing/text/AttributeSet;Z)V";
pub const INIT_NUMBER: &str = "(Ljava/lang/String;I)V";
pub const INIT_FAMILY: &str = "(Ljava/lang/String;Ljava/lang/String;)V";
pub const INIT_COLOR: &str = "(Ljava/lang/String;Ljava/awt/Color;)V";
pub const TOGGLES: [(&str, &str); 4] = [
    (BOLD, "font-bold"),
    (ITALIC, "font-italic"),
    (BREAK, "insert-break"),
    (UNDERLINE, "font-underline"),
];
pub fn setting(name: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match name {
        FAMILY => ("family", STR, INIT_FAMILY),
        SIZE => ("size", "I", INIT_NUMBER),
        ALIGN => ("a", "I", INIT_NUMBER),
        COLOR => ("fg", PAINT, INIT_COLOR),
        _ => return None,
    })
}
pub fn binding(name: &str) -> bool {
    matches!(
        name,
        BASE | FAMILY | SIZE | ALIGN | COLOR | BOLD | ITALIC | UNDERLINE | BREAK
    )
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == BASE {
        f.access |= ABSTRACT;
        f.super_class = Some(TEXT_ACTION.into());
        f.declare_method(a, "<init>", INIT);
        for (k, d) in [
            ("getEditor", GET_EDITOR),
            ("getStyledDocument", DOC),
            ("getStyledEditorKit", GET_STYLE_KIT),
            ("setCharacterAttributes", APPLY),
            ("setParagraphAttributes", APPLY),
        ] {
            f.declare_method(PROTECTED | FINAL | NATIVE, k, d);
        }
        f.declare_field(PRIVATE | STATIC, "commands", ARRAY);
        f.declare_method(STATIC | NATIVE, "styledActions", editor_kit::ACTIONS);
    } else {
        f.super_class = Some(BASE.into());
        if let Some((k, d, init)) = setting(name) {
            f.declare_field(PRIVATE, k, d);
            f.declare_method(a, "<init>", init);
        } else if name == BREAK {
            f.access &= !PUBLIC;
            f.declare_method(NATIVE, "<init>", "()V");
        } else {
            f.declare_method(a, "<init>", "()V");
        }
        f.declare_method(a, "actionPerformed", PERFORM);
    }
}
