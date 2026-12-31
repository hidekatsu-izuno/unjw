//! Legacy keyboard listeners are exposed through an Action wrapper.
use super::*;
pub const STANDIN: &str = "javax/swing/JComponent$ActionStandin";
pub const LISTENER_TYPE: &str = "Ljava/awt/event/ActionListener;";
pub const REGISTER: &str =
    "(Ljava/awt/event/ActionListener;Ljava/lang/String;Ljavax/swing/KeyStroke;I)V";
pub const NOTIFY: &str =
    "(Ljavax/swing/Action;Ljavax/swing/KeyStroke;Ljava/awt/event/KeyEvent;Ljava/lang/Object;I)Z";
pub const VALUE: &str = "(Ljava/lang/String;)Ljava/lang/Object;";
pub(super) fn standin(f: &mut Definition) {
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
pub const KEY_EVENT: &str = "(Ljava/awt/event/KeyEvent;)V";
pub const KEY_CALLBACKS: [(&str, &str); 3] = [
    ("readPressedKeys", "()[I"),
    ("writePressedKeys", "([I)V"),
    (
        "routeComponentKey",
        "(Ljavax/swing/JComponent;Ljava/awt/event/KeyEvent;)Z",
    ),
];
pub(super) fn component_methods(f: &mut Definition) {
    for (key, desc) in KEY_CALLBACKS {
        f.declare_method(PRIVATE | STATIC | NATIVE, key, desc);
    }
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
pub const CALLBACKS: [(&str, &str); 4] = [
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

pub const PROCESS: &str = "(Ljava/awt/event/KeyEvent;)Z";
pub const CHECK_COMPONENT: &str = "(Ljava/awt/Component;)Z";
pub const BINDING: &str = "(Ljavax/swing/KeyStroke;Ljava/awt/event/KeyEvent;IZ)Z";
