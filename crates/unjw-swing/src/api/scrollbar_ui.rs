//! ScrollBarUI extension points, including public and protected listener types.
use super::*;
pub use laf::{BASIC_SCROLL_BAR as BASIC, METAL_SCROLL_BAR as METAL};
pub const ACTIONS: &str = "javax/swing/plaf/basic/BasicScrollBarUI$Actions";
pub const BUTTON: &str = "javax/swing/plaf/metal/MetalScrollButton";
pub const MODEL: &str = "javax/swing/plaf/basic/BasicScrollBarUI$ModelListener";
pub const ARROWS: &str = "javax/swing/plaf/basic/BasicScrollBarUI$ArrowButtonListener";
pub const TRACK: &str = "javax/swing/plaf/basic/BasicScrollBarUI$TrackListener";
pub const REPEAT: &str = "javax/swing/plaf/basic/BasicScrollBarUI$ScrollListener";
pub const PROPS: &str = "javax/swing/plaf/basic/BasicScrollBarUI$PropertyChangeHandler";
pub const OUTER: &str = "Ljavax/swing/plaf/basic/BasicScrollBarUI;";
pub const INIT: &str = "(Ljavax/swing/plaf/basic/BasicScrollBarUI;)V";
pub const REPEAT_INIT: &str = "(Ljavax/swing/plaf/basic/BasicScrollBarUI;IZ)V";
pub const PROP: &str = "Ljava/beans/PropertyChangeListener;";
pub const INSTALL: &str = "(Ljavax/swing/JComponent;)V";
pub const SIZE: &str = "()Ljava/awt/Dimension;";
pub const SCROLL: &str = "Ljavax/swing/JScrollBar;";
pub const BAR: &str = "(Ljavax/swing/JScrollBar;)V";
pub const RECT: &str = "Ljava/awt/Rectangle;";
pub const GET_RECT: &str = "()Ljava/awt/Rectangle;";
pub const DIM: &str = "Ljava/awt/Dimension;";
pub const ARROW: &str = "Ljavax/swing/JButton;";
pub const METAL_BTN: &str = "Ljavax/swing/plaf/metal/MetalScrollButton;";
pub const TIMER: &str = "Ljavax/swing/Timer;";
pub const COLOR: &str = "Ljava/awt/Color;";
pub const BUTTON_NEW: &str = "(IIZ)V";
pub const CREATE: &str = "(I)Ljavax/swing/JButton;";
pub const PAINT: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;Ljava/awt/Rectangle;)V";
pub const AREA: &str = "(IIII)V";
pub const MOUSE: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const FREE: &str = "JScrollBar.isFreeStanding";
pub const PROP_NEW: &str = "()Ljava/beans/PropertyChangeListener;";
pub const COLORS: &[(&str, &str)] = &[
    ("thumbColor", "ScrollBar.thumb"),
    ("thumbHighlightColor", "ScrollBar.thumbHighlight"),
    ("thumbDarkShadowColor", "ScrollBar.thumbDarkShadow"),
    ("thumbLightShadowColor", "ScrollBar.thumbShadow"),
    ("trackColor", "ScrollBar.track"),
    ("trackHighlightColor", "ScrollBar.trackHighlight"),
];
pub const LISTENERS: &[(&str, &str, &str)] = &[
    ("trackListener", "createTrackListener", TRACK),
    ("buttonListener", "createArrowButtonListener", ARROWS),
    ("modelListener", "createModelListener", MODEL),
    ("scrollListener", "createScrollListener", REPEAT),
    (
        "propertyChangeListener",
        "createPropertyChangeListener",
        PROPS,
    ),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        ACTIONS | BUTTON | MODEL | ARROWS | TRACK | REPEAT | PROPS
    )
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n) || matches!(n, BASIC | METAL) && k != "getPreferredSize"
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == ACTIONS {
        f.super_class = Some(action::ACTION.into());
        f.declare_field(PRIVATE, "operation", "I");
        f.declare_method(a, "<init>", "(Ljava/lang/String;I)V");
        f.declare_method(a, "actionPerformed", "(Ljava/awt/event/ActionEvent;)V");
        return;
    }
    if n == BUTTON {
        f.super_class = Some(spinner_ui::ARROW.into());
        f.declare_field(PRIVATE, "buttonWidth", "I");
        f.declare_field(PRIVATE, "isFreeStanding", "Z");
        for (k, d) in [
            ("<init>", BUTTON_NEW),
            ("getButtonWidth", "()I"),
            ("setFreeStanding", "(Z)V"),
            ("paint", "(Ljava/awt/Graphics;)V"),
            ("getMinimumSize", SIZE),
            ("getPreferredSize", SIZE),
            ("getMaximumSize", SIZE),
        ] {
            f.declare_method(a, k, d);
        }
        return;
    }
    f.declare_field(FINAL | SYNTHETIC, "this$0", OUTER);
    f.declare_method(
        if matches!(n, PROPS | REPEAT) { a } else { p },
        "<init>",
        INIT,
    );
    match n {
        TRACK | ARROWS => {
            if n == ARROWS {
                f.declare_field(PRIVATE, "handledEvent", "Z");
            }
            f.super_class = Some("java/awt/event/MouseAdapter".into());
            for k in ["mousePressed", "mouseReleased"] {
                f.declare_method(a, k, MOUSE);
            }
            if n == TRACK {
                f.interfaces
                    .push("java/awt/event/MouseMotionListener".into());
                for key in ["offset", "currentMouseX", "currentMouseY"] {
                    f.declare_field(PROTECTED | TRANSIENT, key, "I");
                }
                for key in ["mouseDragged", "mouseMoved", "mouseExited"] {
                    f.declare_method(a, key, MOUSE);
                }
            }
        }
        MODEL => {
            f.interfaces.push("javax/swing/event/ChangeListener".into());
            f.declare_method(a, "stateChanged", "(Ljavax/swing/event/ChangeEvent;)V");
        }
        PROPS => {
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
        }
        REPEAT => {
            f.interfaces.push("java/awt/event/ActionListener".into());
            f.declare_field(PRIVATE, "direction", "I");
            f.declare_field(PRIVATE, "useBlockIncrement", "Z");
            for (k, d) in [
                ("<init>", REPEAT_INIT),
                ("setDirection", "(I)V"),
                ("setScrollByBlock", "(Z)V"),
                ("actionPerformed", "(Ljava/awt/event/ActionEvent;)V"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        _ => unreachable!(),
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !matches!(n, BASIC | METAL) {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    f.declare_field(PROTECTED, "scrollBarWidth", "I");
    for (k, d) in [
        ("installDefaults", "()V"),
        ("installListeners", "()V"),
        ("configureScrollBarColors", "()V"),
        ("createIncreaseButton", CREATE),
        ("createDecreaseButton", CREATE),
        ("getMinimumThumbSize", SIZE),
        ("setThumbBounds", AREA),
        ("paintThumb", PAINT),
        ("paintTrack", PAINT),
        ("createPropertyChangeListener", PROP_NEW),
    ] {
        f.declare_method(p, k, d);
    }
    f.declare_method(p | SYNTHETIC, "syncButtons", "()V");
    if n == METAL {
        string_constant(f, PUBLIC, "FREE_STANDING_PROP", FREE);
        f.declare_field(PROTECTED, "isFreeStanding", "Z");
        f.declare_field(PROTECTED, "increaseButton", METAL_BTN);
        f.declare_field(PROTECTED, "decreaseButton", METAL_BTN);
        return;
    }
    f.interfaces.extend([
        "java/awt/LayoutManager".into(),
        "javax/swing/SwingConstants".into(),
    ]);
    for (k, d) in [
        ("scrollbar", SCROLL),
        ("minimumThumbSize", DIM),
        ("maximumThumbSize", DIM),
        ("incrButton", ARROW),
        ("decrButton", ARROW),
        ("incrGap", "I"),
        ("decrGap", "I"),
        ("thumbRect", RECT),
        ("trackRect", RECT),
        ("isDragging", "Z"),
        ("trackHighlight", "I"),
        ("scrollTimer", TIMER),
    ] {
        f.declare_field(PROTECTED, k, d);
    }
    for &(key, _) in COLORS {
        f.declare_field(PROTECTED, key, COLOR);
    }
    for k in ["thumbRollover", "supportsAbsolutePositioning"] {
        f.declare_field(PRIVATE, k, "Z");
    }
    for &(key, factory, ty) in LISTENERS {
        let desc = if ty == PROPS {
            PROP.into()
        } else {
            format!("L{ty};")
        };
        f.declare_field(PROTECTED, key, &desc);
        if ty != PROPS {
            f.declare_method(p, factory, &format!("(){desc}"));
        }
    }
    for (i, key) in ["NO_HIGHLIGHT", "DECREASE_HIGHLIGHT", "INCREASE_HIGHLIGHT"]
        .into_iter()
        .enumerate()
    {
        let idx = f.literal(Literal::Integer(i as i32));
        f.declare_field(PROTECTED | STATIC | FINAL, key, "I");
        f.fields.last_mut().unwrap().constant = Some(idx);
    }
    for (k, d) in [
        ("installUI", INSTALL),
        ("uninstallUI", INSTALL),
        ("isThumbRollover", "()Z"),
        ("getSupportsAbsolutePositioning", "()Z"),
        (
            "getMaximumSize",
            "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
        ),
        ("paint", "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V"),
        ("layoutContainer", "(Ljava/awt/Container;)V"),
        (
            "minimumLayoutSize",
            "(Ljava/awt/Container;)Ljava/awt/Dimension;",
        ),
        (
            "preferredLayoutSize",
            "(Ljava/awt/Container;)Ljava/awt/Dimension;",
        ),
        (
            "addLayoutComponent",
            "(Ljava/lang/String;Ljava/awt/Component;)V",
        ),
        ("removeLayoutComponent", "(Ljava/awt/Component;)V"),
    ] {
        f.declare_method(a, k, d);
    }
    for k in [
        "installComponents",
        "installKeyboardActions",
        "uninstallDefaults",
        "uninstallListeners",
        "uninstallComponents",
        "uninstallKeyboardActions",
    ] {
        f.declare_method(p, k, "()V");
    }
    for (k, d) in [
        ("setThumbRollover", "(Z)V"),
        ("getMaximumThumbSize", SIZE),
        ("getThumbBounds", GET_RECT),
        ("getTrackBounds", GET_RECT),
        ("layoutHScrollbar", BAR),
        ("layoutVScrollbar", BAR),
        ("scrollByBlock", "(I)V"),
        ("scrollByUnit", "(I)V"),
        ("paintDecreaseHighlight", "(Ljava/awt/Graphics;)V"),
        ("paintIncreaseHighlight", "(Ljava/awt/Graphics;)V"),
    ] {
        f.declare_method(p, k, d);
    }
}
pub const FREE_STANDING: i32 = 1 << 17;
pub const TRACK_PART: i32 = 1 << 18;
pub const THUMB_PART: i32 = 1 << 19;
