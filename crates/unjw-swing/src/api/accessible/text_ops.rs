//! AccessibleJTextComponent's public listener, action and editing contracts.
use super::*;
pub const NOTIFY: &str =
    "javax/swing/text/JTextComponent$AccessibleJTextComponent$TextNotification";
pub const SEQ: &str = "Ljavax/accessibility/AccessibleTextSequence;";
pub const INIT: &str =
    "(Ljavax/accessibility/AccessibleContext;Ljava/lang/Object;Ljava/lang/Object;)V";
pub const EXTRA: &[(&str, &str)] = &[
    (
        "getAccessibleAction",
        "()Ljavax/accessibility/AccessibleAction;",
    ),
    ("getAccessibleActionCount", "()I"),
    ("getAccessibleActionDescription", "(I)Ljava/lang/String;"),
    ("doAccessibleAction", "(I)Z"),
    ("getIndexAtPoint", "(Ljava/awt/Point;)I"),
    ("getCharacterBounds", "(I)Ljava/awt/Rectangle;"),
    ("getTextBounds", "(II)Ljava/awt/Rectangle;"),
    (
        "getCharacterAttribute",
        "(I)Ljavax/swing/text/AttributeSet;",
    ),
    ("cut", "(II)V"),
    ("paste", "(I)V"),
    ("setAttributes", "(IILjavax/swing/text/AttributeSet;)V"),
    ("addPropertyChangeListener", column::PROPERTY_CALLBACK),
    ("removePropertyChangeListener", column::PROPERTY_CALLBACK),
    ("caretUpdate", "(Ljavax/swing/event/CaretEvent;)V"),
    ("insertUpdate", text::CALLBACK),
    ("removeUpdate", text::CALLBACK),
    ("changedUpdate", text::CALLBACK),
];
pub(super) fn declare(f: &mut Definition) {
    f.interfaces.extend([
        "javax/accessibility/AccessibleAction".into(),
        "javax/swing/event/CaretListener".into(),
        text::DOC_LISTENER.into(),
    ]);
    for &(k, d) in EXTRA {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for (k, d) in [
        ("caretPos", "I"),
        ("previousText", "Ljava/lang/String;"),
        ("pendingRemoval", SEQ),
        ("textListeners", "Ljava/util/ArrayList;"),
    ] {
        f.declare_field(PRIVATE | TRANSIENT, k, d);
    }
    for (k, d) in [
        ("trackDocument", text::SET_DOC),
        ("snapshot", "()V"),
        ("flushRemoval", "()V"),
        ("textChanged", "(Ljava/lang/Object;Ljava/lang/Object;)V"),
    ] {
        f.declare_method(NATIVE, k, d);
    }
}
pub(super) fn notification(f: &mut Definition) {
    f.interfaces.push("java/lang/Runnable".into());
    for (k, d) in [
        ("context", "Ljavax/accessibility/AccessibleContext;"),
        ("before", "Ljava/lang/Object;"),
        ("after", "Ljava/lang/Object;"),
    ] {
        f.declare_field(PRIVATE, k, d);
    }
    f.declare_method(NATIVE, "<init>", INIT);
    f.declare_method(PUBLIC | NATIVE, "run", "()V");
}
