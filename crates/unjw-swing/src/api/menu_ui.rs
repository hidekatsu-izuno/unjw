//! Menu delegates, listener factories and compatibility handlers.
use super::*;
use laf::BASIC_ITEM;
pub const LAYOUT: &str = "javax/swing/plaf/basic/DefaultMenuLayout";
pub const BAR: &str = "javax/swing/plaf/basic/BasicMenuBarUI";
pub const MENU: &str = "javax/swing/plaf/basic/BasicMenuUI";
pub const CHECK: &str = "javax/swing/plaf/basic/BasicCheckBoxMenuItemUI";
pub const RADIO: &str = "javax/swing/plaf/basic/BasicRadioButtonMenuItemUI";
pub const CHANGE: &str = "javax/swing/plaf/basic/BasicMenuUI$ChangeHandler";
pub const ITEM_MOUSE: &str = "javax/swing/plaf/basic/BasicMenuItemUI$MouseInputHandler";
pub const MENU_MOUSE: &str = "javax/swing/plaf/basic/BasicMenuUI$MouseInputHandler";
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicMenuUI$Handler";
pub const BAR_HANDLER: &str = "javax/swing/plaf/basic/BasicMenuBarUI$Handler";
pub const ACTION: &str = "javax/swing/plaf/basic/BasicMenuItemUI$Actions";
pub const BAR_TYPE: &str = "Ljavax/swing/JMenuBar;";
pub const BAR_UI: &str = "Ljavax/swing/plaf/basic/BasicMenuBarUI;";
pub const MENU_TYPE: &str = "Ljavax/swing/JMenu;";
pub const MENU_UI: &str = "Ljavax/swing/plaf/basic/BasicMenuUI;";
pub const ITEM_UI: &str = "Ljavax/swing/plaf/basic/BasicMenuItemUI;";
pub const ITEM: &str = "Ljavax/swing/JMenuItem;";
pub const MENU_ARG: &str = "(Ljavax/swing/JMenu;)V";
pub const ITEM_ARG: &str = "(Ljavax/swing/JMenuItem;)V";
pub const COLOR: &str = "Ljava/awt/Color;";
pub const FONT: &str = "Ljava/awt/Font;";
pub const STR: &str = "Ljava/lang/String;";
pub const CHANGE_ARG: &str = "(Ljavax/swing/event/ChangeEvent;)V";
pub const CONTAINER_ARG: &str = "(Ljava/awt/event/ContainerEvent;)V";
pub const INIT_CHANGE: &str = "(Ljavax/swing/plaf/basic/BasicMenuUI;Ljavax/swing/JMenu;Ljavax/swing/plaf/basic/BasicMenuUI;)V";
pub const ACTION_INIT: &str = "(Ljava/lang/String;ILjavax/swing/JMenu;)V";
pub const PROCESS: &str = "(Ljavax/swing/JMenuItem;Ljava/awt/event/MouseEvent;[Ljavax/swing/MenuElement;Ljavax/swing/MenuSelectionManager;)V";
pub const MEASURE: &str =
    "(Ljavax/swing/JComponent;Ljavax/swing/Icon;Ljavax/swing/Icon;I)Ljava/awt/Dimension;";
pub const DRAW: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;Ljavax/swing/Icon;Ljavax/swing/Icon;Ljava/awt/Color;Ljava/awt/Color;I)V";
pub const BACK: &str = "(Ljava/awt/Graphics;Ljavax/swing/JMenuItem;Ljava/awt/Color;)V";
pub const TEXT: &str =
    "(Ljava/awt/Graphics;Ljavax/swing/JMenuItem;Ljava/awt/Rectangle;Ljava/lang/String;)V";
