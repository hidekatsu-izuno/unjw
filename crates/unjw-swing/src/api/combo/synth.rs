//! Nimbus uses a dedicated popup, renderer and shared arrow-button model.
use super::*;
pub const MENU: &str = "javax/swing/plaf/synth/SynthComboPopup";
pub const RENDER: &str = "javax/swing/plaf/synth/SynthComboBoxUI$SynthComboBoxRenderer";
pub const EDIT: &str = "javax/swing/plaf/synth/SynthComboBoxUI$SynthComboBoxEditor";
pub const BUTTON: &str = "javax/swing/plaf/synth/SynthComboBoxUI$ButtonHandler";
pub const FOCUS: &str = "javax/swing/plaf/synth/SynthComboBoxUI$EditorFocusHandler";
pub const ENABLED: &str = "javax/swing/plaf/synth/SynthComboBoxUI$DlcrEnabledHandler";
pub const OWNER: &str = "Ljavax/swing/plaf/synth/SynthComboBoxUI;";
pub const INIT: &str = "(Ljavax/swing/plaf/synth/SynthComboBoxUI;)V";
pub const BUTTON_REF: &str = "Ljavax/swing/plaf/synth/SynthComboBoxUI$ButtonHandler;";
pub const FOCUS_REF: &str = "Ljavax/swing/plaf/synth/SynthComboBoxUI$EditorFocusHandler;";
pub const ENABLED_REF: &str = "Ljavax/swing/plaf/synth/SynthComboBoxUI$DlcrEnabledHandler;";
pub const EVENT: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const CREATE_EDITOR: &str = "()Ljavax/swing/ComboBoxEditor;";
pub const CREATE_RENDERER: &str = "()Ljavax/swing/ListCellRenderer;";
pub const GET_BOX: &str = "()Ljavax/swing/JComboBox;";
pub fn binding(n: &str) -> bool {
    matches!(n, MENU | EDIT | BUTTON | FOCUS | ENABLED | RENDER)
}
pub(in crate::api) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        SYNTH => {
            super::super::synth_views::extend(f, n);
            f.declare_method(a | STATIC, "createUI", laf::GET_UI);
            for k in ["installUI", "uninstallUI"] {
                f.declare_method(a, k, button_ui::UI_ARG);
            }
            f.declare_method(a, "getMinimumSize", tree_ui::SIZE);
            f.declare_method(a, "paintCurrentValue", ui::PAINT);
            for (k, d) in [
                ("createArrowButton", ui::CREATE_ARROW),
                ("createPopup", READ_POPUP),
                ("createEditor", CREATE_EDITOR),
                ("createRenderer", CREATE_RENDERER),
                ("getDefaultSize", ui::SIZE),
            ] {
                f.declare_method(p, k, d);
            }
            for (k, t) in [
                ("popupInsets", ui::INSETS),
                ("buttonHandler", BUTTON_REF),
                ("editorFocusHandler", FOCUS_REF),
                ("dlcrEnabledHandler", ENABLED_REF),
            ] {
                f.declare_field(0, k, t);
            }
            for k in [
                "buttonWhenNotEditable",
                "pressedWhenPopupVisible",
                "forceOpaque",
                "useListColors",
            ] {
                f.declare_field(0, k, "Z");
            }
            f.declare_method(NATIVE, "shouldActLikeButton", "()Z");
            f.declare_method(NATIVE, "getComboBox", GET_BOX);
        }
        MENU => {
            f.access &= !PUBLIC;
            f.super_class = Some(POPUP.into());
            f.declare_method(a, "<init>", POPUP_INIT);
            f.declare_method(p, "configureList", "()V");
            f.declare_method(p, "computePopupBounds", popup::BOUNDS);
        }
        EDIT => {
            f.super_class = Some(BASIC_RESOURCE.into());
            f.declare_method(NATIVE, "<init>", "()V");
            f.declare_method(a, "createEditorComponent", "()Ljavax/swing/JTextField;");
        }
        RENDER | BUTTON => {
            f.declare_field(FINAL | SYNTHETIC, "this$0", OWNER);
            f.declare_method(NATIVE, "<init>", INIT);
            if n == RENDER {
                f.super_class = Some(component::LABEL.into());
                f.interfaces.extend([
                    "javax/swing/ListCellRenderer".into(),
                    resources::RESOURCE.into(),
                ]);
                f.declare_method(a, "getName", "()Ljava/lang/String;");
                f.declare_method(a, "getListCellRendererComponent", jlist::RENDER);
                f.declare_method(a, "paint", "(Ljava/awt/Graphics;)V");
            } else {
                f.super_class = Some(button::BUTTON.into());
                f.interfaces.extend([
                    "java/awt/event/MouseListener".into(),
                    "javax/swing/event/PopupMenuListener".into(),
                ]);
                f.declare_method(NATIVE, "reset", "()V");
                for k in ["over", "pressed"] {
                    f.declare_field(PRIVATE, k, "Z");
                }
                for k in ["isPressed", "isArmed", "isRollover"] {
                    f.declare_method(a, k, "()Z");
                }
                for k in ["setPressed", "setRollover"] {
                    f.declare_method(a, k, "(Z)V");
                }
                for k in [
                    "mouseEntered",
                    "mouseExited",
                    "mousePressed",
                    "mouseReleased",
                    "mouseClicked",
                ] {
                    f.declare_method(a, k, EVENT);
                }
                for k in [
                    "popupMenuCanceled",
                    "popupMenuWillBecomeVisible",
                    "popupMenuWillBecomeInvisible",
                ] {
                    f.declare_method(a, k, "(Ljavax/swing/event/PopupMenuEvent;)V");
                }
            }
        }
        FOCUS | ENABLED => {
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            f.declare_field(PRIVATE, "comboBox", BOX_TYPE);
            f.declare_method(NATIVE, "<init>", POPUP_INIT);
            f.declare_method(a, "propertyChange", ui::PROP);
            f.declare_method(a, "unregister", "()V");
            if n == FOCUS {
                f.interfaces.push("java/awt/event/FocusListener".into());
                f.declare_field(PRIVATE, "editorComponent", ui::COMP);
                for k in ["focusGained", "focusLost"] {
                    f.declare_method(a, k, "(Ljava/awt/event/FocusEvent;)V");
                }
            }
        }
        _ => unreachable!(),
    }
}
