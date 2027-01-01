use super::button::*;
use super::*;
pub const VERIFIER: &str = "javax/swing/InputVerifier";
pub const CHECK_SOURCE: &str = "(Ljavax/swing/JComponent;)Z";
pub const CHECK_BOTH: &str = "(Ljavax/swing/JComponent;Ljavax/swing/JComponent;)Z";
pub const VERIFIER_TYPE: &str = "Ljavax/swing/InputVerifier;";
pub const COMPONENT: &str = "javax/swing/JComponent";
pub const ABSTRACT_BUTTON: &str = "javax/swing/AbstractButton";
pub const CHECK_ITEM: &str = "javax/swing/JCheckBoxMenuItem";
pub const RADIO_ITEM: &str = "javax/swing/JRadioButtonMenuItem";
pub const MENU_ITEM: &str = "javax/swing/JMenuItem";
pub const PUSH: &str = "javax/swing/JButton";
pub const SWITCH: &str = "javax/swing/JToggleButton";
pub const CHECK: &str = "javax/swing/JCheckBox";
pub const RADIO: &str = "javax/swing/JRadioButton";
pub const LABEL: &str = "javax/swing/JLabel";
pub const PANEL: &str = "javax/swing/JPanel";
pub const SEPARATOR: &str = "javax/swing/JSeparator";
pub const POPUP_SEPARATOR: &str = "javax/swing/JPopupMenu$Separator";
pub const POPUP_MENU: &str = "javax/swing/JPopupMenu";
pub const TIP: &str = "javax/swing/JToolTip";
pub const FIELD_RELAY: &str = "javax/swing/JTextField$TextFieldActionPropertyChangeListener";
pub const ACTION_RELAY: &str = "javax/swing/UnjwButtonActionListener";
pub const ACTION_TYPE: &str = "Ljavax/swing/Action;";
pub const SET_ACTION: &str = "(Ljavax/swing/Action;)V";
pub const ACTION_CHANGED: &str = "(Ljavax/swing/Action;Ljava/lang/String;)V";
pub const MAKE_RELAY: &str = "(Ljavax/swing/Action;)Ljava/beans/PropertyChangeListener;";
pub const RELAY: &str = "javax/swing/UnjwButtonListener";
pub const GET_MODEL: &str = "()Ljavax/swing/ButtonModel;";
pub const SET_MODEL: &str = "(Ljavax/swing/ButtonModel;)V";
pub const BUTTON_ARG: &str = "(Ljavax/swing/AbstractButton;)V";
pub const TEXT: &str = "Ljava/lang/String;";
pub const ICON_TYPE: &str = "Ljavax/swing/Icon;";
pub fn binding(name: &str) -> bool {
    matches!(
        name,
        COMPONENT
            | VERIFIER
            | ABSTRACT_BUTTON
            | CHECK_ITEM
            | RADIO_ITEM
            | MENU_ITEM
            | PUSH
            | SWITCH
            | CHECK
            | RADIO
            | LABEL
            | FIELD_RELAY
            | ACTION_RELAY
            | RELAY
            | PANEL
            | SEPARATOR
            | TIP
            | POPUP_SEPARATOR
            | POPUP_MENU
    )
}
pub fn base(name: &str) -> &'static str {
    match name {
        COMPONENT => "java/awt/Container",
        ABSTRACT_BUTTON | LABEL | PANEL | SEPARATOR | TIP | POPUP_MENU => COMPONENT,
        POPUP_SEPARATOR => SEPARATOR,
        CHECK | RADIO => SWITCH,
        CHECK_ITEM | RADIO_ITEM => MENU_ITEM,
        _ => ABSTRACT_BUTTON,
    }
}
pub(super) fn declare(f: &mut Definition, name: &str) -> bool {
    if !binding(name) {
        return false;
    }
    let access = PUBLIC | NATIVE;
    if name == VERIFIER {
        f.access |= ABSTRACT;
        f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
        f.declare_method(PUBLIC | ABSTRACT, "verify", CHECK_SOURCE);
        f.declare_method(access, "shouldYieldFocus", CHECK_SOURCE);
        f.declare_method(access, "shouldYieldFocus", CHECK_BOTH);
        f.declare_method(access, "verifyTarget", CHECK_SOURCE);
        return true;
    }
    if matches!(name, FIELD_RELAY | ACTION_RELAY) {
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
        f.declare_field(
            0,
            "button",
            if name == FIELD_RELAY {
                "Ljavax/swing/JTextField;"
            } else {
                "Ljavax/swing/AbstractButton;"
            },
        );
        f.declare_method(
            access,
            "propertyChange",
            "(Ljava/beans/PropertyChangeEvent;)V",
        );
        return true;
    }
    if name == RELAY {
        f.interfaces.extend([
            ACTION_LISTENER.into(),
            ITEM_LISTENER.into(),
            LISTENER.into(),
        ]);
        f.declare_field(0, "button", "Ljavax/swing/AbstractButton;");
        for (key, desc) in [
            ("stateChanged", "(Ljavax/swing/event/ChangeEvent;)V"),
            ("itemStateChanged", ITEM_DESC),
            ("actionPerformed", ACTION_DESC),
        ] {
            f.declare_method(access, key, desc);
        }
        return true;
    }
    f.super_class = Some(base(name).into());
    if matches!(name, COMPONENT | ABSTRACT_BUTTON) {
        f.access |= ABSTRACT;
        let constructor = if name == COMPONENT {
            access
        } else {
            PROTECTED | NATIVE
        };
        f.declare_method(constructor, "<init>", "()V");
    } else if name == POPUP_SEPARATOR {
        f.declare_method(access, "<init>", "()V");
    } else if matches!(name, PANEL | SEPARATOR | TIP | POPUP_MENU) {
        f.interfaces.push("javax/accessibility/Accessible".into());
        f.declare_method(access, "<init>", "()V");
        f.declare_method(access, "updateUI", "()V");
        match name {
            POPUP_MENU => {
                menu::notifications(f, true);
                f.declare_field(PRIVATE | STATIC, "defaultHeavy", "Z");
                f.declare_method(access | STATIC, "getDefaultLightWeightPopupEnabled", "()Z");
                f.declare_method(access | STATIC, "setDefaultLightWeightPopupEnabled", "(Z)V");
                f.declare_field(PRIVATE, "popup", "Ljavax/swing/Popup;");
                f.declare_field(PRIVATE, "desiredLocationX", "I");
                f.declare_field(PRIVATE, "desiredLocationY", "I");
                for &(key, d) in menu::POPUP_BRIDGE {
                    f.declare_method(PRIVATE | NATIVE, key, d);
                }
                for &(key, d) in menu::POPUP_PUBLIC {
                    f.declare_method(access, key, d);
                }
                f.interfaces.push(menu::MENU.into());
                f.declare_field(
                    PRIVATE,
                    "selectionModel",
                    "Ljavax/swing/SingleSelectionModel;",
                );
                for (key, sig) in [
                    ("getSelectionModel", "()Ljavax/swing/SingleSelectionModel;"),
                    ("setSelectionModel", "(Ljavax/swing/SingleSelectionModel;)V"),
                    ("getComponentIndex", "(Ljava/awt/Component;)I"),
                    ("getComponentAtIndex", "(I)Ljava/awt/Component;"),
                    ("setSelected", "(Ljava/awt/Component;)V"),
                    ("add", "(Ljavax/swing/JMenuItem;)Ljavax/swing/JMenuItem;"),
                    ("add", "(Ljava/lang/String;)Ljavax/swing/JMenuItem;"),
                    ("add", "(Ljavax/swing/Action;)Ljavax/swing/JMenuItem;"),
                    ("insert", "(Ljava/awt/Component;I)V"),
                    ("insert", "(Ljavax/swing/Action;I)V"),
                    ("remove", "(I)V"),
                    ("addSeparator", "()V"),
                    ("getSubElements", menu::GET_MENU),
                    ("getMargin", "()Ljava/awt/Insets;"),
                    ("setPopupSize", "(II)V"),
                    ("setPopupSize", "(Ljava/awt/Dimension;)V"),
                    (
                        "processMouseEvent",
                        "(Ljava/awt/event/MouseEvent;[Ljavax/swing/MenuElement;Ljavax/swing/MenuSelectionManager;)V",
                    ),
                ] {
                    f.declare_method(access, key, sig);
                }
                f.declare_method(
                    PROTECTED | NATIVE,
                    "createActionComponent",
                    "(Ljavax/swing/Action;)Ljavax/swing/JMenuItem;",
                );
                f.declare_method(PROTECTED | NATIVE, "paintBorder", "(Ljava/awt/Graphics;)V");
                f.declare_method(access, "<init>", "(Ljava/lang/String;)V");
                f.declare_method(access, "getComponent", "()Ljava/awt/Component;");
                f.declare_method(access, "isPopupTrigger", "(Ljava/awt/event/MouseEvent;)Z");
                for (prop, ty) in [
                    ("Label", TEXT),
                    ("Invoker", "Ljava/awt/Component;"),
                    ("LightWeightPopupEnabled", "Z"),
                    ("BorderPainted", "Z"),
                ] {
                    let get = if ty == "Z" { "is" } else { "get" };
                    f.declare_field(PRIVATE, prop, ty);
                    f.declare_method(access, &format!("{get}{prop}"), &format!("(){ty}"));
                    f.declare_method(access, &format!("set{prop}"), &format!("({ty})V"));
                }
            }
            PANEL => {
                for desc in [
                    "(Z)V",
                    "(Ljava/awt/LayoutManager;)V",
                    "(Ljava/awt/LayoutManager;Z)V",
                ] {
                    f.declare_method(access, "<init>", desc);
                }
            }
            SEPARATOR => {
                f.interfaces.push("javax/swing/SwingConstants".into());
                f.declare_method(access, "<init>", "(I)V");
                f.declare_field(PRIVATE, "Orientation", "I");
                f.declare_method(access, "getOrientation", "()I");
                f.declare_method(access, "setOrientation", "(I)V");
            }
            _ => {
                for (prop, ty) in [("TipText", TEXT), ("Component", "Ljavax/swing/JComponent;")] {
                    f.declare_field(PRIVATE, prop, ty);
                    f.declare_method(access, &format!("get{prop}"), &format!("(){ty}"));
                    f.declare_method(access, &format!("set{prop}"), &format!("({ty})V"));
                }
            }
        }
    } else {
        f.interfaces.push("javax/accessibility/Accessible".into());
        for desc in ["()V", "(Ljava/lang/String;)V", "(Ljavax/swing/Icon;)V"] {
            f.declare_method(access, "<init>", desc);
        }
        if name != LABEL {
            f.declare_method(access, "<init>", SET_ACTION);
            f.declare_method(access, "<init>", "(Ljava/lang/String;Ljavax/swing/Icon;)V");
        }
        if matches!(name, SWITCH | CHECK | RADIO | RADIO_ITEM | CHECK_ITEM) {
            for desc in [
                "(Ljava/lang/String;Z)V",
                "(Ljavax/swing/Icon;Z)V",
                "(Ljava/lang/String;Ljavax/swing/Icon;Z)V",
            ] {
                if name != CHECK_ITEM || desc != "(Ljavax/swing/Icon;Z)V" {
                    f.declare_method(access, "<init>", desc);
                }
            }
        }
        if name == CHECK_ITEM {
            f.interfaces.push("javax/swing/SwingConstants".into());
            f.declare_method(access, "getState", "()Z");
            f.declare_method(access | SYNCHRONIZED, "setState", "(Z)V");
            f.declare_method(access, "getSelectedObjects", "()[Ljava/lang/Object;");
        }
        if name == LABEL {
            f.declare_field(PROTECTED, "labelFor", "Ljava/awt/Component;");
            f.declare_field(PRIVATE, "mnemonic", "I");
            f.declare_field(PRIVATE, "mnemonicIndex", "I");
            f.declare_field(PRIVATE, "disabledIconSet", "Z");
            f.declare_method(
                PRIVATE | NATIVE,
                "makeDisabledIcon",
                "(Ljavax/swing/Icon;)Ljavax/swing/Icon;",
            );
            f.declare_method(
                PRIVATE | NATIVE,
                "iconChanged",
                "(Ljavax/swing/Icon;Ljavax/swing/Icon;)V",
            );
            f.declare_method(access, "imageUpdate", "(Ljava/awt/Image;IIIII)Z");
            f.declare_method(
                PRIVATE | NATIVE,
                "accessibleLabelName",
                "()Ljava/lang/String;",
            );
            f.declare_method(
                PRIVATE | NATIVE,
                "labelNameChanged",
                "(Ljava/lang/String;)V",
            );
            for (key, desc) in [
                ("updateUI", "()V"),
                ("getLabelFor", "()Ljava/awt/Component;"),
                ("setLabelFor", "(Ljava/awt/Component;)V"),
                ("getDisplayedMnemonic", "()I"),
                ("getDisplayedMnemonicIndex", "()I"),
                ("setDisplayedMnemonic", "(I)V"),
                ("setDisplayedMnemonic", "(C)V"),
                ("setDisplayedMnemonicIndex", "(I)V"),
            ] {
                f.declare_method(access, key, desc);
            }
            for key in ["checkHorizontalKey", "checkVerticalKey"] {
                f.declare_method(PROTECTED | NATIVE, key, "(ILjava/lang/String;)I");
            }
            f.declare_method(
                PRIVATE | NATIVE,
                "updateTarget",
                "(Ljava/awt/Component;Ljava/awt/Component;)V",
            );
            for desc in [
                "(Ljava/lang/String;I)V",
                "(Ljavax/swing/Icon;I)V",
                "(Ljava/lang/String;Ljavax/swing/Icon;I)V",
            ] {
                f.declare_method(access, "<init>", desc);
            }
        }
    }
    if matches!(
        name,
        ABSTRACT_BUTTON | PUSH | SWITCH | CHECK | RADIO | MENU_ITEM
    ) {
        f.declare_method(access, "updateUI", "()V");
    }
    if name == MENU_ITEM {
        menu::item(f);
    }
    if name == PUSH {
        f.declare_method(access, "isDefaultButton", "()Z");
        f.declare_method(access, "removeNotify", "()V");
        f.declare_field(PRIVATE, "defaultCapable", "Z");
        f.declare_method(access, "isDefaultCapable", "()Z");
        f.declare_method(access, "setDefaultCapable", "(Z)V");
    }
    if name == CHECK {
        f.declare_field(PRIVATE, "BorderPaintedFlat", "Z");
        f.declare_method(access, "isBorderPaintedFlat", "()Z");
        f.declare_method(access, "setBorderPaintedFlat", "(Z)V");
    }
    if name != ABSTRACT_BUTTON {
        f.declare_method(access, "getUIClassID", "()Ljava/lang/String;");
    }
    if matches!(
        name,
        COMPONENT | LABEL | ABSTRACT_BUTTON | PANEL | SEPARATOR | TIP | POPUP_MENU
    ) {
        let ui = match name {
            LABEL => laf::LABEL_UI,
            POPUP_MENU => laf::POPUP_UI,
            PANEL => "javax/swing/plaf/PanelUI",
            SEPARATOR => "javax/swing/plaf/SeparatorUI",
            TIP => "javax/swing/plaf/ToolTipUI",
            ABSTRACT_BUTTON => laf::BUTTON_UI,
            _ => laf::UI,
        };
        f.declare_method(access, "getUI", &format!("()L{ui};"));
        if name == COMPONENT {
            f.declare_method(PROTECTED | NATIVE, "setUI", &format!("(L{ui};)V"));
        } else {
            if name != TIP {
                f.declare_method(access, "setUI", &format!("(L{ui};)V"));
            }
            f.declare_method(
                access | BRIDGE | SYNTHETIC,
                "getUI",
                "()Ljavax/swing/plaf/ComponentUI;",
            );
        }
    }
    if name == COMPONENT {
        f.declare_field(PROTECTED | SYNTHETIC, "explicitUIProperties", "I");
        f.declare_method(access, "setFocusTraversalKeys", "(ILjava/util/Set;)V");
        f.declare_method(access, "getRootPane", root::GET_ROOT);
        super::bounds::declare(f);
        super::repaint::component(f);
        super::component_events::declare(f);
        super::maps::component_maps(f);
        super::keyboard::component_methods(f);
        for (name, descriptor) in [
            ("setForeground", "(Ljava/awt/Color;)V"),
            ("setBackground", "(Ljava/awt/Color;)V"),
            ("setFont", "(Ljava/awt/Font;)V"),
            ("getFontMetrics", "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"),
            ("enable", "()V"),
            ("disable", "()V"),
            ("addNotify", "()V"),
            ("removeNotify", "()V"),
            ("firePropertyChange", "(Ljava/lang/String;ZZ)V"),
            ("firePropertyChange", "(Ljava/lang/String;II)V"),
            ("firePropertyChange", "(Ljava/lang/String;CC)V"),
            ("reshape", "(IIII)V"),
            ("setVisible", "(Z)V"),
            ("hide", "()V"),
        ] {
            f.declare_method(access, name, descriptor);
        }
        f.declare_method(access, "setEnabled", "(Z)V");
        f.declare_field(PRIVATE | STATIC, "defaultLocale", "Ljava/util/Locale;");
        f.declare_method(access | STATIC, "getDefaultLocale", "()Ljava/util/Locale;");
        f.declare_method(access | STATIC, "setDefaultLocale", "(Ljava/util/Locale;)V");
        for key in ["getMinimumSize", "getPreferredSize", "getMaximumSize"] {
            f.declare_method(access, key, "()Ljava/awt/Dimension;");
        }
        f.declare_method(access, "getBaseline", "(II)I");
        f.declare_method(
            access,
            "getBaselineResizeBehavior",
            "()Ljava/awt/Component$BaselineResizeBehavior;",
        );
        f.declare_method(access, "contains", "(II)Z");
        f.declare_method(access, "getVisibleRect", "()Ljava/awt/Rectangle;");
        f.declare_method(access, "computeVisibleRect", "(Ljava/awt/Rectangle;)V");
        f.declare_method(access, "getInsets", "()Ljava/awt/Insets;");
        f.declare_method(access, "getInsets", "(Ljava/awt/Insets;)Ljava/awt/Insets;");
        for field in ["printing", "printingAll"] {
            f.declare_field(PRIVATE, field, "Z");
        }
        super::debug_graphics::component(f);
        super::autoscroll::component(f);
        f.interfaces.push(super::top_level::HAS_TRANSFER.into());
        f.declare_method(PROTECTED | NATIVE, "paramString", "()Ljava/lang/String;");
        f.declare_method(access | FINAL, "isPaintingForPrint", "()Z");
        f.declare_method(
            PROTECTED | NATIVE,
            "getComponentGraphics",
            "(Ljava/awt/Graphics;)Ljava/awt/Graphics;",
        );
        for name in ["paint", "print", "printAll", "update"] {
            f.declare_method(access, name, "(Ljava/awt/Graphics;)V");
        }
        for name in [
            "paintComponent",
            "paintBorder",
            "paintChildren",
            "printComponent",
            "printBorder",
            "printChildren",
        ] {
            f.declare_method(PROTECTED | NATIVE, name, "(Ljava/awt/Graphics;)V");
        }
        f.declare_field(PRIVATE, "verifier", VERIFIER_TYPE);
        f.declare_field(PRIVATE, "skipVerification", "Z");
        f.declare_field(PRIVATE, "requestFocusDisabled", "Z");
        f.declare_field(PRIVATE | STATIC, "verifying", "Ljavax/swing/JComponent;");
        f.declare_method(PRIVATE | NATIVE, "acceptsFocus", "()Z");
        f.declare_method(PROTECTED | NATIVE, "requestFocusInWindow", "(Z)Z");
        for (name, desc) in [
            ("getInputVerifier", "()Ljavax/swing/InputVerifier;"),
            ("setInputVerifier", "(Ljavax/swing/InputVerifier;)V"),
            ("isRequestFocusEnabled", "()Z"),
            ("setRequestFocusEnabled", "(Z)V"),
            ("getVerifyInputWhenFocusTarget", "()Z"),
            ("setVerifyInputWhenFocusTarget", "(Z)V"),
            ("getNextFocusableComponent", "()Ljava/awt/Component;"),
            ("setNextFocusableComponent", "(Ljava/awt/Component;)V"),
            ("requestDefaultFocus", "()Z"),
            ("requestFocus", "(Z)Z"),
            ("grabFocus", "()V"),
            ("requestFocus", "()V"),
            ("requestFocusInWindow", "()Z"),
        ] {
            f.declare_method(access, name, desc);
        }
        f.declare_method(access, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V");
        f.declare_method(
            access,
            "getToolTipText",
            "(Ljava/awt/event/MouseEvent;)Ljava/lang/String;",
        );
        for key in ["getToolTipLocation", "getPopupLocation"] {
            f.declare_method(access, key, "(Ljava/awt/event/MouseEvent;)Ljava/awt/Point;");
        }
        for key in [
            "isValidateRoot",
            "isOptimizedDrawingEnabled",
            "isManagingFocus",
        ] {
            f.declare_method(access, key, "()Z");
        }
        f.declare_method(PROTECTED | NATIVE, "isPaintingOrigin", "()Z");
        f.declare_method(access, "setToolTipText", "(Ljava/lang/String;)V");
        f.declare_method(access, "getToolTipText", "()Ljava/lang/String;");
        string_constant(f, PUBLIC, "TOOL_TIP_TEXT_KEY", "ToolTipText");
        super::transfer::component(f);
        f.declare_method(access, "createToolTip", "()Ljavax/swing/JToolTip;");
        f.declare_field(PROTECTED, "ui", "Ljavax/swing/plaf/ComponentUI;");
        f.declare_method(access, "updateUI", "()V");
        f.interfaces.push("java/io/Serializable".into());
        for (key, ty) in [
            ("Opaque", "Z"),
            ("Border", "Ljavax/swing/border/Border;"),
            ("DoubleBuffered", "Z"),
            ("Autoscrolls", "Z"),
            ("ComponentPopupMenu", "Ljavax/swing/JPopupMenu;"),
            ("InheritsPopupMenu", "Z"),
        ] {
            f.declare_field(PRIVATE, key, ty);
            f.declare_method(
                access,
                &format!(
                    "{}{key}",
                    if ty == "Z" && !matches!(key, "Autoscrolls" | "InheritsPopupMenu") {
                        "is"
                    } else {
                        "get"
                    }
                ),
                &format!("(){ty}"),
            );
            f.declare_method(access, &format!("set{key}"), &format!("({ty})V"));
        }
        f.declare_field(PRIVATE, "properties", "Ljava/util/HashMap;");
        f.declare_method(
            access,
            "getClientProperty",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
        );
        f.declare_method(
            access,
            "putClientProperty",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
        );
    }
    if matches!(name, ABSTRACT_BUTTON | LABEL) {
        f.interfaces.push("javax/swing/SwingConstants".into());
        for (key, ty) in [
            ("Text", TEXT),
            ("Icon", ICON_TYPE),
            ("DisabledIcon", ICON_TYPE),
            ("HorizontalAlignment", "I"),
            ("VerticalAlignment", "I"),
            ("HorizontalTextPosition", "I"),
            ("VerticalTextPosition", "I"),
            ("IconTextGap", "I"),
        ] {
            f.declare_field(PROTECTED, key, ty);
            f.declare_method(access, &format!("get{key}"), &format!("(){ty}"));
            f.declare_method(access, &format!("set{key}"), &format!("({ty})V"));
        }
    }
    if name == ABSTRACT_BUTTON {
        for key in ["checkHorizontalKey", "checkVerticalKey"] {
            f.declare_method(PROTECTED | NATIVE, key, "(ILjava/lang/String;)I");
        }
        declare_action(f);
        f.declare_field(PRIVATE, "hideActionText", "Z");
        f.declare_method(access, "getHideActionText", "()Z");
        f.declare_method(access, "setHideActionText", "(Z)V");
        f.declare_method(NATIVE, "refreshActionText", SET_ACTION);
        f.declare_field(PRIVATE, "margin", "Ljava/awt/Insets;");
        f.declare_field(PRIVATE, "defaultMargin", "Ljava/awt/Insets;");
        f.declare_method(access, "getMargin", "()Ljava/awt/Insets;");
        f.declare_method(access, "setMargin", "(Ljava/awt/Insets;)V");
        f.declare_field(PRIVATE, "threshold", "J");
        f.declare_method(access, "setMultiClickThreshhold", "(J)V");
        f.declare_method(access, "getMultiClickThreshhold", "()J");
        f.declare_field(PRIVATE, "mnemonic", "I");
        f.declare_field(PRIVATE, "mnemonicIndex", "I");
        f.declare_method(access, "getDisplayedMnemonicIndex", "()I");
        f.declare_method(access, "setDisplayedMnemonicIndex", "(I)V");
        f.declare_method(access, "setMnemonic", "(C)V");
        f.declare_method(NATIVE, "syncMnemonic", "()V");
        f.declare_method(
            PRIVATE | NATIVE,
            "buttonTextChanged",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
        );
        f.interfaces.push("java/awt/ItemSelectable".into());
        for field in [
            "SelectedIcon",
            "PressedIcon",
            "DisabledSelectedIcon",
            "RolloverIcon",
            "RolloverSelectedIcon",
        ] {
            f.declare_field(PRIVATE, field, ICON_TYPE);
            f.declare_method(access, &format!("get{field}"), "()Ljavax/swing/Icon;");
            f.declare_method(access, &format!("set{field}"), "(Ljavax/swing/Icon;)V");
        }
        for field in [
            "BorderPainted",
            "FocusPainted",
            "ContentAreaFilled",
            "RolloverEnabled",
        ] {
            f.declare_field(PRIVATE, field, "Z");
            f.declare_method(access, &format!("is{field}"), "()Z");
            f.declare_method(access, &format!("set{field}"), "(Z)V");
        }
        for (kind, ty) in [
            ("Change", LISTENER),
            ("Item", ITEM_LISTENER),
            ("Action", ACTION_LISTENER),
        ] {
            f.declare_field(
                PROTECTED,
                &format!("{}Listener", kind.to_ascii_lowercase()),
                &format!("L{ty};"),
            );
            f.declare_method(
                PROTECTED | NATIVE,
                &format!("create{kind}Listener"),
                &format!("()L{ty};"),
            );
        }
        f.declare_method(
            PRIVATE | NATIVE,
            "modelChanged",
            "(Ljavax/swing/ButtonModel;Ljavax/swing/ButtonModel;)V",
        );
        f.declare_method(PROTECTED | NATIVE, "paintBorder", "(Ljava/awt/Graphics;)V");
        f.declare_method(access, "removeNotify", "()V");
        f.declare_method(access, "imageUpdate", "(Ljava/awt/Image;IIIII)Z");
        f.declare_method(
            PROTECTED | NATIVE,
            "init",
            "(Ljava/lang/String;Ljavax/swing/Icon;)V",
        );
        f.declare_field(PRIVATE, "layoutSet", "Z");
        f.declare_method(
            PROTECTED | NATIVE,
            "addImpl",
            "(Ljava/awt/Component;Ljava/lang/Object;I)V",
        );
        f.declare_method(access, "setLayout", "(Ljava/awt/LayoutManager;)V");
        f.declare_field(PROTECTED, "model", "Ljavax/swing/ButtonModel;");
        f.declare_field(PRIVATE, "relay", "Ljavax/swing/UnjwButtonListener;");
        for (key, desc) in [
            ("setModel", SET_MODEL),
            ("getModel", GET_MODEL),
            ("doClick", "()V"),
            ("doClick", "(I)V"),
            ("getSelectedObjects", "()[Ljava/lang/Object;"),
            ("isSelected", "()Z"),
            ("setSelected", "(Z)V"),
            ("isEnabled", "()Z"),
            ("setEnabled", "(Z)V"),
            ("getActionCommand", "()Ljava/lang/String;"),
            ("setActionCommand", "(Ljava/lang/String;)V"),
            ("getMnemonic", "()I"),
            ("setMnemonic", "(I)V"),
            ("getLabel", "()Ljava/lang/String;"),
            ("setLabel", "(Ljava/lang/String;)V"),
        ] {
            f.declare_method(access, key, desc);
        }
        button::listeners(f, access);
    }
    true
}

pub(super) fn declare_action(f: &mut Definition) {
    let access = PUBLIC | NATIVE;
    f.declare_field(PRIVATE, "action", ACTION_TYPE);
    f.declare_field(
        PRIVATE,
        "actionPropertyChangeListener",
        "Ljava/beans/PropertyChangeListener;",
    );
    f.declare_method(access, "getAction", "()Ljavax/swing/Action;");
    f.declare_method(access, "setAction", SET_ACTION);
    f.declare_method(
        PROTECTED | NATIVE,
        "configurePropertiesFromAction",
        SET_ACTION,
    );
    f.declare_method(PROTECTED | NATIVE, "actionPropertyChanged", ACTION_CHANGED);
    f.declare_method(
        PROTECTED | NATIVE,
        "createActionPropertyChangeListener",
        MAKE_RELAY,
    );
}
