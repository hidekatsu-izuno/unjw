use super::*;
pub(crate) const MANAGER: &str = "javax/swing/UIManager";
pub(crate) const INFO: &str = "javax/swing/UIManager$LookAndFeelInfo";
pub(crate) const INFO_ARRAY: &str = "[Ljavax/swing/UIManager$LookAndFeelInfo;";
pub(crate) const LAF: &str = "javax/swing/LookAndFeel";
pub(crate) const BASIC: &str = "javax/swing/plaf/basic/BasicLookAndFeel";
pub(crate) const METAL: &str = "javax/swing/plaf/metal/MetalLookAndFeel";
pub(crate) const SYNTH: &str = "javax/swing/plaf/synth/SynthLookAndFeel";
pub(crate) const NIMBUS: &str = "javax/swing/plaf/nimbus/NimbusLookAndFeel";
pub(crate) const MULTI: &str = "javax/swing/plaf/multi/MultiLookAndFeel";
pub(crate) const DEFAULTS: &str = "javax/swing/UIDefaults";
pub(crate) const UI: &str = "javax/swing/plaf/ComponentUI";
pub(crate) const BUTTON_UI: &str = "javax/swing/plaf/ButtonUI";
pub(crate) const LABEL_UI: &str = "javax/swing/plaf/LabelUI";
pub(crate) const MULTI_BUTTON: &str = "javax/swing/plaf/multi/MultiButtonUI";
pub(crate) const UI_ARRAY: &str = "[Ljavax/swing/plaf/ComponentUI;";
pub(crate) const GET_UI: &str = "(Ljavax/swing/JComponent;)Ljavax/swing/plaf/ComponentUI;";
pub(crate) const GET_DEFAULTS: &str = "()Ljavax/swing/UIDefaults;";
pub(crate) const GET_LAF: &str = "()Ljavax/swing/LookAndFeel;";
pub(crate) const SET_LAF: &str = "(Ljavax/swing/LookAndFeel;)V";
pub(crate) const GET_TEXT: &str = "()Ljava/lang/String;";
pub(crate) const UI_CLASSES: [(&str, &str, &str); 5] = [
    (
        "ButtonUI",
        "javax/swing/plaf/metal/MetalButtonUI",
        "javax/swing/plaf/synth/SynthButtonUI",
    ),
    (
        "ToggleButtonUI",
        "javax/swing/plaf/metal/MetalToggleButtonUI",
        "javax/swing/plaf/synth/SynthToggleButtonUI",
    ),
    (
        "RadioButtonUI",
        "javax/swing/plaf/metal/MetalRadioButtonUI",
        "javax/swing/plaf/synth/SynthRadioButtonUI",
    ),
    (
        "CheckBoxUI",
        "javax/swing/plaf/metal/MetalCheckBoxUI",
        "javax/swing/plaf/synth/SynthCheckBoxUI",
    ),
    (
        "LabelUI",
        "javax/swing/plaf/metal/MetalLabelUI",
        "javax/swing/plaf/synth/SynthLabelUI",
    ),
];
pub(crate) fn ui_parent(name: &str) -> Option<&'static str> {
    const B: &str = "javax/swing/plaf/basic/BasicButtonUI";
    const T: &str = "javax/swing/plaf/basic/BasicToggleButtonUI";
    const R: &str = "javax/swing/plaf/basic/BasicRadioButtonUI";
    const L: &str = "javax/swing/plaf/basic/BasicLabelUI";
    Some(match name {
        BUTTON_UI | LABEL_UI => UI,
        B | MULTI_BUTTON => BUTTON_UI,
        T => B,
        R => T,
        "javax/swing/plaf/basic/BasicCheckBoxUI" => R,
        L => LABEL_UI,
        "javax/swing/plaf/metal/MetalButtonUI" | "javax/swing/plaf/synth/SynthButtonUI" => B,
        "javax/swing/plaf/metal/MetalToggleButtonUI" => T,
        "javax/swing/plaf/metal/MetalRadioButtonUI" => R,
        "javax/swing/plaf/metal/MetalCheckBoxUI" => UI_CLASSES[2].1,
        "javax/swing/plaf/synth/SynthToggleButtonUI" => UI_CLASSES[0].2,
        "javax/swing/plaf/synth/SynthRadioButtonUI" => UI_CLASSES[1].2,
        "javax/swing/plaf/synth/SynthCheckBoxUI" => UI_CLASSES[2].2,
        "javax/swing/plaf/metal/MetalLabelUI" | "javax/swing/plaf/synth/SynthLabelUI" => L,
        _ => return None,
    })
}
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        MANAGER | INFO | LAF | BASIC | METAL | SYNTH | NIMBUS | MULTI | DEFAULTS | UI
    ) || ui_parent(name).is_some()
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let a = PUBLIC | NATIVE;
    match name {
        MANAGER => {
            f.declare_field(PRIVATE | STATIC, "look", "Ljavax/swing/LookAndFeel;");
            f.declare_field(PRIVATE | STATIC, "aux", "Ljava/util/Vector;");
            for (key, desc) in [
                (
                    "getInstalledLookAndFeels",
                    "()[Ljavax/swing/UIManager$LookAndFeelInfo;",
                ),
                ("getLookAndFeel", GET_LAF),
                ("setLookAndFeel", SET_LAF),
                ("setLookAndFeel", "(Ljava/lang/String;)V"),
                ("getSystemLookAndFeelClassName", GET_TEXT),
                ("getCrossPlatformLookAndFeelClassName", GET_TEXT),
                ("getUI", GET_UI),
                ("getLookAndFeelDefaults", GET_DEFAULTS),
                ("getDefaults", GET_DEFAULTS),
                ("getString", "(Ljava/lang/Object;)Ljava/lang/String;"),
                (
                    "getString",
                    "(Ljava/lang/Object;Ljava/util/Locale;)Ljava/lang/String;",
                ),
                ("addAuxiliaryLookAndFeel", SET_LAF),
                ("removeAuxiliaryLookAndFeel", "(Ljavax/swing/LookAndFeel;)Z"),
                ("getAuxiliaryLookAndFeels", "()[Ljavax/swing/LookAndFeel;"),
                (
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                ),
                ("get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
            ] {
                f.declare_method(a | STATIC, key, desc);
            }
        }
        INFO => {
            f.declare_method(a, "<init>", "(Ljava/lang/String;Ljava/lang/String;)V");
            for key in ["Name", "ClassName"] {
                f.declare_field(PRIVATE, key, "Ljava/lang/String;");
                f.declare_method(a, &format!("get{key}"), GET_TEXT);
            }
        }
        LAF | BASIC | SYNTH | METAL | NIMBUS | MULTI => {
            if matches!(name, LAF | BASIC) {
                f.access |= ABSTRACT;
            }
            if name != LAF {
                f.super_class = Some(
                    match name {
                        BASIC | MULTI => LAF,
                        NIMBUS => SYNTH,
                        _ => BASIC,
                    }
                    .into(),
                );
            }
            f.declare_method(a, "<init>", "()V");
            if name == LAF {
                f.declare_field(PRIVATE, "defaults", "Ljavax/swing/UIDefaults;");
                for key in ["initialize", "uninitialize"] {
                    f.declare_method(a, key, "()V");
                }
                f.declare_method(a, "getDefaults", GET_DEFAULTS);
            }
            if name != BASIC {
                let access = if name == LAF { PUBLIC | ABSTRACT } else { a };
                for key in ["getName", "getID", "getDescription"] {
                    f.declare_method(access, key, GET_TEXT);
                }
                for key in ["isNativeLookAndFeel", "isSupportedLookAndFeel"] {
                    f.declare_method(access, key, "()Z");
                }
            }
        }
        DEFAULTS => {
            f.super_class = Some("java/util/Hashtable".into());
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a, "getUI", GET_UI);
        }
        _ if name == UI || ui_parent(name).is_some() => {
            if matches!(name, UI | BUTTON_UI | LABEL_UI) {
                f.access |= ABSTRACT;
            }
            if let Some(parent) = ui_parent(name) {
                f.super_class = Some(parent.into());
            }
            f.declare_method(a, "<init>", "()V");
            if name == MULTI_BUTTON {
                f.declare_field(PRIVATE, "uis", UI_ARRAY);
                f.declare_method(a, "<init>", "([Ljavax/swing/plaf/ComponentUI;)V");
                f.declare_method(a, "getUIs", "()[Ljavax/swing/plaf/ComponentUI;");
            }
        }
        _ => return false,
    }
    true
}
