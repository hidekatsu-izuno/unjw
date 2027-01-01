//! Layout, property and accessible interfaces of the spinner editors.
use super::{spinner as s, *};

pub const ACCESS: &str = "javax/swing/JSpinner$AccessibleJSpinner";
pub const TEXT: &str = "javax/accessibility/AccessibleText";
pub const EDIT: &str = "javax/accessibility/AccessibleEditableText";
pub const READ: &[(&str, &str)] = &[
    ("getIndexAtPoint", "(Ljava/awt/Point;)I"),
    ("getCharacterBounds", "(I)Ljava/awt/Rectangle;"),
    ("getCharCount", "()I"),
    ("getCaretPosition", "()I"),
    ("getSelectionStart", "()I"),
    ("getSelectionEnd", "()I"),
    ("getAtIndex", "(II)Ljava/lang/String;"),
    ("getBeforeIndex", "(II)Ljava/lang/String;"),
    ("getAfterIndex", "(II)Ljava/lang/String;"),
    ("getSelectedText", "()Ljava/lang/String;"),
    (
        "getCharacterAttribute",
        "(I)Ljavax/swing/text/AttributeSet;",
    ),
];
pub const WRITE: &[(&str, &str)] = &[
    ("setTextContents", "(Ljava/lang/String;)V"),
    ("insertTextAtIndex", "(ILjava/lang/String;)V"),
    ("getTextRange", "(II)Ljava/lang/String;"),
    ("delete", "(II)V"),
    ("cut", "(II)V"),
    ("paste", "(I)V"),
    ("replaceText", "(IILjava/lang/String;)V"),
    ("selectText", "(II)V"),
    ("setAttributes", "(IILjavax/swing/text/AttributeSet;)V"),
];
pub(super) fn extend(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    match name {
        s::DEFAULT_EDITOR => {
            f.declare_field(PRIVATE | STATIC, "disabledAction", "Ljavax/swing/Action;");
            f.interfaces.extend([
                "java/awt/LayoutManager".into(),
                "java/beans/PropertyChangeListener".into(),
            ]);
            for (k, d) in [
                (
                    "addLayoutComponent",
                    "(Ljava/lang/String;Ljava/awt/Component;)V",
                ),
                ("removeLayoutComponent", "(Ljava/awt/Component;)V"),
                ("layoutContainer", "(Ljava/awt/Container;)V"),
                (
                    "preferredLayoutSize",
                    "(Ljava/awt/Container;)Ljava/awt/Dimension;",
                ),
                (
                    "minimumLayoutSize",
                    "(Ljava/awt/Container;)Ljava/awt/Dimension;",
                ),
                ("getBaseline", "(II)I"),
                (
                    "getBaselineResizeBehavior",
                    "()Ljava/awt/Component$BaselineResizeBehavior;",
                ),
                ("propertyChange", "(Ljava/beans/PropertyChangeEvent;)V"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        s::NUMBER_EDITOR => f.declare_method(
            a,
            "setComponentOrientation",
            "(Ljava/awt/ComponentOrientation;)V",
        ),
        ACCESS => {
            f.interfaces.extend([
                "javax/accessibility/AccessibleValue".into(),
                "javax/accessibility/AccessibleAction".into(),
                TEXT.into(),
                EDIT.into(),
                "javax/swing/event/ChangeListener".into(),
            ]);
            f.declare_field(PRIVATE, "oldModelValue", "Ljava/lang/Object;");
            for (k, d) in [
                ("stateChanged", s::CHANGE_EVENT),
                ("getAccessibleChildrenCount", "()I"),
                ("getAccessibleChild", "(I)Ljavax/accessibility/Accessible;"),
                (
                    "getAccessibleAction",
                    "()Ljavax/accessibility/AccessibleAction;",
                ),
                (
                    "getAccessibleText",
                    "()Ljavax/accessibility/AccessibleText;",
                ),
                (
                    "getAccessibleValue",
                    "()Ljavax/accessibility/AccessibleValue;",
                ),
                ("getAccessibleActionCount", "()I"),
                ("getAccessibleActionDescription", "(I)Ljava/lang/String;"),
                ("doAccessibleAction", "(I)Z"),
                ("getCurrentAccessibleValue", "()Ljava/lang/Number;"),
                ("getMinimumAccessibleValue", "()Ljava/lang/Number;"),
                ("getMaximumAccessibleValue", "()Ljava/lang/Number;"),
                ("setCurrentAccessibleValue", "(Ljava/lang/Number;)Z"),
            ]
            .into_iter()
            .chain(READ.iter().chain(WRITE).copied())
            {
                f.declare_method(a, k, d);
            }
        }
        _ => {}
    }
}

pub const DISABLED: &str = "javax/swing/JSpinner$DisabledAction";
pub(super) fn disabled(f: &mut Definition) {
    f.interfaces.push("javax/swing/Action".into());
    f.declare_method(NATIVE, "<init>", "()V");
    for (k, d) in [
        ("getValue", "(Ljava/lang/String;)Ljava/lang/Object;"),
        ("putValue", action::PUT),
        ("setEnabled", "(Z)V"),
        ("isEnabled", "()Z"),
        ("addPropertyChangeListener", column::PROPERTY_CALLBACK),
        ("removePropertyChangeListener", column::PROPERTY_CALLBACK),
        ("actionPerformed", "(Ljava/awt/event/ActionEvent;)V"),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
