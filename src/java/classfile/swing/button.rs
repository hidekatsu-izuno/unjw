use super::*;
pub(crate) const BUTTON: &str = "javax/swing/DefaultButtonModel";
pub(crate) const TOGGLE: &str = "javax/swing/JToggleButton$ToggleButtonModel";
pub(crate) const BUTTON_API: &str = "javax/swing/ButtonModel";
pub(crate) const GROUP: &str = "javax/swing/ButtonGroup";
pub(crate) const ACTION_LISTENER: &str = "java/awt/event/ActionListener";
pub(crate) const ITEM_LISTENER: &str = "java/awt/event/ItemListener";
pub(crate) const ACTION_ARRAY: &str = "[Ljava/awt/event/ActionListener;";
pub(crate) const ITEM_ARRAY: &str = "[Ljava/awt/event/ItemListener;";
pub(crate) const ACTION_DESC: &str = "(Ljava/awt/event/ActionEvent;)V";
pub(crate) const ITEM_DESC: &str = "(Ljava/awt/event/ItemEvent;)V";
pub(crate) const PROPERTIES: [&str; 5] = ["Armed", "Selected", "Pressed", "Enabled", "Rollover"];
pub(crate) fn listeners(f: &mut ClassFile, access: u16) {
    for (name, ty) in [
        ("Change", LISTENER),
        ("Action", ACTION_LISTENER),
        ("Item", ITEM_LISTENER),
    ] {
        for op in ["add", "remove"] {
            f.declare_method(
                access,
                &format!("{op}{name}Listener"),
                &format!("(L{ty};)V"),
            );
        }
        if access & NATIVE != 0 {
            f.declare_method(
                access,
                &format!("get{name}Listeners"),
                &format!("()[L{ty};"),
            );
        }
    }
    if access & NATIVE != 0 {
        for field in ["listeners", "actions", "items"] {
            f.declare_field(PRIVATE | TRANSIENT, field, "Ljava/lang/Object;");
        }
        f.declare_field(
            PROTECTED | TRANSIENT,
            "changeEvent",
            "Ljavax/swing/event/ChangeEvent;",
        );
        f.declare_method(
            access,
            "getListeners",
            "(Ljava/lang/Class;)[Ljava/util/EventListener;",
        );
        for (key, desc) in [
            ("fireStateChanged", "()V"),
            ("fireActionPerformed", ACTION_DESC),
            ("fireItemStateChanged", ITEM_DESC),
        ] {
            f.declare_method(PROTECTED | NATIVE, key, desc);
        }
    }
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let access = if name == BUTTON_API {
        PUBLIC | ABSTRACT
    } else {
        PUBLIC | NATIVE
    };
    match name {
        GROUP => {
            f.interfaces.push("java/io/Serializable".into());
            f.declare_field(PROTECTED, "buttons", "Ljava/util/Vector;");
            f.declare_method(access, "add", component::BUTTON_ARG);
            f.declare_method(access, "remove", component::BUTTON_ARG);
            f.declare_method(access, "getButtonCount", "()I");
            f.declare_method(access, "getElements", "()Ljava/util/Enumeration;");
            f.declare_field(PRIVATE, "selection", "Ljavax/swing/ButtonModel;");
            for (key, desc) in [
                ("<init>", "()V"),
                ("getSelection", "()Ljavax/swing/ButtonModel;"),
                ("setSelected", "(Ljavax/swing/ButtonModel;Z)V"),
                ("isSelected", "(Ljavax/swing/ButtonModel;)Z"),
                ("clearSelection", "()V"),
            ] {
                f.declare_method(access, key, desc);
            }
            return true;
        }
        TOGGLE => {
            f.super_class = Some(BUTTON.into());
            f.declare_method(access, "<init>", "()V");
            for key in ["setSelected", "setPressed"] {
                f.declare_method(access, key, "(Z)V");
            }
            return true;
        }
        BUTTON_API => {
            f.access |= INTERFACE | ABSTRACT;
            f.interfaces.push("java/awt/ItemSelectable".into());
        }
        BUTTON => {
            f.declare_field(0, "menuItem", "Z");
            f.interfaces
                .extend([BUTTON_API.into(), "java/io/Serializable".into()]);
            for (key, ty) in [
                ("stateMask", "I"),
                ("mnemonic", "I"),
                ("group", "Ljavax/swing/ButtonGroup;"),
                ("actionCommand", "Ljava/lang/String;"),
            ] {
                f.declare_field(PROTECTED, key, ty);
            }
            f.declare_method(access, "<init>", "()V");
            f.declare_method(access, "getSelectedObjects", "()[Ljava/lang/Object;");
        }
        _ => return false,
    }
    for prop in PROPERTIES {
        f.declare_method(access, &format!("is{prop}"), "()Z");
        f.declare_method(access, &format!("set{prop}"), "(Z)V");
    }
    for (name, ty) in [
        ("ActionCommand", "Ljava/lang/String;"),
        ("Group", "Ljavax/swing/ButtonGroup;"),
        ("Mnemonic", "I"),
    ] {
        f.declare_method(access, &format!("get{name}"), &format!("(){ty}"));
        f.declare_method(access, &format!("set{name}"), &format!("({ty})V"));
    }
    listeners(f, access);
    true
}
