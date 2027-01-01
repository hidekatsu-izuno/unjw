//! Guest extension points shared by BasicComboBoxUI and MetalComboBoxUI.
use super::*;
pub const BASIC_TYPE: &str = "Ljavax/swing/plaf/basic/BasicComboBoxUI;";
pub const ACTIONS: &str = "javax/swing/plaf/basic/BasicComboBoxUI$Actions";
pub const ACTION_INIT: &str = "(Ljava/lang/String;I)V";
pub const INIT: &str = "(Ljavax/swing/plaf/basic/BasicComboBoxUI;)V";
pub const METAL_TYPE: &str = "Ljavax/swing/plaf/metal/MetalComboBoxUI;";
pub const METAL_INIT: &str = "(Ljavax/swing/plaf/metal/MetalComboBoxUI;)V";
pub const LAYOUT: &str = "javax/swing/plaf/basic/BasicComboBoxUI$ComboBoxLayoutManager";
pub const FOCUS: &str = "javax/swing/plaf/basic/BasicComboBoxUI$FocusHandler";
pub const ITEM: &str = "javax/swing/plaf/basic/BasicComboBoxUI$ItemHandler";
pub const KEYS: &str = "javax/swing/plaf/basic/BasicComboBoxUI$KeyHandler";
pub const DATA: &str = "javax/swing/plaf/basic/BasicComboBoxUI$ListDataHandler";
pub const PROPERTY: &str = "javax/swing/plaf/basic/BasicComboBoxUI$PropertyChangeHandler";
pub const METAL_LAYOUT: &str = "javax/swing/plaf/metal/MetalComboBoxUI$MetalComboBoxLayoutManager";
pub const METAL_PROPERTY: &str =
    "javax/swing/plaf/metal/MetalComboBoxUI$MetalPropertyChangeListener";
pub const METAL_POPUP: &str = "javax/swing/plaf/metal/MetalComboBoxUI$MetalComboPopup";
pub const BUTTON: &str = "javax/swing/plaf/metal/MetalComboBoxButton";
pub const ARROW: &str = "Ljavax/swing/JButton;";
pub const COMP: &str = "Ljava/awt/Component;";
pub const PANE: &str = "Ljavax/swing/CellRendererPane;";
pub const INSETS: &str = "Ljava/awt/Insets;";
pub const DIM: &str = "Ljava/awt/Dimension;";
pub const LAYOUT_ARG: &str = "(Ljava/awt/Container;)V";
pub const METAL_LAYOUT_ARG: &str =
    "(Ljava/awt/Container;Ljavax/swing/plaf/metal/MetalComboBoxUI$MetalComboBoxLayoutManager;)V";
pub const PAINT: &str = "(Ljava/awt/Graphics;Ljava/awt/Rectangle;Z)V";
pub const SIZE: &str = "()Ljava/awt/Dimension;";
pub const FOR_COMP: &str = "(Ljava/awt/Component;)Ljava/awt/Dimension;";
pub const RECT: &str = "()Ljava/awt/Rectangle;";
pub const CREATE_ARROW: &str = "()Ljavax/swing/JButton;";
pub const CREATE_LAYOUT: &str = "()Ljava/awt/LayoutManager;";
pub const PROP: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub const PROP_CTOR: &str = "()Ljava/beans/PropertyChangeListener;";
pub const NEW_POPUP: &str = "(Ljavax/swing/plaf/metal/MetalComboBoxUI;Ljavax/swing/JComboBox;)V";
pub const NEW_BUTTON: &str =
    "(Ljavax/swing/JComboBox;Ljavax/swing/Icon;Ljavax/swing/CellRendererPane;Ljavax/swing/JList;)V";
