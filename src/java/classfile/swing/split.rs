use super::*;
pub(crate) const FRAME: &str = "javax/swing/plaf/basic/BasicBorders$SplitPaneBorder";
pub(crate) const COLOR_TYPE: &str = "Ljava/awt/Color;";
pub(crate) const FRAME_INIT: &str = "(Ljava/awt/Color;Ljava/awt/Color;)V";
pub(crate) const PANE: &str = "javax/swing/JSplitPane";
pub(crate) const UI: &str = "javax/swing/plaf/SplitPaneUI";
pub(crate) const BASIC: &str = "javax/swing/plaf/basic/BasicSplitPaneUI";
pub(crate) const METAL: &str = "javax/swing/plaf/metal/MetalSplitPaneUI";
pub(crate) const SYNTH: &str = "javax/swing/plaf/synth/SynthSplitPaneUI";
pub(crate) const DIVIDER: &str = "javax/swing/plaf/basic/BasicSplitPaneDivider";
pub(crate) const METAL_DIVIDER: &str = "javax/swing/plaf/metal/MetalSplitPaneDivider";
pub(crate) const SYNTH_DIVIDER: &str = "javax/swing/plaf/synth/SynthSplitPaneDivider";
pub(crate) const LAYOUT: &str =
    "javax/swing/plaf/basic/BasicSplitPaneUI$BasicHorizontalLayoutManager";
