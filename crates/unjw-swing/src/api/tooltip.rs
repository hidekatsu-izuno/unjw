//! ToolTipManager and its per-manager event adapters.
use super::*;
pub const MANAGER: &str = "javax/swing/ToolTipManager";
pub const MOVEMENT: &str = "javax/swing/ToolTipManager$MoveBeforeEnterListener";
pub const ACCESS: &str = "javax/swing/ToolTipManager$AccessibilityKeyListener";
pub const INSTANCE: &str = "Ljavax/swing/ToolTipManager;";
pub const SHARED: &str = "()Ljavax/swing/ToolTipManager;";
pub const COMP: &str = "Ljavax/swing/JComponent;";
pub const REGISTER: &str = "(Ljavax/swing/JComponent;)V";
pub const MOUSE_ARG: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const KEY_ARG: &str = "(Ljava/awt/event/KeyEvent;)V";
pub const MENU_ARG: &str = "(Ljavax/swing/event/MenuKeyEvent;)V";
pub const MOTION: &str = "Ljava/awt/event/MouseMotionListener;";
pub const KEYS: &str = "Ljava/awt/event/KeyListener;";
pub const MENU_KEYS: &str = "Ljavax/swing/event/MenuKeyListener;";
pub const ADAPTER_INIT: &str = "(Ljavax/swing/ToolTipManager;)V";
pub const DELAYS: [&str; 3] = ["InitialDelay", "ReshowDelay", "DismissDelay"];
pub const FLAGS: [&str; 2] = ["Enabled", "LightWeightPopupEnabled"];
pub fn parent(name: &str) -> &'static str {
    match name {
        MANAGER => "java/awt/event/MouseAdapter",
        MOVEMENT => "java/awt/event/MouseMotionAdapter",
        _ => "java/awt/event/KeyAdapter",
    }
}
pub const ENTER: &str = "javax/swing/ToolTipManager$insideTimerAction";
pub const EXIT: &str = "javax/swing/ToolTipManager$outsideTimerAction";
pub const DISMISS: &str = "javax/swing/ToolTipManager$stillInsideTimerAction";
pub const TIMERS: [(&str, &str, &str); 3] = [
    (ENTER, "enterTimer", "initialDelay"),
    (EXIT, "exitTimer", "reshowDelay"),
    (DISMISS, "insideTimer", "dismissDelay"),
];
pub fn binding(name: &str) -> bool {
    matches!(name, MANAGER | MOVEMENT | ACCESS | ENTER | EXIT | DISMISS)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    if TIMERS.iter().any(|(t, _, _)| name == *t) {
        f.interfaces.push(timer::LISTENER.into());
        f.declare_field(FINAL, "this$0", INSTANCE);
        f.declare_method(PROTECTED | NATIVE, "<init>", ADAPTER_INIT);
        f.declare_method(a, "actionPerformed", "(Ljava/awt/event/ActionEvent;)V");
        return;
    }
    f.super_class = Some(parent(name).into());
    if name != MANAGER {
        f.declare_field(FINAL, "this$0", INSTANCE);
        f.declare_method(NATIVE, "<init>", ADAPTER_INIT);
        if name == MOVEMENT {
            f.declare_method(a, "mouseMoved", MOUSE_ARG);
        } else {
            f.interfaces
                .push("javax/swing/event/MenuKeyListener".into());
            f.declare_method(a, "keyPressed", KEY_ARG);
            for k in ["menuKeyPressed", "menuKeyTyped", "menuKeyReleased"] {
                f.declare_method(a, k, MENU_ARG);
            }
        }
        return;
    }
    f.access |= FINAL;
    f.interfaces
        .push("java/awt/event/MouseMotionListener".into());
    f.declare_field(PRIVATE | STATIC, "instance", INSTANCE);
    f.declare_field(PRIVATE, "moveBeforeEnterListener", MOTION);
    f.declare_field(PRIVATE, "accessibilityKeyListener", KEYS);
    f.declare_field(PROTECTED, "heavyWeightPopupEnabled", "Z");
    f.declare_field(0, "showImmediately", "Z");
    for (_, k, _) in TIMERS {
        f.declare_field(0, k, timer::TIMER_TYPE);
    }
    f.declare_method(NATIVE, "tipTimeout", "(I)V");
    f.declare_method(NATIVE, "showTipWindow", "()V");
    f.declare_field(0, "insideComponent", COMP);
    f.declare_field(0, "mouseEvent", "Ljava/awt/event/MouseEvent;");
    f.declare_field(0, "toolTipText", "Ljava/lang/String;");
    f.declare_field(TRANSIENT, "tipWindow", "Ljavax/swing/Popup;");
    f.declare_method(NATIVE, "<init>", "()V");
    f.declare_method(a | STATIC, "sharedInstance", SHARED);
    for k in FLAGS.into_iter().chain(DELAYS) {
        let flag = FLAGS.contains(&k);
        let field = format!("{}{}", k[..1].to_lowercase(), &k[1..]);
        f.declare_field(
            if k == "Enabled" {
                0
            } else if flag {
                PROTECTED
            } else {
                PRIVATE
            },
            &field,
            if flag { "Z" } else { "I" },
        );
        f.declare_method(a, &format!("set{k}"), if flag { "(Z)V" } else { "(I)V" });
        f.declare_method(
            a,
            &format!("{}{k}", if flag { "is" } else { "get" }),
            if flag { "()Z" } else { "()I" },
        );
    }
    for k in ["registerComponent", "unregisterComponent"] {
        f.declare_method(a, k, REGISTER);
    }
    for k in [
        "mouseEntered",
        "mouseExited",
        "mousePressed",
        "mouseDragged",
        "mouseMoved",
    ] {
        f.declare_method(a, k, MOUSE_ARG);
    }
    f.declare_method(PRIVATE | NATIVE, "initiateToolTip", MOUSE_ARG);
    f.declare_method(NATIVE, "hideTipWindow", "()V");
    f.declare_method(NATIVE, "show", REGISTER);
}
