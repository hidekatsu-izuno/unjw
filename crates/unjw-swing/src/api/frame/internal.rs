//! Internal-frame delegate declarations and public extension points.
use super::{desktop as desk, *};
pub mod title;
pub const MENU: &str = "javax/swing/plaf/basic/BasicInternalFrameUI$SystemMenuAction";
pub const MENU_INIT: &str = "(Ljava/lang/String;)V";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicInternalFrameUI";
pub const METAL: &str = "javax/swing/plaf/metal/MetalInternalFrameUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthInternalFrameUI";
pub const BASE: &str = "javax/swing/plaf/InternalFrameUI";
pub const BORDER: &str = "javax/swing/plaf/basic/BasicInternalFrameUI$BorderListener";
pub const OBSERVE: &str = "javax/swing/plaf/basic/BasicInternalFrameUI$BasicInternalFrameListener";
pub const COMPONENT: &str = "javax/swing/plaf/basic/BasicInternalFrameUI$ComponentHandler";
pub const PROPERTY: &str =
    "javax/swing/plaf/basic/BasicInternalFrameUI$InternalFramePropertyChangeListener";
pub const LAYOUT: &str = "javax/swing/plaf/basic/BasicInternalFrameUI$InternalFrameLayout";
pub const GLASS: &str = "javax/swing/plaf/basic/BasicInternalFrameUI$GlassPaneDispatcher";
pub const TYPE: &str = "Ljavax/swing/plaf/basic/BasicInternalFrameUI;";
pub const INIT: &str = "(Ljavax/swing/plaf/basic/BasicInternalFrameUI;)V";
pub const PANE: &str = "Ljavax/swing/JComponent;";
pub const READ_PANE: &str = "()Ljavax/swing/JComponent;";
pub const CREATE_PANE: &str = "(Ljavax/swing/JInternalFrame;)Ljavax/swing/JComponent;";
pub const CREATE_BORDER: &str =
    "(Ljavax/swing/JInternalFrame;)Ljavax/swing/event/MouseInputAdapter;";
