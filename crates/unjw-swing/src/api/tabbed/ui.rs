//! Public and protected Basic/Metal tabbed pane delegates.
use super::*;
mod theme;
pub const METAL_LAYOUT: &str = "javax/swing/plaf/metal/MetalTabbedPaneUI$TabbedPaneLayout";
pub const METAL_INIT: &str = "(Ljavax/swing/plaf/metal/MetalTabbedPaneUI;)V";
pub const ACTIONS: &str = "javax/swing/plaf/basic/BasicTabbedPaneUI$Actions";
pub const COMMAND: &str = "(Ljava/lang/String;I)V";
pub const CHANGE: &str = "javax/swing/plaf/basic/BasicTabbedPaneUI$TabSelectionHandler";
pub const MOUSE: &str = "javax/swing/plaf/basic/BasicTabbedPaneUI$MouseHandler";
pub const FOCUS: &str = "javax/swing/plaf/basic/BasicTabbedPaneUI$FocusHandler";
pub const PROPERTY: &str = "javax/swing/plaf/basic/BasicTabbedPaneUI$PropertyChangeHandler";
pub const INSETS: &str = "Ljava/awt/Insets;";
pub const COLOR: &str = "Ljava/awt/Color;";
pub const RECT: &str = "Ljava/awt/Rectangle;";
pub const RECTS: &str = "[Ljava/awt/Rectangle;";
pub const MANAGER: &str = "()Ljava/awt/LayoutManager;";
pub const SIZE: &str = "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;";
pub const FONT: &str = "()Ljava/awt/FontMetrics;";
pub const DRAW: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V";
pub const EDGE: &str = "(Ljava/awt/Graphics;IIIIII)V";
pub const FACE: &str = "(Ljava/awt/Graphics;IIIIIIZ)V";
pub const DIRECTION: &str = "(ILjava/awt/Graphics;IIIIIIZ)V";
pub const TAB: &str =
    "(Ljava/awt/Graphics;I[Ljava/awt/Rectangle;ILjava/awt/Rectangle;Ljava/awt/Rectangle;)V";
pub const INDICATOR: &str =
    "(Ljava/awt/Graphics;I[Ljava/awt/Rectangle;ILjava/awt/Rectangle;Ljava/awt/Rectangle;Z)V";