pub const BAR_EVENTS: &[(&str, &str, &str)] = &[
    (
        "containerListener",
        "Container",
        "Ljava/awt/event/ContainerListener;",
    ),
    (
        "changeListener",
        "Change",
        "Ljavax/swing/event/ChangeListener;",
    ),
];
pub const MENU_EVENTS: &[(&str, &str, &str)] = &[
    (
        "changeListener",
        "Change",
        "Ljavax/swing/event/ChangeListener;",
    ),
    ("menuListener", "Menu", "Ljavax/swing/event/MenuListener;"),
];
pub const ITEM_EVENTS: &[(&str, &str, &str)] = &[
    (
        "mouseInputListener",
        "MouseInput",
        "Ljavax/swing/event/MouseInputListener;",
    ),
    (
        "menuDragMouseListener",
        "MenuDragMouse",
        "Ljavax/swing/event/MenuDragMouseListener;",
    ),
    (
        "menuKeyListener",
        "MenuKey",
        "Ljavax/swing/event/MenuKeyListener;",
    ),
    (
        "propertyChangeListener",
        "PropertyChange",
        "Ljava/beans/PropertyChangeListener;",
    ),
];
pub const COLORS: [&str; 5] = [
    "selectionBackground",
    "selectionForeground",
    "disabledForeground",
    "acceleratorForeground",
    "acceleratorSelectionForeground",
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        LAYOUT | CHANGE | ITEM_MOUSE | MENU_MOUSE | HANDLER | BAR_HANDLER | ACTION
    )
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || matches!(n, BASIC_ITEM | BAR | MENU | CHECK | RADIO)
            && !matches!(k, "<init>" | "doClick")
}
pub fn outer(n: &str) -> &'static str {
    match n {
        BAR_HANDLER => BAR_UI,
        MENU_MOUSE => MENU_UI,
        _ => ITEM_UI,
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    match n {
        LAYOUT => {
            f.super_class = Some(size::BOX_LAYOUT.into());
            f.interfaces.push(resources::RESOURCE.into());
            f.declare_method(a, "<init>", "(Ljava/awt/Container;I)V");
            f.declare_method(
                a,
                "preferredLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            );
        }
        CHANGE => {
            f.interfaces.push("javax/swing/event/ChangeListener".into());
            for (k, d) in [
                ("menu", MENU_TYPE),
                ("ui", MENU_UI),
                ("isSelected", "Z"),
                ("wasFocused", "Ljava/awt/Component;"),
            ] {
                f.declare_field(PUBLIC, k, d);
            }
            f.declare_method(a, "<init>", INIT_CHANGE);
            f.declare_method(a, "stateChanged", CHANGE_ARG);
        }
        ACTION => {
            f.super_class = Some(action::ACTION.into());
            f.declare_field(PRIVATE, "menu", MENU_TYPE);
            f.declare_field(PRIVATE, "command", "I");
            f.declare_method(NATIVE, "<init>", ACTION_INIT);
            f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        }
        _ => {
            let ty = outer(n);
            f.declare_field(0, "owner", ty);
            if n == HANDLER {
                f.super_class = Some(laf::MENU_DRAG.into());
                f.declare_method(NATIVE, "<init>", laf::DRAG_INIT);
            } else {
                f.declare_method(
                    if n == BAR_HANDLER {
                        NATIVE
                    } else {
                        PROTECTED | NATIVE
                    },
                    "<init>",
                    &format!("({ty})V"),
                );
            }
            if n == BAR_HANDLER {
                f.interfaces.extend([
                    "java/awt/event/ContainerListener".into(),
                    "javax/swing/event/ChangeListener".into(),
                ]);
                f.declare_method(a, "stateChanged", CHANGE_ARG);
                for k in ["componentAdded", "componentRemoved"] {
                    f.declare_method(a, k, CONTAINER_ARG);
                }
            } else {
                f.interfaces
                    .push("javax/swing/event/MouseInputListener".into());
                for k in [
                    "mousePressed",
                    "mouseReleased",
                    "mouseEntered",
                    "mouseExited",
                    "mouseDragged",
                    "mouseMoved",
                    "mouseClicked",
                ] {
                    f.declare_method(a, k, button_ui::MOUSE);
                }
                if n == HANDLER {
                    f.interfaces.extend([
                        "java/beans/PropertyChangeListener".into(),
                        "javax/swing/event/MenuKeyListener".into(),
                    ]);
                    f.declare_method(a, "propertyChange", menu::FIRE_PROP);
                    for k in ["menuKeyPressed", "menuKeyReleased", "menuKeyTyped"] {
                        f.declare_method(a, k, "(Ljavax/swing/event/MenuKeyEvent;)V");
                    }
                }
            }
        }
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !matches!(n, BAR | MENU | BASIC_ITEM | CHECK | RADIO) {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    if n != BAR {
        f.declare_method(p, "getPropertyPrefix", button_ui::PREFIX);
    }
    if matches!(n, CHECK | RADIO) {
        f.declare_method(a, "processMouseEvent", PROCESS);
        return;
    }
    for k in ["getMinimumSize", "getMaximumSize"] {
        f.declare_method(a, k, button_ui::SIZE);
    }
    for k in [
        "installDefaults",
        "uninstallDefaults",
        "installListeners",
        "uninstallListeners",
        "installKeyboardActions",
        "uninstallKeyboardActions",
    ] {
        f.declare_method(p, k, "()V");
    }
    if n == BAR {
        f.declare_field(PROTECTED, "menuBar", BAR_TYPE);
        for key in ["installUI", "uninstallUI"] {
            f.declare_method(a, key, button_ui::UI_ARG);
        }
        f.declare_field(
            0,
            "handler",
            "Ljavax/swing/plaf/basic/BasicMenuBarUI$Handler;",
        );
        for &(key, event, d) in BAR_EVENTS {
            f.declare_field(PROTECTED, key, d);
            f.declare_method(p, &format!("create{event}Listener"), &format!("(){d}"));
        }
        return;
    }
    for &(key, event, d) in ITEM_EVENTS.iter().chain(if n == MENU {
        MENU_EVENTS.iter()
    } else {
        [].iter()
    }) {
        if n == BASIC_ITEM && event == "MenuDragMouse" {
            continue;
        }
        if n == BASIC_ITEM || matches!(event, "Change" | "Menu") {
            f.declare_field(PROTECTED, key, d);
        }
        f.declare_method(
            p,
            &format!("create{event}Listener"),
            &format!("(Ljavax/swing/JComponent;){d}"),
        );
    }
    if n == MENU {
        f.declare_method(p, "setupPostTimer", MENU_ARG);
        return;
    }
    f.declare_field(0, "handler", "Ljavax/swing/plaf/basic/BasicMenuUI$Handler;");
    for key in COLORS {
        f.declare_field(PROTECTED, key, COLOR);
    }
    for (k, d) in [
        ("acceleratorDelimiter", STR),
        ("acceleratorFont", FONT),
        ("defaultTextIconGap", "I"),
        ("arrowIcon", component::ICON_TYPE),
        ("checkIcon", component::ICON_TYPE),
    ] {
        f.declare_field(PROTECTED, k, d);
    }
    for (k, d) in [
        ("installComponents", ITEM_ARG),
        ("uninstallComponents", ITEM_ARG),
        ("getPreferredMenuItemSize", MEASURE),
        ("paintMenuItem", DRAW),
        ("paintBackground", BACK),
        ("paintText", TEXT),
    ] {
        f.declare_method(p, k, d);
    }
    for (k, d) in [
        ("getPreferredSize", button_ui::SIZE),
        ("getPath", menu::GET_MENU),
        ("update", button_ui::PAINT),
        ("paint", button_ui::PAINT),
    ] {
        f.declare_method(a, k, d);
    }
    f.declare_method(NATIVE, "updateAcceleratorBinding", "()V");
}