pub const REPLACE: &str = "(Ljavax/swing/JComponent;Ljavax/swing/JComponent;)V";
pub const MOUSE_TYPE: &str = "Ljavax/swing/event/MouseInputAdapter;";
pub const COMPONENT_TYPE: &str = "Ljava/awt/event/ComponentListener;";
pub const GLASS_TYPE: &str = "Ljavax/swing/event/MouseInputListener;";
pub const PROP: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub const LAYOUT_TYPE: &str = "Ljava/awt/LayoutManager;";
pub const GET_LAYOUT: &str = "()Ljava/awt/LayoutManager;";
pub const FRAME_LISTENER: &str = "Ljavax/swing/event/InternalFrameListener;";
pub const PANES: [(&str, &str); 4] = [
    ("northPane", "NorthPane"),
    ("southPane", "SouthPane"),
    ("eastPane", "EastPane"),
    ("westPane", "WestPane"),
];
pub const MANAGEMENT: [&str; 7] = [
    "closeFrame",
    "maximizeFrame",
    "minimizeFrame",
    "iconifyFrame",
    "deiconifyFrame",
    "activateFrame",
    "deactivateFrame",
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        BASIC | METAL | SYNTH | BORDER | OBSERVE | COMPONENT | PROPERTY | LAYOUT | GLASS | MENU
    ) || title::binding(n)
}
pub(super) fn layout(f: &mut Definition) {
    f.interfaces.push("java/awt/LayoutManager".into());
    for (k, d) in [
        (
            "addLayoutComponent",
            "(Ljava/lang/String;Ljava/awt/Component;)V",
        ),
        ("removeLayoutComponent", "(Ljava/awt/Component;)V"),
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
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == MENU {
        f.super_class = Some(action::ACTION.into());
        f.declare_method(NATIVE, "<init>", MENU_INIT);
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        f.declare_method(a, "accept", "(Ljava/lang/Object;)Z");
        return;
    }
    if title::binding(n) {
        return title::declare(f, n);
    }
    if !matches!(n, BASIC | METAL | SYNTH) {
        f.declare_field(FINAL | SYNTHETIC, "this$0", TYPE);
        f.declare_method(
            if matches!(n, LAYOUT | PROPERTY) { a } else { p },
            "<init>",
            INIT,
        );
        match n {
            BORDER | GLASS => {
                if n == BORDER {
                    f.super_class = Some(menu::INPUT_ADAPTER.into());
                    f.interfaces.push("javax/swing/SwingConstants".into());
                    f.declare_field(PROTECTED | FINAL, "RESIZE_NONE", "I");
                    for k in [
                        "startX",
                        "startY",
                        "resizeDir",
                        "startWidth",
                        "startHeight",
                        "originX",
                        "originY",
                    ] {
                        f.declare_field(PRIVATE, k, "I");
                    }
                    f.declare_field(PRIVATE, "dragging", "Z");
                } else {
                    f.interfaces
                        .push("javax/swing/event/MouseInputListener".into());
                }
                for k in [
                    "mousePressed",
                    "mouseReleased",
                    "mouseEntered",
                    "mouseExited",
                    "mouseMoved",
                    "mouseClicked",
                    "mouseDragged",
                ] {
                    f.declare_method(a, k, "(Ljava/awt/event/MouseEvent;)V");
                }
            }
            OBSERVE => {
                f.interfaces.push(OBSERVER.into());
                for (_, k) in KINDS {
                    f.declare_method(a, k, CALLBACK);
                }
            }
            COMPONENT => {
                f.interfaces.push("java/awt/event/ComponentListener".into());
                for k in [
                    "componentHidden",
                    "componentShown",
                    "componentResized",
                    "componentMoved",
                ] {
                    f.declare_method(a, k, "(Ljava/awt/event/ComponentEvent;)V");
                }
            }
            PROPERTY => {
                f.interfaces
                    .push("java/beans/PropertyChangeListener".into());
                f.declare_method(a, "propertyChange", PROP);
            }
            LAYOUT => layout(f),
            _ => unreachable!(),
        }
        return;
    }
    f.super_class = Some(if n == BASIC { BASE } else { BASIC }.into());
    f.declare_method(if n == SYNTH { p } else { a }, "<init>", desk::ARG);
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    f.declare_method(a, "installUI", desk::INSTALL);
    if n == SYNTH {
        super::super::synth_views::extend(f, n);
        f.methods
            .iter_mut()
            .find(|m| m.name == "installDefaults")
            .unwrap()
            .access = a;
        f.declare_method(p, "createNorthPane", CREATE_PANE);
        f.declare_method(
            p,
            "createComponentListener",
            "()Ljava/awt/event/ComponentListener;",
        );
        f.declare_method(p, "uninstallComponents", "()V");
        return;
    }
    f.declare_method(a, "uninstallUI", desk::INSTALL);
    f.declare_method(p, "createBorderListener", CREATE_BORDER);
    if n == METAL {
        f.declare_field(PROTECTED | STATIC, "IS_PALETTE", "Ljava/lang/String;");
        f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
        f.declare_method(p, "createNorthPane", CREATE_PANE);
        f.declare_method(a, "setPalette", "(Z)V");
        for k in [
            "installListeners",
            "uninstallListeners",
            "installKeyboardActions",
            "uninstallKeyboardActions",
            "uninstallComponents",
        ] {
            f.declare_method(p, k, "()V");
        }
        return;
    }
    for (k, t) in [
        ("frame", desk::TYPE),
        ("borderListener", MOUSE_TYPE),
        ("propertyChangeListener", desk::PCL),
        ("internalFrameLayout", LAYOUT_TYPE),
        ("componentListener", COMPONENT_TYPE),
        ("glassPaneDispatcher", GLASS_TYPE),
        ("titlePane", title::TYPE),
        ("openMenuKey", "Ljavax/swing/KeyStroke;"),
    ] {
        f.declare_field(PROTECTED, k, t);
    }
    f.declare_field(PRIVATE, "observedParent", "Ljava/awt/Container;");
    f.declare_method(NATIVE, "watchParent", "(Ljava/awt/Container;)V");
    f.declare_method(NATIVE, "activateKeyboardActions", "()V");
    f.declare_field(0, "internalFrameListener", FRAME_LISTENER);
    f.declare_field(0, "fallbackManager", desk::MANAGER_TYPE);
    for (k, s) in PANES {
        f.declare_field(PROTECTED, k, PANE);
        f.declare_method(p, &format!("create{s}"), CREATE_PANE);
        f.declare_method(a, &format!("get{s}"), READ_PANE);
        f.declare_method(a, &format!("set{s}"), desk::INSTALL);
    }
    for k in ["KeyBindingActive", "KeyBindingRegistered"] {
        f.declare_field(PRIVATE, k, "Z");
        f.declare_method(
            (if k == "KeyBindingActive" { a } else { p }) | FINAL,
            &format!("is{k}"),
            "()Z",
        );
        f.declare_method(p | FINAL, &format!("set{k}"), "(Z)V");
    }
    for k in [
        "installDefaults",
        "installListeners",
        "installKeyboardActions",
        "installComponents",
        "uninstallDefaults",
        "uninstallListeners",
        "uninstallComponents",
        "uninstallKeyboardActions",
        "createInternalFrameListener",
        "setupMenuOpenKey",
        "setupMenuCloseKey",
    ] {
        f.declare_method(p, k, "()V");
    }
    for (k, d) in [
        ("createLayoutManager", GET_LAYOUT),
        ("createPropertyChangeListener", desk::CREATE_PCL),
        (
            "createComponentListener",
            "()Ljava/awt/event/ComponentListener;",
        ),
        (
            "createGlassPaneDispatcher",
            "()Ljavax/swing/event/MouseInputListener;",
        ),
        ("getDesktopManager", desk::GET_MANAGER),
        ("createDesktopManager", desk::GET_MANAGER),
        ("replacePane", REPLACE),
        ("installMouseHandlers", desk::INSTALL),
        ("deinstallMouseHandlers", desk::INSTALL),
    ] {
        f.declare_method(p, k, d);
    }
    for k in MANAGEMENT {
        f.declare_method(p, k, desk::ARG);
    }
    for k in ["getMinimumSize", "getPreferredSize", "getMaximumSize"] {
        f.declare_method(a, k, desk::SIZE);
    }
}
