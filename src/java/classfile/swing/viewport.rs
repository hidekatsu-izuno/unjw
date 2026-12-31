use super::*;
pub(crate) const VIEW: &str = "javax/swing/JViewport";
pub(crate) const RESIZE: &str = "javax/swing/JViewport$ViewListener";
pub(crate) const LAYOUT: &str = "javax/swing/ViewportLayout";
pub(crate) const GET_VIEW: &str = "()Ljava/awt/Component;";
pub(crate) const SET_VIEW: &str = "(Ljava/awt/Component;)V";
pub(crate) const GET_SIZE: &str = "()Ljava/awt/Dimension;";
pub(crate) const SET_SIZE: &str = "(Ljava/awt/Dimension;)V";
pub(crate) const GET_POINT: &str = "()Ljava/awt/Point;";
pub(crate) const SET_POINT: &str = "(Ljava/awt/Point;)V";
pub(crate) const VIEW_TYPE: &str = "Ljavax/swing/JViewport;";
pub(crate) const HANDLER: &str = "Ljavax/swing/JViewport$ViewListener;";
pub(crate) const RESIZE_INIT: &str = "(Ljavax/swing/JViewport;)V";
pub(crate) const CREATE: &str = "()Ljavax/swing/JViewport$ViewListener;";
pub(crate) const GET_LAYOUT: &str = "()Ljava/awt/LayoutManager;";
pub(crate) const VIEW_UI: &str = "(Ljavax/swing/plaf/ViewportUI;)V";
pub(crate) const GET_RECT: &str = "()Ljava/awt/Rectangle;";
pub(crate) fn binding(name: &str) -> bool {
    matches!(name, VIEW | RESIZE | LAYOUT)
}
pub(super) fn declare(f: &mut ClassFile, name: &str) {
    if name == LAYOUT {
        f.interfaces.extend([
            "java/awt/LayoutManager".into(),
            "java/io/Serializable".into(),
        ]);
        for (k, d) in [
            ("<init>", "()V"),
            (
                "addLayoutComponent",
                "(Ljava/lang/String;Ljava/awt/Component;)V",
            ),
            ("removeLayoutComponent", SET_VIEW),
            ("layoutContainer", "(Ljava/awt/Container;)V"),
            (
                "preferredLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            ),
            (
                "minimumLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            ),
        ] {
            f.declare_method(PUBLIC | NATIVE, k, d);
        }
        return;
    }
    if name == RESIZE {
        f.interfaces.push("java/lang/Runnable".into());
        f.declare_method(PUBLIC | NATIVE, "run", "()V");
        f.super_class = Some("java/awt/event/ComponentAdapter".into());
        f.interfaces.push("java/io/Serializable".into());
        f.declare_field(0, "viewport", VIEW_TYPE);
        f.declare_method(PROTECTED | NATIVE, "<init>", RESIZE_INIT);
        f.declare_method(
            PUBLIC | NATIVE,
            "componentResized",
            "(Ljava/awt/event/ComponentEvent;)V",
        );
        return;
    }
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces.push("javax/accessibility/Accessible".into());
    for (i, k) in [
        "SIMPLE_SCROLL_MODE",
        "BLIT_SCROLL_MODE",
        "BACKINGSTORE_SCROLL_MODE",
    ]
    .into_iter()
    .enumerate()
    {
        let index = f.pool.entries.len() as u16;
        f.pool.entries.push(Constant::Number(Number::Int(i as i32)));
        f.declare_field(PUBLIC | STATIC | FINAL, k, "I");
        f.fields.last_mut().unwrap().constant = Some(index);
    }
    for k in ["isViewSizeSet", "backingStore", "scrollUnderway"] {
        f.declare_field(PROTECTED, k, "Z");
    }
    f.declare_field(PROTECTED, "lastPaintPosition", "Ljava/awt/Point;");
    f.declare_field(
        PROTECTED | TRANSIENT,
        "backingStoreImage",
        "Ljava/awt/Image;",
    );
    f.declare_field(PRIVATE, "scrollMode", "I");
    f.declare_field(PRIVATE, "viewChanged", "Z");
    f.declare_field(PRIVATE, "hasHadValidView", "Z");
    f.declare_field(0, "viewListener", HANDLER);
    f.declare_field(
        PRIVATE | TRANSIENT,
        "changeEvent",
        "Ljavax/swing/event/ChangeEvent;",
    );
    f.declare_method(
        PUBLIC | NATIVE | BRIDGE | SYNTHETIC,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
    for (k, d) in [
        ("<init>", "()V"),
        ("getUI", "()Ljavax/swing/plaf/ViewportUI;"),
        ("setUI", VIEW_UI),
        ("updateUI", "()V"),
        ("getUIClassID", "()Ljava/lang/String;"),
        ("remove", SET_VIEW),
        ("scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
        ("isOptimizedDrawingEnabled", "()Z"),
        ("reshape", "(IIII)V"),
        ("setScrollMode", "(I)V"),
        ("getScrollMode", "()I"),
        ("isBackingStoreEnabled", "()Z"),
        ("setBackingStoreEnabled", "(Z)V"),
        ("getView", GET_VIEW),
        ("setView", SET_VIEW),
        ("getViewSize", GET_SIZE),
        ("setViewSize", SET_SIZE),
        ("getViewPosition", GET_POINT),
        ("setViewPosition", SET_POINT),
        ("getViewRect", GET_RECT),
        ("getExtentSize", GET_SIZE),
        ("setExtentSize", SET_SIZE),
        (
            "toViewCoordinates",
            "(Ljava/awt/Dimension;)Ljava/awt/Dimension;",
        ),
        ("toViewCoordinates", "(Ljava/awt/Point;)Ljava/awt/Point;"),
        ("addChangeListener", "(Ljavax/swing/event/ChangeListener;)V"),
        (
            "removeChangeListener",
            "(Ljavax/swing/event/ChangeListener;)V",
        ),
        (
            "getChangeListeners",
            "()[Ljavax/swing/event/ChangeListener;",
        ),
        ("repaint", "(JIIII)V"),
        ("paint", "(Ljava/awt/Graphics;)V"),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for (k, d) in [
        ("setBorder", "(Ljavax/swing/border/Border;)V"),
        ("getInsets", "()Ljava/awt/Insets;"),
        ("getInsets", "(Ljava/awt/Insets;)Ljava/awt/Insets;"),
    ] {
        f.declare_method(PUBLIC | FINAL | NATIVE, k, d);
    }
    for (k, d) in [
        ("addImpl", "(Ljava/awt/Component;Ljava/lang/Object;I)V"),
        ("isPaintingOrigin", "()Z"),
        (
            "computeBlit",
            "(IILjava/awt/Point;Ljava/awt/Point;Ljava/awt/Dimension;Ljava/awt/Rectangle;)Z",
        ),
        ("createViewListener", CREATE),
        ("createLayoutManager", GET_LAYOUT),
        ("fireStateChanged", "()V"),
        (
            "firePropertyChange",
            "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
        ),
        ("paramString", "()Ljava/lang/String;"),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
}
