//! Basic button delegates and per-component input listeners.
use super::*;
use component::BUTTON_ARG;
pub const BASIC: &str = "javax/swing/plaf/basic/BasicButtonUI";
pub const TOGGLE: &str = "javax/swing/plaf/basic/BasicToggleButtonUI";
pub const RADIO: &str = "javax/swing/plaf/basic/BasicRadioButtonUI";
pub const CHECK: &str = "javax/swing/plaf/basic/BasicCheckBoxUI";
pub const LISTENER: &str = "javax/swing/plaf/basic/BasicButtonListener";
pub const KEYS: &str = "javax/swing/plaf/basic/BasicButtonUI$KeyHandler";
pub const ACTIONS: &str = "javax/swing/plaf/basic/BasicButtonListener$Actions";
pub const SHARED: &str = "Ljavax/swing/plaf/ComponentUI;";
pub const BUTTON_LISTENER: &str =
    "(Ljavax/swing/AbstractButton;)Ljavax/swing/plaf/basic/BasicButtonListener;";
pub const UI_ARG: &str = "(Ljavax/swing/JComponent;)V";
pub const PAINT: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V";
pub const SIZE: &str = "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;";
pub const MOUSE: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const FOCUS: &str = "(Ljava/awt/event/FocusEvent;)V";
pub const PREFIX: &str = "()Ljava/lang/String;";
pub const ICON: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;Ljava/awt/Rectangle;)V";
pub const TOGGLE_ICON: &str =
    "(Ljava/awt/Graphics;Ljavax/swing/AbstractButton;Ljava/awt/Rectangle;)V";
pub const TEXT: &str =
    "(Ljava/awt/Graphics;Ljavax/swing/JComponent;Ljava/awt/Rectangle;Ljava/lang/String;)V";
pub const BUTTON_TEXT: &str =
    "(Ljava/awt/Graphics;Ljavax/swing/AbstractButton;Ljava/awt/Rectangle;Ljava/lang/String;)V";
