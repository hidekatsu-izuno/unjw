//! Basic and Metal toolbar delegates and their listeners.
use super::*;
use toolbar::{BASIC, METAL};
pub const WINDOW: &str = "javax/swing/plaf/basic/BasicToolBarUI$DragWindow";
pub const WINDOW_TYPE: &str = "Ljavax/swing/plaf/basic/BasicToolBarUI$DragWindow;";
pub const FRAME: &str = "javax/swing/plaf/basic/BasicToolBarUI$FrameListener";
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicToolBarUI$Handler";
pub const DOCK: &str = "javax/swing/plaf/basic/BasicToolBarUI$DockingListener";
pub const CONTAINER: &str = "javax/swing/plaf/basic/BasicToolBarUI$ToolBarContListener";
pub const FOCUS: &str = "javax/swing/plaf/basic/BasicToolBarUI$ToolBarFocusListener";
pub const PROP: &str = "javax/swing/plaf/basic/BasicToolBarUI$PropertyListener";
pub const ACTION: &str = "javax/swing/plaf/basic/BasicToolBarUI$Actions";
pub const MD: &str = "javax/swing/plaf/metal/MetalToolBarUI$MetalDockingListener";
pub const MC: &str = "javax/swing/plaf/metal/MetalToolBarUI$MetalContainerListener";
pub const MP: &str = "javax/swing/plaf/metal/MetalToolBarUI$MetalRolloverListener";
pub const OWNER: &str = "Ljavax/swing/plaf/basic/BasicToolBarUI;";
pub const BAR: &str = "Ljavax/swing/JToolBar;";
pub const MENU: &str = "Ljavax/swing/JMenuBar;";
pub const SCAN: &str = "(Ljavax/swing/JComponent;Ljava/lang/Class;)Ljava/lang/Object;";
pub const TOUCH: &str = "(Ljavax/swing/JMenuBar;)Z";
pub const PAIR: &str = "(Ljavax/swing/JMenuBar;Ljavax/swing/JToolBar;)Z";
pub const FIND: &str = "(Ljavax/swing/JComponent;)Ljavax/swing/JComponent;";
pub const COLOR: &str = "Ljava/awt/Color;";
pub const COMP: &str = "(Ljava/awt/Component;)V";
pub const FLOAT: &str = "(Ljavax/swing/JToolBar;)Ljavax/swing/RootPaneContainer;";
pub const BORDER: &str = "Ljavax/swing/border/Border;";
pub const CREATE: &str = "()Ljavax/swing/border/Border;";
pub const GET: &str = "(Ljavax/swing/AbstractButton;)Ljavax/swing/border/Border;";
pub const MAP: &str = "Ljava/util/HashMap;";
pub const HANDLER_TYPE: &str = "Ljavax/swing/plaf/basic/BasicToolBarUI$Handler;";
pub const LISTENERS: &[(&str, &str, &str)] = &[
    (
        "dockingListener",
        "createDockingListener",
        "Ljavax/swing/event/MouseInputListener;",
    ),
    (
        "propertyListener",
        "createPropertyListener",
        "Ljava/beans/PropertyChangeListener;",
    ),
    (
        "toolBarContListener",
        "createToolBarContListener",
        "Ljava/awt/event/ContainerListener;",
    ),
    (
        "toolBarFocusListener",
        "createToolBarFocusListener",
        "Ljava/awt/event/FocusListener;",
    ),
    (
        "contListener",
        "createContainerListener",
        "Ljava/awt/event/ContainerListener;",
    ),
    (
        "rolloverListener",
        "createRolloverListener",
        "Ljava/beans/PropertyChangeListener;",
    ),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        FRAME | WINDOW | HANDLER | DOCK | CONTAINER | FOCUS | PROP | ACTION | MD | MC | MP
    )
}
pub fn handles(n: &str, _: &str) -> bool {
    binding(n) || matches!(n, BASIC | METAL)
}
pub fn ctor(n: &str) -> &'static str {
    match n {
        MD => "(Ljavax/swing/plaf/metal/MetalToolBarUI;Ljavax/swing/JToolBar;)V",
        MC | MP => "(Ljavax/swing/plaf/metal/MetalToolBarUI;)V",
        DOCK => "(Ljavax/swing/plaf/basic/BasicToolBarUI;Ljavax/swing/JToolBar;)V",
        _ => "(Ljavax/swing/plaf/basic/BasicToolBarUI;)V",
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == WINDOW {
        f.super_class = Some("java/awt/Window".into());
        f.declare_field(FINAL, "delegate", OWNER);
        f.declare_field(0, "orientation", "I");
        f.declare_field(0, "offset", "Ljava/awt/Point;");
        f.declare_field(0, "borderColor", COLOR);
        f.declare_method(
            NATIVE,
            "<init>",
            "(Ljavax/swing/plaf/basic/BasicToolBarUI;Ljava/awt/Window;)V",
        );
        for (key, d) in [
            ("getOrientation", "()I"),
            ("setOrientation", "(I)V"),
            ("getOffset", "()Ljava/awt/Point;"),
            ("setOffset", "(Ljava/awt/Point;)V"),
            ("getBorderColor", "()Ljava/awt/Color;"),
            ("setBorderColor", "(Ljava/awt/Color;)V"),
            ("paint", "(Ljava/awt/Graphics;)V"),
            ("getInsets", "()Ljava/awt/Insets;"),
        ] {
            f.declare_method(a, key, d);
        }
        return;
    }
    if n == FRAME {
        f.super_class = Some("java/awt/event/WindowAdapter".into());
        f.declare_field(FINAL, "delegate", OWNER);
        f.declare_method(PROTECTED | NATIVE, "<init>", ctor(n));
        f.declare_method(a, "windowClosing", "(Ljava/awt/event/WindowEvent;)V");
        return;
    }
    if n == ACTION {
        f.super_class = Some(action::ACTION.into());
        f.declare_field(PRIVATE, "direction", "I");
        f.declare_method(a, "<init>", "(Ljava/lang/String;I)V");
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        return;
    }
    f.declare_method(
        if matches!(n, DOCK | MD) {
            a
        } else {
            PROTECTED | NATIVE
        },
        "<init>",
        ctor(n),
    );
    if matches!(n, MD | MC | MP) {
        f.super_class = Some(
            match n {
                MD => DOCK,
                MC => CONTAINER,
                _ => PROP,
            }
            .into(),
        );
        if n == MD {
            f.declare_field(PRIVATE, "pressedInBumps", "Z");
            for k in ["mousePressed", "mouseDragged"] {
                f.declare_method(a, k, button_ui::MOUSE);
            }
        }
        return;
    }
    f.declare_field(FINAL | PROTECTED, "owner", OWNER);
    if matches!(n, DOCK | HANDLER) {
        f.interfaces
            .push("javax/swing/event/MouseInputListener".into());
        f.declare_field(PROTECTED, "toolBar", BAR);
        f.declare_field(PROTECTED, "isDragging", "Z");
        f.declare_field(PROTECTED, "origin", "Ljava/awt/Point;");
        for k in [
            "mousePressed",
            "mouseReleased",
            "mouseMoved",
            "mouseClicked",
            "mouseDragged",
            "mouseEntered",
            "mouseExited",
        ] {
            f.declare_method(a, k, button_ui::MOUSE);
        }
    }
    if matches!(n, CONTAINER | HANDLER) {
        f.interfaces.push("java/awt/event/ContainerListener".into());
        for k in ["componentAdded", "componentRemoved"] {
            f.declare_method(a, k, "(Ljava/awt/event/ContainerEvent;)V");
        }
    }
    if matches!(n, FOCUS | HANDLER) {
        f.interfaces.push("java/awt/event/FocusListener".into());
        for k in ["focusGained", "focusLost"] {
            f.declare_method(a, k, button_ui::FOCUS);
        }
    }
    if matches!(n, PROP | HANDLER) {
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
        f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !matches!(n, BASIC | METAL) {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    for k in ["installUI", "uninstallUI"] {
        f.declare_method(a, k, button_ui::UI_ARG);
    }
    for k in ["installListeners", "uninstallListeners"] {
        f.declare_method(p, k, "()V");
    }
    for k in ["createRolloverBorder", "createNonRolloverBorder"] {
        f.declare_method(p, k, CREATE);
    }
    f.declare_method(p, "setBorderToNonRollover", COMP);
    for (i, &(key, factory, ty)) in LISTENERS.iter().enumerate() {
        if (i < 4) == (n == BASIC) {
            f.declare_field(PROTECTED, key, ty);
        }
        if (i < 4) == (n == BASIC) || i == 0 {
            f.declare_method(p, factory, &format!("(){ty}"));
        }
    }
    if n == METAL {
        f.declare_field(PRIVATE | STATIC, "components", "Ljava/util/ArrayList;");
        f.declare_field(PRIVATE, "lastMenuBar", MENU);
        f.declare_field(PRIVATE | STATIC, "nonRolloverBorder", BORDER);
        for (key, d) in [
            ("register", button_ui::UI_ARG),
            ("unregister", button_ui::UI_ARG),
            ("findRegisteredComponentOfType", SCAN),
            ("doesMenuBarBorderToolBar", TOUCH),
            ("borders", PAIR),
            ("gradientPartner", FIND),
        ] {
            f.declare_method(STATIC | NATIVE, key, d);
        }
        f.declare_method(
            PRIVATE | NATIVE,
            "setLastMenuBar",
            "(Ljavax/swing/JMenuBar;)V",
        );
        f.declare_method(p, "setDragOffset", "(Ljava/awt/Point;)V");
        f.declare_method(a, "update", button_ui::PAINT);
        return;
    }
    f.declare_field(PROTECTED, "dragWindow", WINDOW_TYPE);
    f.declare_method(
        p,
        "createDragWindow",
        "(Ljavax/swing/JToolBar;)Ljavax/swing/plaf/basic/BasicToolBarUI$DragWindow;",
    );
    f.declare_method(
        p,
        "createFrameListener",
        "()Ljava/awt/event/WindowListener;",
    );
    f.declare_method(p, "paintDragWindow", "(Ljava/awt/Graphics;)V");
    f.interfaces.push("javax/swing/SwingConstants".into());
    for (key, ty) in [
        ("toolBar", BAR),
        ("focusedCompIndex", "I"),
        ("constraintBeforeFloating", "Ljava/lang/String;"),
        ("upKey", "Ljavax/swing/KeyStroke;"),
        ("downKey", "Ljavax/swing/KeyStroke;"),
        ("leftKey", "Ljavax/swing/KeyStroke;"),
        ("rightKey", "Ljavax/swing/KeyStroke;"),
    ] {
        f.declare_field(PROTECTED, key, ty);
    }
    for key in [
        "dockingColor",
        "floatingColor",
        "dockingBorderColor",
        "floatingBorderColor",
    ] {
        f.declare_field(PROTECTED, key, COLOR);
    }
    for (key, ty) in [
        ("handler", HANDLER_TYPE),
        ("rolloverBorders", "Z"),
        ("floating", "Z"),
        ("floatingX", "I"),
        ("floatingY", "I"),
        ("borderTable", MAP),
        ("rolloverTable", MAP),
        ("rolloverBorder", BORDER),
        ("nonRolloverBorder", BORDER),
    ] {
        f.declare_field(PRIVATE, key, ty);
    }
    for (k, d) in [
        ("setOrientation", "(I)V"),
        ("setRolloverBorders", "(Z)V"),
        ("isRolloverBorders", "()Z"),
        ("isFloating", "()Z"),
        ("setFloatingLocation", "(II)V"),
        ("setFloating", "(ZLjava/awt/Point;)V"),
        ("canDock", "(Ljava/awt/Component;Ljava/awt/Point;)Z"),
        ("getDockingColor", "()Ljava/awt/Color;"),
        ("getFloatingColor", "()Ljava/awt/Color;"),
        ("setDockingColor", "(Ljava/awt/Color;)V"),
        ("setFloatingColor", "(Ljava/awt/Color;)V"),
    ] {
        f.declare_method(a, k, d);
    }
    for k in [
        "installDefaults",
        "uninstallDefaults",
        "installComponents",
        "uninstallComponents",
        "installKeyboardActions",
        "uninstallKeyboardActions",
    ] {
        f.declare_method(p, k, "()V");
    }
    for k in [
        "installRolloverBorders",
        "installNonRolloverBorders",
        "installNormalBorders",
    ] {
        f.declare_method(p, k, button_ui::UI_ARG);
    }
    for k in ["setBorderToRollover", "setBorderToNormal"] {
        f.declare_method(p, k, COMP);
    }
    for k in ["getRolloverBorder", "getNonRolloverBorder"] {
        f.declare_method(p, k, GET);
    }
    for k in ["floatAt", "dragTo"] {
        f.declare_method(p, k, "(Ljava/awt/Point;Ljava/awt/Point;)V");
    }
    f.declare_method(p, "navigateFocusedComp", "(I)V");
    f.declare_method(p, "createFloatingWindow", FLOAT);
    f.declare_method(
        p,
        "createFloatingFrame",
        "(Ljavax/swing/JToolBar;)Ljavax/swing/JFrame;",
    );
}
