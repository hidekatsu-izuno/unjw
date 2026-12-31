//! Keyboard binding maps and their UIResource subclasses.
use super::*;
pub(crate) const INPUT: &str = "javax/swing/InputMap";
pub(crate) const ACTION_MAP: &str = "javax/swing/ActionMap";
pub(crate) const COMPONENT_MAP: &str = "javax/swing/ComponentInputMap";
pub(crate) const COMPONENT_TYPE: &str = "Ljavax/swing/JComponent;";
pub(crate) const MAP_INIT: &str = "(Ljavax/swing/JComponent;)V";
pub(crate) fn base(name: &str) -> Option<&'static str> {
    Some(match name {
        INPUT | "javax/swing/plaf/InputMapUIResource" => INPUT,
        ACTION_MAP | "javax/swing/plaf/ActionMapUIResource" => ACTION_MAP,
        COMPONENT_MAP | "javax/swing/plaf/ComponentInputMapUIResource" => COMPONENT_MAP,
        _ => return None,
    })
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let Some(owner) = base(name) else {
        return false;
    };
    let access = PUBLIC | NATIVE;
    f.declare_method(
        access,
        "<init>",
        if owner == COMPONENT_MAP {
            MAP_INIT
        } else {
            "()V"
        },
    );
    if owner != name {
        f.super_class = Some(owner.into());
        f.interfaces.push("javax/swing/plaf/UIResource".into());
        return true;
    }
    let object = "Ljava/lang/Object;";
    let (parent, key, value) = if owner == ACTION_MAP {
        (ACTION_MAP, object, "Ljavax/swing/Action;")
    } else {
        (INPUT, "Ljavax/swing/KeyStroke;", object)
    };
    f.declare_method(access, "setParent", &format!("(L{parent};)V"));
    f.declare_method(access, "put", &format!("({key}{value})V"));
    f.declare_method(access, "remove", &format!("({key})V"));
    f.declare_method(access, "clear", "()V");
    if owner == COMPONENT_MAP {
        f.super_class = Some(INPUT.into());
        f.declare_field(PRIVATE, "component", COMPONENT_TYPE);
        f.declare_method(access, "getComponent", "()Ljavax/swing/JComponent;");
    } else {
        f.interfaces.push("java/io/Serializable".into());
        f.declare_field(PRIVATE, "entries", action::ARRAY);
        f.declare_field(PRIVATE, "parent", &format!("L{parent};"));
        f.declare_field(0, "uiParent", "Z");
        f.declare_method(access, "getParent", &format!("()L{parent};"));
        f.declare_method(access, "size", "()I");
        f.declare_method(access, "get", &format!("({key}){value}"));
        for method in ["keys", "allKeys"] {
            f.declare_method(access, method, &format!("()[{key}"));
        }
    }
    true
}

pub(crate) const MAP_FIELDS: [(&str, &str, &str); 4] = [
    ("focusInputMap", "Ljavax/swing/InputMap;", INPUT),
    ("ancestorInputMap", "Ljavax/swing/InputMap;", INPUT),
    (
        "windowInputMap",
        "Ljavax/swing/ComponentInputMap;",
        COMPONENT_MAP,
    ),
    ("actionMap", "Ljavax/swing/ActionMap;", ACTION_MAP),
];
pub(super) fn component_maps(f: &mut ClassFile) {
    f.declare_method(FINAL | NATIVE, "getInputMap", GET_INPUT);
    f.declare_method(FINAL | NATIVE, "getActionMap", GET_ACTION);
    for (name, ty, _) in MAP_FIELDS {
        f.declare_field(PRIVATE, name, ty);
        f.declare_field(PRIVATE, &format!("{name}Created"), "Z");
    }
    for (key, desc) in [
        ("getInputMap", "()Ljavax/swing/InputMap;"),
        ("getInputMap", "(I)Ljavax/swing/InputMap;"),
        ("setInputMap", "(ILjavax/swing/InputMap;)V"),
        ("getActionMap", "()Ljavax/swing/ActionMap;"),
        ("setActionMap", "(Ljavax/swing/ActionMap;)V"),
    ] {
        f.declare_method(PUBLIC | FINAL | NATIVE, key, desc);
    }
    for (key, desc) in [
        ("getRegisteredKeyStrokes", "()[Ljavax/swing/KeyStroke;"),
        ("getConditionForKeyStroke", "(Ljavax/swing/KeyStroke;)I"),
        (
            "getActionForKeyStroke",
            "(Ljavax/swing/KeyStroke;)Ljava/awt/event/ActionListener;",
        ),
        ("resetKeyboardActions", "()V"),
        ("unregisterKeyboardAction", "(Ljavax/swing/KeyStroke;)V"),
    ] {
        f.declare_method(PUBLIC | NATIVE, key, desc);
    }
}

pub(crate) const UI_METHODS: [(&str, &str); 4] = [
    (
        "getUIInputMap",
        "(Ljavax/swing/JComponent;I)Ljavax/swing/InputMap;",
    ),
    (
        "getUIActionMap",
        "(Ljavax/swing/JComponent;)Ljavax/swing/ActionMap;",
    ),
    (
        "replaceUIInputMap",
        "(Ljavax/swing/JComponent;ILjavax/swing/InputMap;)V",
    ),
    (
        "replaceUIActionMap",
        "(Ljavax/swing/JComponent;Ljavax/swing/ActionMap;)V",
    ),
];
pub(crate) const GET_INPUT: &str = "(IZ)Ljavax/swing/InputMap;";
pub(crate) const GET_ACTION: &str = "(Z)Ljavax/swing/ActionMap;";
pub(crate) const UI_TESTS: [(&str, &str); 2] = [
    (
        "isUIInputParent",
        "(Ljavax/swing/InputMap;Ljavax/swing/InputMap;)Z",
    ),
    (
        "isUIActionParent",
        "(Ljavax/swing/ActionMap;Ljavax/swing/ActionMap;)Z",
    ),
];