pub const PRESSED: &str = "(Ljava/awt/Graphics;Ljavax/swing/AbstractButton;)V";
pub const DRAW_FOCUS: &str = "(Ljava/awt/Graphics;Ljavax/swing/AbstractButton;Ljava/awt/Rectangle;Ljava/awt/Rectangle;Ljava/awt/Rectangle;)V";
pub const RADIO_FOCUS: &str = "(Ljava/awt/Graphics;Ljava/awt/Rectangle;Ljava/awt/Dimension;)V";
pub const INIT: &str = "(Ljava/lang/String;I)V";
pub const EVENTS: &[(&str, &str)] = &[
    ("Mouse", "java/awt/event/MouseListener"),
    ("MouseMotion", "java/awt/event/MouseMotionListener"),
    ("Focus", "java/awt/event/FocusListener"),
    ("PropertyChange", "java/beans/PropertyChangeListener"),
    ("Change", "javax/swing/event/ChangeListener"),
];
pub fn binding(n: &str) -> bool {
    matches!(n, LISTENER | ACTIONS | KEYS)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n) || matches!(n, BASIC | TOGGLE | RADIO | CHECK) && k != "<init>"
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !matches!(n, BASIC | TOGGLE | RADIO | CHECK) {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_field(PRIVATE | STATIC, "shared", SHARED);
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    f.declare_method(if n == CHECK { a } else { p }, "getPropertyPrefix", PREFIX);
    if n == CHECK {
        return;
    }
    f.declare_method(a, "paint", PAINT);
    if n == TOGGLE {
        f.declare_method(p, "paintIcon", TOGGLE_ICON);
        f.declare_method(p, "getTextShiftOffset", "()I");
        return;
    }
    f.declare_method(a, "getPreferredSize", SIZE);
    for k in ["installDefaults", "uninstallDefaults"] {
        f.declare_method(p, k, BUTTON_ARG);
    }
    if n == RADIO {
        f.declare_field(PROTECTED, "icon", component::ICON_TYPE);
        f.declare_field(PRIVATE, "initialized", "Z");
        f.declare_method(a, "getDefaultIcon", "()Ljavax/swing/Icon;");
        f.declare_method(p, "paintFocus", RADIO_FOCUS);
        return;
    }
    f.declare_field(PRIVATE, "shiftOffset", "I");
    for (k, d) in [
        ("installUI", UI_ARG),
        ("uninstallUI", UI_ARG),
        ("getDefaultTextIconGap", "(Ljavax/swing/AbstractButton;)I"),
        ("getMinimumSize", SIZE),
        ("getMaximumSize", SIZE),
        ("getBaseline", "(Ljavax/swing/JComponent;II)I"),
        (
            "getBaselineResizeBehavior",
            "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;",
        ),
    ] {
        f.declare_method(a, k, d);
    }
    for (k, d) in [
        ("createButtonListener", BUTTON_LISTENER),
        ("installListeners", BUTTON_ARG),
        ("uninstallListeners", BUTTON_ARG),
        ("installKeyboardActions", BUTTON_ARG),
        ("uninstallKeyboardActions", BUTTON_ARG),
        ("paintIcon", ICON),
        ("paintText", TEXT),
        ("paintText", BUTTON_TEXT),
        ("paintFocus", DRAW_FOCUS),
        ("paintButtonPressed", PRESSED),
        ("clearTextShiftOffset", "()V"),
        ("setTextShiftOffset", "()V"),
        ("getTextShiftOffset", "()I"),
    ] {
        f.declare_method(p, k, d);
    }
    f.declare_method(FINAL | NATIVE, "getButtonListener", BUTTON_LISTENER);
    f.declare_method(
        FINAL | NATIVE,
        "getToggleHandler",
        "(Ljavax/swing/AbstractButton;)Ljava/awt/event/KeyListener;",
    );
    f.declare_method(
        FINAL | NATIVE,
        "toggleKeys",
        "(Ljavax/swing/AbstractButton;Z)V",
    );
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == KEYS {
        f.interfaces.push("java/awt/event/KeyListener".into());
        f.declare_method(NATIVE, "<init>", "()V");
        for k in ["keyPressed", "keyReleased", "keyTyped"] {
            f.declare_method(a, k, keyboard::KEY_EVENT);
        }
        return;
    }
    if n == ACTIONS {
        f.super_class = Some(action::ACTION.into());
        f.declare_field(PRIVATE | FINAL, "command", "I");
        f.declare_method(NATIVE, "<init>", INIT);
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        f.declare_method(a, "accept", "(Ljava/lang/Object;)Z");
        return;
    }
    for &(_, ty) in EVENTS {
        f.interfaces.push(ty.into());
    }
    f.declare_field(PRIVATE, "lastPressedTimestamp", "J");
    f.declare_field(PRIVATE, "shouldDiscardRelease", "Z");
    f.declare_method(PROTECTED | NATIVE, "checkOpacity", BUTTON_ARG);
    f.declare_method(NATIVE, "updateMnemonicBinding", BUTTON_ARG);
    for (k, d) in [
        ("<init>", BUTTON_ARG),
        ("propertyChange", "(Ljava/beans/PropertyChangeEvent;)V"),
        ("installKeyboardActions", UI_ARG),
        ("uninstallKeyboardActions", UI_ARG),
        ("stateChanged", "(Ljavax/swing/event/ChangeEvent;)V"),
        ("focusGained", FOCUS),
        ("focusLost", FOCUS),
    ] {
        f.declare_method(a, k, d);
    }
    for k in [
        "mousePressed",
        "mouseReleased",
        "mouseEntered",
        "mouseExited",
        "mouseDragged",
        "mouseMoved",
        "mouseClicked",
    ] {
        f.declare_method(a, k, MOUSE);
    }
}
