use super::*;
pub const LAYER: &str = "javax/swing/JLayer";
pub const UI: &str = "javax/swing/plaf/LayerUI";
pub const GLASS: &str = "javax/swing/JLayer$DefaultLayerGlassPane";
pub const CONTROLLER: &str = "javax/swing/JLayer$LayerEventController";
pub const SCROLL: &str = "javax/swing/Scrollable";
pub const CTL: &str = "Ljavax/swing/JLayer$LayerEventController;";
pub const T_UI: &str = "Ljavax/swing/plaf/LayerUI;";
pub const T_VIEW: &str = "Ljava/awt/Component;";
pub const T_GLASS: &str = "Ljavax/swing/JPanel;";
pub const SET_GLASS: &str = "(Ljavax/swing/JPanel;)V";
pub const GET_GLASS: &str = "()Ljavax/swing/JPanel;";
pub const SET_VIEW: &str = "(Ljava/awt/Component;)V";
pub const GET_VIEW: &str = "()Ljava/awt/Component;";
pub const SET_UI: &str = "(Ljavax/swing/plaf/LayerUI;)V";
pub const GET_UI: &str = "()Ljavax/swing/plaf/LayerUI;";
pub const INIT: &str = "(Ljava/awt/Component;Ljavax/swing/plaf/LayerUI;)V";
pub const GRAPHICS: &str = "(Ljava/awt/Graphics;)V";
pub const IMAGE: &str = "(Ljava/awt/Image;IIIII)Z";
pub const UI_IMAGE: &str = "(Ljava/awt/Image;IIIIILjavax/swing/JLayer;)Z";
pub const UI_IMMEDIATE: &str = "(IIIILjavax/swing/JLayer;)V";
pub const SIZE: &str = "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;";
pub const INSTALL: &str = "(Ljavax/swing/JComponent;)V";
pub const ONE: &str = "(Ljavax/swing/JLayer;)V";
pub const CHANGE: &str = "(Ljava/beans/PropertyChangeEvent;Ljavax/swing/JLayer;)V";
pub const DISPATCH: &str = "(Ljava/awt/AWTEvent;Ljavax/swing/JLayer;)V";
pub const SUPPORT: &str = "Ljava/beans/PropertyChangeSupport;";
pub const PCL: &str = "(Ljava/beans/PropertyChangeListener;)V";
pub const FIRE: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
pub const PROCESS: &[(&str, &str)] = &[
    ("Focus", "Focus"),
    ("Mouse", "Mouse"),
    ("MouseMotion", "Mouse"),
    ("MouseWheel", "MouseWheel"),
    ("Key", "Key"),
    ("Component", "Component"),
    ("InputMethod", "InputMethod"),
    ("Hierarchy", "Hierarchy"),
    ("HierarchyBounds", "Hierarchy"),
];
pub fn process(kind: &str, ty: &str) -> (String, String) {
    (
        format!("process{kind}Event"),
        format!("(Ljava/awt/event/{ty}Event;Ljavax/swing/JLayer;)V"),
    )
}
pub fn binding(n: &str) -> bool {
    matches!(n, LAYER | UI | GLASS | CONTROLLER)
}
pub(super) fn declare(f: &mut Definition, n: &str) -> bool {
    let a = PUBLIC | NATIVE;
    match n {
        LAYER => {
            f.access |= FINAL;
            f.signature = Some(concat!(
                "<V:Ljava/awt/Component;>Ljavax/swing/JComponent;",
                "Ljavax/swing/Scrollable;Ljava/beans/PropertyChangeListener;Ljavax/accessibility/Accessible;"
            ).into());
            f.super_class = Some(component::COMPONENT.into());
            for i in [
                SCROLL,
                "java/beans/PropertyChangeListener",
                "javax/accessibility/Accessible",
            ] {
                f.interfaces.push(i.into());
            }
            f.declare_field(PRIVATE | STATIC | FINAL, "eventController", CTL);
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            for (k, d) in [
                ("view", T_VIEW),
                ("layerUI", T_UI),
                ("glassPane", T_GLASS),
                ("eventMask", "J"),
                ("isPaintCalling", "Z"),
                ("isPaintImmediatelyCalling", "Z"),
                ("isImageUpdateCalling", "Z"),
            ] {
                f.declare_field(PRIVATE, k, d);
            }
            for (k, d) in [
                ("<init>", "()V"),
                ("<init>", SET_VIEW),
                ("<init>", INIT),
                ("getView", GET_VIEW),
                ("setView", SET_VIEW),
                ("getUI", GET_UI),
                ("setUI", SET_UI),
                ("updateUI", "()V"),
                ("getGlassPane", GET_GLASS),
                ("setGlassPane", SET_GLASS),
                ("createGlassPane", GET_GLASS),
                ("setLayout", "(Ljava/awt/LayoutManager;)V"),
                ("setBorder", "(Ljavax/swing/border/Border;)V"),
                ("getBorder", "()Ljavax/swing/border/Border;"),
                ("remove", SET_VIEW),
                ("removeAll", "()V"),
                ("paintImmediately", "(IIII)V"),
                ("imageUpdate", IMAGE),
                ("paint", GRAPHICS),
                ("isOptimizedDrawingEnabled", "()Z"),
                ("propertyChange", "(Ljava/beans/PropertyChangeEvent;)V"),
                ("getLayerEventMask", "()J"),
                ("setLayerEventMask", "(J)V"),
                (
                    "getPreferredScrollableViewportSize",
                    "()Ljava/awt/Dimension;",
                ),
                ("getScrollableBlockIncrement", "(Ljava/awt/Rectangle;II)I"),
                ("getScrollableUnitIncrement", "(Ljava/awt/Rectangle;II)I"),
                ("getScrollableTracksViewportHeight", "()Z"),
                ("getScrollableTracksViewportWidth", "()Z"),
                ("doLayout", "()V"),
                ("addNotify", "()V"),
                ("removeNotify", "()V"),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(
                a | BRIDGE | SYNTHETIC,
                "getUI",
                "()Ljavax/swing/plaf/ComponentUI;",
            );
            for (k, d) in [
                ("addImpl", "(Ljava/awt/Component;Ljava/lang/Object;I)V"),
                ("isPaintingOrigin", "()Z"),
                ("paintComponent", GRAPHICS),
                ("paintBorder", GRAPHICS),
            ] {
                f.declare_method(PROTECTED | NATIVE, k, d);
            }
        }
        UI => {
            f.super_class = Some(laf::UI.into());
            f.signature = Some(
                "<V:Ljava/awt/Component;>Ljavax/swing/plaf/ComponentUI;Ljava/io/Serializable;"
                    .into(),
            );
            f.interfaces.push("java/io/Serializable".into());
            f.declare_field(PRIVATE | FINAL, "propertyChangeSupport", SUPPORT);
            for (k, d) in [
                ("<init>", "()V"),
                ("paint", "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V"),
                ("eventDispatched", DISPATCH),
                ("updateUI", ONE),
                ("installUI", INSTALL),
                ("uninstallUI", INSTALL),
                ("addPropertyChangeListener", PCL),
                ("removePropertyChangeListener", PCL),
                (
                    "addPropertyChangeListener",
                    "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V",
                ),
                (
                    "removePropertyChangeListener",
                    "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V",
                ),
                (
                    "getPropertyChangeListeners",
                    "()[Ljava/beans/PropertyChangeListener;",
                ),
                (
                    "getPropertyChangeListeners",
                    "(Ljava/lang/String;)[Ljava/beans/PropertyChangeListener;",
                ),
                ("applyPropertyChange", CHANGE),
                ("getBaseline", "(Ljavax/swing/JComponent;II)I"),
                (
                    "getBaselineResizeBehavior",
                    "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;",
                ),
                ("doLayout", ONE),
                ("getPreferredSize", SIZE),
                ("getMinimumSize", SIZE),
                ("getMaximumSize", SIZE),
                ("paintImmediately", UI_IMMEDIATE),
                ("imageUpdate", UI_IMAGE),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(PROTECTED | NATIVE, "firePropertyChange", FIRE);
            for &(kind, ty) in PROCESS {
                let (k, d) = process(kind, ty);
                f.declare_method(PROTECTED | NATIVE, &k, &d);
            }
        }
        GLASS => {
            f.super_class = Some(component::PANEL.into());
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a, "contains", "(II)Z");
        }
        CONTROLLER => {
            f.interfaces.push("java/awt/event/AWTEventListener".into());
            f.declare_field(PRIVATE, "layerMaskList", "Ljava/util/ArrayList;");
            f.declare_field(PRIVATE, "currentEventMask", "J");
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a, "eventDispatched", "(Ljava/awt/AWTEvent;)V");
            f.declare_method(NATIVE, "updateAWTEventListener", "(JJ)V");
        }
        _ => return false,
    }
    true
}
