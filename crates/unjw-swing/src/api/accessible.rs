//! Accessible contexts whose component and container services come from AWT.
use super::{component::*, renderer::PANE, *};
pub mod text_ops;
pub const AWT_CONTEXT: &str = "java/awt/Container$AccessibleAWTContainer";
pub const BASE_CONTEXT: &str = "javax/swing/JComponent$AccessibleJComponent";
pub const CONTEXT_GET: &str = "()Ljavax/accessibility/AccessibleContext;";
pub const ROLE_GET: &str = "()Ljavax/accessibility/AccessibleRole;";
pub const STRING_GET: &str = "()Ljava/lang/String;";
pub const BORDER_TITLE: &str = "(Ljavax/swing/border/Border;)Ljava/lang/String;";
pub const ACCESS_BUTTON: &str = "javax/swing/AbstractButton$AccessibleAbstractButton";
pub const ACCESS_TOGGLE: &str = "javax/swing/JToggleButton$AccessibleJToggleButton";
pub const AWT_COMPONENT_CONTEXT: &str = "java/awt/Component$AccessibleAWTComponent";
pub const ACCESS_ITEM: &str = "javax/swing/JMenuItem$AccessibleJMenuItem";
pub const ACCESS_TEXT: &str = "javax/swing/text/JTextComponent$AccessibleJTextComponent";
pub const ACCESS_FIELD: &str = "javax/swing/JTextField$AccessibleJTextField";
pub const ACCESS_AREA: &str = "javax/swing/JTextArea$AccessibleJTextArea";
pub const ACCESS_PASSWORD: &str = "javax/swing/JPasswordField$AccessibleJPasswordField";
pub const BINDINGS: [(&str, &str, &str); 42] = [
    (
        chooser_extras::COLOR,
        "javax/swing/JColorChooser$AccessibleJColorChooser",
        "COLOR_CHOOSER",
    ),
    (
        chooser_extras::FILE,
        "javax/swing/JFileChooser$AccessibleJFileChooser",
        "FILE_CHOOSER",
    ),
    (spinner::WIDGET, spinner_editor::ACCESS, "SPIN_BOX"),
    (
        range_controls::BAR,
        "javax/swing/JProgressBar$AccessibleJProgressBar",
        "PROGRESS_BAR",
    ),
    (
        range_controls::SLIDER,
        "javax/swing/JSlider$AccessibleJSlider",
        "SLIDER",
    ),
    (layer::LAYER, "javax/swing/JLayer$1", "PANEL"),
    (
        frame::desktop::PANE,
        "javax/swing/JDesktopPane$AccessibleJDesktopPane",
        "DESKTOP_PANE",
    ),
    (
        frame::desktop::ICON,
        "javax/swing/JInternalFrame$JDesktopIcon$AccessibleJDesktopIcon",
        "DESKTOP_ICON",
    ),
    (
        frame::FRAME,
        "javax/swing/JInternalFrame$AccessibleJInternalFrame",
        "INTERNAL_FRAME",
    ),
    (toolbar::BAR, toolbar::ACCESS, "TOOL_BAR"),
    (tabbed::PANE, tabbed::ACCESS, "PAGE_TAB_LIST"),
    (
        combo::BOX,
        "javax/swing/JComboBox$AccessibleJComboBox",
        "COMBO_BOX",
    ),
    (text::TEXT_COMPONENT, ACCESS_TEXT, "TEXT"),
    (text::INPUT, ACCESS_FIELD, "TEXT"),
    (text::AREA, ACCESS_AREA, "TEXT"),
    (text::PASSWORD, ACCESS_PASSWORD, "PASSWORD_TEXT"),
    (
        split::PANE,
        "javax/swing/JSplitPane$AccessibleJSplitPane",
        "SPLIT_PANE",
    ),
    (jlist::WIDGET, jlist::ACCESS, "LIST"),
    (scroll::PANE, scroll::ACCESS, "SCROLL_PANE"),
    (
        range_controls::SCROLL,
        "javax/swing/JScrollBar$AccessibleJScrollBar",
        "SCROLL_BAR",
    ),
    (
        viewport::VIEW,
        "javax/swing/JViewport$AccessibleJViewport",
        "VIEWPORT",
    ),
    (MENU_ITEM, ACCESS_ITEM, "MENU_ITEM"),
    (
        CHECK_ITEM,
        "javax/swing/JCheckBoxMenuItem$AccessibleJCheckBoxMenuItem",
        "CHECK_BOX",
    ),
    (
        RADIO_ITEM,
        "javax/swing/JRadioButtonMenuItem$AccessibleJRadioButtonMenuItem",
        "RADIO_BUTTON",
    ),
    (menu::SUBMENU, "javax/swing/JMenu$AccessibleJMenu", "MENU"),
    (
        root::ROOT,
        "javax/swing/JRootPane$AccessibleJRootPane",
        "ROOT_PANE",
    ),
    (
        root::MENU,
        "javax/swing/JMenuBar$AccessibleJMenuBar",
        "MENU_BAR",
    ),
    (
        layers::LAYERS,
        "javax/swing/JLayeredPane$AccessibleJLayeredPane",
        "LAYERED_PANE",
    ),
    (size::BOX, "javax/swing/Box$AccessibleBox", "FILLER"),
    (
        size::FILLER,
        "javax/swing/Box$Filler$AccessibleBoxFiller",
        "FILLER",
    ),
    (ABSTRACT_BUTTON, ACCESS_BUTTON, "SWING_COMPONENT"),
    (PUSH, "javax/swing/JButton$AccessibleJButton", "PUSH_BUTTON"),
    (SWITCH, ACCESS_TOGGLE, "TOGGLE_BUTTON"),
    (
        RADIO,
        "javax/swing/JRadioButton$AccessibleJRadioButton",
        "RADIO_BUTTON",
    ),
    (
        CHECK,
        "javax/swing/JCheckBox$AccessibleJCheckBox",
        "CHECK_BOX",
    ),
    (LABEL, ACCESS_LABEL, "LABEL"),
    (COMPONENT, BASE_CONTEXT, "SWING_COMPONENT"),
    (
        PANE,
        "javax/swing/CellRendererPane$AccessibleCellRendererPane",
        "PANEL",
    ),
    (PANEL, "javax/swing/JPanel$AccessibleJPanel", "PANEL"),
    (
        SEPARATOR,
        "javax/swing/JSeparator$AccessibleJSeparator",
        "SEPARATOR",
    ),
    (TIP, "javax/swing/JToolTip$AccessibleJToolTip", "TOOL_TIP"),
    (
        POPUP_MENU,
        "javax/swing/JPopupMenu$AccessibleJPopupMenu",
        "POPUP_MENU",
    ),
];
pub fn binding(name: &str) -> bool {
    matches!(
        name,
        text_ops::NOTIFY | FOCUS_HANDLER | CHILD_HANDLER | LABEL_KEY | BUTTON_KEY
    ) || BINDINGS.iter().any(|(_, context, _)| name == *context)
}
pub(super) fn context_accessor(f: &mut Definition, name: &str) {
    if matches!(name, COMPONENT | PANE) {
        f.declare_field(PROTECTED, "accessibleContext", icon::CONTEXT);
    }
    if !matches!(name, COMPONENT | ABSTRACT_BUTTON)
        && BINDINGS.iter().any(|(owner, _, _)| *owner == name)
    {
        f.declare_method(PUBLIC | NATIVE, "getAccessibleContext", CONTEXT_GET);
    }
}
pub(super) fn declare(f: &mut Definition, name: &str) -> bool {
    if name == text_ops::NOTIFY {
        text_ops::notification(f);
        return true;
    }
    if matches!(name, LABEL_KEY | BUTTON_KEY) {
        key_binding(f, name == BUTTON_KEY);
        return true;
    }
    if matches!(name, FOCUS_HANDLER | CHILD_HANDLER) {
        handler(f, name == FOCUS_HANDLER);
        return true;
    }
    let Some(&(owner, _, _)) = BINDINGS.iter().find(|(_, context, _)| *context == name) else {
        return false;
    };
    f.super_class = Some(
        if matches!(owner, text::AREA | text::INPUT) {
            ACCESS_TEXT
        } else if owner == text::PASSWORD {
            ACCESS_FIELD
        } else if owner == size::FILLER {
            AWT_COMPONENT_CONTEXT
        } else if matches!(owner, COMPONENT | PANE | size::BOX) {
            AWT_CONTEXT
        } else if matches!(owner, PUSH | SWITCH | MENU_ITEM) {
            ACCESS_BUTTON
        } else if matches!(owner, CHECK_ITEM | RADIO_ITEM | menu::SUBMENU) {
            ACCESS_ITEM
        } else if matches!(owner, CHECK | RADIO) {
            ACCESS_TOGGLE
        } else {
            BASE_CONTEXT
        }
        .into(),
    );
    if matches!(
        owner,
        root::MENU | menu::SUBMENU | jlist::WIDGET | combo::BOX | tabbed::PANE
    ) {
        f.interfaces
            .push("javax/accessibility/AccessibleSelection".into());
        for (key, d) in [
            (
                "getAccessibleSelection",
                "()Ljavax/accessibility/AccessibleSelection;",
            ),
            (
                "getAccessibleSelection",
                "(I)Ljavax/accessibility/Accessible;",
            ),
            ("getAccessibleSelectionCount", "()I"),
            ("isAccessibleChildSelected", "(I)Z"),
            ("addAccessibleSelection", "(I)V"),
            ("removeAccessibleSelection", "(I)V"),
            ("clearAccessibleSelection", "()V"),
            ("selectAllAccessibleSelection", "()V"),
        ] {
            f.declare_method(PUBLIC | NATIVE, key, d);
        }
        if matches!(
            owner,
            menu::SUBMENU | jlist::WIDGET | combo::BOX | tabbed::PANE
        ) {
            f.declare_method(PUBLIC | NATIVE, "getAccessibleChildrenCount", "()I");
            f.declare_method(
                PUBLIC | NATIVE,
                "getAccessibleChild",
                "(I)Ljavax/accessibility/Accessible;",
            );
        }
    }
    if owner == range_controls::SLIDER {
        f.interfaces.extend([
            "javax/accessibility/AccessibleAction".into(),
            "javax/swing/event/ChangeListener".into(),
        ]);
        f.declare_field(PRIVATE, "oldModelValue", "I");
        for (key, desc) in [
            (
                "getAccessibleAction",
                "()Ljavax/accessibility/AccessibleAction;",
            ),
            ("getAccessibleActionCount", "()I"),
            ("getAccessibleActionDescription", "(I)Ljava/lang/String;"),
            ("doAccessibleAction", "(I)Z"),
            ("stateChanged", "(Ljavax/swing/event/ChangeEvent;)V"),
        ] {
            f.declare_method(PUBLIC | NATIVE, key, desc);
        }
    }
    if owner == spinner::WIDGET {
        spinner_editor::extend(f, name);
    }
    if owner == combo::BOX {
        f.interfaces
            .push("javax/accessibility/AccessibleAction".into());
        for (key, desc) in [
            (
                "getAccessibleStateSet",
                "()Ljavax/accessibility/AccessibleStateSet;",
            ),
            (
                "getAccessibleAction",
                "()Ljavax/accessibility/AccessibleAction;",
            ),
            ("getAccessibleActionCount", "()I"),
            ("getAccessibleActionDescription", "(I)Ljava/lang/String;"),
            ("doAccessibleAction", "(I)Z"),
        ] {
            f.declare_method(PUBLIC | NATIVE, key, desc);
        }
    }
    if owner == tabbed::PANE {
        f.interfaces.push("javax/swing/event/ChangeListener".into());
        f.declare_method(
            PUBLIC | NATIVE,
            "stateChanged",
            "(Ljavax/swing/event/ChangeEvent;)V",
        );
        f.declare_method(PUBLIC | NATIVE, "getAccessibleAt", jlist::HIT);
        f.declare_method(PUBLIC | NATIVE, "getAccessibleName", STRING_GET);
    }
    if owner == jlist::WIDGET {
        jlist::accessible(f);
    }
    if owner == scroll::PANE {
        f.declare_field(PROTECTED, "viewPort", viewport::VIEW_TYPE);
        f.interfaces.extend([
            "javax/swing/event/ChangeListener".into(),
            "java/beans/PropertyChangeListener".into(),
        ]);
        f.declare_method(PUBLIC | NATIVE, "resetViewPort", "()V");
        f.declare_method(
            PUBLIC | NATIVE,
            "stateChanged",
            "(Ljavax/swing/event/ChangeEvent;)V",
        );
        f.declare_method(
            PUBLIC | NATIVE,
            "propertyChange",
            "(Ljava/beans/PropertyChangeEvent;)V",
        );
        f.declare_method(
            NATIVE,
            "setScrollBarRelations",
            "(Ljavax/swing/JScrollBar;)V",
        );
    }
    if owner == root::MENU {
        f.declare_method(
            PUBLIC | NATIVE,
            "getAccessibleStateSet",
            "()Ljavax/accessibility/AccessibleStateSet;",
        );
    }
    if owner == root::ROOT {
        f.declare_method(PUBLIC | NATIVE, "getAccessibleChildrenCount", "()I");
        f.declare_method(
            PUBLIC | NATIVE,
            "getAccessibleChild",
            "(I)Ljavax/accessibility/Accessible;",
        );
    }
    if owner == frame::FRAME {
        f.declare_method(PUBLIC | NATIVE, "getAccessibleName", STRING_GET);
    }
    if matches!(
        owner,
        range_controls::SCROLL
            | range_controls::BAR
            | range_controls::SLIDER
            | split::PANE
            | frame::FRAME
            | frame::desktop::ICON
    ) {
        f.interfaces
            .push("javax/accessibility/AccessibleValue".into());
        for (k, d) in [
            (
                "getAccessibleStateSet",
                "()Ljavax/accessibility/AccessibleStateSet;",
            ),
            (
                "getAccessibleValue",
                "()Ljavax/accessibility/AccessibleValue;",
            ),
            ("getCurrentAccessibleValue", "()Ljava/lang/Number;"),
            ("setCurrentAccessibleValue", "(Ljava/lang/Number;)Z"),
            ("getMinimumAccessibleValue", "()Ljava/lang/Number;"),
            ("getMaximumAccessibleValue", "()Ljava/lang/Number;"),
        ] {
            if k == "getAccessibleStateSet" && matches!(owner, frame::FRAME | frame::desktop::ICON)
            {
                continue;
            }
            f.declare_method(PUBLIC | NATIVE, k, d);
        }
    }
    let access = if matches!(
        owner,
        SWITCH | scroll::PANE | tabbed::PANE | jlist::WIDGET | text::TEXT_COMPONENT | combo::BOX
    ) {
        PUBLIC
    } else {
        PROTECTED
    };
    f.declare_method(access | NATIVE, "<init>", &format!("(L{owner};)V"));
    if owner == MENU_ITEM {
        f.interfaces.push("javax/swing/event/ChangeListener".into());
        f.declare_field(PRIVATE, "previousStates", "I");
        f.declare_method(
            PUBLIC | NATIVE,
            "stateChanged",
            "(Ljavax/swing/event/ChangeEvent;)V",
        );
    }
    if owner == POPUP_MENU {
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
        f.declare_method(
            PUBLIC | NATIVE,
            "propertyChange",
            "(Ljava/beans/PropertyChangeEvent;)V",
        );
    }
    if owner == SWITCH {
        f.interfaces.push("java/awt/event/ItemListener".into());
        f.declare_method(
            PUBLIC | NATIVE,
            "itemStateChanged",
            "(Ljava/awt/event/ItemEvent;)V",
        );
    }
    if owner == ABSTRACT_BUTTON {
        f.access |= ABSTRACT;
        for interface in [
            "AccessibleAction",
            "AccessibleValue",
            "AccessibleText",
            "AccessibleExtendedComponent",
        ] {
            f.interfaces
                .push(format!("javax/accessibility/{interface}"));
        }
        for (key, desc) in [
            ("getAccessibleName", STRING_GET),
            ("getAccessibleRelationSet", RELATIONS),
            (
                "getAccessibleKeyBinding",
                "()Ljavax/accessibility/AccessibleKeyBinding;",
            ),
            (
                "getAccessibleText",
                "()Ljavax/accessibility/AccessibleText;",
            ),
            ("getCharCount", "()I"),
            ("getCaretPosition", "()I"),
            ("getSelectionStart", "()I"),
            ("getSelectionEnd", "()I"),
            ("getSelectedText", STRING_GET),
            ("getToolTipText", STRING_GET),
            ("getTitledBorderText", STRING_GET),
            (
                "getAccessibleIcon",
                "()[Ljavax/accessibility/AccessibleIcon;",
            ),
            (
                "getAccessibleStateSet",
                "()Ljavax/accessibility/AccessibleStateSet;",
            ),
            (
                "getAccessibleAction",
                "()Ljavax/accessibility/AccessibleAction;",
            ),
            (
                "getAccessibleValue",
                "()Ljavax/accessibility/AccessibleValue;",
            ),
            ("getAccessibleActionCount", "()I"),
            ("getAccessibleActionDescription", "(I)Ljava/lang/String;"),
            ("doAccessibleAction", "(I)Z"),
            ("getCurrentAccessibleValue", "()Ljava/lang/Number;"),
            ("setCurrentAccessibleValue", "(Ljava/lang/Number;)Z"),
            ("getMinimumAccessibleValue", "()Ljava/lang/Number;"),
            ("getMaximumAccessibleValue", "()Ljava/lang/Number;"),
        ] {
            f.declare_method(PUBLIC | NATIVE, key, desc);
        }
        return true;
    }
    f.declare_method(PUBLIC | NATIVE, "getAccessibleRole", ROLE_GET);
    if matches!(
        owner,
        text::TEXT_COMPONENT | text::INPUT | text::AREA | toolbar::BAR
    ) {
        f.declare_method(
            PUBLIC | NATIVE,
            "getAccessibleStateSet",
            "()Ljavax/accessibility/AccessibleStateSet;",
        );
    }
    if matches!(owner, text::TEXT_COMPONENT | text::PASSWORD) {
        let a = PUBLIC | NATIVE;
        f.declare_method(
            a,
            "getAccessibleText",
            "()Ljavax/accessibility/AccessibleText;",
        );
        for key in [
            "getAtIndex",
            "getAfterIndex",
            "getBeforeIndex",
            "getTextRange",
        ] {
            f.declare_method(a, key, "(II)Ljava/lang/String;");
        }
        for key in [
            "getTextSequenceAt",
            "getTextSequenceBefore",
            "getTextSequenceAfter",
        ] {
            f.declare_method(a, key, "(II)Ljavax/accessibility/AccessibleTextSequence;");
        }
        if owner == text::TEXT_COMPONENT {
            text_ops::declare(f);
            f.interfaces.extend([
                "javax/accessibility/AccessibleText".into(),
                "javax/accessibility/AccessibleEditableText".into(),
                "javax/accessibility/AccessibleExtendedText".into(),
            ]);
            f.declare_method(
                a,
                "getAccessibleEditableText",
                "()Ljavax/accessibility/AccessibleEditableText;",
            );
            for key in [
                "getCharCount",
                "getCaretPosition",
                "getSelectionStart",
                "getSelectionEnd",
            ] {
                f.declare_method(a, key, "()I");
            }
            for (key, desc) in [
                ("getSelectedText", "()Ljava/lang/String;"),
                ("setTextContents", "(Ljava/lang/String;)V"),
                ("selectText", "(II)V"),
                ("replaceText", "(IILjava/lang/String;)V"),
                ("insertTextAtIndex", "(ILjava/lang/String;)V"),
                ("delete", "(II)V"),
            ] {
                f.declare_method(a, key, desc);
            }
        }
    }
    if owner == LABEL {
        label_context(f);
        f.declare_method(NATIVE, "clearLabelForRelation", "()V");
    }
    if owner == TIP {
        f.declare_method(PUBLIC | NATIVE, "getAccessibleDescription", STRING_GET);
    }
    if owner == COMPONENT {
        f.access |= ABSTRACT;
        f.declare_field(PRIVATE, "labeledBy", RELATION);
        f.declare_method(NATIVE, "clearLabelRelation", "()V");
        f.declare_method(PUBLIC | NATIVE, "getAccessibleRelationSet", RELATIONS);
        f.interfaces
            .push("javax/accessibility/AccessibleExtendedComponent".into());
        // Text accessibility subclasses live in javax.swing.text.
        f.declare_field(
            PROTECTED | FINAL | SYNTHETIC,
            "component",
            "Ljavax/swing/JComponent;",
        );
        f.declare_field(
            PROTECTED,
            "accessibleFocusHandler",
            "Ljava/awt/event/FocusListener;",
        );
        f.declare_method(PROTECTED | NATIVE, "getBorderTitle", BORDER_TITLE);
        for key in [
            "getAccessibleName",
            "getAccessibleDescription",
            "getToolTipText",
            "getTitledBorderText",
        ] {
            f.declare_method(PUBLIC | NATIVE, key, STRING_GET);
        }
        f.declare_method(
            PUBLIC | NATIVE,
            "getAccessibleStateSet",
            "()Ljavax/accessibility/AccessibleStateSet;",
        );
        f.declare_method(
            PUBLIC | NATIVE,
            "getAccessibleKeyBinding",
            "()Ljavax/accessibility/AccessibleKeyBinding;",
        );
        for (key, desc) in [
            ("getAccessibleChildrenCount", "()I"),
            ("getAccessibleChild", "(I)Ljavax/accessibility/Accessible;"),
            ("addPropertyChangeListener", column::PROPERTY_CALLBACK),
            ("removePropertyChangeListener", column::PROPERTY_CALLBACK),
        ] {
            f.declare_method(PUBLIC | NATIVE, key, desc);
        }
    }
    true
}

