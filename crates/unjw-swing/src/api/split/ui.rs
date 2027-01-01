//! Basic, Metal and Synth split pane delegates and divider helpers.
use super::*;
pub const VERTICAL: &str = "javax/swing/plaf/basic/BasicSplitPaneUI$BasicVerticalLayoutManager";
pub const MANAGER: &str = "Ljavax/swing/plaf/basic/BasicSplitPaneUI$BasicHorizontalLayoutManager;";
pub const DRAG: &str = "javax/swing/plaf/basic/BasicSplitPaneDivider$DragController";
pub const DRAG_V: &str = "javax/swing/plaf/basic/BasicSplitPaneDivider$VerticalDragController";
pub const DRAG_TYPE: &str = "Ljavax/swing/plaf/basic/BasicSplitPaneDivider$DragController;";
pub const MOUSE: &str = "javax/swing/plaf/basic/BasicSplitPaneDivider$MouseHandler";
pub const MOUSE_TYPE: &str = "Ljavax/swing/plaf/basic/BasicSplitPaneDivider$MouseHandler;";
pub const BUTTONS: &str = "javax/swing/plaf/basic/BasicSplitPaneDivider$DividerLayout";
pub const METAL_BUTTONS: &str = "javax/swing/plaf/metal/MetalSplitPaneDivider$MetalDividerLayout";
pub const FOCUS: &str = "javax/swing/plaf/basic/BasicSplitPaneUI$FocusHandler";
pub const PROPERTY: &str = "javax/swing/plaf/basic/BasicSplitPaneUI$PropertyHandler";
pub const KEYS: [(&str, &str); 5] = [
    (
        "UpLeft",
        "javax/swing/plaf/basic/BasicSplitPaneUI$KeyboardUpLeftHandler",
    ),
    (
        "DownRight",
        "javax/swing/plaf/basic/BasicSplitPaneUI$KeyboardDownRightHandler",
    ),
    (
        "Home",
        "javax/swing/plaf/basic/BasicSplitPaneUI$KeyboardHomeHandler",
    ),
    (
        "End",
        "javax/swing/plaf/basic/BasicSplitPaneUI$KeyboardEndHandler",
    ),
    (
        "ResizeToggle",
        "javax/swing/plaf/basic/BasicSplitPaneUI$KeyboardResizeToggleHandler",
    ),
];
pub const DIV_INIT: &str = "(Ljavax/swing/plaf/basic/BasicSplitPaneDivider;)V";
pub const METAL_INIT: &str = "(Ljavax/swing/plaf/metal/MetalSplitPaneDivider;)V";
pub const DRAG_INIT: &str =
    "(Ljavax/swing/plaf/basic/BasicSplitPaneDivider;Ljava/awt/event/MouseEvent;)V";
