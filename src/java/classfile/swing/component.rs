use super::button::*;
use super::*;
pub(crate) const COMPONENT: &str = "javax/swing/JComponent";
pub(crate) const ABSTRACT_BUTTON: &str = "javax/swing/AbstractButton";
pub(crate) const PUSH: &str = "javax/swing/JButton";
pub(crate) const SWITCH: &str = "javax/swing/JToggleButton";
pub(crate) const CHECK: &str = "javax/swing/JCheckBox";
pub(crate) const RADIO: &str = "javax/swing/JRadioButton";
pub(crate) const LABEL: &str = "javax/swing/JLabel";
pub(crate) const RELAY: &str = "javax/swing/UnjwButtonListener";
pub(crate) const GET_MODEL: &str = "()Ljavax/swing/ButtonModel;";
pub(crate) const SET_MODEL: &str = "(Ljavax/swing/ButtonModel;)V";
pub(crate) const BUTTON_ARG: &str = "(Ljavax/swing/AbstractButton;)V";
pub(crate) const TEXT: &str = "Ljava/lang/String;";
pub(crate) const ICON_TYPE: &str = "Ljavax/swing/Icon;";
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        COMPONENT | ABSTRACT_BUTTON | PUSH | SWITCH | CHECK | RADIO | LABEL | RELAY
    )
}
pub(crate) fn base(name: &str) -> &'static str {
    match name {
        COMPONENT => "java/awt/Container",
        ABSTRACT_BUTTON | LABEL => COMPONENT,
        CHECK | RADIO => SWITCH,
        _ => ABSTRACT_BUTTON,
    }
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    if !binding(name) {
        return false;
    }
    let access = PUBLIC | NATIVE;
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
        f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
    } else {
        f.interfaces.push("javax/accessibility/Accessible".into());
        for desc in ["()V", "(Ljava/lang/String;)V", "(Ljavax/swing/Icon;)V"] {
            f.declare_method(access, "<init>", desc);
        }
        if name != LABEL {
            f.declare_method(access, "<init>", "(Ljava/lang/String;Ljavax/swing/Icon;)V");
        }
        if matches!(name, SWITCH | CHECK | RADIO) {
            for desc in [
                "(Ljava/lang/String;Z)V",
                "(Ljavax/swing/Icon;Z)V",
                "(Ljava/lang/String;Ljavax/swing/Icon;Z)V",
            ] {
                f.declare_method(access, "<init>", desc);
            }
        }
        if name == LABEL {
            for desc in [
                "(Ljava/lang/String;I)V",
                "(Ljavax/swing/Icon;I)V",
                "(Ljava/lang/String;Ljavax/swing/Icon;I)V",
            ] {
                f.declare_method(access, "<init>", desc);
            }
        }
    }
    if name != ABSTRACT_BUTTON {
        f.declare_method(access, "getUIClassID", "()Ljava/lang/String;");
    }
    if matches!(name, COMPONENT | LABEL | ABSTRACT_BUTTON) {
        let ui = match name {
            LABEL => laf::LABEL_UI,
            ABSTRACT_BUTTON => laf::BUTTON_UI,
            _ => laf::UI,
        };
        f.declare_method(access, "getUI", &format!("()L{ui};"));
        f.declare_method(access, "setUI", &format!("(L{ui};)V"));
    }
    if name == COMPONENT {
        f.declare_field(PROTECTED, "ui", "Ljavax/swing/plaf/ComponentUI;");
        f.declare_method(access, "updateUI", "()V");
        f.interfaces.push("java/io/Serializable".into());
        for (key, ty) in [
            ("Opaque", "Z"),
            ("ToolTipText", TEXT),
            ("Border", "Ljavax/swing/border/Border;"),
            ("DoubleBuffered", "Z"),
            ("Autoscrolls", "Z"),
        ] {
            f.declare_field(PRIVATE, key, ty);
            f.declare_method(
                access,
                &format!(
                    "{}{key}",
                    if ty == "Z" && key != "Autoscrolls" {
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
        f.interfaces.push("java/awt/ItemSelectable".into());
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
