use super::*;
pub const ROOT: &str = "javax/swing/JRootPane";
pub const ROOT_LAYOUT: &str = "javax/swing/JRootPane$RootLayout";
pub const ROUTE_MENUS: &str =
    "(Ljava/awt/Component;Ljava/awt/event/KeyEvent;Ljavax/swing/KeyStroke;Z)Z";
pub const MENU: &str = "javax/swing/JMenuBar";
pub const GET_ROOT: &str = "()Ljavax/swing/JRootPane;";
pub const FIND_ROOT: &str = "(Ljava/awt/Component;)Ljavax/swing/JRootPane;";
pub const PARTS: [(&str, &str, &str); 5] = [
    ("ContentPane", "contentPane", "Ljava/awt/Container;"),
    ("LayeredPane", "layeredPane", "Ljavax/swing/JLayeredPane;"),
    ("GlassPane", "glassPane", "Ljava/awt/Component;"),
    ("MenuBar", "menuBar", "Ljavax/swing/JMenuBar;"),
    ("DefaultButton", "defaultButton", "Ljavax/swing/JButton;"),
];
pub(super) fn declare(f: &mut Definition, name: &str) {
    let access = PUBLIC | NATIVE;
    if name == ROOT_LAYOUT {
        f.interfaces.extend([
            "java/awt/LayoutManager2".into(),
            "java/io/Serializable".into(),
        ]);
        f.declare_field(0, "root", "Ljavax/swing/JRootPane;");
        f.declare_method(PROTECTED | NATIVE, "<init>", "(Ljavax/swing/JRootPane;)V");
        for (key, desc) in [
            ("layoutContainer", "(Ljava/awt/Container;)V"),
            ("invalidateLayout", "(Ljava/awt/Container;)V"),
            (
                "addLayoutComponent",
                "(Ljava/lang/String;Ljava/awt/Component;)V",
            ),
            (
                "addLayoutComponent",
                "(Ljava/awt/Component;Ljava/lang/Object;)V",
            ),
            ("removeLayoutComponent", "(Ljava/awt/Component;)V"),
            ("getLayoutAlignmentX", "(Ljava/awt/Container;)F"),
            ("getLayoutAlignmentY", "(Ljava/awt/Container;)F"),
            (
                "preferredLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            ),
            (
                "minimumLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            ),
            (
                "maximumLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            ),
        ] {
            f.declare_method(access, key, desc);
        }
        return;
    }
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces.push("javax/accessibility/Accessible".into());
    let ui = if name == ROOT {
        "RootPaneUI"
    } else {
        "MenuBarUI"
    };
    f.declare_method(access, "<init>", "()V");
    f.declare_method(access, "getUIClassID", "()Ljava/lang/String;");
    f.declare_method(access, "getUI", &format!("()Ljavax/swing/plaf/{ui};"));
    f.declare_method(
        access | BRIDGE | SYNTHETIC,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
    f.declare_method(access, "setUI", &format!("(Ljavax/swing/plaf/{ui};)V"));
    f.declare_method(access, "updateUI", "()V");
    if name == MENU {
        f.declare_field(PRIVATE | STATIC, "registeredBars", "Ljava/util/Vector;");
        f.declare_field(PRIVATE, "registrationRoot", "Ljava/awt/Container;");
        f.declare_method(STATIC | NATIVE, "routeMenus", ROUTE_MENUS);
        f.declare_method(access, "addNotify", "()V");
        f.declare_method(access, "removeNotify", "()V");
        f.declare_method(PROTECTED | NATIVE, "processKeyBinding", keyboard::BINDING);
        f.interfaces.push(menu::MENU.into());
        f.declare_field(
            PRIVATE,
            "selectionModel",
            "Ljavax/swing/SingleSelectionModel;",
        );
        f.declare_field(PRIVATE, "paintBorder", "Z");
        f.declare_field(PRIVATE, "margin", "Ljava/awt/Insets;");
        for (key, desc) in [
            ("getSelectionModel", "()Ljavax/swing/SingleSelectionModel;"),
            ("setSelectionModel", "(Ljavax/swing/SingleSelectionModel;)V"),
            ("add", "(Ljavax/swing/JMenu;)Ljavax/swing/JMenu;"),
            ("getMenu", "(I)Ljavax/swing/JMenu;"),
            ("getHelpMenu", "()Ljavax/swing/JMenu;"),
            ("setHelpMenu", "(Ljavax/swing/JMenu;)V"),
            ("getMenuCount", "()I"),
            ("getComponentAtIndex", "(I)Ljava/awt/Component;"),
            ("getComponentIndex", "(Ljava/awt/Component;)I"),
            ("setSelected", "(Ljava/awt/Component;)V"),
            ("isSelected", "()Z"),
            ("isBorderPainted", "()Z"),
            ("setBorderPainted", "(Z)V"),
            ("getMargin", "()Ljava/awt/Insets;"),
            ("setMargin", "(Ljava/awt/Insets;)V"),
            (
                "processMouseEvent",
                "(Ljava/awt/event/MouseEvent;[Ljavax/swing/MenuElement;Ljavax/swing/MenuSelectionManager;)V",
            ),
            (
                "processKeyEvent",
                "(Ljava/awt/event/KeyEvent;[Ljavax/swing/MenuElement;Ljavax/swing/MenuSelectionManager;)V",
            ),
            ("menuSelectionChanged", "(Z)V"),
            ("getSubElements", menu::GET_MENU),
            ("getComponent", "()Ljava/awt/Component;"),
        ] {
            f.declare_method(access, key, desc);
        }
        f.declare_method(PROTECTED | NATIVE, "paintBorder", "(Ljava/awt/Graphics;)V");
        return;
    }
    for (i, key) in [
        "NONE",
        "FRAME",
        "PLAIN_DIALOG",
        "INFORMATION_DIALOG",
        "ERROR_DIALOG",
        "COLOR_CHOOSER_DIALOG",
        "FILE_CHOOSER_DIALOG",
        "QUESTION_DIALOG",
        "WARNING_DIALOG",
    ]
    .into_iter()
    .enumerate()
    {
        let index = f.literal(Literal::Integer(i as i32));
        f.declare_field(PUBLIC | STATIC | FINAL, key, "I");
        f.fields.last_mut().unwrap().constant = Some(index);
    }
    for (prop, key, ty) in PARTS {
        f.declare_field(PROTECTED, key, ty);
        f.declare_method(access, &format!("get{prop}"), &format!("(){ty}"));
        f.declare_method(access, &format!("set{prop}"), &format!("({ty})V"));
        if prop.ends_with("Pane") {
            f.declare_method(
                PROTECTED | NATIVE,
                &format!("create{prop}"),
                &format!("(){ty}"),
            );
        }
    }
    f.declare_field(PRIVATE, "windowDecorationStyle", "I");
    f.declare_method(
        PROTECTED | NATIVE,
        "createRootLayout",
        "()Ljava/awt/LayoutManager;",
    );
    f.declare_method(
        PROTECTED | NATIVE,
        "addImpl",
        "(Ljava/awt/Component;Ljava/lang/Object;I)V",
    );
    for (key, desc) in [
        ("getJMenuBar", "()Ljavax/swing/JMenuBar;"),
        ("setJMenuBar", "(Ljavax/swing/JMenuBar;)V"),
        ("getWindowDecorationStyle", "()I"),
        ("setWindowDecorationStyle", "(I)V"),
        ("isValidateRoot", "()Z"),
        ("isOptimizedDrawingEnabled", "()Z"),
        ("setDoubleBuffered", "(Z)V"),
        ("addNotify", "()V"),
        ("removeNotify", "()V"),
    ] {
        f.declare_method(access, key, desc);
    }
}
