use super::*;
pub const INPUT_HANDLER: &str = "javax/swing/plaf/basic/BasicOptionPaneUI$Handler";
pub const FRAME_HANDLER: &str = "javax/swing/JOptionPane$FrameListener";
pub const FRAME_INIT: &str = "(Ljavax/swing/JOptionPane;Ljavax/swing/JInternalFrame;)V";
pub const FRAME: &str = "Ljavax/swing/JInternalFrame;";
pub fn binding(name: &str) -> bool {
    matches!(name, INPUT_HANDLER | FRAME_HANDLER)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    f.access = 0;
    if name == FRAME_HANDLER {
        f.super_class = Some(frame::ADAPTER.into());
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
        f.declare_field(FINAL, "pane", OWNER);
        f.declare_field(FINAL, "frame", FRAME);
        f.declare_method(NATIVE, "<init>", FRAME_INIT);
        f.declare_method(a, "internalFrameClosing", frame::CALLBACK);
        f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
    } else {
        f.interfaces.extend([
            button::ACTION_LISTENER.into(),
            "java/awt/event/MouseListener".into(),
        ]);
        f.declare_field(FINAL, "this$0", DELEGATE);
        f.declare_method(NATIVE, "<init>", OBSERVE);
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        for k in [
            "mouseClicked",
            "mouseReleased",
            "mousePressed",
            "mouseEntered",
            "mouseExited",
        ] {
            f.declare_method(a, k, "(Ljava/awt/event/MouseEvent;)V");
        }
    }
}
