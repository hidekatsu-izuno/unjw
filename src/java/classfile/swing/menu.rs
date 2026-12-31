//! Menu path and input event declarations.
use super::*;
pub(crate) const MENU: &str = "javax/swing/MenuElement";
pub(crate) const MENUS: &str = "javax/swing/MenuSelectionManager";
pub(crate) const MENU_PATH: &str = "[Ljavax/swing/MenuElement;";
pub(crate) const MENU_MANAGER: &str = "Ljavax/swing/MenuSelectionManager;";
pub(crate) const MOUSE: &str = "javax/swing/event/MenuDragMouseEvent";
pub(crate) const KEY: &str = "javax/swing/event/MenuKeyEvent";
pub(crate) const MOUSE_BASE: &str = "java/awt/event/MouseEvent";
pub(crate) const KEY_BASE: &str = "java/awt/event/KeyEvent";
pub(crate) const INPUT_ADAPTER: &str = "javax/swing/event/MouseInputAdapter";
pub(crate) const SUPPORT_EDT: &str = "javax/swing/event/SwingPropertyChangeSupport";
pub(crate) const POST_EDT: &str = "javax/swing/event/UnjwPropertyNotification";
pub(crate) const PROP_EVENT: &str = "Ljava/beans/PropertyChangeEvent;";
pub(crate) const FIRE_PROP: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub(crate) const GET_MENU: &str = "()[Ljavax/swing/MenuElement;";
pub(crate) const SET_MENU: &str = "([Ljavax/swing/MenuElement;)V";
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        MENUS | MOUSE | KEY | INPUT_ADAPTER | SUPPORT_EDT | POST_EDT
    )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let a = PUBLIC | NATIVE;
    let api = PUBLIC | ABSTRACT;
    match name {
        SUPPORT_EDT => {
            f.access |= FINAL;
            f.super_class = Some(column::PROPS.into());
            f.declare_field(PRIVATE | FINAL, "notifyOnEDT", "Z");
            for (key, d) in [
                ("<init>", "(Ljava/lang/Object;)V"),
                ("<init>", "(Ljava/lang/Object;Z)V"),
                ("isNotifyOnEDT", "()Z"),
                ("firePropertyChange", FIRE_PROP),
            ] {
                f.declare_method(a, key, d);
            }
        }
        POST_EDT => {
            f.access = FINAL;
            f.interfaces.push("java/lang/Runnable".into());
            f.declare_field(0, "target", "Ljava/lang/Object;");
            f.declare_field(0, "event", PROP_EVENT);
            f.declare_method(a, "run", "()V");
        }
        INPUT_ADAPTER => {
            f.access |= ABSTRACT;
            f.super_class = Some("java/awt/event/MouseAdapter".into());
            f.interfaces
                .push("javax/swing/event/MouseInputListener".into());
            f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
        }
        MENU => {
            f.access |= ABSTRACT | INTERFACE;
            for (k, d) in [
                ("getComponent", "()Ljava/awt/Component;"),
                ("getSubElements", GET_MENU),
                ("menuSelectionChanged", "(Z)V"),
                (
                    "processMouseEvent",
                    "(Ljava/awt/event/MouseEvent;[Ljavax/swing/MenuElement;Ljavax/swing/MenuSelectionManager;)V",
                ),
                (
                    "processKeyEvent",
                    "(Ljava/awt/event/KeyEvent;[Ljavax/swing/MenuElement;Ljavax/swing/MenuSelectionManager;)V",
                ),
            ] {
                f.declare_method(api, k, d);
            }
        }
        MENUS => {
            f.declare_field(PRIVATE | STATIC, "instance", MENU_MANAGER);
            f.declare_field(PRIVATE, "selection", "Ljava/util/Vector;");
            f.declare_field(PRIVATE, "listeners", "Ljava/lang/Object;");
            f.declare_field(
                PROTECTED | TRANSIENT,
                "changeEvent",
                "Ljavax/swing/event/ChangeEvent;",
            );
            f.declare_method(
                a | STATIC,
                "defaultManager",
                "()Ljavax/swing/MenuSelectionManager;",
            );
            f.declare_method(PROTECTED | NATIVE, "fireStateChanged", "()V");
            for (k, d) in [
                ("<init>", "()V"),
                ("getSelectedPath", GET_MENU),
                ("setSelectedPath", SET_MENU),
                ("clearSelectedPath", "()V"),
                ("addChangeListener", "(Ljavax/swing/event/ChangeListener;)V"),
                (
                    "removeChangeListener",
                    "(Ljavax/swing/event/ChangeListener;)V",
                ),
                (
                    "getChangeListeners",
                    "()[Ljavax/swing/event/ChangeListener;",
                ),
            ] {
                f.declare_method(a, k, d);
            }
        }
        MOUSE | KEY => {
            f.super_class = Some(if name == MOUSE { MOUSE_BASE } else { KEY_BASE }.into());
            f.declare_field(PRIVATE, "path", MENU_PATH);
            f.declare_field(PRIVATE, "manager", MENU_MANAGER);
            f.declare_method(a, "getPath", GET_MENU);
            f.declare_method(
                a,
                "getMenuSelectionManager",
                "()Ljavax/swing/MenuSelectionManager;",
            );
            let args: &[&str] = if name == MOUSE {
                &["IJIIIIZ", "IJIIIIIIZ"]
            } else {
                &["IJIIC"]
            };
            for desc in args {
                f.declare_method(
                    a,
                    "<init>",
                    &format!("(Ljava/awt/Component;{desc}{MENU_PATH}{MENU_MANAGER})V"),
                );
            }
        }
        _ => return false,
    }
    true
}