pub const FOCUS_HANDLER: &str =
    "javax/swing/JComponent$AccessibleJComponent$AccessibleFocusHandler";
pub const CHILD_HANDLER: &str =
    "javax/swing/JComponent$AccessibleJComponent$AccessibleContainerHandler";
pub const OWNER: &str = "Ljavax/swing/JComponent$AccessibleJComponent;";
fn handler(f: &mut Definition, focus: bool) {
    f.declare_field(PRIVATE, "context", OWNER);
    f.declare_method(
        PROTECTED | NATIVE,
        "<init>",
        "(Ljavax/swing/JComponent$AccessibleJComponent;)V",
    );
    let (interface, methods, desc) = if focus {
        (
            "java/awt/event/FocusListener",
            ["focusGained", "focusLost"],
            "(Ljava/awt/event/FocusEvent;)V",
        )
    } else {
        (
            "java/awt/event/ContainerListener",
            ["componentAdded", "componentRemoved"],
            "(Ljava/awt/event/ContainerEvent;)V",
        )
    };
    f.interfaces.push(interface.into());
    for key in methods {
        f.declare_method(PUBLIC | NATIVE, key, desc);
    }
}
pub const ACCESS_LABEL: &str = "javax/swing/JLabel$AccessibleJLabel";
pub const LABEL_KEY: &str = "javax/swing/JLabel$AccessibleJLabel$LabelKeyBinding";
pub const KEY_INIT: &str = "(Ljavax/swing/JLabel$AccessibleJLabel;I)V";
pub const RELATIONS: &str = "()Ljavax/accessibility/AccessibleRelationSet;";
pub const RELATION: &str = "Ljavax/accessibility/AccessibleRelation;";
pub const BUTTON_KEY: &str = "javax/swing/AbstractButton$AccessibleAbstractButton$ButtonKeyBinding";
pub const BUTTON_KEY_INIT: &str = "(Ljavax/swing/AbstractButton$AccessibleAbstractButton;I)V";
fn key_binding(f: &mut Definition, button: bool) {
    f.access = 0x20;
    f.interfaces
        .push("javax/accessibility/AccessibleKeyBinding".into());
    f.declare_field(0, "mnemonic", "I");
    f.declare_method(
        NATIVE,
        "<init>",
        if button { BUTTON_KEY_INIT } else { KEY_INIT },
    );
    f.declare_method(PUBLIC | NATIVE, "getAccessibleKeyBindingCount", "()I");
    f.declare_method(
        PUBLIC | NATIVE,
        "getAccessibleKeyBinding",
        "(I)Ljava/lang/Object;",
    );
}
fn label_context(f: &mut Definition) {
    f.interfaces
        .push("javax/accessibility/AccessibleText".into());
    f.interfaces
        .push("javax/accessibility/AccessibleExtendedComponent".into());
    f.declare_field(PRIVATE, "labelForRelation", RELATION);
    for (name, desc) in [
        ("getAccessibleName", STRING_GET),
        ("getAccessibleRelationSet", RELATIONS),
        (
            "getAccessibleIcon",
            "()[Ljavax/accessibility/AccessibleIcon;",
        ),
        (
            "getAccessibleKeyBinding",
            "()Ljavax/accessibility/AccessibleKeyBinding;",
        ),
        (
            "getAccessibleText",
            "()Ljavax/accessibility/AccessibleText;",
        ),
        ("getCharCount", "()I"),
        ("getCaretPosition", "()I"),
        ("getSelectionStart", "()I"),
        ("getSelectionEnd", "()I"),
        ("getSelectedText", STRING_GET),
        ("getToolTipText", STRING_GET),
        ("getTitledBorderText", STRING_GET),
    ] {
        f.declare_method(PUBLIC | NATIVE, name, desc);
    }
}
