use super::*;
pub(crate) const FRAME: &str = "javax/swing/JInternalFrame";
pub(crate) const EVENT_CLASS: &str = "javax/swing/event/InternalFrameEvent";
pub(crate) const ADAPTER: &str = "javax/swing/event/InternalFrameAdapter";
pub(crate) const OBSERVER: &str = "javax/swing/event/InternalFrameListener";
pub(crate) const CLOSE: &str = "javax/swing/WindowConstants";
pub(crate) const INIT_EVENT: &str = "(Ljavax/swing/JInternalFrame;I)V";
pub(crate) const CALLBACK: &str = "(Ljavax/swing/event/InternalFrameEvent;)V";
pub(crate) const FIRST: i32 = 25549;
pub(crate) const KINDS: [(&str, &str); 7] = [
    ("INTERNAL_FRAME_OPENED", "internalFrameOpened"),
    ("INTERNAL_FRAME_CLOSING", "internalFrameClosing"),
    ("INTERNAL_FRAME_CLOSED", "internalFrameClosed"),
    ("INTERNAL_FRAME_ICONIFIED", "internalFrameIconified"),
    ("INTERNAL_FRAME_DEICONIFIED", "internalFrameDeiconified"),
    ("INTERNAL_FRAME_ACTIVATED", "internalFrameActivated"),
    ("INTERNAL_FRAME_DEACTIVATED", "internalFrameDeactivated"),
];
pub(crate) const FLAGS: [&str; 8] = [
    "Resizable",
    "Closable",
    "Maximizable",
    "Iconifiable",
    "Maximum",
    "Icon",
    "Closed",
    "Selected",
];
pub(crate) fn binding(name: &str) -> bool {
    matches!(name, FRAME | ADAPTER | EVENT_CLASS)
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let a = PUBLIC | NATIVE;
    match name {
        CLOSE => f.access |= INTERFACE | ABSTRACT,
        OBSERVER | ADAPTER => {
            f.access |= ABSTRACT;
            let flags = if name == OBSERVER {
                f.access |= INTERFACE;
                f.interfaces.push("java/util/EventListener".into());
                PUBLIC | ABSTRACT
            } else {
                f.interfaces.push(OBSERVER.into());
                f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
                a
            };
            for (_, k) in KINDS {
                f.declare_method(flags, k, CALLBACK);
            }
        }
        EVENT_CLASS => {
            f.super_class = Some("java/awt/AWTEvent".into());
            f.declare_method(a, "<init>", INIT_EVENT);
            f.declare_method(a, "getInternalFrame", "()Ljavax/swing/JInternalFrame;");
            f.declare_method(a, "paramString", "()Ljava/lang/String;");
        }
        FRAME => {
            f.super_class = Some(component::COMPONENT.into());
            f.interfaces.push(CLOSE.into());
            for (k, v) in [
                ("CONTENT_PANE", "contentPane"),
                ("MENU_BAR", "JMenuBar"),
                ("TITLE", "title"),
                ("LAYERED_PANE", "layeredPane"),
                ("ROOT_PANE", "rootPane"),
                ("GLASS_PANE", "glassPane"),
                ("FRAME_ICON", "frameIcon"),
                ("IS_SELECTED", "selected"),
                ("IS_CLOSED", "closed"),
                ("IS_MAXIMUM", "maximum"),
                ("IS_ICON", "icon"),
            ] {
                string_constant(f, PUBLIC, &format!("{k}_PROPERTY"), v);
            }
            f.declare_field(
                PRIVATE,
                "listeners",
                "Ljavax/swing/event/EventListenerList;",
            );
            f.declare_field(PRIVATE, "close", "I");
            f.declare_field(PROTECTED, "title", "Ljava/lang/String;");
            for key in FLAGS {
                let field = flag_field(key);
                f.declare_field(PROTECTED, &field, "Z");
                f.declare_method(a, &format!("is{key}"), "()Z");
                f.declare_method(a, &format!("set{key}"), "(Z)V");
            }
            for n in 0..=4 {
                f.declare_method(
                    a,
                    "<init>",
                    &format!("(Ljava/lang/String;{})V", "Z".repeat(n)),
                );
            }
            for (k, d) in [
                ("<init>", "()V"),
                ("getUIClassID", "()Ljava/lang/String;"),
                ("getTitle", "()Ljava/lang/String;"),
                ("setTitle", "(Ljava/lang/String;)V"),
                ("getDefaultCloseOperation", "()I"),
                ("setDefaultCloseOperation", "(I)V"),
                ("dispose", "()V"),
                ("doDefaultCloseAction", "()V"),
                (
                    "addInternalFrameListener",
                    "(Ljavax/swing/event/InternalFrameListener;)V",
                ),
                (
                    "removeInternalFrameListener",
                    "(Ljavax/swing/event/InternalFrameListener;)V",
                ),
                (
                    "getInternalFrameListeners",
                    "()[Ljavax/swing/event/InternalFrameListener;",
                ),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(PROTECTED | NATIVE, "fireInternalFrameEvent", "(I)V");
        }
        _ => return false,
    }
    true
}
pub(crate) fn flag_field(key: &str) -> String {
    match key {
        "Closed" | "Icon" | "Maximum" | "Selected" => format!("is{key}"),
        "Iconifiable" => "iconable".into(),
        _ => key.to_ascii_lowercase(),
    }
}
