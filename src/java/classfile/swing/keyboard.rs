//! Legacy keyboard listeners are exposed through an Action wrapper.
use super::*;
pub(crate) const STANDIN: &str = "javax/swing/JComponent$ActionStandin";
pub(crate) const LISTENER_TYPE: &str = "Ljava/awt/event/ActionListener;";
pub(crate) const REGISTER: &str =
    "(Ljava/awt/event/ActionListener;Ljava/lang/String;Ljavax/swing/KeyStroke;I)V";
pub(crate) const NOTIFY: &str =
    "(Ljavax/swing/Action;Ljavax/swing/KeyStroke;Ljava/awt/event/KeyEvent;Ljava/lang/Object;I)Z";
pub(crate) const VALUE: &str = "(Ljava/lang/String;)Ljava/lang/Object;";
pub(super) fn standin(f: &mut ClassFile) {
    f.access = FINAL | 0x20;
    f.interfaces.push(ACTION_API.into());
    f.declare_field(0, "actionListener", LISTENER_TYPE);
    f.declare_field(0, "command", component::TEXT);
    for (key, desc) in [
        ("getValue", VALUE),
        ("putValue", action::PUT),
        ("isEnabled", "()Z"),
        ("setEnabled", "(Z)V"),
        ("actionPerformed", button::ACTION_DESC),
        ("addPropertyChangeListener", column::PROPERTY_CALLBACK),
        ("removePropertyChangeListener", column::PROPERTY_CALLBACK),
    ] {
        f.declare_method(PUBLIC | NATIVE, key, desc);
    }
}
pub(crate) const KEY_EVENT: &str = "(Ljava/awt/event/KeyEvent;)V";
pub(super) fn component_methods(f: &mut ClassFile) {
    f.declare_field(PRIVATE | STATIC, "pressedKeys", "[I");
    for key in ["processComponentKeyEvent", "processKeyEvent"] {
        f.declare_method(PROTECTED | NATIVE, key, KEY_EVENT);
    }
    f.declare_method(PUBLIC | NATIVE, "registerKeyboardAction", REGISTER);
    f.declare_method(
        PUBLIC | NATIVE,
        "registerKeyboardAction",
        "(Ljava/awt/event/ActionListener;Ljavax/swing/KeyStroke;I)V",
    );
    f.declare_method(PROTECTED | NATIVE, "processKeyBinding", BINDING);
}
pub(crate) const CALLBACKS: [(&str, &str); 4] = [
    ("commandString", "(Ljavax/swing/Action;)Ljava/lang/String;"),
    (
        "characterString",
        "(Ljava/awt/event/KeyEvent;)Ljava/lang/String;",
    ),
    (
        "performAction",
        "(Ljavax/swing/Action;Ljava/lang/Object;Ljava/lang/String;Ljava/awt/event/KeyEvent;I)V",
    ),
    (
        "toggleSource",
        "(Ljavax/swing/Action;Ljava/awt/event/KeyEvent;)V",
    ),
];

pub(crate) const PROCESS: &str = "(Ljava/awt/event/KeyEvent;)Z";
pub(crate) const CHECK_COMPONENT: &str = "(Ljava/awt/Component;)Z";
pub(crate) const BINDING: &str = "(Ljavax/swing/KeyStroke;Ljava/awt/event/KeyEvent;IZ)Z";
