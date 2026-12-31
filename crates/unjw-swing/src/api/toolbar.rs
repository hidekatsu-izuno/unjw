//! JToolBar, its sizing separator and the orientation-sensitive layout.
use super::*;
pub const BAR: &str = "javax/swing/JToolBar";
pub const SEP: &str = "javax/swing/JToolBar$Separator";
pub const LAYOUT: &str = "javax/swing/JToolBar$DefaultToolBarLayout";
pub const UI: &str = "javax/swing/plaf/ToolBarUI";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicToolBarUI";
pub const METAL: &str = "javax/swing/plaf/metal/MetalToolBarUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthToolBarUI";
pub const BASIC_SEP: &str = "javax/swing/plaf/basic/BasicToolBarSeparatorUI";
pub const READ_UI: &str = "()Ljavax/swing/plaf/ToolBarUI;";
pub const WRITE_UI: &str = "(Ljavax/swing/plaf/ToolBarUI;)V";
pub const DIM: &str = "Ljava/awt/Dimension;";
pub const SIZE: &str = "()Ljava/awt/Dimension;";
pub const SET_SIZE: &str = "(Ljava/awt/Dimension;)V";
pub const ADD: &str = "(Ljava/awt/Component;Ljava/lang/Object;I)V";
pub const ACTION_BUTTON: &str = "(Ljavax/swing/Action;)Ljavax/swing/JButton;";
pub const TOOL_LAYOUT: &str = "(Ljavax/swing/JToolBar;I)V";
pub const SET_LAYOUT: &str = "(Ljava/awt/LayoutManager;)V";
pub const MARGIN: &str = "Ljava/awt/Insets;";
pub const ACCESS: &str = "javax/swing/JToolBar$AccessibleJToolBar";
pub fn binding(name: &str) -> bool {
    matches!(name, BAR | SEP | LAYOUT)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if name == LAYOUT {
        f.interfaces.extend(
            [
                "java/awt/LayoutManager2",
                "java/io/Serializable",
                "java/beans/PropertyChangeListener",
                "javax/swing/plaf/UIResource",
            ]
            .map(String::from),
        );
        f.declare_field(PRIVATE, "lm", "Ljavax/swing/BoxLayout;");
        f.declare_method(NATIVE, "<init>", TOOL_LAYOUT);
        f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
        for &(k, d) in size::LAYOUT_METHODS {
            f.declare_method(a, k, d);
        }
        return;
    }
    f.declare_method(a, "getUIClassID", "()Ljava/lang/String;");
    f.declare_method(a, "<init>", "()V");
    if name == SEP {
        f.super_class = Some(component::SEPARATOR.into());
        f.declare_field(PRIVATE, "separatorSize", DIM);
        f.declare_method(a, "<init>", SET_SIZE);
        f.declare_method(a, "setSeparatorSize", SET_SIZE);
        for k in [
            "getSeparatorSize",
            "getMinimumSize",
            "getMaximumSize",
            "getPreferredSize",
        ] {
            f.declare_method(a, k, SIZE);
        }
        return;
    }
    f.super_class = Some(component::COMPONENT.into());
    f.declare_method(
        PRIVATE | STATIC | NATIVE,
        "isToolBarSeparator",
        "(Ljava/awt/Component;)Z",
    );
    f.declare_method(
        PRIVATE | STATIC | NATIVE,
        "newSize",
        "(II)Ljava/awt/Dimension;",
    );
    f.interfaces.extend(
        [
            "javax/swing/SwingConstants",
            "javax/accessibility/Accessible",
        ]
        .map(String::from),
    );
    for (k, d) in [
        ("orientation", "I"),
        ("floatable", "Z"),
        ("paintBorder", "Z"),
        ("margin", MARGIN),
    ] {
        f.declare_field(PRIVATE, k, d);
    }
    for (k, d) in [
        ("<init>", "(I)V"),
        ("<init>", "(Ljava/lang/String;)V"),
        ("<init>", "(Ljava/lang/String;I)V"),
        ("getUI", READ_UI),
        ("setUI", WRITE_UI),
        ("updateUI", "()V"),
        ("getComponentIndex", "(Ljava/awt/Component;)I"),
        ("getComponentAtIndex", "(I)Ljava/awt/Component;"),
        ("getMargin", "()Ljava/awt/Insets;"),
        ("setMargin", "(Ljava/awt/Insets;)V"),
        ("getOrientation", "()I"),
        ("setOrientation", "(I)V"),
        ("isFloatable", "()Z"),
        ("setFloatable", "(Z)V"),
        ("isBorderPainted", "()Z"),
        ("setBorderPainted", "(Z)V"),
        ("isRollover", "()Z"),
        ("setRollover", "(Z)V"),
        ("addSeparator", "()V"),
        ("addSeparator", SET_SIZE),
        ("add", ACTION_BUTTON),
        ("setLayout", SET_LAYOUT),
    ] {
        f.declare_method(a, k, d);
    }
    f.declare_method(
        a | BRIDGE | SYNTHETIC,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
    f.declare_method(p, "paintBorder", "(Ljava/awt/Graphics;)V");
    f.declare_method(p, "addImpl", ADD);
    f.declare_method(p, "createActionComponent", ACTION_BUTTON);
    f.declare_method(
        p,
        "createActionChangeListener",
        "(Ljavax/swing/JButton;)Ljava/beans/PropertyChangeListener;",
    );
}
