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
        WIN_LISTENER
            | ACTION_MENU_ITEM
            | ACTION_POPUP_ITEM
            | MENU_CHANGE
            | SUBMENU
            | MENUS
            | MOUSE
            | KEY
            | INPUT_ADAPTER
            | SUPPORT_EDT
            | POST_EDT
    )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let a = PUBLIC | NATIVE;
    let api = PUBLIC | ABSTRACT;
    match name {
        WIN_LISTENER => {
            f.super_class = Some("java/awt/event/WindowAdapter".into());
            f.interfaces.push("java/io/Serializable".into());
            f.declare_field(PRIVATE, "menu", "Ljavax/swing/JMenu;");
            f.declare_field(0, "popupMenu", POPUP_TYPE);
            f.declare_method(a, "<init>", WIN_INIT);
            f.declare_method(a, "windowClosing", "(Ljava/awt/event/WindowEvent;)V");
        }
        ACTION_MENU_ITEM | ACTION_POPUP_ITEM => {
            let parent = if name == ACTION_MENU_ITEM {
                SUBMENU
            } else {
                component::POPUP_MENU
            };
            f.super_class = Some(component::MENU_ITEM.into());
            f.declare_field(PRIVATE, "owner", &format!("L{parent};"));
            f.declare_method(NATIVE, "<init>", &format!("(L{parent};)V"));
            f.declare_method(
                PROTECTED | NATIVE,
                "createActionPropertyChangeListener",
                component::MAKE_RELAY,
            );
        }
        MENU_CHANGE => {
            f.interfaces.extend([
                "javax/swing/event/ChangeListener".into(),
                "java/io/Serializable".into(),
            ]);
            f.declare_field(PRIVATE, "menu", "Ljavax/swing/JMenu;");
            f.declare_field(PRIVATE, "selected", "Z");
            f.declare_method(a, "<init>", "(Ljavax/swing/JMenu;)V");
            f.declare_method(a, "stateChanged", "(Ljavax/swing/event/ChangeEvent;)V");
        }
        SUBMENU => submenu(f),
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
            f.declare_method(
                PRIVATE | NATIVE,
                "menuDimensions",
                "(Ljava/awt/Component;)J",
            );
            f.declare_method(PRIVATE | NATIVE, "dispatchMouse", DISPATCH_MOUSE);
            f.declare_method(
                a,
                "componentForPoint",
                "(Ljava/awt/Component;Ljava/awt/Point;)Ljava/awt/Component;",
            );
            f.declare_method(a, "processMouseEvent", "(Ljava/awt/event/MouseEvent;)V");
            f.declare_field(PRIVATE | STATIC, "instance", MENU_MANAGER);
            f.declare_field(PRIVATE, "selection", "Ljava/util/Vector;");
            f.declare_field(PROTECTED, "listenerList", component_events::LISTENER_TYPE);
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
                ("processKeyEvent", "(Ljava/awt/event/KeyEvent;)V"),
                ("isComponentPartOfCurrentMenu", "(Ljava/awt/Component;)Z"),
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

pub(crate) const ITEM_KEY: &[&str] = &["Pressed", "Released", "Typed"];
pub(crate) const ITEM_MOUSE: &[&str] = &["Entered", "Exited", "Dragged", "Released"];
pub(super) fn item(f: &mut ClassFile) {
    f.declare_method(PUBLIC | NATIVE, "setUI", "(Ljavax/swing/plaf/MenuItemUI;)V");
    f.declare_method(PUBLIC | NATIVE, "setModel", component::SET_MODEL);
    f.declare_method(PUBLIC | NATIVE, "setEnabled", "(Z)V");
    f.declare_method(
        PROTECTED | NATIVE,
        "configurePropertiesFromAction",
        component::SET_ACTION,
    );
    f.declare_method(
        PROTECTED | NATIVE,
        "actionPropertyChanged",
        component::ACTION_CHANGED,
    );
    let a = PUBLIC | NATIVE;
    f.interfaces.push(MENU.into());
    f.declare_field(PRIVATE, "dragged", "Z");
    f.declare_field(PRIVATE, "accelerator", "Ljavax/swing/KeyStroke;");
    for (key, desc) in [
        ("<init>", "(Ljava/lang/String;I)V"),
        ("isArmed", "()Z"),
        ("setArmed", "(Z)V"),
        ("getAccelerator", "()Ljavax/swing/KeyStroke;"),
        ("setAccelerator", "(Ljavax/swing/KeyStroke;)V"),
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
        f.declare_method(a, key, desc);
    }
    f.declare_method(
        PROTECTED | NATIVE,
        "init",
        "(Ljava/lang/String;Ljavax/swing/Icon;)V",
    );
    for (name, events) in [("MenuKey", ITEM_KEY), ("MenuDragMouse", ITEM_MOUSE)] {
        let listener = format!("Ljavax/swing/event/{name}Listener;");
        for op in ["add", "remove"] {
            f.declare_method(a, &format!("{op}{name}Listener"), &format!("({listener})V"));
        }
        f.declare_method(a, &format!("get{name}Listeners"), &format!("()[{listener}"));
        let desc = format!("(Ljavax/swing/event/{name}Event;)V");
        f.declare_method(a, &format!("process{name}Event"), &desc);
        for suffix in events {
            f.declare_method(PROTECTED | NATIVE, &format!("fire{name}{suffix}"), &desc);
        }
    }
}

pub(crate) const SUBMENU: &str = "javax/swing/JMenu";
pub(crate) const POPUP_TYPE: &str = "Ljavax/swing/JPopupMenu;";
pub(crate) const GET_POPUP: &str = "()Ljavax/swing/JPopupMenu;";
pub(super) fn submenu(f: &mut ClassFile) {
    let a = PUBLIC | NATIVE;
    f.super_class = Some(component::MENU_ITEM.into());
    f.interfaces
        .extend(["javax/accessibility/Accessible".into(), MENU.into()]);
    f.declare_field(PRIVATE, "customMenuLocation", "Ljava/awt/Point;");
    f.declare_method(PUBLIC | NATIVE, "setMenuLocation", "(II)V");
    f.declare_method(PUBLIC | NATIVE, "setPopupMenuVisible", "(Z)V");
    f.declare_method(
        PROTECTED | NATIVE,
        "getPopupMenuOrigin",
        "()Ljava/awt/Point;",
    );
    notifications(f, false);
    f.declare_method(PROTECTED | NATIVE, "createActionComponent", ACTION_FACTORY);
    f.declare_field(PROTECTED, "popupListener", WIN_TYPE);
    f.declare_method(PROTECTED | NATIVE, "createWinListener", WIN_FACTORY);
    f.declare_method(
        PRIVATE | NATIVE,
        "attachPopup",
        "(Ljavax/swing/JPopupMenu;)V",
    );
    for op in ["setComponentOrientation", "applyComponentOrientation"] {
        f.declare_method(a, op, "(Ljava/awt/ComponentOrientation;)V");
    }
    f.declare_method(PUBLIC | NATIVE, "isSelected", "()Z");
    f.declare_method(PUBLIC | NATIVE, "setSelected", "(Z)V");
    f.declare_method(PUBLIC | NATIVE, "updateUI", "()V");
    f.declare_method(PUBLIC | NATIVE, "doClick", "(I)V");
    f.declare_field(PRIVATE, "menuEvent", "Ljavax/swing/event/MenuEvent;");
    f.declare_field(PRIVATE, "menuChangeListener", CHANGE_TYPE);
    f.declare_method(a, "setModel", component::SET_MODEL);
    f.declare_field(PRIVATE, "popupMenu", POPUP_TYPE);
    f.declare_field(PRIVATE, "delay", "I");
    f.declare_method(PRIVATE | NATIVE, "newPopup", GET_POPUP);
    f.declare_method(
        PROTECTED | NATIVE,
        "addImpl",
        "(Ljava/awt/Component;Ljava/lang/Object;I)V",
    );
    for (key, d) in [
        ("<init>", "()V"),
        ("<init>", "(Ljava/lang/String;)V"),
        ("<init>", "(Ljava/lang/String;Z)V"),
        ("<init>", "(Ljavax/swing/Action;)V"),
        ("getUIClassID", "()Ljava/lang/String;"),
        ("getPopupMenu", GET_POPUP),
        ("getSubElements", GET_MENU),
        ("menuSelectionChanged", "(Z)V"),
        ("getComponent", "()Ljava/awt/Component;"),
        ("getDelay", "()I"),
        ("setDelay", "(I)V"),
        ("getItemCount", "()I"),
        ("getMenuComponentCount", "()I"),
        ("getItem", "(I)Ljavax/swing/JMenuItem;"),
        ("getMenuComponent", "(I)Ljava/awt/Component;"),
        ("getMenuComponents", "()[Ljava/awt/Component;"),
        ("isMenuComponent", "(Ljava/awt/Component;)Z"),
        ("isTopLevelMenu", "()Z"),
        ("isTearOff", "()Z"),
        ("isPopupMenuVisible", "()Z"),
        ("setAccelerator", "(Ljavax/swing/KeyStroke;)V"),
        ("add", "(Ljavax/swing/JMenuItem;)Ljavax/swing/JMenuItem;"),
        ("add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
        ("add", "(Ljava/awt/Component;I)Ljava/awt/Component;"),
        ("add", "(Ljava/lang/String;)Ljavax/swing/JMenuItem;"),
        ("add", "(Ljavax/swing/Action;)Ljavax/swing/JMenuItem;"),
        ("insert", "(Ljava/lang/String;I)V"),
        (
            "insert",
            "(Ljavax/swing/JMenuItem;I)Ljavax/swing/JMenuItem;",
        ),
        ("insert", "(Ljavax/swing/Action;I)Ljavax/swing/JMenuItem;"),
        ("addSeparator", "()V"),
        ("insertSeparator", "(I)V"),
        ("remove", "(Ljavax/swing/JMenuItem;)V"),
        ("remove", "(Ljava/awt/Component;)V"),
        ("remove", "(I)V"),
        ("removeAll", "()V"),
    ] {
        f.declare_method(a, key, d);
    }
}

pub(crate) const MENU_CHANGE: &str = "javax/swing/JMenu$MenuChangeListener";
pub(crate) const CHANGE_TYPE: &str = "Ljavax/swing/event/ChangeListener;";
pub(crate) const MENU_EVENT: &str = "javax/swing/event/MenuEvent";
pub(crate) const POPUP_EVENT: &str = "javax/swing/event/PopupMenuEvent";
pub(super) fn notifications(f: &mut ClassFile, popup: bool) {
    f.declare_method(
        PROTECTED | NATIVE,
        "createActionChangeListener",
        LISTENER_FACTORY,
    );
    f.declare_method(
        PROTECTED | NATIVE,
        "processKeyEvent",
        "(Ljava/awt/event/KeyEvent;)V",
    );
    if popup {
        f.declare_method(
            PROTECTED | NATIVE,
            "processFocusEvent",
            "(Ljava/awt/event/FocusEvent;)V",
        );
    }
    if popup {
        let d = "(Ljavax/swing/event/MenuKeyEvent;)V";
        for (key, sig) in [
            (
                "processKeyEvent",
                "(Ljava/awt/event/KeyEvent;[Ljavax/swing/MenuElement;Ljavax/swing/MenuSelectionManager;)V",
            ),
            (
                "addMenuKeyListener",
                "(Ljavax/swing/event/MenuKeyListener;)V",
            ),
            (
                "removeMenuKeyListener",
                "(Ljavax/swing/event/MenuKeyListener;)V",
            ),
            (
                "getMenuKeyListeners",
                "()[Ljavax/swing/event/MenuKeyListener;",
            ),
        ] {
            f.declare_method(PUBLIC | NATIVE, key, sig);
        }
        f.declare_method(PRIVATE | NATIVE, "processMenuKeyEvent", d);
        for event in ITEM_KEY {
            f.declare_method(PRIVATE | NATIVE, &format!("fireMenuKey{event}"), d);
        }
    }
    let (prefix, events) = if popup {
        (
            "PopupMenu",
            ["WillBecomeVisible", "WillBecomeInvisible", "Canceled"],
        )
    } else {
        ("Menu", ["Selected", "Deselected", "Canceled"])
    };
    let listener = format!("Ljavax/swing/event/{prefix}Listener;");
    for op in ["add", "remove"] {
        f.declare_method(
            PUBLIC | NATIVE,
            &format!("{op}{prefix}Listener"),
            &format!("({listener})V"),
        );
    }
    f.declare_method(
        PUBLIC | NATIVE,
        &format!("get{prefix}Listeners"),
        &format!("()[{listener}"),
    );
    for suffix in events {
        f.declare_method(PROTECTED | NATIVE, &format!("fire{prefix}{suffix}"), "()V");
    }
}

pub(crate) const POPUP_BRIDGE: &[(&str, &str)] = &[
    ("refreshPopup", "()V"),
    ("createPopup", "()Ljavax/swing/Popup;"),
    ("popupPath", "(Z)V"),
    ("clearPopupSelection", "()V"),
    ("takeCanceled", "()Z"),
    ("notifyVisible", "(Z)V"),
];
pub(crate) const POPUP_PUBLIC: &[(&str, &str)] = &[
    ("pack", "()V"),
    ("isVisible", "()Z"),
    ("setVisible", "(Z)V"),
    ("show", "(Ljava/awt/Component;II)V"),
    ("setLocation", "(II)V"),
    ("menuSelectionChanged", "(Z)V"),
];

pub(crate) const DISPATCH_MOUSE: &str = "(Ljava/awt/event/MouseEvent;Ljavax/swing/MenuElement;Ljava/awt/Component;I[Ljavax/swing/MenuElement;II)V";

pub(crate) const WIN_LISTENER: &str = "javax/swing/JMenu$WinListener";
pub(crate) const WIN_TYPE: &str = "Ljavax/swing/JMenu$WinListener;";
pub(crate) const WIN_INIT: &str = "(Ljavax/swing/JMenu;Ljavax/swing/JPopupMenu;)V";
pub(crate) const WIN_FACTORY: &str = "(Ljavax/swing/JPopupMenu;)Ljavax/swing/JMenu$WinListener;";
pub(crate) const ACTION_MENU_ITEM: &str = "javax/swing/JMenu$1";
pub(crate) const ACTION_POPUP_ITEM: &str = "javax/swing/JPopupMenu$1";
pub(crate) const ACTION_FACTORY: &str = "(Ljavax/swing/Action;)Ljavax/swing/JMenuItem;";
pub(crate) const LISTENER_FACTORY: &str =
    "(Ljavax/swing/JMenuItem;)Ljava/beans/PropertyChangeListener;";
