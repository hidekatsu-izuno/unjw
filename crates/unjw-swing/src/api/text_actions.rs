//! Names and registration order of the actions shared by DefaultEditorKit.
use super::*;
pub const TEXT_ACTION: &str = "javax/swing/text/TextAction";
pub const ARRAY: &str = "[Ljavax/swing/Action;";
pub const INIT: &str = "(Ljava/lang/String;)V";
pub const PRIVATE_INIT: &str = "(Ljava/lang/String;I)V";
pub const AUGMENT: &str = "([Ljavax/swing/Action;[Ljavax/swing/Action;)[Ljavax/swing/Action;";
pub const TARGET: &str = "(Ljava/awt/event/ActionEvent;)Ljavax/swing/text/JTextComponent;";
pub const FOCUSED: &str = "()Ljavax/swing/text/JTextComponent;";
pub const PERFORM: &str = "(Ljava/awt/event/ActionEvent;)V";
pub const FIELD_ACTION: &str = "javax/swing/JTextField$NotifyAction";
pub const COMMANDS: &[(&str, &str)] = &[
    ("InsertContentAction", "insert-content"),
    ("DeletePrevCharAction", "delete-previous"),
    ("DeleteNextCharAction", "delete-next"),
    ("ReadOnlyAction", "set-read-only"),
    ("DeleteWordAction", "delete-previous-word"),
    ("DeleteWordAction", "delete-next-word"),
    ("WritableAction", "set-writable"),
    ("CutAction", "cut-to-clipboard"),
    ("CopyAction", "copy-to-clipboard"),
    ("PasteAction", "paste-from-clipboard"),
    ("VerticalPageAction", "page-up"),
    ("VerticalPageAction", "page-down"),
    ("VerticalPageAction", "selection-page-up"),
    ("VerticalPageAction", "selection-page-down"),
    ("PageAction", "selection-page-left"),
    ("PageAction", "selection-page-right"),
    ("InsertBreakAction", "insert-break"),
    ("BeepAction", "beep"),
    ("NextVisualPositionAction", "caret-forward"),
    ("NextVisualPositionAction", "caret-backward"),
    ("NextVisualPositionAction", "selection-forward"),
    ("NextVisualPositionAction", "selection-backward"),
    ("NextVisualPositionAction", "caret-up"),
    ("NextVisualPositionAction", "caret-down"),
    ("NextVisualPositionAction", "selection-up"),
    ("NextVisualPositionAction", "selection-down"),
    ("BeginWordAction", "caret-begin-word"),
    ("EndWordAction", "caret-end-word"),
    ("BeginWordAction", "selection-begin-word"),
    ("EndWordAction", "selection-end-word"),
    ("PreviousWordAction", "caret-previous-word"),
    ("NextWordAction", "caret-next-word"),
    ("PreviousWordAction", "selection-previous-word"),
    ("NextWordAction", "selection-next-word"),
    ("BeginLineAction", "caret-begin-line"),
    ("BeginLineUpAction", "caret-begin-line-and-up"),
    ("EndLineAction", "caret-end-line"),
    ("EndLineDownAction", "caret-end-line-and-down"),
    ("BeginLineAction", "selection-begin-line"),
    ("EndLineAction", "selection-end-line"),
    ("BeginParagraphAction", "caret-begin-paragraph"),
    ("EndParagraphAction", "caret-end-paragraph"),
    ("BeginParagraphAction", "selection-begin-paragraph"),
    ("EndParagraphAction", "selection-end-paragraph"),
    ("BeginAction", "caret-begin"),
    ("EndAction", "caret-end"),
    ("BeginAction", "selection-begin"),
    ("EndAction", "selection-end"),
    ("DefaultKeyTypedAction", "default-typed"),
    ("InsertTabAction", "insert-tab"),
    ("SelectWordAction", "select-word"),
    ("SelectLineAction", "select-line"),
    ("SelectParagraphAction", "select-paragraph"),
    ("SelectAllAction", "select-all"),
    ("UnselectAction", "unselect"),
    (
        "ToggleComponentOrientationAction",
        "toggle-componentOrientation",
    ),
    ("DumpModelAction", "dump-model"),
];
pub fn exported(short: &str) -> bool {
    matches!(
        short,
        "InsertContentAction"
            | "InsertBreakAction"
            | "InsertTabAction"
            | "DefaultKeyTypedAction"
            | "CutAction"
            | "CopyAction"
            | "PasteAction"
            | "BeepAction"
    )
}
pub fn binding(n: &str) -> bool {
    matches!(n, TEXT_ACTION | FIELD_ACTION)
        || n.strip_prefix("javax/swing/text/DefaultEditorKit$")
            .is_some_and(|short| COMMANDS.iter().any(|&(k, _)| k == short))
}
pub fn handles(n: &str, key: &str) -> bool {
    binding(n)
        || (n == text::TEXT_COMPONENT && matches!(key, "getActions" | "cut" | "copy" | "paste"))
        || (n == text::INPUT && key == "getActions")
}
pub(super) fn component(f: &mut Definition, n: &str) {
    f.declare_method(PUBLIC | NATIVE, "getActions", editor_kit::ACTIONS);
    if n == text::TEXT_COMPONENT {
        for k in ["cut", "copy", "paste"] {
            f.declare_method(PUBLIC | NATIVE, k, "()V");
        }
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == TEXT_ACTION {
        f.super_class = Some(action::ACTION.into());
        f.access |= ABSTRACT;
        f.declare_method(a, "<init>", INIT);
        f.declare_method(PROTECTED | NATIVE | FINAL, "getTextComponent", TARGET);
        f.declare_method(PROTECTED | NATIVE | FINAL, "getFocusedComponent", FOCUSED);
        f.declare_method(a | STATIC | FINAL, "augmentList", AUGMENT);
        f.declare_field(PRIVATE | STATIC, "commands", ARRAY);
        f.declare_method(NATIVE | STATIC, "defaultActions", editor_kit::ACTIONS);
    } else {
        f.super_class = Some(TEXT_ACTION.into());
        let short = n.rsplit('$').next().unwrap();
        if exported(short) || n == FIELD_ACTION {
            f.declare_method(a, "<init>", "()V");
        } else {
            f.access &= !PUBLIC;
            f.declare_method(NATIVE, "<init>", PRIVATE_INIT);
            f.declare_field(PRIVATE | FINAL, "index", "I");
        }
        f.declare_method(a, "actionPerformed", PERFORM);
    }
}
pub mod edit;
