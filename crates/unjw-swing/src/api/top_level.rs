//! Swing top-level containers share root-pane, menu and transfer handling.
use super::*;
pub const FRAME: &str = "javax/swing/JFrame";
pub const DIALOG: &str = "javax/swing/JDialog";
pub const WINDOW: &str = "javax/swing/JWindow";
pub const APPLET: &str = "javax/swing/JApplet";
pub const HAS_TRANSFER: &str = "javax/swing/TransferHandler$HasGetTransferHandler";
pub const CONTEXT: &str = "Ljavax/accessibility/AccessibleContext;";
pub const ACCESS: &str = "()Ljavax/accessibility/AccessibleContext;";
pub const ROOT_REF: &str = "Ljavax/swing/JRootPane;";
pub const GET_ROOT: &str = "()Ljavax/swing/JRootPane;";
pub const SET_ROOT: &str = "(Ljavax/swing/JRootPane;)V";
pub const CHECK: &str = "rootPaneCheckingEnabled";
pub const SET_HANDLER: &str = "(Ljavax/swing/TransferHandler;)V";
pub const STRING: &str = "()Ljava/lang/String;";
pub const GRAPHICS: &str = "(Ljava/awt/Graphics;)V";
pub const CONFIG: &str = "Ljava/awt/GraphicsConfiguration;";
pub const EVENT: &str = "(Ljava/awt/event/WindowEvent;)V";
pub const WINDOWS: [(&str, &str, &str, &str); 4] = [
    (
        FRAME,
        "java/awt/Frame",
        "frameInit",
        "javax/swing/JFrame$AccessibleJFrame",
    ),
    (
        DIALOG,
        "java/awt/Dialog",
        "dialogInit",
        "javax/swing/JDialog$AccessibleJDialog",
    ),
    (
        WINDOW,
        "java/awt/Window",
        "windowInit",
        "javax/swing/JWindow$AccessibleJWindow",
    ),
    (
        APPLET,
        "java/applet/Applet",
        "appletInit",
        "javax/swing/JApplet$AccessibleJApplet",
    ),
];
pub fn info(n: &str) -> Option<(&'static str, &'static str, &'static str, &'static str)> {
    WINDOWS
        .into_iter()
        .find(|&(owner, _, _, context)| n == owner || n == context)
}
pub fn binding(n: &str) -> bool {
    info(n).is_some()
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == HAS_TRANSFER {
        f.access = ABSTRACT | INTERFACE;
        f.declare_method(PUBLIC | ABSTRACT, "getTransferHandler", transfer::GET);
        return;
    }
    let (owner, parent, init, context) = info(n).unwrap();
    let closable = matches!(owner, FRAME | DIALOG);
    if n == context {
        f.super_class = Some(context_parent(owner).0.into());
        f.declare_field(PRIVATE, "host", &format!("L{owner};"));
        f.declare_method(p, "<init>", &format!("(L{owner};)V"));
        if owner != APPLET {
            f.declare_method(
                a,
                "getAccessibleRole",
                "()Ljavax/accessibility/AccessibleRole;",
            );
        }
        if closable {
            f.declare_method(a, "getAccessibleName", STRING);
            f.declare_method(
                a,
                "getAccessibleStateSet",
                "()Ljavax/accessibility/AccessibleStateSet;",
            );
        }
        return;
    }
    f.super_class = Some(parent.into());
    for ty in [
        "javax/accessibility/Accessible",
        "javax/swing/RootPaneContainer",
        HAS_TRANSFER,
    ] {
        f.interfaces.push(ty.into());
    }
    f.declare_field(PROTECTED, "rootPane", ROOT_REF);
    f.declare_field(PROTECTED, CHECK, "Z");
    f.declare_field(PROTECTED, "accessibleContext", CONTEXT);
    f.declare_field(PRIVATE, "transferHandler", transfer::HANDLER_TYPE);
    f.declare_method(a, "<init>", "()V");
    f.declare_method(if n == APPLET { PRIVATE | NATIVE } else { p }, init, "()V");
    if closable {
        f.interfaces.push(frame::CLOSE.into());
        f.declare_field(PRIVATE, "defaultCloseOperation", "I");
        f.declare_field(PRIVATE | STATIC, "decorated", "Z");
        f.declare_method(p, "processWindowEvent", EVENT);
        f.declare_method(a, "getDefaultCloseOperation", "()I");
        f.declare_method(a, "setDefaultCloseOperation", "(I)V");
        f.declare_method(a | STATIC, "setDefaultLookAndFeelDecorated", "(Z)V");
        f.declare_method(a | STATIC, "isDefaultLookAndFeelDecorated", "()Z");
    }
    match n {
        FRAME => {
            f.declare_method(a, "setIconImage", "(Ljava/awt/Image;)V");
            for args in [
                "Ljava/lang/String;".into(),
                CONFIG.to_owned(),
                format!("Ljava/lang/String;{CONFIG}"),
            ] {
                f.declare_method(a, "<init>", &format!("({args})V"));
            }
        }
        DIALOG => {
            for ty in ["Frame", "Dialog", "Window"] {
                let mode = if ty == "Window" {
                    "Ljava/awt/Dialog$ModalityType;"
                } else {
                    "Z"
                };
                for args in [
                    String::new(),
                    mode.to_owned(),
                    "Ljava/lang/String;".into(),
                    format!("Ljava/lang/String;{mode}"),
                    format!("Ljava/lang/String;{mode}{CONFIG}"),
                ] {
                    f.declare_method(a, "<init>", &format!("(Ljava/awt/{ty};{args})V"));
                }
            }
        }
        WINDOW => {
            for args in [
                CONFIG.to_owned(),
                "Ljava/awt/Frame;".into(),
                "Ljava/awt/Window;".into(),
                format!("Ljava/awt/Window;{CONFIG}"),
            ] {
                f.declare_method(a, "<init>", &format!("({args})V"));
            }
        }
        _ => {}
    }
    if n != WINDOW {
        f.declare_method(a, "getJMenuBar", "()Ljavax/swing/JMenuBar;");
        f.declare_method(a, "setJMenuBar", "(Ljavax/swing/JMenuBar;)V");
    }
    for (k, d) in [
        ("getRootPane", GET_ROOT),
        ("getAccessibleContext", ACCESS),
        ("setTransferHandler", SET_HANDLER),
        ("getTransferHandler", transfer::GET),
        ("update", GRAPHICS),
        ("remove", "(Ljava/awt/Component;)V"),
        ("setLayout", "(Ljava/awt/LayoutManager;)V"),
        ("getContentPane", "()Ljava/awt/Container;"),
        ("setContentPane", "(Ljava/awt/Container;)V"),
        ("getLayeredPane", "()Ljavax/swing/JLayeredPane;"),
        ("setLayeredPane", "(Ljavax/swing/JLayeredPane;)V"),
        ("getGlassPane", "()Ljava/awt/Component;"),
        ("setGlassPane", "(Ljava/awt/Component;)V"),
        ("getGraphics", "()Ljava/awt/Graphics;"),
        ("repaint", "(JIIII)V"),
    ] {
        f.declare_method(a, k, d);
    }
    for (k, d) in [
        ("createRootPane", GET_ROOT),
        ("setRootPane", SET_ROOT),
        ("isRootPaneCheckingEnabled", "()Z"),
        ("setRootPaneCheckingEnabled", "(Z)V"),
        ("paramString", STRING),
        ("addImpl", "(Ljava/awt/Component;Ljava/lang/Object;I)V"),
    ] {
        f.declare_method(p, k, d);
    }
}

pub fn context_parent(owner: &str) -> (&'static str, &'static str) {
    match owner {
        APPLET => (
            "java/applet/Applet$AccessibleApplet",
            "(Ljava/applet/Applet;)V",
        ),
        FRAME => ("java/awt/Frame$AccessibleAWTFrame", "(Ljava/awt/Frame;)V"),
        DIALOG => (
            "java/awt/Dialog$AccessibleAWTDialog",
            "(Ljava/awt/Dialog;)V",
        ),
        _ => (
            "java/awt/Window$AccessibleAWTWindow",
            "(Ljava/awt/Window;)V",
        ),
    }
}