pub(crate) const COMPONENT_TYPE: &str = "Ljava/awt/Component;";
pub(crate) const GET: &str = "()Ljava/awt/Component;";
pub(crate) const PUT: &str = "(Ljava/awt/Component;)V";
pub(crate) const READ_UI: &str = "()Ljavax/swing/plaf/SplitPaneUI;";
pub(crate) const WRITE_UI: &str = "(Ljavax/swing/plaf/SplitPaneUI;)V";
pub(crate) const GET_DIVIDER: &str = "()Ljavax/swing/plaf/basic/BasicSplitPaneDivider;";
pub(crate) const DIV_TYPE: &str = "Ljavax/swing/plaf/basic/BasicSplitPaneDivider;";
pub(crate) const PANE_TYPE: &str = "Ljavax/swing/JSplitPane;";
pub(crate) const GET_PANE: &str = "()Ljavax/swing/JSplitPane;";
pub(crate) const SET_BASIC: &str = "(Ljavax/swing/plaf/basic/BasicSplitPaneUI;)V";
pub(crate) const BASIC_TYPE: &str = "Ljavax/swing/plaf/basic/BasicSplitPaneUI;";
pub(crate) const PROPS: [(&str, &str, &str, &str); 7] = [
    ("Orientation", "orientation", "I", "ORIENTATION_PROPERTY"),
    (
        "ContinuousLayout",
        "continuousLayout",
        "Z",
        "CONTINUOUS_LAYOUT_PROPERTY",
    ),
    ("DividerSize", "dividerSize", "I", "DIVIDER_SIZE_PROPERTY"),
    (
        "OneTouchExpandable",
        "oneTouchExpandable",
        "Z",
        "ONE_TOUCH_EXPANDABLE_PROPERTY",
    ),
    (
        "LastDividerLocation",
        "lastDividerLocation",
        "I",
        "LAST_DIVIDER_LOCATION_PROPERTY",
    ),
    (
        "DividerLocation",
        "dividerLocation",
        "I",
        "DIVIDER_LOCATION_PROPERTY",
    ),
    (
        "ResizeWeight",
        "resizeWeight",
        "D",
        "RESIZE_WEIGHT_PROPERTY",
    ),
];
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        FRAME | PANE | DIVIDER | METAL_DIVIDER | SYNTH_DIVIDER | LAYOUT
    )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == FRAME {
        f.interfaces.extend([
            "javax/swing/border/Border".into(),
            "javax/swing/plaf/UIResource".into(),
        ]);
        for field in ["highlight", "shadow"] {
            f.declare_field(PROTECTED, field, COLOR_TYPE);
        }
        f.declare_method(a, "<init>", FRAME_INIT);
        f.declare_method(
            a,
            "getBorderInsets",
            "(Ljava/awt/Component;)Ljava/awt/Insets;",
        );
        f.declare_method(
            a,
            "paintBorder",
            "(Ljava/awt/Component;Ljava/awt/Graphics;IIII)V",
        );
        f.declare_method(a, "isBorderOpaque", "()Z");
        return;
    }
    if name == LAYOUT {
        f.interfaces.push("java/awt/LayoutManager".into());
        f.declare_field(0, "ui", BASIC_TYPE);
        for (k, d) in [
            (
                "addLayoutComponent",
                "(Ljava/lang/String;Ljava/awt/Component;)V",
            ),
            ("removeLayoutComponent", PUT),
            (
                "minimumLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            ),
            (
                "preferredLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            ),
            ("layoutContainer", "(Ljava/awt/Container;)V"),
        ] {
            f.declare_method(a, k, d);
        }
        return;
    }
    if name != PANE {
        f.declare_method(a, "<init>", SET_BASIC);
        if name != DIVIDER {
            f.super_class = Some(DIVIDER.into());
            return;
        }
        f.super_class = Some("java/awt/Container".into());
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
        f.declare_field(PROTECTED, "splitPaneUI", BASIC_TYPE);
        f.declare_field(PROTECTED, "splitPane", PANE_TYPE);
        f.declare_field(PROTECTED, "dividerSize", "I");
        f.declare_field(PRIVATE, "border", "Ljavax/swing/border/Border;");
        for (k, d) in [
            (
                "getBasicSplitPaneUI",
                "()Ljavax/swing/plaf/basic/BasicSplitPaneUI;",
            ),
            ("setBasicSplitPaneUI", SET_BASIC),
            ("getDividerSize", "()I"),
            ("setDividerSize", "(I)V"),
            ("getBorder", "()Ljavax/swing/border/Border;"),
            ("setBorder", "(Ljavax/swing/border/Border;)V"),
            ("getPreferredSize", "()Ljava/awt/Dimension;"),
            ("getMinimumSize", "()Ljava/awt/Dimension;"),
            ("propertyChange", "(Ljava/beans/PropertyChangeEvent;)V"),
        ] {
            f.declare_method(a, k, d);
        }
        return;
    }
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces.push("javax/accessibility/Accessible".into());
    for (i, k) in ["VERTICAL_SPLIT", "HORIZONTAL_SPLIT"]
        .into_iter()
        .enumerate()
    {
        let id = f.pool.entries.len() as u16;
        f.pool.entries.push(Constant::Number(Number::Int(i as i32)));
        f.declare_field(PUBLIC | STATIC | FINAL, k, "I");
        f.fields.last_mut().unwrap().constant = Some(id);
    }
    for name in ["LEFT", "RIGHT", "TOP", "BOTTOM", "DIVIDER"] {
        string_constant(f, PUBLIC, name, &name.to_ascii_lowercase());
    }
    for (prop, name, ty, constant) in PROPS {
        string_constant(f, PUBLIC, constant, name);
        f.declare_field(
            if matches!(name, "dividerLocation" | "resizeWeight") {
                PRIVATE
            } else {
                PROTECTED
            },
            name,
            ty,
        );
        f.declare_method(
            a,
            &format!("{}{prop}", if ty == "Z" { "is" } else { "get" }),
            &format!("(){ty}"),
        );
        f.declare_method(a, &format!("set{prop}"), &format!("({ty})V"));
    }
    for name in ["leftComponent", "rightComponent"] {
        f.declare_field(PROTECTED, name, COMPONENT_TYPE);
    }
    f.declare_field(PRIVATE, "dividerSizeSet", "Z");
    for prop in ["Left", "Right", "Top", "Bottom"] {
        f.declare_method(a, &format!("get{prop}Component"), GET);
        f.declare_method(a, &format!("set{prop}Component"), PUT);
    }
    for d in [
        "()V",
        "(I)V",
        "(IZ)V",
        "(ILjava/awt/Component;Ljava/awt/Component;)V",
        "(IZLjava/awt/Component;Ljava/awt/Component;)V",
    ] {
        f.declare_method(a, "<init>", d);
    }
    for (k, d) in [
        ("getUI", READ_UI),
        ("setUI", WRITE_UI),
        ("updateUI", "()V"),
        ("getUIClassID", "()Ljava/lang/String;"),
        ("setEnabled", "(Z)V"),
        (
            "setComponentOrientation",
            "(Ljava/awt/ComponentOrientation;)V",
        ),
        ("resetToPreferredSizes", "()V"),
        ("setDividerLocation", "(D)V"),
        ("getMinimumDividerLocation", "()I"),
        ("getMaximumDividerLocation", "()I"),
        ("remove", PUT),
        ("remove", "(I)V"),
        ("removeAll", "()V"),
        ("isValidateRoot", "()Z"),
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
    f.declare_method(
        PROTECTED | NATIVE,
        "paintChildren",
        "(Ljava/awt/Graphics;)V",
    );
}
pub(super) fn declare_ui(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    f.declare_method(a, "createDefaultDivider", GET_DIVIDER);
    if name != BASIC {
        return;
    }
    f.declare_field(PROTECTED, "splitPane", PANE_TYPE);
    f.declare_field(PROTECTED, "divider", DIV_TYPE);
    f.declare_field(PRIVATE, "reset", "Z");
    for &(k, d) in laf::delegate_methods(UI).unwrap() {
        f.declare_method(a, k, d);
    }
    for (k, d) in [
        ("getSplitPane", GET_PANE),
        ("getDivider", GET_DIVIDER),
        ("installUI", "(Ljavax/swing/JComponent;)V"),
        ("uninstallUI", "(Ljavax/swing/JComponent;)V"),
        (
            "getPreferredSize",
            "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
        ),
        (
            "getMinimumSize",
            "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
        ),
        (
            "getMaximumSize",
            "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
        ),
    ] {
        f.declare_method(a, k, d);
    }
}
