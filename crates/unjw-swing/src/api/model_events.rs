//! Protected extension points shared by the Swing models.
use super::*;
pub const RANGE_MODEL: &str = RANGE;
pub const REG: &str = "Ljavax/swing/event/EventListenerList;";
pub fn registry(n: &str) -> bool {
    matches!(
        n,
        RANGE | SINGLE | list::BASE | button::BUTTON | selection::SELECTION
    )
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if registry(n) {
        f.declare_field(PROTECTED, "listenerList", REG);
    }
    if matches!(n, RANGE | selection::SELECTION) {
        f.declare_method(PUBLIC | NATIVE, "toString", "()Ljava/lang/String;");
    }
    if n == selection::SELECTION {
        f.declare_field(PROTECTED, "leadAnchorNotificationEnabled", "Z");
        f.declare_method(PROTECTED | NATIVE, "fireValueChanged", "(Z)V");
    }
    if n == button::TOGGLE {
        f.declare_method(PUBLIC | NATIVE, "isSelected", "()Z");
    }
}

pub const LEGACY_BUTTON: &str = "javax/swing/AbstractButton$ButtonChangeListener";
pub const BUTTON_REF: &str = "Ljavax/swing/AbstractButton;";
pub(super) fn legacy(f: &mut Definition) {
    f.access = PROTECTED;
    f.interfaces
        .extend([LISTENER.into(), "java/io/Serializable".into()]);
    f.declare_field(FINAL | SYNTHETIC, "this$0", BUTTON_REF);
    f.declare_method(NATIVE, "<init>", "(Ljavax/swing/AbstractButton;)V");
    f.declare_method(
        PUBLIC | NATIVE,
        "stateChanged",
        "(Ljavax/swing/event/ChangeEvent;)V",
    );
}
