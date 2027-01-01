//! Basic and Metal slider delegates, including application-overridable
//! geometry methods and the public listener classes.
use super::{button_ui as b, *};
pub mod synth;
pub const BASIC: &str = "javax/swing/plaf/basic/BasicSliderUI";
pub const METAL: &str = "javax/swing/plaf/metal/MetalSliderUI";
pub const ACTION: &str = "javax/swing/plaf/basic/BasicSliderUI$ActionScroller";
pub const CHANGE: &str = "javax/swing/plaf/basic/BasicSliderUI$ChangeHandler";
pub const FOCUS: &str = "javax/swing/plaf/basic/BasicSliderUI$FocusHandler";
pub const COMPONENT: &str = "javax/swing/plaf/basic/BasicSliderUI$ComponentHandler";
pub const PROPERTY: &str = "javax/swing/plaf/basic/BasicSliderUI$PropertyChangeHandler";
pub const TRACK: &str = "javax/swing/plaf/basic/BasicSliderUI$TrackListener";
pub const SCROLL: &str = "javax/swing/plaf/basic/BasicSliderUI$ScrollListener";
pub const SHARED: &str = "javax/swing/plaf/basic/BasicSliderUI$Handler";
pub const METAL_PROP: &str = "javax/swing/plaf/metal/MetalSliderUI$MetalPropertyListener";
pub const OWNER: &str = "Ljavax/swing/plaf/basic/BasicSliderUI;";
pub const INIT: &str = "(Ljavax/swing/plaf/basic/BasicSliderUI;)V";
pub const METAL_INIT: &str = "(Ljavax/swing/plaf/metal/MetalSliderUI;)V";
pub const SCROLL_INIT: &str = "(Ljavax/swing/plaf/basic/BasicSliderUI;IZ)V";
pub const ACTION_INIT: &str = "(Ljavax/swing/plaf/basic/BasicSliderUI;Ljavax/swing/JSlider;IZ)V";
pub const ARG: &str = "(Ljavax/swing/JSlider;)V";
pub const SLIDER: &str = "Ljavax/swing/JSlider;";
pub const RECT: &str = "Ljava/awt/Rectangle;";
pub const INSETS: &str = "Ljava/awt/Insets;";
pub const GRAPHICS: &str = "(Ljava/awt/Graphics;)V";
pub const COLOR: &str = "Ljava/awt/Color;";
pub const GET_COLOR: &str = "()Ljava/awt/Color;";
pub const TIMER: &str = "Ljavax/swing/Timer;";
pub const GET_LABEL: &str = "()Ljava/awt/Component;";
pub const VALUE: &str = "()Ljava/lang/Integer;";
pub const TICK: &str = "(Ljava/awt/Graphics;Ljava/awt/Rectangle;I)V";
pub const LABEL: &str = "(Ljava/awt/Graphics;ILjava/awt/Component;)V";
pub const EVENT: &str = "(Ljava/awt/event/ComponentEvent;)V";
pub const HANDLER: &str = "Ljavax/swing/plaf/basic/BasicSliderUI$Handler;";
pub const SCROLL_REF: &str = "Ljavax/swing/plaf/basic/BasicSliderUI$ScrollListener;";
pub const TRACK_REF: &str = "Ljavax/swing/plaf/basic/BasicSliderUI$TrackListener;";
pub const REGIONS: [&str; 6] = [
    "focusRect",
    "contentRect",
    "labelRect",
    "tickRect",
    "trackRect",
    "thumbRect",
];
pub const COMPUTE: [&str; 8] = [
    "calculateFocusRect",
    "calculateContentRect",
    "calculateThumbSize",
    "calculateTrackBuffer",
    "calculateTrackRect",
    "calculateTickRect",
    "calculateLabelRect",
    "calculateThumbLocation",
];
pub const EVENTS: [(&str, &str, &str, &str); 6] = [
    ("trackListener", "createTrackListener", TRACK_REF, TRACK),
    (
        "changeListener",
        "createChangeListener",
        "Ljavax/swing/event/ChangeListener;",
        SHARED,
    ),
    (
        "componentListener",
        "createComponentListener",
        "Ljava/awt/event/ComponentListener;",
        SHARED,
    ),
    (
        "focusListener",
        "createFocusListener",
        "Ljava/awt/event/FocusListener;",
        SHARED,
    ),
    ("scrollListener", "createScrollListener", SCROLL_REF, SCROLL),
    (
        "propertyChangeListener",
        "createPropertyChangeListener",
        "Ljava/beans/PropertyChangeListener;",
        SHARED,
    ),
];
pub const TICKS: [&str; 4] = [
    "paintMinorTickForHorizSlider",
    "paintMajorTickForHorizSlider",
    "paintMinorTickForVertSlider",
    "paintMajorTickForVertSlider",
];
pub const FILL: &str = "JSlider.isFilled";
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        ACTION
            | CHANGE
            | FOCUS
            | COMPONENT
            | PROPERTY
            | TRACK
            | SCROLL
            | SHARED
            | METAL_PROP
            | synth::TRACK_LISTENER
    )
}
pub fn handles(n: &str) -> bool {
    binding(n) || matches!(n, BASIC | METAL | synth::UI)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == synth::TRACK_LISTENER {
        return synth::declare(f);
    }
    if n == METAL_PROP {
        f.super_class = Some(PROPERTY.into());
        f.declare_field(PRIVATE | FINAL, "metalUI", OWNER);
        f.declare_method(PROTECTED | NATIVE, "<init>", METAL_INIT);
        f.declare_method(a, "propertyChange", menu::FIRE_PROP);
        return;
    }
    f.declare_field(FINAL, "owner", OWNER);
    f.declare_method(a, "<init>", if n == ACTION { ACTION_INIT } else { INIT });
    if matches!(n, CHANGE | SHARED) {
        f.interfaces.push("javax/swing/event/ChangeListener".into());
        f.declare_method(a, "stateChanged", spinner::CHANGE_EVENT);
    }
    if matches!(n, FOCUS | SHARED) {
        f.interfaces.push("java/awt/event/FocusListener".into());
        for k in ["focusGained", "focusLost"] {
            f.declare_method(a, k, b::FOCUS);
        }
    }
    if matches!(n, COMPONENT | SHARED) {
        if n == COMPONENT {
            f.super_class = Some("java/awt/event/ComponentAdapter".into());
        } else {
            f.interfaces.push("java/awt/event/ComponentListener".into());
            for k in ["componentShown", "componentHidden", "componentMoved"] {
                f.declare_method(a, k, EVENT);
            }
        }
        f.declare_method(a, "componentResized", EVENT);
    }
    if matches!(n, PROPERTY | SHARED) {
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
        f.declare_method(a, "propertyChange", menu::FIRE_PROP);
    }
    if n == TRACK {
        f.super_class = Some(menu::INPUT_ADAPTER.into());
        for k in ["offset", "currentMouseX", "currentMouseY"] {
            f.declare_field(PROTECTED | TRANSIENT, k, "I");
        }
        for k in [
            "mousePressed",
            "mouseDragged",
            "mouseMoved",
            "mouseReleased",
        ] {
            f.declare_method(a, k, b::MOUSE);
        }
        f.declare_method(a, "shouldScroll", "(I)Z");
    }
    if matches!(n, ACTION | SCROLL) {
        f.declare_field(0, "direction", "I");
        f.declare_field(0, "block", "Z");
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        if n == ACTION {
            f.super_class = Some(action::ACTION.into());
            f.declare_field(0, "slider", SLIDER);
            f.declare_method(a, "isEnabled", "()Z");
        } else {
            f.interfaces.push(button::ACTION_LISTENER.into());
            f.declare_method(a, "<init>", SCROLL_INIT);
            f.declare_method(a, "setDirection", "(I)V");
            f.declare_method(a, "setScrollByBlock", "(Z)V");
        }
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if n == synth::UI {
        return synth::extend(f);
    }
    if !matches!(n, BASIC | METAL) {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    f.declare_method(a, "installUI", b::UI_ARG);
    for (_, k, d, _) in EVENTS {
        if n == BASIC || k == "createPropertyChangeListener" {
            f.declare_method(p, k, &format!("({SLIDER}){d}"));
        }
    }
    for k in ["paintThumb", "paintTrack", "paintFocus"] {
        f.declare_method(a, k, GRAPHICS);
    }
    for k in TICKS {
        f.declare_method(p, k, TICK);
    }
    f.declare_method(p, "scrollDueToClickInTrack", "(I)V");
    f.declare_method(p, "getThumbSize", toolbar::SIZE);
    if n == METAL {
        f.declare_field(PROTECTED | FINAL, "TICK_BUFFER", "I");
        f.declare_field(PROTECTED | FINAL, "SLIDER_FILL", "Ljava/lang/String;");
        f.declare_field(PROTECTED, "filledSlider", "Z");
        f.declare_field(PRIVATE, "safeLength", "I");
        for k in ["thumbColor", "highlightColor", "darkShadowColor"] {
            f.declare_field(PROTECTED | STATIC, k, COLOR);
        }
        for k in ["trackWidth", "tickLength"] {
            f.declare_field(PROTECTED | STATIC, k, "I");
        }
        for k in ["horizThumbIcon", "vertThumbIcon"] {
            f.declare_field(PROTECTED | STATIC, k, component::ICON_TYPE);
        }
        f.declare_method(a, "getTickLength", "()I");
        for k in ["getThumbOverhang", "getTrackLength", "getTrackWidth"] {
            f.declare_method(p, k, "()I");
        }
        f.declare_method(NATIVE, "prepareFilledSliderField", "()V");
        return;
    }
    for (k, v) in [
        ("POSITIVE_SCROLL", 1),
        ("NEGATIVE_SCROLL", -1),
        ("MIN_SCROLL", -2),
        ("MAX_SCROLL", 2),
    ] {
        let id = f.literal(Literal::Integer(v));
        f.declare_field(PUBLIC | STATIC | FINAL, k, "I");
        f.fields.last_mut().unwrap().constant = Some(id);
    }
    for (k, d) in [
        ("scrollTimer", TIMER),
        ("slider", SLIDER),
        ("focusInsets", INSETS),
        ("insetCache", INSETS),
        ("leftToRightCache", "Z"),
        ("trackBuffer", "I"),
    ] {
        f.declare_field(PROTECTED, k, d);
    }
    for k in REGIONS {
        f.declare_field(PROTECTED, k, RECT);
    }
    for (k, _, d, _) in EVENTS {
        f.declare_field(PROTECTED, k, d);
    }
    for (k, d) in [
        ("handler", HANDLER),
        ("isDragging", "Z"),
        ("lastValue", "I"),
        ("shadowColor", COLOR),
        ("highlightColor", COLOR),
        ("focusColor", COLOR),
    ] {
        f.declare_field(
            if matches!(k, "isDragging" | "lastValue") {
                0
            } else {
                PRIVATE
            },
            k,
            d,
        );
    }
    f.declare_method(a, "<init>", ARG);
    f.declare_method(a, "uninstallUI", b::UI_ARG);
    for k in [
        "installDefaults",
        "uninstallDefaults",
        "installListeners",
        "uninstallListeners",
        "installKeyboardActions",
        "uninstallKeyboardActions",
    ] {
        f.declare_method(p, k, ARG);
    }
    for k in ["getShadowColor", "getHighlightColor", "getFocusColor"] {
        f.declare_method(p, k, GET_COLOR);
    }
    for k in ["isDragging", "drawInverted", "labelsHaveSameBaselines"] {
        f.declare_method(p, k, "()Z");
    }
    for k in COMPUTE.into_iter().chain([
        "calculateGeometry",
        "recalculateIfInsetsChanged",
        "recalculateIfOrientationChanged",
    ]) {
        f.declare_method(p, k, "()V");
    }
    for k in [
        "getTickLength",
        "getHeightOfHighValueLabel",
        "getHeightOfLowValueLabel",
        "getHeightOfTallestLabel",
        "getWidthOfHighValueLabel",
        "getWidthOfLowValueLabel",
        "getWidthOfWidestLabel",
    ] {
        f.declare_method(p, k, "()I");
    }
    for k in ["getLowestValue", "getHighestValue"] {
        f.declare_method(p, k, VALUE);
    }
    for k in ["getLowestValueLabel", "getHighestValueLabel"] {
        f.declare_method(p, k, GET_LABEL);
    }
    for k in [
        "getPreferredHorizontalSize",
        "getPreferredVerticalSize",
        "getMinimumHorizontalSize",
        "getMinimumVerticalSize",
    ] {
        f.declare_method(a, k, toolbar::SIZE);
    }
    for k in ["getPreferredSize", "getMinimumSize", "getMaximumSize"] {
        f.declare_method(a, k, b::SIZE);
    }
    f.declare_method(a, "getBaseline", panel_ui::BASELINE);
    f.declare_method(
        a,
        "getBaselineResizeBehavior",
        "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;",
    );
    f.declare_method(a, "paint", b::PAINT);
    for k in ["paintTicks", "paintLabels"] {
        f.declare_method(a, k, GRAPHICS);
    }
    for k in ["paintHorizontalLabel", "paintVerticalLabel"] {
        f.declare_method(p, k, LABEL);
    }
    f.declare_method(a, "setThumbLocation", "(II)V");
    for k in ["scrollByBlock", "scrollByUnit"] {
        f.declare_method(a, k, "(I)V");
    }
    for k in ["xPositionForValue", "yPositionForValue"] {
        f.declare_method(p, k, "(I)I");
    }
    f.declare_method(p, "yPositionForValue", "(III)I");
    for k in ["valueForXPosition", "valueForYPosition"] {
        f.declare_method(a, k, "(I)I");
    }
    f.declare_method(NATIVE, "getTickSpacing", "()I");
}
