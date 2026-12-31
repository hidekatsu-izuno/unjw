//! Scroll pane, layout and UI-managed scrollbar declarations.
use super::*;
pub(crate) const PANE: &str = "javax/swing/JScrollPane";
pub(crate) const LAYOUT: &str = "javax/swing/ScrollPaneLayout";
pub(crate) const RESOURCE: &str = "javax/swing/ScrollPaneLayout$UIResource";
pub(crate) const BAR: &str = "javax/swing/JScrollPane$ScrollBar";
pub(crate) const ACCESS: &str = "javax/swing/JScrollPane$AccessibleJScrollPane";
pub(crate) const PANE_TYPE: &str = "Ljavax/swing/JScrollPane;";
pub(crate) const BAR_INIT: &str = "(Ljavax/swing/JScrollPane;I)V";
pub(crate) const SYNC: &str = "(Ljavax/swing/JScrollPane;)V";
pub(crate) const SINGLETON: &str = "(Ljava/awt/Component;Ljava/awt/Component;)Ljava/awt/Component;";
pub(crate) const GET_CORNER: &str = "(Ljava/lang/String;)Ljava/awt/Component;";
pub(crate) const SET_CORNER: &str = "(Ljava/lang/String;Ljava/awt/Component;)V";
pub(crate) const GET_BORDER: &str = "()Ljavax/swing/border/Border;";
pub(crate) const BORDER: &str = "Ljavax/swing/border/Border;";
pub(crate) const GET_VIEWPORT: &str = "()Ljavax/swing/JViewport;";
pub(crate) const GET_BAR: &str = "()Ljavax/swing/JScrollBar;";
pub(crate) const PANE_UI: &str = "(Ljavax/swing/plaf/ScrollPaneUI;)V";
pub(crate) const FIELDS: [(&str, &str, &str, &str); 9] = [
    ("viewport", "viewport", "Viewport", viewport::VIEW_TYPE),
    (
        "verticalScrollBar",
        "vsb",
        "VerticalScrollBar",
        "Ljavax/swing/JScrollBar;",
    ),
    (
        "horizontalScrollBar",
        "hsb",
        "HorizontalScrollBar",
        "Ljavax/swing/JScrollBar;",
    ),
    ("rowHeader", "rowHead", "RowHeader", viewport::VIEW_TYPE),
    (
        "columnHeader",
        "colHead",
        "ColumnHeader",
        viewport::VIEW_TYPE,
    ),
    ("lowerLeft", "lowerLeft", "", "Ljava/awt/Component;"),
    ("lowerRight", "lowerRight", "", "Ljava/awt/Component;"),
    ("upperLeft", "upperLeft", "", "Ljava/awt/Component;"),
    ("upperRight", "upperRight", "", "Ljava/awt/Component;"),
];
pub(crate) const POLICIES: [(&str, &str, &str, i32); 2] = [
    (
        "verticalScrollBarPolicy",
        "vsbPolicy",
        "VerticalScrollBarPolicy",
        20,
    ),
    (
        "horizontalScrollBarPolicy",
        "hsbPolicy",
        "HorizontalScrollBarPolicy",
        30,
    ),
];
pub(crate) fn binding(name: &str) -> bool {
    matches!(name, PANE | LAYOUT | RESOURCE | BAR)
}
pub(super) fn declare(f: &mut ClassFile, name: &str) {
    let public = PUBLIC | NATIVE;
    if name == RESOURCE || name == BAR {
        f.interfaces.push("javax/swing/plaf/UIResource".into());
        if name == RESOURCE {
            f.super_class = Some(LAYOUT.into());
            f.declare_method(public, "<init>", "()V");
        } else {
            f.super_class = Some(range_controls::SCROLL.into());
            f.declare_field(PRIVATE, "pane", PANE_TYPE);
            f.declare_method(public, "<init>", BAR_INIT);
            for (key, field) in [("Unit", "unitIncrementSet"), ("Block", "blockIncrementSet")] {
                f.declare_field(PRIVATE, field, "Z");
                f.declare_method(public, &format!("get{key}Increment"), "(I)I");
                f.declare_method(public, &format!("set{key}Increment"), "(I)V");
            }
        }
        return;
    }
    let pane = name == PANE;
    f.interfaces.push("javax/swing/ScrollPaneConstants".into());
    for (key, layout, suffix, ty) in FIELDS {
        f.declare_field(PROTECTED, if pane { key } else { layout }, ty);
        if !suffix.is_empty() {
            f.declare_method(public, &format!("get{suffix}"), &format!("(){ty}"));
            if pane {
                f.declare_method(public, &format!("set{suffix}"), &format!("({ty})V"));
            }
        }
    }
    for (key, layout, suffix, _) in POLICIES {
        f.declare_field(PROTECTED, if pane { key } else { layout }, "I");
        f.declare_method(public, &format!("get{suffix}"), "()I");
        f.declare_method(public, &format!("set{suffix}"), "(I)V");
    }
    f.declare_method(public, "<init>", "()V");
    f.declare_method(public, "getCorner", GET_CORNER);
    if !pane {
        f.interfaces.extend([
            "java/awt/LayoutManager".into(),
            "java/io/Serializable".into(),
        ]);
        f.declare_method(PROTECTED | NATIVE, "addSingletonComponent", SINGLETON);
        for (k, d) in [
            ("syncWithScrollPane", SYNC),
            ("addLayoutComponent", SET_CORNER),
            ("removeLayoutComponent", viewport::SET_VIEW),
            (
                "preferredLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            ),
            (
                "minimumLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            ),
            ("layoutContainer", "(Ljava/awt/Container;)V"),
            (
                "getViewportBorderBounds",
                "(Ljavax/swing/JScrollPane;)Ljava/awt/Rectangle;",
            ),
        ] {
            f.declare_method(public, k, d);
        }
        return;
    }
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces.push("javax/accessibility/Accessible".into());
    f.declare_field(PRIVATE, "viewportBorder", BORDER);
    f.declare_field(PRIVATE, "wheelScrollState", "Z");
    f.declare_method(PROTECTED | NATIVE, "createViewport", GET_VIEWPORT);
    f.declare_method(
        PUBLIC | NATIVE | BRIDGE | SYNTHETIC,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
    for (k, d) in [
        ("<init>", "(II)V"),
        ("<init>", viewport::SET_VIEW),
        ("<init>", "(Ljava/awt/Component;II)V"),
        ("getUI", "()Ljavax/swing/plaf/ScrollPaneUI;"),
        ("setUI", PANE_UI),
        ("updateUI", "()V"),
        ("getUIClassID", "()Ljava/lang/String;"),
        ("setLayout", "(Ljava/awt/LayoutManager;)V"),
        ("isValidateRoot", "()Z"),
        ("getViewportBorder", GET_BORDER),
        ("setViewportBorder", "(Ljavax/swing/border/Border;)V"),
        ("getViewportBorderBounds", viewport::GET_RECT),
        ("createHorizontalScrollBar", GET_BAR),
        ("createVerticalScrollBar", GET_BAR),
        ("setViewportView", viewport::SET_VIEW),
        ("setColumnHeaderView", viewport::SET_VIEW),
        ("setRowHeaderView", viewport::SET_VIEW),
        ("setCorner", SET_CORNER),
        (
            "setComponentOrientation",
            "(Ljava/awt/ComponentOrientation;)V",
        ),
        ("isWheelScrollingEnabled", "()Z"),
        ("setWheelScrollingEnabled", "(Z)V"),
    ] {
        f.declare_method(public, k, d);
    }
}
pub(crate) const BASIC: &str = "javax/swing/plaf/basic/BasicScrollPaneUI";
pub(crate) const HANDLER: &str = "javax/swing/plaf/basic/BasicScrollPaneUI$Handler";
pub(crate) const HANDLER_TYPE: &str = "Ljavax/swing/plaf/basic/BasicScrollPaneUI$Handler;";
pub(crate) const UI_TYPE: &str = "Ljavax/swing/plaf/basic/BasicScrollPaneUI;";
pub(crate) const PROPERTY: &str = "Ljava/beans/PropertyChangeListener;";
pub(crate) const CHANGE: &str = "Ljavax/swing/event/ChangeListener;";
pub(crate) const ATTACH: &str = "(Ljava/lang/Object;IZ)V";
pub(crate) const UPDATE: &str = "(Ljava/lang/Object;)V";
pub(crate) const FACTORIES: [(&str, &str); 4] = [
    ("viewportChangeListener", "createViewportChangeListener"),
    ("vsbChangeListener", "createVSBChangeListener"),
    ("hsbChangeListener", "createHSBChangeListener"),
    ("spPropertyChangeListener", "createPropertyChangeListener"),
];
pub(super) fn ui(f: &mut ClassFile) {
    f.declare_field(PROTECTED, "scrollpane", PANE_TYPE);
    f.declare_field(0, "handler", HANDLER_TYPE);
    f.declare_field(0, "syncState", "[I");
    for (i, (field, k)) in FACTORIES.into_iter().enumerate() {
        let ty = if i == 3 { PROPERTY } else { CHANGE };
        f.declare_field(PROTECTED, field, ty);
        f.declare_method(PROTECTED | NATIVE, k, &format!("(){ty}"));
    }
    for k in ["installUI", "uninstallUI"] {
        f.declare_method(PUBLIC | NATIVE, k, "(Ljavax/swing/JComponent;)V");
    }
    f.declare_method(PROTECTED | NATIVE, "installListeners", SYNC);
    f.declare_method(
        PROTECTED | NATIVE,
        "uninstallListeners",
        "(Ljavax/swing/JComponent;)V",
    );
    f.declare_method(PROTECTED | NATIVE, "syncScrollPaneWithViewport", "()V");
    f.declare_method(NATIVE, "attach", ATTACH);
    f.declare_method(NATIVE, "refreshScrollBars", "()V");
    f.declare_method(NATIVE, "updateScrollPosition", UPDATE);
}
pub(super) fn handler(f: &mut ClassFile) {
    f.interfaces.extend([
        "javax/swing/event/ChangeListener".into(),
        "java/beans/PropertyChangeListener".into(),
    ]);
    f.declare_field(0, "delegate", UI_TYPE);
    f.declare_method(
        PUBLIC | NATIVE,
        "stateChanged",
        "(Ljavax/swing/event/ChangeEvent;)V",
    );
    f.declare_method(
        PUBLIC | NATIVE,
        "propertyChange",
        "(Ljava/beans/PropertyChangeEvent;)V",
    );
}
