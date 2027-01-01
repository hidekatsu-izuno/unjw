use super::*;
pub const FOCUS: &str = "javax/swing/plaf/basic/BasicTreeUI$FocusHandler";
pub const MOVE: &str = "javax/swing/plaf/basic/BasicTreeUI$ComponentHandler";
pub const FOCUS_TYPE: &str = "Ljava/awt/event/FocusListener;";
pub const MOVE_TYPE: &str = "Ljava/awt/event/ComponentListener;";
pub const BAR_TYPE: &str = "Ljavax/swing/JScrollBar;";
pub const FOCUS_EVENT: &str = "(Ljava/awt/event/FocusEvent;)V";
pub const GET_PANE: &str = "()Ljavax/swing/JScrollPane;";
pub const CREATE_FOCUS: &str = "()Ljava/awt/event/FocusListener;";
pub const CREATE_MOVE: &str = "()Ljava/awt/event/ComponentListener;";
pub fn handles(n: &str, k: &str) -> bool {
    matches!(n, FOCUS | MOVE)
        || n == BASIC
            && matches!(
                k,
                "createFocusListener"
                    | "createComponentListener"
                    | "updateSize"
                    | "installTreeHandlers"
                    | "uninstallTreeHandlers"
            )
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == BASIC {
        f.declare_field(PROTECTED, "validCachedPreferredSize", "Z");
        f.declare_field(PRIVATE, "focusListener", FOCUS_TYPE);
        f.declare_field(PRIVATE, "componentListener", MOVE_TYPE);
        f.declare_method(PROTECTED | NATIVE, "updateSize", "()V");
        f.declare_method(PROTECTED | NATIVE, "createFocusListener", CREATE_FOCUS);
        f.declare_method(PROTECTED | NATIVE, "createComponentListener", CREATE_MOVE);
        for key in ["installTreeHandlers", "uninstallTreeHandlers"] {
            f.declare_method(PRIVATE | NATIVE, key, "()V");
        }
        return;
    }
    f.declare_field(FINAL | SYNTHETIC, "this$0", mouse::OWNER);
    f.declare_method(a, "<init>", mouse::CTOR);
    if n == FOCUS {
        f.interfaces.push("java/awt/event/FocusListener".into());
        for k in ["focusGained", "focusLost"] {
            f.declare_method(a, k, FOCUS_EVENT);
        }
    } else {
        f.super_class = Some("java/awt/event/ComponentAdapter".into());
        f.interfaces.push(button::ACTION_LISTENER.into());
        f.declare_field(PROTECTED, "timer", timer::TIMER_TYPE);
        f.declare_field(PROTECTED, "scrollBar", BAR_TYPE);
        f.declare_method(a, "componentMoved", "(Ljava/awt/event/ComponentEvent;)V");
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        f.declare_method(PROTECTED | NATIVE, "startTimer", "()V");
        f.declare_method(PRIVATE | NATIVE, "stopTimer", "()V");
        f.declare_method(PROTECTED | NATIVE, "getScrollPane", GET_PANE);
    }
}