pub const NEW_ICON_BUTTON: &str = "(Ljavax/swing/JComboBox;Ljavax/swing/Icon;ZLjavax/swing/CellRendererPane;Ljavax/swing/JList;)V";
pub const LISTENERS: [(&str, &str, &str, &str); 5] = [
    (
        ITEM,
        "itemListener",
        "ItemListener",
        "java/awt/event/ItemListener",
    ),
    (
        PROPERTY,
        "propertyChangeListener",
        "PropertyChangeListener",
        "java/beans/PropertyChangeListener",
    ),
    (
        KEYS,
        "keyListener",
        "KeyListener",
        "java/awt/event/KeyListener",
    ),
    (
        FOCUS,
        "focusListener",
        "FocusListener",
        "java/awt/event/FocusListener",
    ),
    (
        DATA,
        "listDataListener",
        "ListDataListener",
        list::DATA_LISTENER,
    ),
];
pub const POPUP_EVENTS: [(&str, &str, &str); 3] = [
    (
        "popupMouseListener",
        "MouseListener",
        "Ljava/awt/event/MouseListener;",
    ),
    (
        "popupMouseMotionListener",
        "MouseMotionListener",
        "Ljava/awt/event/MouseMotionListener;",
    ),
    (
        "popupKeyListener",
        "KeyListener",
        "Ljava/awt/event/KeyListener;",
    ),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        LAYOUT
            | ACTIONS
            | FOCUS
            | ITEM
            | KEYS
            | DATA
            | PROPERTY
            | METAL_LAYOUT
            | METAL_PROPERTY
            | METAL_POPUP
            | BUTTON
    )
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || matches!(n, BASIC | METAL)
            && !matches!(
                k,
                "<init>"
                    | "createEditor"
                    | "createRenderer"
                    | "getAccessibleChild"
                    | "getAccessibleChildrenCount"
                    | "isPopupVisible"
                    | "setPopupVisible"
                    | "isFocusTraversable"
            )
            && !(n == BASIC && k == "createPopup")
}
pub(in crate::api) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == ACTIONS {
        f.super_class = Some(action::ACTION.into());
        f.declare_field(PRIVATE, "command", "I");
        f.declare_method(NATIVE, "<init>", ACTION_INIT);
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        f.declare_method(a, "accept", "(Ljava/lang/Object;)Z");
        return;
    }
    if n == BUTTON {
        f.super_class = Some(component::PUSH.into());
        for (key, ty) in [
            ("comboBox", BOX_TYPE),
            ("listBox", jlist::LTYPE),
            ("rendererPane", PANE),
            ("comboIcon", component::ICON_TYPE),
            ("iconOnly", "Z"),
        ] {
            f.declare_field(PROTECTED, key, ty);
        }
        for d in [NEW_BUTTON, NEW_ICON_BUTTON] {
            f.declare_method(a, "<init>", d);
        }
        for (k, d) in [
            ("getComboBox", "()Ljavax/swing/JComboBox;"),
            ("setComboBox", POPUP_INIT),
            ("getComboIcon", "()Ljavax/swing/Icon;"),
            ("setComboIcon", "(Ljavax/swing/Icon;)V"),
            ("isIconOnly", "()Z"),
            ("setIconOnly", "(Z)V"),
        ] {
            f.declare_method(a | FINAL, k, d);
        }
        for (k, d) in [
            ("isFocusTraversable", "()Z"),
            ("setEnabled", "(Z)V"),
            ("getMinimumSize", SIZE),
            ("paintComponent", "(Ljava/awt/Graphics;)V"),
        ] {
            f.declare_method(a, k, d);
        }
        return;
    }
    if binding(n) {
        let metal = matches!(n, METAL_LAYOUT | METAL_PROPERTY | METAL_POPUP);
        f.declare_field(
            FINAL | SYNTHETIC,
            "this$0",
            if metal { METAL_TYPE } else { BASIC_TYPE },
        );
        f.declare_method(
            a,
            "<init>",
            if n == METAL_POPUP {
                NEW_POPUP
            } else if metal {
                METAL_INIT
            } else {
                INIT
            },
        );
        if let Some(s) = LISTENERS.iter().find(|i| i.0 == n) {
            f.interfaces.push(s.3.into());
        }
        match n {
            METAL_POPUP => {
                f.super_class = Some(POPUP.into());
                f.declare_method(a, "delegateFocus", "(Ljava/awt/event/MouseEvent;)V");
            }
            METAL_PROPERTY | PROPERTY => {
                if metal {
                    f.super_class = Some(PROPERTY.into());
                }
                f.declare_method(a, "propertyChange", PROP);
            }
            METAL_LAYOUT => {
                f.super_class = Some(LAYOUT.into());
                for k in ["layoutContainer", "superLayout"] {
                    f.declare_method(a, k, LAYOUT_ARG);
                }
            }
            LAYOUT => {
                f.interfaces.push("java/awt/LayoutManager".into());
                for (k, d) in [
                    (
                        "addLayoutComponent",
                        "(Ljava/lang/String;Ljava/awt/Component;)V",
                    ),
                    ("removeLayoutComponent", "(Ljava/awt/Component;)V"),
                    (
                        "preferredLayoutSize",
                        "(Ljava/awt/Container;)Ljava/awt/Dimension;",
                    ),
                    (
                        "minimumLayoutSize",
                        "(Ljava/awt/Container;)Ljava/awt/Dimension;",
                    ),
                    ("layoutContainer", LAYOUT_ARG),
                ] {
                    f.declare_method(a, k, d);
                }
            }
            KEYS => {
                f.super_class = Some("java/awt/event/KeyAdapter".into());
                for k in ["keyPressed", "keyTyped", "keyReleased"] {
                    f.declare_method(a, k, "(Ljava/awt/event/KeyEvent;)V");
                }
            }
            ITEM => f.declare_method(a, "itemStateChanged", "(Ljava/awt/event/ItemEvent;)V"),
            DATA => {
                for k in list::CALLBACKS {
                    f.declare_method(a, k, "(Ljavax/swing/event/ListDataEvent;)V");
                }
            }
            FOCUS => {
                for k in ["focusGained", "focusLost"] {
                    f.declare_method(a, k, "(Ljava/awt/event/FocusEvent;)V");
                }
            }
            _ => unreachable!(),
        }
        return;
    }
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    if n == BASIC {
        f.declare_field(PRIVATE, "sameBaseline", "Z");
    }
    f.declare_method(p, "createArrowButton", CREATE_ARROW);
    f.declare_method(p, "createLayoutManager", CREATE_LAYOUT);
    for k in ["configureEditor", "unconfigureEditor"] {
        f.declare_method(if n == METAL { a } else { p }, k, "()V");
    }
    for (k, d) in [
        ("paint", tree_ui::PAINT),
        ("paintCurrentValue", PAINT),
        ("paintCurrentValueBackground", PAINT),
        ("getMinimumSize", tree_ui::SIZE),
        ("getBaseline", panel_ui::BASELINE),
    ] {
        f.declare_method(a, k, d);
    }
    if n == METAL {
        f.declare_method(p, "createPopup", READ_POPUP);
        f.declare_method(a, "createPropertyChangeListener", PROP_CTOR);
        f.declare_method(p, "editablePropertyChanged", PROP);
        f.declare_method(NATIVE, "applyMetalProperty", PROP);
        f.declare_method(a, "layoutComboBox", METAL_LAYOUT_ARG);
        f.declare_method(p, "removeListeners", "()V");
        return;
    }
    for (key, ty) in [
        ("currentValuePane", PANE),
        ("editor", COMP),
        ("arrowButton", ARROW),
        ("hasFocus", "Z"),
        ("isMinimumSizeDirty", "Z"),
        ("cachedMinimumSize", DIM),
        ("squareButton", "Z"),
        ("padding", INSETS),
    ] {
        f.declare_field(PROTECTED, key, ty);
    }
    for (_, key, suffix, itf) in LISTENERS {
        f.declare_field(PROTECTED, key, &format!("L{itf};"));
        f.declare_method(p, &format!("create{suffix}"), &format!("()L{itf};"));
    }
    for (key, _, ty) in POPUP_EVENTS {
        f.declare_field(PROTECTED, key, ty);
    }
    for prefix in ["install", "uninstall"] {
        for kind in ["Components", "Listeners", "Defaults", "KeyboardActions"] {
            f.declare_method(p, &format!("{prefix}{kind}"), "()V");
        }
    }
    for k in [
        "addEditor",
        "removeEditor",
        "configureArrowButton",
        "unconfigureArrowButton",
    ] {
        f.declare_method(a, k, "()V");
    }
    for k in ["getPreferredSize", "getMaximumSize"] {
        f.declare_method(a, k, tree_ui::SIZE);
    }
    f.declare_method(a, "getBaselineResizeBehavior", panel_ui::RESIZE);
    for (k, d) in [
        ("selectNextPossibleValue", "()V"),
        ("selectPreviousPossibleValue", "()V"),
        ("toggleOpenClose", "()V"),
        ("isNavigationKey", "(I)Z"),
        ("getInsets", "()Ljava/awt/Insets;"),
        ("getDisplaySize", SIZE),
        ("getDefaultSize", SIZE),
        ("getSizeForComponent", FOR_COMP),
        ("rectangleForCurrentValue", RECT),
    ] {
        f.declare_method(p, k, d);
    }
}
