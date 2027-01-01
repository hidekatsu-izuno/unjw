//! Named keymaps, text component accelerators and drop targets.
use super::*;
pub const WRAPPER: &str = "javax/swing/text/JTextComponent$KeymapWrapper";
pub const ACTION_WRAPPER: &str = "javax/swing/text/JTextComponent$KeymapActionMap";
pub const WRAP_INIT: &str = "(Ljavax/swing/text/Keymap;)V";
pub const MARKER: &str = "Ljava/lang/Object;";
pub const MAP: &str = "javax/swing/text/Keymap";
pub const DEFAULT: &str = "javax/swing/text/JTextComponent$DefaultKeymap";
pub const LOCATION: &str = "javax/swing/text/JTextComponent$DropLocation";
pub const LOCATION_REF: &str = "Ljavax/swing/text/JTextComponent$DropLocation;";
pub const MAP_REF: &str = "Ljavax/swing/text/Keymap;";
pub const NAME: &str = "Ljava/lang/String;";
pub const ACTION: &str = "Ljavax/swing/Action;";
pub const KEY: &str = "Ljavax/swing/KeyStroke;";
pub const ADD: &str = "(Ljavax/swing/KeyStroke;Ljavax/swing/Action;)V";
pub const INIT: &str = "(Ljava/lang/String;Ljavax/swing/text/Keymap;)V";
pub const ADD_MAP: &str = "(Ljava/lang/String;Ljavax/swing/text/Keymap;)Ljavax/swing/text/Keymap;";
pub const BY_NAME: &str = "(Ljava/lang/String;)Ljavax/swing/text/Keymap;";
pub const LOAD: &str = "(Ljavax/swing/text/Keymap;[Ljavax/swing/text/JTextComponent$KeyBinding;[Ljavax/swing/Action;)V";
pub const DROP_INIT: &str = "(Ljava/awt/Point;ILjavax/swing/text/Position$Bias;)V";
pub const BIAS: &str = "Ljavax/swing/text/Position$Bias;";
pub const INSETS: &str = "Ljava/awt/Insets;";
pub const FOCUS: &str = "focusAcceleratorKey";
pub const METHODS: &[(&str, &str)] = &[
    ("getName", "()Ljava/lang/String;"),
    ("getDefaultAction", "()Ljavax/swing/Action;"),
    ("setDefaultAction", "(Ljavax/swing/Action;)V"),
    ("getAction", "(Ljavax/swing/KeyStroke;)Ljavax/swing/Action;"),
    ("getBoundKeyStrokes", "()[Ljavax/swing/KeyStroke;"),
    ("getBoundActions", "()[Ljavax/swing/Action;"),
    (
        "getKeyStrokesForAction",
        "(Ljavax/swing/Action;)[Ljavax/swing/KeyStroke;",
    ),
    ("isLocallyDefined", "(Ljavax/swing/KeyStroke;)Z"),
    ("addActionForKeyStroke", ADD),
    ("removeKeyStrokeBinding", "(Ljavax/swing/KeyStroke;)V"),
    ("removeBindings", "()V"),
    ("getResolveParent", "()Ljavax/swing/text/Keymap;"),
    ("setResolveParent", "(Ljavax/swing/text/Keymap;)V"),
];
const SHARED: &[(&str, &str)] = &[
    ("addKeymap", ADD_MAP),
    ("getKeymap", BY_NAME),
    ("removeKeymap", BY_NAME),
    ("loadKeymap", LOAD),
];
const INSTANCE: &[(&str, &str)] = &[
    ("getKeymap", "()Ljavax/swing/text/Keymap;"),
    ("setKeymap", "(Ljavax/swing/text/Keymap;)V"),
    ("getFocusAccelerator", "()C"),
    ("setFocusAccelerator", "(C)V"),
    ("getMargin", "()Ljava/awt/Insets;"),
    ("setMargin", "(Ljava/awt/Insets;)V"),
    ("getDragEnabled", "()Z"),
    ("setDragEnabled", "(Z)V"),
    ("setDropMode", "(Ljavax/swing/DropMode;)V"),
    ("getDropMode", "()Ljavax/swing/DropMode;"),
    (
        "getDropLocation",
        "()Ljavax/swing/text/JTextComponent$DropLocation;",
    ),
];
pub fn binding(n: &str) -> bool {
    matches!(n, DEFAULT | LOCATION | WRAPPER | ACTION_WRAPPER)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n) || n == text::TEXT_COMPONENT && SHARED.iter().chain(INSTANCE).any(|p| p.0 == k)
}
pub(super) fn component(f: &mut Definition) {
    super::accessor::component(f);
    f.declare_field(PRIVATE, "keymapSet", "Z");
    string_constant(f, PUBLIC, "FOCUS_ACCELERATOR_KEY", FOCUS);
    string_constant(f, PUBLIC, "DEFAULT_KEYMAP", "default");
    for (key, sig) in [
        ("margin", INSETS),
        ("keymap", MAP_REF),
        ("focusAccelerator", "C"),
        ("dragEnabled", "Z"),
        ("dropMode", table_component::DROP_TYPE),
        ("dropLocation", LOCATION_REF),
    ] {
        f.declare_field(PRIVATE, key, sig);
    }
    for &(key, sig) in INSTANCE {
        f.declare_method(
            PUBLIC | NATIVE | if key.contains("Drop") { FINAL } else { 0 },
            key,
            sig,
        );
    }
    for &(key, sig) in SHARED {
        f.declare_method(PUBLIC | STATIC | NATIVE, key, sig);
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if matches!(n, WRAPPER | ACTION_WRAPPER) {
        let input = n == WRAPPER;
        f.access = 0;
        f.super_class = Some(if input { maps::INPUT } else { maps::ACTION_MAP }.into());
        f.declare_field(PRIVATE, "keymap", MAP_REF);
        f.declare_method(NATIVE, "<init>", WRAP_INIT);
        if input {
            f.declare_field(STATIC | FINAL, "DefaultActionKey", MARKER);
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
        }
        f.declare_method(a, "size", "()I");
        f.declare_method(
            a,
            "keys",
            if input {
                "()[Ljavax/swing/KeyStroke;"
            } else {
                "()[Ljava/lang/Object;"
            },
        );
        f.declare_method(
            a,
            "get",
            if input {
                "(Ljavax/swing/KeyStroke;)Ljava/lang/Object;"
            } else {
                "(Ljava/lang/Object;)Ljavax/swing/Action;"
            },
        );
        return;
    }
    if n == DEFAULT {
        f.access = 0;
        f.interfaces.push(MAP.into());
        for (key, sig) in [
            ("nm", NAME),
            ("parent", MAP_REF),
            ("defaultAction", ACTION),
            ("bindings", "Ljava/util/Hashtable;"),
        ] {
            f.declare_field(0, key, sig);
        }
        f.declare_field(STATIC, "registry", "Ljava/util/HashMap;");
        f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
        f.declare_method(NATIVE, "<init>", INIT);
        for &(key, sig) in METHODS {
            f.declare_method(a, key, sig);
        }
    } else {
        f.access |= FINAL;
        f.super_class = Some(table_component::DROP.into());
        f.declare_method(NATIVE, "<init>", DROP_INIT);
        f.declare_field(PRIVATE | FINAL, "index", "I");
        f.declare_field(PRIVATE | FINAL, "bias", BIAS);
        f.declare_method(a, "getIndex", "()I");
        f.declare_method(a, "getBias", "()Ljavax/swing/text/Position$Bias;");
    }
    f.declare_method(a, "toString", "()Ljava/lang/String;");
}
