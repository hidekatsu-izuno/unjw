use super::*;
pub(crate) const VETO: &str = "java/beans/VetoableChangeSupport";
pub(crate) const LISTENER_TYPE: &str = "Ljavax/swing/event/EventListenerList;";
pub(crate) const ANCESTOR: &str = "javax/swing/event/AncestorListener";
pub(crate) const LISTENERS: &str = "(Ljava/lang/Class;)[Ljava/util/EventListener;";
pub(crate) const METHODS: &[(&str, &str)] = &[
    ("getListeners", LISTENERS),
    (
        "addAncestorListener",
        "(Ljavax/swing/event/AncestorListener;)V",
    ),
    (
        "removeAncestorListener",
        "(Ljavax/swing/event/AncestorListener;)V",
    ),
    (
        "getAncestorListeners",
        "()[Ljavax/swing/event/AncestorListener;",
    ),
    (
        "addVetoableChangeListener",
        "(Ljava/beans/VetoableChangeListener;)V",
    ),
    (
        "removeVetoableChangeListener",
        "(Ljava/beans/VetoableChangeListener;)V",
    ),
    (
        "getVetoableChangeListeners",
        "()[Ljava/beans/VetoableChangeListener;",
    ),
    ("fireVetoableChange", action::FIRE),
];
pub(super) fn declare(f: &mut ClassFile) {
    f.declare_field(PROTECTED, "listenerList", LISTENER_TYPE);
    f.declare_field(PRIVATE, "ancestors", LISTENER_TYPE);
    f.declare_field(PRIVATE, "notifier", NOTIFIER_TYPE);
    f.declare_field(PRIVATE, "vetoSupport", "Ljava/beans/VetoableChangeSupport;");
    for &(name, desc) in METHODS {
        let visibility = if name.starts_with("fire") {
            PROTECTED
        } else {
            PUBLIC
        };
        let sync = if name.contains("VetoableChangeListener") {
            SYNCHRONIZED
        } else {
            0
        };
        f.declare_method(visibility | sync | NATIVE, name, desc);
    }
}

pub(crate) const NOTIFIER: &str = "javax/swing/AncestorNotifier";
pub(crate) const NOTIFIER_TYPE: &str = "Ljavax/swing/AncestorNotifier;";
pub(crate) const INIT: &str = "(Ljavax/swing/JComponent;)V";
pub(crate) const CHANGE: &str = "(ILjava/awt/Component;Ljava/awt/Container;)V";
pub(super) fn notifier(f: &mut ClassFile) {
    f.access = 0x20;
    f.interfaces.extend([
        "java/awt/event/ComponentListener".into(),
        "java/beans/PropertyChangeListener".into(),
        "java/io/Serializable".into(),
    ]);
    f.declare_field(PRIVATE, "root", "Ljavax/swing/JComponent;");
    f.declare_field(TRANSIENT, "firstInvisibleAncestor", "Ljava/awt/Component;");
    f.declare_method(NATIVE, "<init>", INIT);
    f.declare_method(NATIVE, "removeAllListeners", "()V");
    f.declare_method(PRIVATE | NATIVE, "observe", CHANGE);
    f.declare_method(
        PUBLIC | NATIVE,
        "propertyChange",
        "(Ljava/beans/PropertyChangeEvent;)V",
    );
    for key in [
        "componentMoved",
        "componentResized",
        "componentHidden",
        "componentShown",
    ] {
        f.declare_method(PUBLIC | NATIVE, key, "(Ljava/awt/event/ComponentEvent;)V");
    }
}
