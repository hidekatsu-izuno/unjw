use super::*;
pub(crate) const SELECTION: &str = "javax/swing/DefaultListSelectionModel";
pub(crate) const SELECTION_EVENT: &str = "javax/swing/event/ListSelectionEvent";
pub(crate) const SELECTION_LISTENER: &str = "javax/swing/event/ListSelectionListener";
pub(crate) const SELECTION_ARRAY: &str = "[Ljavax/swing/event/ListSelectionListener;";
pub(crate) const CHANGED_DESC: &str = "(Ljavax/swing/event/ListSelectionEvent;)V";
const API: &str = "javax/swing/ListSelectionModel";
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let access = if matches!(name, API | SELECTION_LISTENER) {
        f.access |= INTERFACE | ABSTRACT;
        PUBLIC | ABSTRACT
    } else {
        PUBLIC | NATIVE
    };
    match name {
        API | SELECTION => {
            if name == SELECTION {
                f.interfaces.extend([
                    API.into(),
                    "java/io/Serializable".into(),
                    "java/lang/Cloneable".into(),
                ]);
                f.declare_field(PRIVATE | TRANSIENT, "listeners", "Ljava/lang/Object;");
                f.declare_field(PRIVATE, "selection", "[I");
                f.declare_method(
                    access,
                    "getListeners",
                    "(Ljava/lang/Class;)[Ljava/util/EventListener;",
                );
                f.declare_method(
                    access,
                    "getListSelectionListeners",
                    "()[Ljavax/swing/event/ListSelectionListener;",
                );
                f.declare_method(access, "clone", "()Ljava/lang/Object;");
                for desc in ["(IIZ)V", "(II)V"] {
                    f.declare_method(PROTECTED | NATIVE, "fireValueChanged", desc);
                }
            }
            for &(key, desc) in unjw_swing::SELECTION_METHODS {
                if name == API
                    && matches!(
                        key,
                        "<init>"
                            | "moveLeadSelectionIndex"
                            | "isLeadAnchorNotificationEnabled"
                            | "setLeadAnchorNotificationEnabled"
                    )
                {
                    continue;
                }
                f.declare_method(access, key, desc);
            }
            for key in ["addListSelectionListener", "removeListSelectionListener"] {
                f.declare_method(access, key, "(Ljavax/swing/event/ListSelectionListener;)V");
            }
        }
        SELECTION_LISTENER => {
            f.interfaces.push("java/util/EventListener".into());
            f.declare_method(access, "valueChanged", CHANGED_DESC);
        }
        SELECTION_EVENT => {
            f.declare_method(access, "toString", "()Ljava/lang/String;");
            f.super_class = Some("java/util/EventObject".into());
            f.declare_method(access, "<init>", "(Ljava/lang/Object;IIZ)V");
            for (key, getter, ty) in [
                ("firstIndex", "getFirstIndex", "I"),
                ("lastIndex", "getLastIndex", "I"),
                ("isAdjusting", "getValueIsAdjusting", "Z"),
            ] {
                f.declare_field(PRIVATE, key, ty);
                f.declare_method(access, getter, &format!("(){ty}"));
            }
        }
        _ => return false,
    }
    true
}