pub const MOUSE_CALLBACK: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const LISTENER: &str = "Ljava/awt/event/ActionListener;";
pub const PROP: &str = "Ljava/beans/PropertyChangeListener;";
pub const EVENT: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub const FL: &str = "Ljava/awt/event/FocusListener;";
pub const BUTTON: &str = "Ljavax/swing/JButton;";
pub const MAKE_BUTTON: &str = "()Ljavax/swing/JButton;";
pub const SIZE: &str = "(Ljava/awt/Container;)Ljava/awt/Dimension;";
pub const PAINT: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V";
pub const SET_GHOST: &str = "(Ljava/awt/Component;Z)V";
pub const CHILDREN: &str = "[Ljava/awt/Component;";
pub const CTX: &str = "javax/swing/plaf/basic/BasicSplitPaneDivider$1";
pub const TOGGLE: &str = "javax/swing/plaf/basic/BasicSplitPaneDivider$OneTouchActionHandler";
pub const TOGGLE_INIT: &str = "(Ljavax/swing/plaf/basic/BasicSplitPaneDivider;Z)V";
pub const ACTIONS: &str = "javax/swing/plaf/basic/BasicSplitPaneUI$Actions";
pub const ACTION_INIT: &str = "(Ljava/lang/String;I)V";
pub const ACCESS: &str = "()Ljavax/accessibility/AccessibleContext;";
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        CTX | TOGGLE
            | ACTIONS
            | VERTICAL
            | DRAG
            | DRAG_V
            | MOUSE
            | BUTTONS
            | METAL_BUTTONS
            | FOCUS
            | PROPERTY
    ) || KEYS.iter().any(|(_, t)| *t == n)
}
pub const AXIS_INIT: &str = "(Ljavax/swing/plaf/basic/BasicSplitPaneUI;I)V";
pub const PLACE: &str = "(Ljava/awt/Component;IILjava/awt/Insets;Ljava/awt/Dimension;)V";
pub(super) fn layout(f: &mut Definition) {
    let a = PUBLIC | NATIVE;
    f.interfaces.push("java/awt/LayoutManager2".into());
    f.declare_method(NATIVE, "syncSizes", "()V");
    f.declare_method(a, "resetToPreferredSizes", "()V");
    f.declare_field(PROTECTED, "sizes", "[I");
    f.declare_field(PROTECTED, "components", CHILDREN);
    f.declare_field(PRIVATE, "axis", "I");
    f.declare_method(NATIVE, "<init>", SET_BASIC);
    f.declare_method(NATIVE, "<init>", AXIS_INIT);
    for (key, d) in [
        (
            "addLayoutComponent",
            "(Ljava/awt/Component;Ljava/lang/Object;)V",
        ),
        ("getLayoutAlignmentX", "(Ljava/awt/Container;)F"),
        ("getLayoutAlignmentY", "(Ljava/awt/Container;)F"),
        ("invalidateLayout", "(Ljava/awt/Container;)V"),
        ("maximumLayoutSize", SIZE),
    ] {
        f.declare_method(a, key, d);
    }
    for (key, d) in [
        (
            "getAvailableSize",
            "(Ljava/awt/Dimension;Ljava/awt/Insets;)I",
        ),
        ("getInitialLocation", "(Ljava/awt/Insets;)I"),
        ("getPreferredSizeOfComponent", "(Ljava/awt/Component;)I"),
        ("getSizeOfComponent", "(Ljava/awt/Component;)I"),
        ("setSizes", "([I)V"),
        ("getSizes", "()[I"),
        ("resetSizeAt", "(I)V"),
        ("setComponentToSize", PLACE),
        ("updateComponents", "()V"),
    ] {
        f.declare_method(PROTECTED | NATIVE, key, d);
    }
}
pub(super) fn divider(f: &mut Definition) {
    for (name, value) in [("ONE_TOUCH_SIZE", 6), ("ONE_TOUCH_OFFSET", 2)] {
        let id = f.literal(Literal::Integer(value));
        f.declare_field(PROTECTED | STATIC | FINAL, name, "I");
        f.fields.last_mut().unwrap().constant = Some(id);
    }
    f.declare_field(PRIVATE, "mouseOver", "Z");
    f.declare_field(
        PRIVATE,
        "accessibleDivider",
        "Ljavax/accessibility/AccessibleContext;",
    );
    f.declare_method(NATIVE, "initButtons", "()V");
    f.declare_method(NATIVE, "mouseListeners", "(Z)V");
    f.declare_method(NATIVE, "mouseEvent", "(Ljava/awt/event/MouseEvent;I)V");
    f.declare_method(NATIVE, "toggle", "(Z)V");
    for (key, d) in [
        ("dragger", DRAG_TYPE),
        ("mouseHandler", MOUSE_TYPE),
        ("orientation", "I"),
        ("leftButton", BUTTON),
        ("rightButton", BUTTON),
        ("hiddenDivider", COMPONENT_TYPE),
    ] {
        f.declare_field(PROTECTED, key, d);
    }
    for (key, d) in [
        ("getInsets", "()Ljava/awt/Insets;"),
        ("isMouseOver", "()Z"),
        ("getAccessibleContext", ACCESS),
        ("paint", "(Ljava/awt/Graphics;)V"),
        ("setEnabled", "(Z)V"),
    ] {
        f.declare_method(PUBLIC | NATIVE, key, d);
    }
    for (key, d) in [
        ("createLeftOneTouchButton", MAKE_BUTTON),
        ("createRightOneTouchButton", MAKE_BUTTON),
        ("oneTouchExpandableChanged", "()V"),
        ("prepareForDragging", "()V"),
        ("dragDividerTo", "(I)V"),
        ("finishDraggingTo", "(I)V"),
        ("setMouseOver", "(Z)V"),
    ] {
        f.declare_method(PROTECTED | NATIVE, key, d);
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    if n == METAL {
        return;
    }
    for k in [
        "installDefaults",
        "installListeners",
        "uninstallDefaults",
        "uninstallListeners",
    ] {
        f.declare_method(p, k, "()V");
    }
    f.declare_method(p, "createDefaultNonContinuousLayoutDivider", GET);
    f.declare_method(a, "paint", PAINT);
    if n == SYNTH {
        use text_views::themes as t;
        f.interfaces.extend([
            t::SYNTH_UI.into(),
            "java/beans/PropertyChangeListener".into(),
        ]);
        f.declare_method(p, "paint", t::PAINT_CONTEXT);
        for (k, d) in [
            ("getContext", t::GET_CONTEXT),
            ("paintBorder", t::PAINT_BOUNDARY),
            ("update", PAINT),
            ("propertyChange", EVENT),
            (
                "finishedPaintingChildren",
                "(Ljavax/swing/JSplitPane;Ljava/awt/Graphics;)V",
            ),
        ] {
            f.declare_method(a, k, d);
        }
        return;
    }
    f.declare_field(PRIVATE, "painted", "Z");
    f.declare_method(NATIVE, "syncDefaults", "()V");
    f.declare_method(NATIVE, "applyProperty", EVENT);
    f.declare_method(NATIVE, "focusChanged", "(Z)V");
    f.declare_method(NATIVE, "keyPressed", "(I)V");
    string_constant(
        f,
        PROTECTED,
        "NON_CONTINUOUS_DIVIDER",
        "nonContinuousDivider",
    );
    let id = f.literal(Literal::Integer(3));
    f.declare_field(PROTECTED | STATIC, "KEYBOARD_DIVIDER_MOVE_OFFSET", "I");
    f.fields.last_mut().unwrap().constant = Some(id);
    for (k, d) in [
        ("layoutManager", MANAGER),
        ("dividerSize", "I"),
        ("draggingHW", "Z"),
        ("beginDragDividerLocation", "I"),
        ("nonContinuousLayoutDivider", COMPONENT_TYPE),
        ("focusListener", FL),
        ("propertyChangeListener", PROP),
    ] {
        f.declare_field(PROTECTED, k, d);
    }
    for (k, d) in [
        ("orientation", "I"),
        ("continuousLayout", "Z"),
        ("lastDragLocation", "I"),
        ("dividerKeyboardResize", "Z"),
        ("rememberPaneSizes", "Z"),
    ] {
        f.declare_field(PRIVATE, k, d);
    }
    for k in [
        "dividerResizeToggleKey",
        "upKey",
        "downKey",
        "leftKey",
        "rightKey",
        "homeKey",
        "endKey",
    ] {
        f.declare_field(PROTECTED, k, "Ljavax/swing/KeyStroke;");
    }
    for (suffix, _) in KEYS {
        f.declare_field(PROTECTED, &format!("keyboard{suffix}Listener"), LISTENER);
        f.declare_method(
            p,
            &format!("createKeyboard{suffix}Listener"),
            "()Ljava/awt/event/ActionListener;",
        );
    }
    for (k, d) in [
        ("getOrientation", "()I"),
        ("setOrientation", "(I)V"),
        ("isContinuousLayout", "()Z"),
        ("setContinuousLayout", "(Z)V"),
        ("getNonContinuousLayoutDivider", GET),
        ("getLastDragLocation", "()I"),
        ("setLastDragLocation", "(I)V"),
        ("getInsets", "(Ljavax/swing/JComponent;)Ljava/awt/Insets;"),
    ] {
        f.declare_method(a, k, d);
    }
    for (k, d) in [
        ("setNonContinuousLayoutDivider", PUT),
        ("setNonContinuousLayoutDivider", SET_GHOST),
        ("installKeyboardActions", "()V"),
        ("uninstallKeyboardActions", "()V"),
        ("resetLayoutManager", "()V"),
        ("startDragging", "()V"),
        ("dragDividerTo", "(I)V"),
        ("finishDraggingTo", "(I)V"),
        ("getDividerBorderSize", "()I"),
        ("createFocusListener", "()Ljava/awt/event/FocusListener;"),
        (
            "createPropertyChangeListener",
            "()Ljava/beans/PropertyChangeListener;",
        ),
    ] {
        f.declare_method(p, k, d);
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == CTX {
        f.super_class = Some(accessible::AWT_CONTEXT.into());
        f.declare_method(NATIVE, "<init>", DIV_INIT);
        f.declare_method(a, "getAccessibleRole", accessible::ROLE_GET);
    } else if n == TOGGLE {
        f.declare_field(FINAL | SYNTHETIC, "this$0", DIV_TYPE);
        f.declare_field(PRIVATE | FINAL, "left", "Z");
        f.interfaces.push("java/awt/event/ActionListener".into());
        f.declare_method(NATIVE, "<init>", TOGGLE_INIT);
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
    } else if n == ACTIONS {
        f.super_class = Some(action::ACTION.into());
        f.declare_field(PRIVATE | FINAL, "command", "I");
        f.declare_method(NATIVE, "<init>", ACTION_INIT);
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
    } else if n == VERTICAL {
        f.super_class = Some(LAYOUT.into());
        f.declare_method(a, "<init>", SET_BASIC);
    } else if matches!(n, BUTTONS | METAL_BUTTONS) {
        f.declare_field(FINAL | SYNTHETIC, "this$0", DIV_TYPE);
        f.declare_method(
            if n == BUTTONS { p } else { a },
            "<init>",
            if n == BUTTONS { DIV_INIT } else { METAL_INIT },
        );
        f.interfaces.push("java/awt/LayoutManager".into());
        for (key, d) in [
            (
                "addLayoutComponent",
                "(Ljava/lang/String;Ljava/awt/Component;)V",
            ),
            ("removeLayoutComponent", PUT),
            ("layoutContainer", "(Ljava/awt/Container;)V"),
            ("minimumLayoutSize", SIZE),
            ("preferredLayoutSize", SIZE),
        ] {
            f.declare_method(a, key, d);
        }
    } else if n == MOUSE {
        f.super_class = Some("java/awt/event/MouseAdapter".into());
        f.interfaces
            .push("java/awt/event/MouseMotionListener".into());
        f.declare_field(FINAL | SYNTHETIC, "this$0", DIV_TYPE);
        f.declare_method(p, "<init>", DIV_INIT);
        for key in [
            "mousePressed",
            "mouseReleased",
            "mouseDragged",
            "mouseEntered",
            "mouseExited",
            "mouseMoved",
        ] {
            f.declare_method(a, key, MOUSE_CALLBACK);
        }
    } else if matches!(n, DRAG | DRAG_V) {
        f.declare_method(p, "<init>", DRAG_INIT);
        f.declare_method(p, "getNeededLocation", "(II)I");
        f.declare_method(p, "positionForMouseEvent", "(Ljava/awt/event/MouseEvent;)I");
        if n == DRAG_V {
            f.super_class = Some(DRAG.into());
            return;
        }
        f.declare_field(FINAL | SYNTHETIC, "this$0", DIV_TYPE);
        for key in ["offset", "minX", "maxX", "initialX"] {
            f.declare_field(0, key, "I");
        }
        f.declare_method(p, "isValid", "()Z");
        for key in ["continueDrag", "completeDrag"] {
            for d in ["(II)V", MOUSE_CALLBACK] {
                f.declare_method(p, key, d);
            }
        }
    } else {
        f.declare_field(FINAL | SYNTHETIC, "this$0", BASIC_TYPE);
        f.declare_method(a, "<init>", SET_BASIC);
        if n == FOCUS {
            f.super_class = Some("java/awt/event/FocusAdapter".into());
            for key in ["focusGained", "focusLost"] {
                f.declare_method(a, key, "(Ljava/awt/event/FocusEvent;)V");
            }
        } else if n == PROPERTY {
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            f.declare_method(a, "propertyChange", EVENT);
        } else {
            f.interfaces.push("java/awt/event/ActionListener".into());
            f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        }
    }
}
