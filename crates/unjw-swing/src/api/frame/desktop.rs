pub mod actions;
pub mod icon;
use super::*;
pub const NESTED: &str = "javax/swing/JDesktopPane$EnclosingSelection";
pub const PANE_REF: &str = "Ljavax/swing/JDesktopPane;";
pub const INIT_NESTED: &str = "(Ljavax/swing/JDesktopPane;)V";
pub const WEAK_REF: &str = "Ljava/lang/ref/WeakReference;";
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicDesktopPaneUI$Handler";
pub const UI_CTOR: &str = "(Ljavax/swing/plaf/basic/BasicDesktopPaneUI;)V";
pub const UI_TYPE: &str = "Ljavax/swing/plaf/basic/BasicDesktopPaneUI;";
pub const PCL: &str = "Ljava/beans/PropertyChangeListener;";
pub const CREATE_PCL: &str = "()Ljava/beans/PropertyChangeListener;";
pub const SIZE: &str = "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;";
pub const PANE: &str = "javax/swing/JDesktopPane";
pub const ICON: &str = "javax/swing/JInternalFrame$JDesktopIcon";
pub const MANAGER: &str = "javax/swing/DefaultDesktopManager";
pub const DEFAULT: &str = "javax/swing/plaf/basic/BasicDesktopPaneUI$BasicDesktopManager";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicDesktopPaneUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthDesktopPaneUI";
pub const UI: &str = "javax/swing/plaf/DesktopPaneUI";
pub const TYPE: &str = "Ljavax/swing/JInternalFrame;";
pub const ARG: &str = "(Ljavax/swing/JInternalFrame;)V";
pub const GET: &str = "()Ljavax/swing/JInternalFrame;";
pub const ALL: &str = "()[Ljavax/swing/JInternalFrame;";
pub const GET_PANE: &str = "()Ljavax/swing/JDesktopPane;";
pub const GET_ICON: &str = "()Ljavax/swing/JInternalFrame$JDesktopIcon;";
pub const ICON_TYPE: &str = "Ljavax/swing/JInternalFrame$JDesktopIcon;";
pub const MANAGER_TYPE: &str = "Ljavax/swing/DesktopManager;";
pub const GET_MANAGER: &str = "()Ljavax/swing/DesktopManager;";
pub const SET_MANAGER: &str = "(Ljavax/swing/DesktopManager;)V";
pub const GET_UI: &str = "()Ljavax/swing/plaf/DesktopPaneUI;";
pub const SET_UI: &str = "(Ljavax/swing/plaf/DesktopPaneUI;)V";
pub const INSTALL: &str = "(Ljavax/swing/JComponent;)V";
pub const KIND: &str = "(Ljava/awt/Component;)I";
pub const ARRAY: &str = "[Ljavax/swing/JInternalFrame;";
pub const NEXT: &str = "(Ljavax/swing/JInternalFrame;Z)Ljavax/swing/JInternalFrame;";
pub const MOVE: &str = "(Ljava/awt/Component;)V";
pub const FRAME_METHODS: &[(&str, &str)] = &[
    ("getNormalBounds", "()Ljava/awt/Rectangle;"),
    ("setNormalBounds", "(Ljava/awt/Rectangle;)V"),
    ("getDesktopPane", GET_PANE),
    ("getDesktopIcon", GET_ICON),
    (
        "setDesktopIcon",
        "(Ljavax/swing/JInternalFrame$JDesktopIcon;)V",
    ),
    ("moveToFront", "()V"),
    ("moveToBack", "()V"),
    ("toFront", "()V"),
    ("toBack", "()V"),
    ("getLayer", "()I"),
    ("setLayer", "(I)V"),
    ("setLayer", "(Ljava/lang/Integer;)V"),
];
pub fn binding(n: &str) -> bool {
    icon::binding(n)
        || actions::binding(n)
        || matches!(
            n,
            NESTED | PANE | ICON | MANAGER | DEFAULT | BASIC | SYNTH | HANDLER
        )
}
pub(super) fn frame(f: &mut Definition) {
    f.declare_field(PROTECTED, "desktopIcon", ICON_TYPE);
    f.declare_field(PRIVATE, "normalBounds", "Ljava/awt/Rectangle;");
    for &(k, d) in FRAME_METHODS {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) -> bool {
    if icon::binding(n) {
        icon::declare(f, n);
        return true;
    }
    if actions::binding(n) {
        actions::declare(f, n);
        return true;
    }
    if matches!(n, BASIC | SYNTH) {
        actions::declare(f, n);
    }
    let a = PUBLIC | NATIVE;
    match n {
        NESTED => {
            f.access = FINAL;
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            f.declare_field(PRIVATE, "desktop", PANE_REF);
            f.declare_method(NATIVE, "<init>", INIT_NESTED);
            f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
        }
        PANE => {
            f.interfaces.push("javax/accessibility/Accessible".into());
            f.declare_field(PRIVATE, "enclosingFrame", TYPE);
            f.declare_field(PRIVATE, "enclosingSelection", PCL);
            f.declare_field(PRIVATE, "suspendedSelection", WEAK_REF);
            f.declare_method(NATIVE, "updateNestedSelection", "(Z)V");
            f.declare_method(a, "addNotify", "()V");
            f.declare_method(a, "removeNotify", "()V");
            f.declare_method(PROTECTED | NATIVE, "paramString", "()Ljava/lang/String;");
            f.super_class = Some(layers::LAYERS.into());
            f.declare_field(PRIVATE, "selectedFrame", TYPE);
            f.declare_field(PRIVATE, "dragMode", "I");
            f.declare_field(PRIVATE, "desktopManager", MANAGER_TYPE);
            f.declare_field(PRIVATE, "framesCache", ARRAY);
            f.declare_field(PRIVATE, "componentOrderCheckingEnabled", "Z");
            for (k, d) in [
                ("<init>", "()V"),
                ("getUIClassID", "()Ljava/lang/String;"),
                ("getUI", GET_UI),
                ("setUI", SET_UI),
                ("updateUI", "()V"),
                ("getDragMode", "()I"),
                ("setDragMode", "(I)V"),
                ("getDesktopManager", GET_MANAGER),
                ("setDesktopManager", SET_MANAGER),
                ("getAllFrames", ALL),
                ("getAllFramesInLayer", "(I)[Ljavax/swing/JInternalFrame;"),
                ("getSelectedFrame", GET),
                ("setSelectedFrame", ARG),
                ("selectFrame", "(Z)Ljavax/swing/JInternalFrame;"),
                ("remove", "(I)V"),
                ("remove", MOVE),
                ("removeAll", "()V"),
                ("setComponentZOrder", "(Ljava/awt/Component;I)V"),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(
                a | BRIDGE | SYNTHETIC,
                "getUI",
                "()Ljavax/swing/plaf/ComponentUI;",
            );
            f.declare_method(
                PROTECTED | NATIVE,
                "addImpl",
                "(Ljava/awt/Component;Ljava/lang/Object;I)V",
            );
            f.declare_method(PRIVATE | STATIC | NATIVE, "componentKind", KIND);
            f.declare_method(PRIVATE | NATIVE, "getNextFrame", NEXT);
            f.declare_method(
                NATIVE,
                "getNextFrame",
                "(Ljavax/swing/JInternalFrame;)Ljavax/swing/JInternalFrame;",
            );
            f.declare_method(NATIVE, "setComponentOrderCheckingEnabled", "(Z)V");
        }
        ICON => {
            f.super_class = Some(component::COMPONENT.into());
            f.interfaces.push("javax/accessibility/Accessible".into());
            f.declare_field(PRIVATE, "internalFrame", TYPE);
            for (k, d) in [
                ("<init>", ARG),
                ("getInternalFrame", GET),
                ("setInternalFrame", ARG),
                ("getDesktopPane", GET_PANE),
                ("getUIClassID", "()Ljava/lang/String;"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        HANDLER => {
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            f.declare_field(PRIVATE, "this$0", UI_TYPE);
            f.declare_method(a, "<init>", UI_CTOR);
            f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
        }
        SYNTH | BASIC => {
            f.super_class = Some(if n == BASIC { UI } else { BASIC }.into());
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a | STATIC, "createUI", laf::GET_UI);
            if n == BASIC {
                f.declare_field(PROTECTED, "desktop", "Ljavax/swing/JDesktopPane;");
                f.declare_field(PROTECTED, "desktopManager", MANAGER_TYPE);
                for k in ["installUI", "uninstallUI"] {
                    f.declare_method(a, k, INSTALL);
                }
                f.declare_field(PRIVATE, "pcl", PCL);
                f.declare_method(
                    PROTECTED | NATIVE,
                    "createPropertyChangeListener",
                    CREATE_PCL,
                );
                for k in ["getMaximumSize", "getMinimumSize", "getPreferredSize"] {
                    f.declare_method(a, k, SIZE);
                }
                for k in [
                    "installDesktopManager",
                    "uninstallDesktopManager",
                    "installListeners",
                    "uninstallListeners",
                    "installDefaults",
                    "uninstallDefaults",
                ] {
                    f.declare_method(PROTECTED | NATIVE, k, "()V");
                }
            }
        }
        DEFAULT => {
            f.super_class = Some(MANAGER.into());
            f.interfaces.push("javax/swing/plaf/UIResource".into());
            f.declare_method(a, "<init>", "()V");
        }
        MANAGER => {
            f.interfaces.push("javax/swing/DesktopManager".into());
            f.declare_field(PRIVATE, "outline", "Z");
            f.declare_field(PRIVATE, "pending", "Ljava/awt/Rectangle;");
            for (k, d) in [
                (
                    "getBoundsForIconOf",
                    "(Ljavax/swing/JInternalFrame;)Ljava/awt/Rectangle;",
                ),
                (
                    "getPreviousBounds",
                    "(Ljavax/swing/JInternalFrame;)Ljava/awt/Rectangle;",
                ),
                (
                    "setPreviousBounds",
                    "(Ljavax/swing/JInternalFrame;Ljava/awt/Rectangle;)V",
                ),
                ("wasIcon", "(Ljavax/swing/JInternalFrame;)Z"),
                (
                    "setWasIcon",
                    "(Ljavax/swing/JInternalFrame;Ljava/lang/Boolean;)V",
                ),
            ] {
                f.declare_method(PROTECTED | NATIVE, k, d);
            }
            f.declare_method(PROTECTED | NATIVE, "removeIconFor", ARG);
            f.interfaces.push("java/io/Serializable".into());
            f.declare_method(a, "<init>", "()V");
            for op in [
                "open",
                "close",
                "maximize",
                "minimize",
                "iconify",
                "deiconify",
                "activate",
                "deactivate",
            ] {
                f.declare_method(a, &format!("{op}Frame"), ARG);
            }
            for (k, d) in [
                ("beginDraggingFrame", INSTALL),
                ("dragFrame", "(Ljavax/swing/JComponent;II)V"),
                ("endDraggingFrame", INSTALL),
                ("beginResizingFrame", "(Ljavax/swing/JComponent;I)V"),
                ("resizeFrame", "(Ljavax/swing/JComponent;IIII)V"),
                ("endResizingFrame", INSTALL),
                ("setBoundsForFrame", "(Ljavax/swing/JComponent;IIII)V"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        _ => return false,
    }
    true
}