pub const TEXT: &str = "(Ljava/awt/Graphics;ILjava/awt/Font;Ljava/awt/FontMetrics;ILjava/lang/String;Ljava/awt/Rectangle;Z)V";
pub const PAINT_ICON: &str = "(Ljava/awt/Graphics;IILjavax/swing/Icon;Ljava/awt/Rectangle;Z)V";
pub const LABEL: &str = "(ILjava/awt/FontMetrics;ILjava/lang/String;Ljavax/swing/Icon;Ljava/awt/Rectangle;Ljava/awt/Rectangle;Ljava/awt/Rectangle;Z)V";
pub const AREA: &str = "(Ljava/awt/Graphics;II)V";
pub const SHIFT: &str = "(IIZ)I";
pub const GET_INSETS: &str = "(I)Ljava/awt/Insets;";
pub const ROTATE: &str = "(Ljava/awt/Insets;Ljava/awt/Insets;I)V";
pub const GET_ICON: &str = "(I)Ljavax/swing/Icon;";
pub const CONTENT_BOUNDS: &str = "(ILjava/awt/Rectangle;)Ljava/awt/Rectangle;";
pub const BUTTON: &str = "(I)Ljavax/swing/JButton;";
pub const WIDTH: &str = "(IILjava/awt/FontMetrics;)I";
pub const LISTENERS: [(&str, &str, &str, &str); 4] = [
    ("tabChangeListener", "Change", CH, CHANGE),
    (
        "focusListener",
        "Focus",
        "Ljava/awt/event/FocusListener;",
        FOCUS,
    ),
    (
        "mouseListener",
        "Mouse",
        "Ljava/awt/event/MouseListener;",
        MOUSE,
    ),
    (
        "propertyChangeListener",
        "PropertyChange",
        "Ljava/beans/PropertyChangeListener;",
        PROPERTY,
    ),
];
pub const EDGES: [&str; 4] = [
    "paintContentBorderTopEdge",
    "paintContentBorderBottomEdge",
    "paintContentBorderLeftEdge",
    "paintContentBorderRightEdge",
];
pub const SIDES: [&str; 4] = [
    "paintTopTabBorder",
    "paintBottomTabBorder",
    "paintLeftTabBorder",
    "paintRightTabBorder",
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        METAL_LAYOUT | ACTIONS | CHANGE | MOUSE | FOCUS | PROPERTY
    )
}
pub fn handles(n: &str, k: &str, d: &str) -> bool {
    binding(n)
        || n == METAL
        || n == SYNTH
        || n == BASIC
            && !(matches!(
                k,
                "getTabRunCount"
                    | "tabForCoordinate"
                    | "createLayoutManager"
                    | "installUI"
                    | "uninstallUI"
            ) || k == "getTabBounds" && d != CONTENT_BOUNDS)
        || n == LAYOUT
            && (k.starts_with("calculate")
                || k.starts_with("preferredTabArea")
                || matches!(
                    k,
                    "normalizeTabRuns" | "padSelectedTab" | "padTabRun" | "rotateTabRuns"
                ))
}
pub(crate) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == ACTIONS {
        f.access = 0;
        f.super_class = Some(action::ACTION.into());
        f.declare_field(PRIVATE | FINAL, "command", "I");
        f.declare_method(NATIVE, "<init>", COMMAND);
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        return;
    }
    if n == METAL_LAYOUT {
        f.super_class = Some(LAYOUT.into());
        f.declare_method(a, "<init>", METAL_INIT);
        layout(f, true);
        return;
    }
    f.declare_field(FINAL | SYNTHETIC, "this$0", BASIC_TYPE);
    f.declare_method(a, "<init>", LAYOUT_INIT);
    match n {
        CHANGE => {
            f.interfaces.push("javax/swing/event/ChangeListener".into());
            f.declare_method(a, "stateChanged", "(Ljavax/swing/event/ChangeEvent;)V");
        }
        PROPERTY => {
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
        }
        MOUSE => {
            f.super_class = Some("java/awt/event/MouseAdapter".into());
            for key in [
                "mousePressed",
                "mouseReleased",
                "mouseEntered",
                "mouseMoved",
                "mouseExited",
            ] {
                f.declare_method(a, key, "(Ljava/awt/event/MouseEvent;)V");
            }
        }
        FOCUS => {
            f.super_class = Some("java/awt/event/FocusAdapter".into());
            for name in ["focusGained", "focusLost"] {
                f.declare_method(a, name, "(Ljava/awt/event/FocusEvent;)V");
            }
        }
        _ => unreachable!(),
    }
}
pub(super) fn layout(f: &mut Definition, metal: bool) {
    let p = PROTECTED | NATIVE;
    for (k, d) in [
        ("normalizeTabRuns", "(IIII)V"),
        ("padSelectedTab", "(II)V"),
        ("rotateTabRuns", "(II)V"),
    ] {
        f.declare_method(p, k, d);
    }
    if metal {
        return;
    }
    f.declare_method(PUBLIC | NATIVE, "calculateLayoutInfo", "()V");
    for (k, d) in [
        ("calculateSize", "(Z)Ljava/awt/Dimension;"),
        ("calculateTabRects", "(II)V"),
        ("padTabRun", "(IIII)V"),
        ("preferredTabAreaHeight", "(II)I"),
        ("preferredTabAreaWidth", "(II)I"),
    ] {
        f.declare_method(p, k, d);
    }
}
pub(crate) fn extend(f: &mut Definition, n: &str) {
    if n == SYNTH {
        return theme::extend(f);
    }
    if !matches!(n, BASIC | METAL) {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    f.declare_method(a, "paint", DRAW);
    for k in EDGES {
        f.declare_method(p, k, EDGE);
    }
    for (k, d) in [
        ("installDefaults", "()V"),
        ("getTabLabelShiftX", SHIFT),
        ("getTabLabelShiftY", SHIFT),
        ("getBaselineOffset", "()I"),
        ("getTabRunOverlay", "(I)I"),
        ("calculateMaxTabHeight", "(I)I"),
        ("shouldPadTabRun", "(II)Z"),
        ("paintTabBackground", FACE),
        ("paintTabBorder", FACE),
        ("paintFocusIndicator", INDICATOR),
    ] {
        f.declare_method(p, k, d);
    }
    if n == METAL {
        for k in ["tabAreaBackground", "selectColor", "selectHighlight"] {
            f.declare_field(PROTECTED, k, COLOR);
        }
        f.declare_field(PROTECTED, "minTabWidth", "I");
        f.declare_method(a, "update", DRAW);
        for k in SIDES {
            f.declare_method(p, k, DIRECTION);
        }
        for (k, d) in [
            ("shouldRotateTabRuns", "(II)Z"),
            ("createLayoutManager", MANAGER),
            ("getColorForGap", "(III)Ljava/awt/Color;"),
            ("paintHighlightBelowTab", "()V"),
            ("shouldFillGap", "(IIII)Z"),
        ] {
            f.declare_method(p, k, d);
        }
        return;
    }
    f.interfaces.push("javax/swing/SwingConstants".into());
    for k in [
        "highlight",
        "lightHighlight",
        "shadow",
        "darkShadow",
        "focus",
    ] {
        f.declare_field(PROTECTED, k, COLOR);
    }
    for k in [
        "tabInsets",
        "selectedTabPadInsets",
        "tabAreaInsets",
        "contentBorderInsets",
    ] {
        f.declare_field(PROTECTED, k, INSETS);
    }
    for k in [
        "textIconGap",
        "tabRunOverlay",
        "runCount",
        "selectedRun",
        "maxTabWidth",
        "maxTabHeight",
    ] {
        f.declare_field(PROTECTED, k, "I");
    }
    for k in ["upKey", "downKey", "leftKey", "rightKey"] {
        f.declare_field(PROTECTED, k, "Ljavax/swing/KeyStroke;");
    }
    for (key, suffix, desc, _) in LISTENERS {
        f.declare_field(PROTECTED, key, desc);
        f.declare_method(p, &format!("create{suffix}Listener"), &format!("(){desc}"));
    }
    f.declare_field(PROTECTED, "rects", RECTS);
    f.declare_field(PROTECTED, "tabRuns", "[I");
    f.declare_field(PROTECTED | TRANSIENT, "calcRect", RECT);
    f.declare_field(PRIVATE, "visibleComponent", CONTENT);
    for k in ["rollover", "focusIndex"] {
        f.declare_field(PRIVATE, k, "I");
    }
    f.declare_method(NATIVE, "syncSelection", "()V");
    f.declare_field(PROTECTED | SYNTHETIC, "selectedTabIsPressed", "Z");
    f.declare_method(NATIVE, "releaseTab", "(Ljava/awt/event/MouseEvent;)V");
    f.declare_method(NATIVE, "mouseTarget", "(Ljava/awt/event/MouseEvent;Z)V");
    f.declare_field(PROTECTED | SYNTHETIC, "tabOverlap", "I");
    f.declare_method(NATIVE, "measureLayout", "([ILjava/awt/FontMetrics;)V");
    f.declare_method(NATIVE, "applyLayout", "([I)V");
    f.declare_method(p | STATIC, "rotateInsets", ROTATE);
    f.declare_method(a, "getBaseline", "(Ljavax/swing/JComponent;II)I");
    f.declare_method(
        a,
        "getBaselineResizeBehavior",
        "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;",
    );
    for k in ["getMinimumSize", "getMaximumSize"] {
        f.declare_method(a, k, SIZE);
    }
    for k in [
        "installComponents",
        "uninstallComponents",
        "uninstallDefaults",
        "installKeyboardActions",
        "uninstallKeyboardActions",
        "installListeners",
        "uninstallListeners",
        "expandTabRunsArray",
    ] {
        f.declare_method(p, k, "()V");
    }
    for k in [
        "getBaseline",
        "calculateMaxTabWidth",
        "getNextTabIndex",
        "getPreviousTabIndex",
        "getPreviousTabRun",
        "getNextTabRun",
    ] {
        f.declare_method(p, k, "(I)I");
    }
    for k in [
        "setRolloverTab",
        "navigateSelectedTab",
        "selectNextTab",
        "selectNextTabInRun",
        "selectPreviousTab",
        "selectPreviousTabInRun",
        "assureRectsCreated",
    ] {
        f.declare_method(p, k, "(I)V");
    }
    for k in [
        "getNextTabIndexInRun",
        "getPreviousTabIndexInRun",
        "getRunForTab",
        "lastTabInRun",
        "getTabRunIndent",
    ] {
        f.declare_method(p, k, "(II)I");
    }
    for k in [
        "calculateTabAreaWidth",
        "calculateTabAreaHeight",
        "calculateTabHeight",
    ] {
        f.declare_method(p, k, "(III)I");
    }
    for k in [
        "getSelectedTabPadInsets",
        "getTabAreaInsets",
        "getContentBorderInsets",
    ] {
        f.declare_method(p, k, GET_INSETS);
    }
    for (k, d) in [
        ("getRolloverTab", "()I"),
        ("getFocusIndex", "()I"),
        ("createScrollButton", BUTTON),
        ("getTabInsets", "(II)Ljava/awt/Insets;"),
        ("getFontMetrics", FONT),
        ("getTabBounds", CONTENT_BOUNDS),
        ("getIconForTab", GET_ICON),
        ("getTextViewForTab", "(I)Ljavax/swing/text/View;"),
        ("getVisibleComponent", "()Ljava/awt/Component;"),
        ("setVisibleComponent", CHILD),
        ("calculateTabWidth", WIDTH),
        ("getTabRunOffset", "(IIIZ)I"),
        ("selectAdjacentRunTab", "(III)V"),
        ("shouldRotateTabRuns", "(I)Z"),
        ("paintTabArea", AREA),
        ("paintTab", TAB),
        ("paintContentBorder", AREA),
        ("paintText", TEXT),
        ("paintIcon", PAINT_ICON),
        ("layoutLabel", LABEL),
    ] {
        f.declare_method(p, k, d);
    }
}
