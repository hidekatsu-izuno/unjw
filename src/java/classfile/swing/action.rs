//! javax.swing.AbstractAction and its application overrides.
use super::*;
use super::{
    column::{PROPERTY_CALLBACK, PROPERTY_LIST},
    tree_selection::PROP_DESC,
};
pub(crate) const ACTION: &str = "javax/swing/AbstractAction";
pub(crate) const ARRAY: &str = "[Ljava/lang/Object;";
pub(crate) const PUT: &str = "(Ljava/lang/String;Ljava/lang/Object;)V";
pub(crate) const FIRE: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    if name == STROKE {
        stroke(f);
        return true;
    }
    if name != ACTION {
        return false;
    }
    f.access |= ABSTRACT;
    f.interfaces.extend([
        ACTION_API.into(),
        "java/lang/Cloneable".into(),
        "java/io/Serializable".into(),
    ]);
    f.declare_field(PROTECTED, "enabled", "Z");
    f.declare_field(PROTECTED, "changeSupport", PROP_DESC);
    f.declare_field(PRIVATE, "entries", ARRAY);
    for (key, desc) in [
        ("<init>", "()V"),
        ("<init>", "(Ljava/lang/String;)V"),
        ("<init>", "(Ljava/lang/String;Ljavax/swing/Icon;)V"),
        ("getValue", "(Ljava/lang/String;)Ljava/lang/Object;"),
        ("putValue", PUT),
        ("isEnabled", "()Z"),
        ("setEnabled", "(Z)V"),
        ("getKeys", "()[Ljava/lang/Object;"),
        ("addPropertyChangeListener", PROPERTY_CALLBACK),
        ("removePropertyChangeListener", PROPERTY_CALLBACK),
        ("getPropertyChangeListeners", PROPERTY_LIST),
    ] {
        f.declare_method(PUBLIC | NATIVE, key, desc);
    }
    f.declare_method(PROTECTED | NATIVE, "firePropertyChange", FIRE);
    f.declare_method(PROTECTED | NATIVE, "clone", "()Ljava/lang/Object;");
    true
}

pub(crate) const STROKE: &str = "javax/swing/KeyStroke";
pub(crate) const AWT_STROKE: &str = "java/awt/AWTKeyStroke";
pub(crate) const AS_STROKE: &str = "(Ljava/awt/AWTKeyStroke;)Ljavax/swing/KeyStroke;";
fn stroke(f: &mut ClassFile) {
    f.super_class = Some(AWT_STROKE.into());
    f.declare_field(PRIVATE | STATIC, "strokes", "Ljava/util/HashMap;");
    f.declare_method(NATIVE, "<init>", "()V");
    f.declare_method(PRIVATE | NATIVE, "<init>", "(CIIZ)V");
    f.declare_method(PROTECTED | NATIVE, "readResolve", "()Ljava/lang/Object;");
    f.declare_method(PRIVATE | STATIC | NATIVE, "asKeyStroke", AS_STROKE);
    for args in [
        "C",
        "CZ",
        "Ljava/lang/Character;I",
        "IIZ",
        "II",
        "Ljava/lang/String;",
        "Ljava/awt/event/KeyEvent;",
    ] {
        let key = if args.ends_with("KeyEvent;") {
            "getKeyStrokeForEvent"
        } else {
            "getKeyStroke"
        };
        f.declare_method(
            PUBLIC | STATIC | NATIVE,
            key,
            &format!("({args})Ljavax/swing/KeyStroke;"),
        );
    }
}
