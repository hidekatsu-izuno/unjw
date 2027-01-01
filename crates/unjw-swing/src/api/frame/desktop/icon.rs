//! The minimized internal frame has a separate lifecycle from its frame UI.
use super::*;
pub const BASIC: &str = "javax/swing/plaf/basic/BasicDesktopIconUI";
pub const METAL: &str = "javax/swing/plaf/metal/MetalDesktopIconUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthDesktopIconUI";
pub const UI: &str = "javax/swing/plaf/DesktopIconUI";
pub const MOUSE: &str = "javax/swing/plaf/basic/BasicDesktopIconUI$MouseInputHandler";
pub const TITLE: &str = "javax/swing/plaf/metal/MetalDesktopIconUI$TitleListener";
pub const HANDLE: &str = "javax/swing/plaf/metal/MetalDesktopIconUI$Handle";
pub const OWNER: &str = "Ljavax/swing/plaf/basic/BasicDesktopIconUI;";
pub const INIT: &str = "(Ljavax/swing/plaf/basic/BasicDesktopIconUI;)V";
pub const METAL_REF: &str = "Ljavax/swing/plaf/metal/MetalDesktopIconUI;";
pub const METAL_INIT: &str = "(Ljavax/swing/plaf/metal/MetalDesktopIconUI;)V";
pub const CREATE: &str = "()Ljavax/swing/event/MouseInputListener;";
pub const MOVE: &str = "(Ljavax/swing/JComponent;IIII)V";
pub const MOUSE_REF: &str = "Ljavax/swing/event/MouseInputListener;";
pub const MOUSE_EVENT: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const INSETS: &str = "(Ljavax/swing/JComponent;)Ljava/awt/Insets;";
pub const ICON_PANE: &str = "Ljavax/swing/JComponent;";
pub const TITLE_REF: &str = "Ljavax/swing/plaf/metal/MetalDesktopIconUI$TitleListener;";
pub const PROPERTY: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub const RECT: &str = "Ljava/awt/Rectangle;";
pub const FOCUS: &str = "(Ljava/awt/event/FocusEvent;)V";
pub const LABEL_REF: &str = "Ljavax/swing/JLabel;";
pub const BUTTON_REF: &str = "Ljavax/swing/JButton;";
pub const FILL: &str = "(Ljava/awt/Component;Ljava/awt/Graphics;II)V";
pub fn binding(n: &str) -> bool {
    matches!(n, BASIC | METAL | SYNTH | MOUSE | TITLE | HANDLE)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        MOUSE => {
            f.super_class = Some("javax/swing/event/MouseInputAdapter".into());
            f.declare_field(SYNTHETIC | FINAL, "this$0", OWNER);
            f.declare_method(a, "<init>", INIT);
            for field in ["_x", "_y", "__x", "__y"] {
                f.declare_field(0, field, "I");
            }
            f.declare_field(0, "startingBounds", RECT);
            for key in [
                "mouseReleased",
                "mousePressed",
                "mouseMoved",
                "mouseDragged",
            ] {
                f.declare_method(a, key, MOUSE_EVENT);
            }
            f.declare_method(a, "moveAndRepaint", MOVE);
        }
        TITLE => {
            f.interfaces.extend([
                "java/awt/event/FocusListener".into(),
                "java/beans/PropertyChangeListener".into(),
            ]);
            f.declare_field(SYNTHETIC | FINAL, "this$0", METAL_REF);
            f.declare_method(NATIVE, "<init>", METAL_INIT);
            f.declare_method(a, "propertyChange", PROPERTY);
            f.declare_method(a, "focusGained", FOCUS);
            f.declare_method(a, "focusLost", FOCUS);
        }
        HANDLE => {
            f.interfaces.push(resources::ICON.into());
            f.declare_field(PRIVATE, "height", "I");
            f.declare_field(PRIVATE, "background", "Ljava/awt/Color;");
            f.declare_method(NATIVE, "<init>", "(ILjava/awt/Color;)V");
            f.declare_method(a, "paintIcon", FILL);
            for key in ["getIconWidth", "getIconHeight"] {
                f.declare_method(a, key, "()I");
            }
        }
        _ => {
            f.super_class = Some(if n == BASIC { UI } else { BASIC }.into());
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a | STATIC, "createUI", laf::GET_UI);
            for key in ["installComponents", "uninstallComponents"] {
                f.declare_method(p, key, "()V");
            }
            if n == SYNTH {
                synth_views::extend(f, n);
            } else {
                for key in ["installListeners", "uninstallListeners", "installDefaults"] {
                    f.declare_method(p, key, "()V");
                }
                for key in ["getPreferredSize", "getMinimumSize", "getMaximumSize"] {
                    f.declare_method(a, key, SIZE);
                }
            }
            if n == BASIC {
                for (field, ty) in [
                    ("desktopIcon", ICON_TYPE),
                    ("frame", TYPE),
                    ("iconPane", ICON_PANE),
                ] {
                    f.declare_field(PROTECTED, field, ty);
                }
                f.declare_field(0, "mouseInputListener", MOUSE_REF);
                for key in ["installUI", "uninstallUI"] {
                    f.declare_method(a, key, button_ui::UI_ARG);
                }
                f.declare_method(p, "uninstallDefaults", "()V");
                f.declare_method(p, "createMouseInputListener", CREATE);
                f.declare_method(a, "getInsets", INSETS);
                f.declare_method(a, "deiconize", "()V");
                f.declare_method(PROTECTED | NATIVE | SYNTHETIC, "setFrameState", "(IZ)V");
            } else {
                f.interfaces.push("java/awt/event/ActionListener".into());
                f.declare_method(a, "actionPerformed", button::ACTION_DESC);
                if n == METAL {
                    f.declare_field(PRIVATE, "width", "I");
                    f.declare_field(PRIVATE, "label", LABEL_REF);
                    f.declare_field(PRIVATE, "button", BUTTON_REF);
                    f.declare_field(PRIVATE, "titleListener", TITLE_REF);
                    f.declare_method(PRIVATE | NATIVE, "updateHandle", "()V");
                    f.declare_method(NATIVE, "titleChanged", PROPERTY);
                    f.declare_method(NATIVE, "selectFrame", FOCUS);
                }
            }
        }
    }
}
