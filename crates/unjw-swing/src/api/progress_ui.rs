//! Progress-bar delegates expose sizing, custom drawing and the protected
//! indeterminate animation hooks to applications.
use super::{button_ui as b, text_views::themes as t, *};
pub const BASIC: &str = "javax/swing/plaf/basic/BasicProgressBarUI";
pub const METAL: &str = "javax/swing/plaf/metal/MetalProgressBarUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthProgressBarUI";
pub const CHANGE: &str = "javax/swing/plaf/basic/BasicProgressBarUI$ChangeHandler";
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicProgressBarUI$Handler";
pub const INIT: &str = "(Ljavax/swing/plaf/basic/BasicProgressBarUI;)V";
pub const OWNER: &str = "Ljavax/swing/plaf/basic/BasicProgressBarUI;";
pub const BAR_REF: &str = "Ljavax/swing/JProgressBar;";
pub const AMOUNT: &str = "(Ljava/awt/Insets;II)I";
pub const BOX: &str = "(Ljava/awt/Rectangle;)Ljava/awt/Rectangle;";
pub const PLACEMENT: &str = "(Ljava/awt/Graphics;Ljava/lang/String;IIII)Ljava/awt/Point;";
pub const DRAW: &str = "(Ljava/awt/Graphics;IIIIILjava/awt/Insets;)V";
pub const TEXT: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;Ljava/lang/String;)V";
pub const BEHAVIOR: &str = "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;";
pub const PROPERTY: &str = "java/beans/PropertyChangeListener";
pub const HIERARCHY: &str = "java/awt/event/HierarchyListener";
pub const EVENT: &str = "(Ljava/awt/event/HierarchyEvent;)V";
pub const COLOR: &str = "Ljava/awt/Color;";
pub const RECT: &str = "Ljava/awt/Rectangle;";
pub const TIMER: &str = "Ljavax/swing/Timer;";
pub fn handles(n: &str) -> bool {
    matches!(n, BASIC | METAL | SYNTH) || binding(n)
}
pub fn binding(n: &str) -> bool {
    matches!(n, CHANGE | HANDLER)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    f.declare_field(FINAL, "owner", OWNER);
    f.declare_method(a, "<init>", INIT);
    f.interfaces.push("javax/swing/event/ChangeListener".into());
    f.declare_method(a, "stateChanged", spinner::CHANGE_EVENT);
    if n == HANDLER {
        for x in [PROPERTY, HIERARCHY, button::ACTION_LISTENER] {
            f.interfaces.push(x.into());
        }
        f.declare_method(a, "hierarchyChanged", EVENT);
        f.declare_method(a, "propertyChange", menu::FIRE_PROP);
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !matches!(n, BASIC | METAL | SYNTH) {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    if n != SYNTH {
        for k in ["paintDeterminate", "paintIndeterminate"] {
            f.declare_method(if n == METAL { a } else { p }, k, b::PAINT);
        }
        if n == METAL {
            return;
        }
    }
    for k in [
        "installDefaults",
        "installListeners",
        "uninstallDefaults",
        "uninstallListeners",
    ] {
        f.declare_method(p, k, "()V");
    }
    f.declare_method(a, "getBaseline", panel_ui::BASELINE);
    f.declare_method(p, "getBox", BOX);
    f.declare_method(a, "getPreferredSize", b::SIZE);
    f.declare_method(a, "paint", b::PAINT);
    f.declare_method(p, "setAnimationIndex", "(I)V");
    if n == SYNTH {
        f.interfaces.push(t::SYNTH_UI.into());
        f.interfaces.push(PROPERTY.into());
        f.declare_field(PRIVATE, "style", synth::STYLE_REF);
        f.declare_field(PRIVATE, "minBarSize", "Ljava/awt/Dimension;");
        for key in ["progressPadding", "glowWidth", "tileWidth"] {
            f.declare_field(PRIVATE, key, "I");
        }
        for key in ["tileWhenIndeterminate", "rotateText", "paintOutsideClip"] {
            f.declare_field(PRIVATE, key, "Z");
        }
        f.declare_method(a, "propertyChange", menu::FIRE_PROP);
        f.declare_method(a, "getContext", t::GET_CONTEXT);
        f.declare_method(PRIVATE | NATIVE, "getContext", panel_ui::CONTEXT);
        f.declare_method(PRIVATE | NATIVE, "updateStyle", b::UI_ARG);
        f.declare_method(a, "update", b::PAINT);
        f.declare_method(p, "paint", t::PAINT_CONTEXT);
        f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
        f.declare_method(p, "paintText", TEXT);
        return;
    }
    for k in ["installUI", "uninstallUI"] {
        f.declare_method(a, k, b::UI_ARG);
    }
    f.declare_field(PROTECTED, "progressBar", BAR_REF);
    f.declare_field(PROTECTED, "boxRect", RECT);
    f.declare_field(PROTECTED, "changeListener", range_controls::RELAY);
    for k in [
        "cellLength",
        "cellSpacing",
        "animationIndex",
        "numFrames",
        "repaintInterval",
        "cachedPercent",
    ] {
        f.declare_field(if k == "cachedPercent" { 0 } else { PRIVATE }, k, "I");
    }
    for k in ["selectionForeground", "selectionBackground"] {
        f.declare_field(PRIVATE, k, COLOR);
    }
    f.declare_field(PRIVATE, "timer", TIMER);
    for k in ["getMinimumSize", "getMaximumSize"] {
        f.declare_method(a, k, b::SIZE);
    }
    f.declare_method(a, "getBaselineResizeBehavior", BEHAVIOR);
    for k in ["getPreferredInnerHorizontal", "getPreferredInnerVertical"] {
        f.declare_method(p, k, toolbar::SIZE);
    }
    for k in ["getSelectionForeground", "getSelectionBackground"] {
        f.declare_method(p, k, "()Ljava/awt/Color;");
    }
    for k in ["getCellLength", "getCellSpacing", "getAnimationIndex"] {
        f.declare_method(p, k, "()I");
    }
    f.declare_method(p | FINAL, "getFrameCount", "()I");
    for k in ["setCellLength", "setCellSpacing"] {
        f.declare_method(p, k, "(I)V");
    }
    for k in [
        "incrementAnimationIndex",
        "startAnimationTimer",
        "stopAnimationTimer",
    ] {
        f.declare_method(p, k, "()V");
    }
    for k in ["initIndeterminateValues", "cleanUpIndeterminateValues"] {
        f.declare_method(NATIVE, k, "()V");
    }
    f.declare_method(p, "getAmountFull", AMOUNT);
    f.declare_method(p, "getBoxLength", "(II)I");
    f.declare_method(p, "getStringPlacement", PLACEMENT);
    f.declare_method(p, "paintString", DRAW);
}
