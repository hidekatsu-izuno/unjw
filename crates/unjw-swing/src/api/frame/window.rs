//! Root-pane forwarding and UI delegates shared by internal frames and desktop icons.
use super::*;
pub const ICON_REF: &str = "Ljavax/swing/Icon;";
pub const CURSOR: &str = "Ljava/awt/Cursor;";
pub const CHECK: &str = "rootPaneCheckingEnabled";
pub const GET_FRAME_UI: &str = "()Ljavax/swing/plaf/InternalFrameUI;";
pub const SET_FRAME_UI: &str = "(Ljavax/swing/plaf/InternalFrameUI;)V";
pub const GET_ICON_UI: &str = "()Ljavax/swing/plaf/DesktopIconUI;";
pub const SET_ICON_UI: &str = "(Ljavax/swing/plaf/DesktopIconUI;)V";
const METHODS: &[(&str, &str)] = &[
    ("getFrameIcon", "()Ljavax/swing/Icon;"),
    ("setFrameIcon", "(Ljavax/swing/Icon;)V"),
    ("getLastCursor", "()Ljava/awt/Cursor;"),
    ("setCursor", "(Ljava/awt/Cursor;)V"),
    ("getWarningString", "()Ljava/lang/String;"),
    ("remove", "(Ljava/awt/Component;)V"),
    ("setLayout", "(Ljava/awt/LayoutManager;)V"),
    ("reshape", "(IIII)V"),
    ("pack", "()V"),
    ("show", "()V"),
    ("hide", "()V"),
];
const HOOKS: &[(&str, &str)] = &[
    ("isRootPaneCheckingEnabled", "()Z"),
    ("setRootPaneCheckingEnabled", "(Z)V"),
    ("addImpl", "(Ljava/awt/Component;Ljava/lang/Object;I)V"),
    ("paintComponent", "(Ljava/awt/Graphics;)V"),
    ("paramString", "()Ljava/lang/String;"),
];
pub fn handles(n: &str, k: &str) -> bool {
    matches!(n, FRAME | desktop::ICON)
        && matches!(k, "getUI" | "setUI" | "updateUI" | "updateUIWhenHidden")
        || n == FRAME && METHODS.iter().chain(HOOKS).any(|&(name, _)| name == k)
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let (get, set) = if n == FRAME {
        f.declare_field(PROTECTED, CHECK, "Z");
        f.declare_field(PROTECTED, "frameIcon", ICON_REF);
        f.declare_field(PRIVATE, "lastCursor", CURSOR);
        for key in ["opened", "isDragging", "danger"] {
            f.declare_field(if key == "opened" { PRIVATE } else { 0 }, key, "Z");
        }
        for &(k, d) in METHODS {
            f.declare_method(
                if k == "getWarningString" {
                    a | FINAL
                } else {
                    a
                },
                k,
                d,
            );
        }
        for &(k, d) in HOOKS {
            f.declare_method(PROTECTED | NATIVE, k, d);
        }
        (GET_FRAME_UI, SET_FRAME_UI)
    } else {
        (GET_ICON_UI, SET_ICON_UI)
    };
    f.declare_method(a, "getUI", get);
    f.declare_method(
        a | SYNTHETIC | 0x40,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
    f.declare_method(a, "setUI", set);
    f.declare_method(a, "updateUI", "()V");
    f.declare_method(NATIVE, "updateUIWhenHidden", "()V");
}
