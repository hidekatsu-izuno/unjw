//! The basic spinner delegate, its layout manager and arrow controls.
use super::{spinner as s, *};
pub const BASIC: &str = "javax/swing/plaf/basic/BasicSpinnerUI";
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicSpinnerUI$Handler";
pub const ACTION: &str = "javax/swing/plaf/basic/BasicSpinnerUI$ArrowButtonHandler";
pub const ARROW: &str = "javax/swing/plaf/basic/BasicArrowButton";
pub const HANDLER_REF: &str = "Ljavax/swing/plaf/basic/BasicSpinnerUI$Handler;";
pub const ACTION_REF: &str = "Ljavax/swing/plaf/basic/BasicSpinnerUI$ArrowButtonHandler;";
pub const LISTENER: &str = "Ljava/beans/PropertyChangeListener;";
pub const CHILD: &str = "Ljava/awt/Component;";
pub const ADD: &str = "(Ljava/awt/Component;Ljava/lang/Object;)V";
pub const CHANGE: &str = "(Ljavax/swing/JComponent;Ljavax/swing/JComponent;)V";
pub const COLOR: &str = "Ljava/awt/Color;";
pub const COLORS: &str = "(ILjava/awt/Color;Ljava/awt/Color;Ljava/awt/Color;Ljava/awt/Color;)V";
pub const TRIANGLE: &str = "(Ljava/awt/Graphics;IIIIZ)V";
pub const LAYOUT: &str = "()Ljava/awt/LayoutManager;";
pub const PROPERTY: &str = "()Ljava/beans/PropertyChangeListener;";
pub const ARROW_INIT: &str = "(Ljava/lang/String;Z)V";
pub const NAME_ARG: &str = "(Ljava/awt/Component;)V";
pub const PARTS: [(&str, &str); 3] = [
    ("nextButton", "Next"),
    ("previousButton", "Previous"),
    ("editor", "Editor"),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        HANDLER | ACTION | ARROW | SYNTH_LAYOUT | SYNTH_ARROW | SYNTH_BUTTON | FOCUS
    )
}
pub fn handles(n: &str) -> bool {
    n == BASIC || n == SYNTH || binding(n)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if synth(n) {
        return synth_api(f, n);
    }
    let a = PUBLIC | NATIVE;
    match n {
        HANDLER => {
            f.interfaces.extend([
                "java/awt/LayoutManager".into(),
                "java/beans/PropertyChangeListener".into(),
                "javax/swing/event/ChangeListener".into(),
            ]);
            for (k, _) in PARTS {
                f.declare_field(PRIVATE, k, CHILD);
            }
            f.declare_method(NATIVE, "<init>", "()V");
            for (k, d) in [
                (
                    "addLayoutComponent",
                    "(Ljava/lang/String;Ljava/awt/Component;)V",
                ),
                ("removeLayoutComponent", NAME_ARG),
                (
                    "preferredLayoutSize",
                    "(Ljava/awt/Container;)Ljava/awt/Dimension;",
                ),
                (
                    "minimumLayoutSize",
                    "(Ljava/awt/Container;)Ljava/awt/Dimension;",
                ),
                ("layoutContainer", "(Ljava/awt/Container;)V"),
                ("propertyChange", "(Ljava/beans/PropertyChangeEvent;)V"),
                ("stateChanged", s::CHANGE_EVENT),
            ] {
                f.declare_method(a, k, d);
            }
        }
        ACTION => {
            f.super_class = Some(action::ACTION.into());
            f.interfaces.extend([
                "java/awt/event/MouseListener".into(),
                "java/awt/event/FocusListener".into(),
                resources::RESOURCE.into(),
            ]);
            for (k, d) in [
                ("autoRepeatTimer", timer::TIMER_TYPE),
                ("isNext", "Z"),
                ("spinner", s::SPINNER_TYPE),
                ("arrowButton", "Ljavax/swing/JButton;"),
            ] {
                f.declare_field(PRIVATE, k, d);
            }
            f.declare_method(NATIVE, "<init>", ARROW_INIT);
            f.declare_method(a, "actionPerformed", text_actions::PERFORM);
            f.declare_method(NATIVE, "getCalendarField", "(Ljavax/swing/JSpinner;)I");
            f.declare_method(NATIVE, "select", s::WIDGET_ARG);
            f.declare_method(NATIVE, "fixedField", "(Ljavax/swing/SpinnerDateModel;I)Z");
            for k in [
                "mouseClicked",
                "mouseExited",
                "mouseEntered",
                "mouseReleased",
                "mousePressed",
            ] {
                f.declare_method(a, k, "(Ljava/awt/event/MouseEvent;)V");
            }
            for k in ["focusGained", "focusLost"] {
                f.declare_method(a, k, "(Ljava/awt/event/FocusEvent;)V");
            }
        }
        ARROW => {
            f.super_class = Some(component::PUSH.into());
            f.interfaces.push("javax/swing/SwingConstants".into());
            f.declare_field(PROTECTED, "direction", "I");
            for k in ["shadow", "darkShadow", "highlight"] {
                f.declare_field(PRIVATE, k, COLOR);
            }
            for (k, d) in [
                ("<init>", "(I)V"),
                ("<init>", COLORS),
                ("getDirection", "()I"),
                ("setDirection", "(I)V"),
                ("paint", "(Ljava/awt/Graphics;)V"),
                ("paintTriangle", TRIANGLE),
                ("getPreferredSize", "()Ljava/awt/Dimension;"),
                ("getMinimumSize", "()Ljava/awt/Dimension;"),
                ("getMaximumSize", "()Ljava/awt/Dimension;"),
                ("isFocusTraversable", "()Z"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        _ => unreachable!(),
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if n == SYNTH {
        return synth_api(f, n);
    }
    if n != BASIC {
        return;
    }
    let a = PUBLIC | NATIVE;
    f.declare_field(PROTECTED, "spinner", s::SPINNER_TYPE);
    f.declare_field(PRIVATE, "handler", HANDLER_REF);
    f.declare_field(PRIVATE, "propertyChangeListener", LISTENER);
    for k in ["nextButtonHandler", "previousButtonHandler"] {
        f.declare_field(PRIVATE | STATIC, k, ACTION_REF);
    }
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    for k in ["installUI", "uninstallUI"] {
        f.declare_method(a, k, button_ui::UI_ARG);
    }
    f.declare_method(a, "getBaseline", "(Ljavax/swing/JComponent;II)I");
    f.declare_method(
        a,
        "getBaselineResizeBehavior",
        "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;",
    );
    for (k, d) in [
        ("installDefaults", "()V"),
        ("uninstallDefaults", "()V"),
        ("installListeners", "()V"),
        ("uninstallListeners", "()V"),
        ("installKeyboardActions", "()V"),
        ("createLayout", LAYOUT),
        ("createPropertyChangeListener", PROPERTY),
        ("createEditor", s::READ_EDITOR),
        ("replaceEditor", CHANGE),
        ("createNextButton", "()Ljava/awt/Component;"),
        ("createPreviousButton", "()Ljava/awt/Component;"),
        ("installNextButtonListeners", NAME_ARG),
        ("installPreviousButtonListeners", NAME_ARG),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
    for (k, d) in [
        (
            "getHandler",
            "()Ljavax/swing/plaf/basic/BasicSpinnerUI$Handler;",
        ),
        ("updateEnabledState", "()V"),
        ("updateEditor", "(Ljavax/swing/JComponent;Z)V"),
        ("editorFocus", "(Ljavax/swing/JComponent;Z)V"),
        ("updateChildren", "(Ljava/awt/Container;ZZ)V"),
    ] {
        f.declare_method(NATIVE, k, d);
    }
}

pub const SYNTH: &str = "javax/swing/plaf/synth/SynthSpinnerUI";
pub const SYNTH_ARROW: &str = "javax/swing/plaf/synth/SynthArrowButton";
pub const SYNTH_BUTTON: &str = "javax/swing/plaf/synth/SynthArrowButton$SynthArrowButtonUI";
pub const SYNTH_LAYOUT: &str = "javax/swing/plaf/synth/SynthSpinnerUI$SpinnerLayout";
pub const FOCUS: &str = "javax/swing/plaf/synth/SynthSpinnerUI$EditorFocusHandler";
pub const FOCUS_REF: &str = "Ljavax/swing/plaf/synth/SynthSpinnerUI$EditorFocusHandler;";
pub const FOCUS_INIT: &str = "(Ljavax/swing/plaf/synth/SynthSpinnerUI;)V";
pub fn synth(n: &str) -> bool {
    matches!(n, SYNTH | SYNTH_ARROW | SYNTH_BUTTON | SYNTH_LAYOUT | FOCUS)
}
fn synth_api(f: &mut Definition, n: &str) {
    use text_views::themes as theme;
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        SYNTH_LAYOUT => {
            f.interfaces
                .extend(["java/awt/LayoutManager".into(), resources::RESOURCE.into()]);
            for (k, _) in PARTS {
                f.declare_field(PRIVATE, k, CHILD);
            }
            f.declare_method(NATIVE, "<init>", "()V");
            for (k, d) in [
                (
                    "addLayoutComponent",
                    "(Ljava/lang/String;Ljava/awt/Component;)V",
                ),
                ("removeLayoutComponent", NAME_ARG),
                (
                    "preferredLayoutSize",
                    "(Ljava/awt/Container;)Ljava/awt/Dimension;",
                ),
                (
                    "minimumLayoutSize",
                    "(Ljava/awt/Container;)Ljava/awt/Dimension;",
                ),
                ("layoutContainer", "(Ljava/awt/Container;)V"),
            ] {
                f.declare_method(a, k, d);
            }
            return;
        }
        FOCUS => {
            f.interfaces.push("java/awt/event/FocusListener".into());
            f.declare_field(PRIVATE, "ui", "Ljavax/swing/plaf/synth/SynthSpinnerUI;");
            f.declare_method(NATIVE, "<init>", FOCUS_INIT);
            for k in ["focusGained", "focusLost"] {
                f.declare_method(a, k, "(Ljava/awt/event/FocusEvent;)V");
            }
            return;
        }
        SYNTH_ARROW => {
            f.super_class = Some(component::PUSH.into());
            f.interfaces.extend([
                "javax/swing/SwingConstants".into(),
                resources::RESOURCE.into(),
            ]);
            f.declare_field(PRIVATE, "direction", "I");
            for (k, d) in [
                ("<init>", "(I)V"),
                ("getDirection", "()I"),
                ("setDirection", "(I)V"),
                ("getUIClassID", "()Ljava/lang/String;"),
                ("setFocusable", "(Z)V"),
                ("updateUI", "()V"),
            ] {
                f.declare_method(a, k, d);
            }
            return;
        }
        SYNTH_BUTTON => {
            f.super_class = Some("javax/swing/plaf/synth/SynthButtonUI".into());
            f.declare_method(NATIVE, "<init>", "()V");
            f.declare_method(a, "getPreferredSize", button_ui::SIZE);
            for k in ["getMinimumSize", "getMaximumSize"] {
                f.declare_method(a, k, "()Ljava/awt/Dimension;");
            }
            f.declare_method(p, "paint", theme::PAINT_CONTEXT);
            f.declare_method(a, "paintBorder", theme::PAINT_BOUNDARY);
            f.declare_method(NATIVE, "paintBackground", super::synth_buttons::BACKGROUND);
            return;
        }
        SYNTH => {
            f.declare_field(PRIVATE, "editorFocusHandler", FOCUS_REF);
            f.declare_method(FINAL | NATIVE, "repaintSpinner", "()V");
            f.declare_method(a | STATIC, "createUI", laf::GET_UI);
            for (k, d) in [
                ("installDefaults", "()V"),
                ("uninstallDefaults", "()V"),
                ("installListeners", "()V"),
                ("uninstallListeners", "()V"),
                ("createLayout", LAYOUT),
                ("createEditor", s::READ_EDITOR),
                ("replaceEditor", CHANGE),
                ("createNextButton", "()Ljava/awt/Component;"),
                ("createPreviousButton", "()Ljava/awt/Component;"),
            ] {
                f.declare_method(p, k, d);
            }
        }
        _ => unreachable!(),
    }
    f.interfaces.extend([
        "java/beans/PropertyChangeListener".into(),
        theme::SYNTH_UI.into(),
    ]);
    f.declare_field(PRIVATE, "style", synth::STYLE_REF);
    for k in ["paint", "update"] {
        f.declare_method(a, k, button_ui::PAINT);
    }
    f.declare_method(p, "paint", theme::PAINT_CONTEXT);
    f.declare_method(a, "paintBorder", theme::PAINT_BOUNDARY);
    f.declare_method(a, "getContext", theme::GET_CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "getContext", panel_ui::CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "updateStyle", button_ui::UI_ARG);
    f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
}
