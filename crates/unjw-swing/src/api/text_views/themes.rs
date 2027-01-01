//! Text-specific Metal and Synth UI classes.
use super::*;
pub const METAL: &str = "javax/swing/plaf/metal/MetalTextFieldUI";
pub const FIELD: &str = "javax/swing/plaf/synth/SynthTextFieldUI";
pub const AREA: &str = "javax/swing/plaf/synth/SynthTextAreaUI";
pub const EDITOR: &str = "javax/swing/plaf/synth/SynthEditorPaneUI";
pub const PASSWORD: &str = "javax/swing/plaf/synth/SynthPasswordFieldUI";
pub const FORMATTED: &str = "javax/swing/plaf/synth/SynthFormattedTextFieldUI";
pub const RICH: &str = "javax/swing/plaf/synth/SynthTextPaneUI";
pub const SYNTH_UI: &str = "javax/swing/plaf/synth/SynthUI";
pub const CONTEXT: &str = "javax/swing/plaf/synth/SynthContext";
pub const GET_CONTEXT: &str = "(Ljavax/swing/JComponent;)Ljavax/swing/plaf/synth/SynthContext;";
pub const PAINT_CONTEXT: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;)V";
pub const PAINT_BOUNDARY: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;IIII)V";
pub const CLASSES: &[(&str, &str, &str, &str)] = &[
    (FIELD, delegates::FIELD, "TextField", "TEXT_FIELD"),
    (AREA, delegates::AREA, "TextArea", "TEXT_AREA"),
    (EDITOR, delegates::EDITOR, "EditorPane", "EDITOR_PANE"),
    (PASSWORD, FIELD, "PasswordField", "PASSWORD_FIELD"),
    (
        FORMATTED,
        FIELD,
        "FormattedTextField",
        "FORMATTED_TEXT_FIELD",
    ),
    (RICH, EDITOR, "TextPane", "TEXT_PANE"),
    (METAL, delegates::FIELD, "TextField", "TEXT_FIELD"),
];
pub fn binding(n: &str) -> bool {
    CLASSES.iter().any(|&(ty, _, _, _)| ty == n)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    let &(_, parent, _, _) = CLASSES.iter().find(|&&(ty, _, _, _)| ty == n).unwrap();
    f.super_class = Some(parent.into());
    f.declare_method(a, "<init>", "()V");
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    if n == METAL {
        f.declare_method(a, "propertyChange", updates::PROPERTY);
        return;
    }
    if n == RICH {
        f.declare_method(a, "installUI", "(Ljavax/swing/JComponent;)V");
        f.declare_method(p, "propertyChange", updates::PROPERTY);
    }
    if matches!(n, AREA | FIELD | EDITOR) {
        f.interfaces.push(SYNTH_UI.into());
        if n == EDITOR {
            f.declare_field(PRIVATE, "localTrue", "Ljava/lang/Boolean;");
        }
        f.declare_method(p, "installDefaults", "()V");
        f.declare_method(p, "uninstallDefaults", "()V");
        f.declare_method(p, "propertyChange", updates::PROPERTY);
        f.declare_method(p, "paint", PAINT_CONTEXT);
        f.declare_method(p, "paintBackground", delegates::GRAPHICS);
    } else {
        f.declare_method(p, "getPropertyPrefix", flow::STRING);
    }
    f.declare_method(a, "update", delegates::DRAW);
    f.declare_method(a, "getContext", GET_CONTEXT);
    f.declare_method(a, "paintBorder", PAINT_BOUNDARY);
    if n == PASSWORD {
        f.declare_method(p, "installDefaults", "()V");
        f.declare_method(a, "create", CREATE);
    }
}
