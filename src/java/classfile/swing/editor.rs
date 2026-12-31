use super::*;
pub(crate) const EDITOR_BASE: &str = "javax/swing/AbstractCellEditor";
pub(crate) const UNSUPPORTED: &str = "javax/swing/UnsupportedLookAndFeelException";
pub(crate) const CONTAINER_ANNOTATION: &str = "javax/swing/SwingContainer";

pub(super) fn declare(f: &mut ClassFile, name: &str) {
    if name == UNSUPPORTED {
        f.super_class = Some("java/lang/Exception".into());
        f.declare_method(PUBLIC | NATIVE, "<init>", "(Ljava/lang/String;)V");
        return;
    }
    if name == CONTAINER_ANNOTATION {
        return container_annotation::declare(f);
    }
    f.access |= ABSTRACT;
    f.interfaces
        .extend([column::CELL.into(), "java/io/Serializable".into()]);
    f.declare_field(PROTECTED, "listenerList", component_events::LISTENER_TYPE);
    f.declare_field(
        PROTECTED | TRANSIENT,
        "changeEvent",
        "Ljavax/swing/event/ChangeEvent;",
    );
    for k in ["<init>", "fireEditingStopped", "fireEditingCanceled"] {
        f.declare_method(PROTECTED | NATIVE, k, "()V");
    }
    for (k, d) in [
        ("stopCellEditing", "()Z"),
        ("cancelCellEditing", "()V"),
        ("isCellEditable", "(Ljava/util/EventObject;)Z"),
        ("shouldSelectCell", "(Ljava/util/EventObject;)Z"),
        (
            "addCellEditorListener",
            "(Ljavax/swing/event/CellEditorListener;)V",
        ),
        (
            "removeCellEditorListener",
            "(Ljavax/swing/event/CellEditorListener;)V",
        ),
        (
            "getCellEditorListeners",
            "()[Ljavax/swing/event/CellEditorListener;",
        ),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
