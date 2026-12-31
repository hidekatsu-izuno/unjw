//! Signatures of the local list and combo box models.
use super::*;
pub(crate) const LIST: &str = "javax/swing/DefaultListModel";
pub(crate) const COMBO: &str = "javax/swing/DefaultComboBoxModel";
pub(crate) const BASE: &str = "javax/swing/AbstractListModel";
pub(crate) const DATA: &str = "javax/swing/event/ListDataEvent";
pub(crate) const DATA_LISTENER: &str = "javax/swing/event/ListDataListener";
pub(crate) const FIRES: [&str; 3] = [
    "fireContentsChanged",
    "fireIntervalAdded",
    "fireIntervalRemoved",
];
pub(crate) const CALLBACKS: [&str; 3] = ["contentsChanged", "intervalAdded", "intervalRemoved"];
pub(crate) const FIRE_DESC: &str = "(Ljava/lang/Object;II)V";
pub(crate) const DATA_ARRAY: &str = "[Ljavax/swing/event/ListDataListener;";
const MODEL: &str = "javax/swing/ListModel";
const BOX: &str = "javax/swing/ComboBoxModel";
const MUTABLE: &str = "javax/swing/MutableComboBoxModel";
const GET: &str = "(I)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;)V";
const INDEX: &str = "(Ljava/lang/Object;)I";
const INSERT: &str = "(Ljava/lang/Object;I)V";
const LISTEN: &str = "(Ljavax/swing/event/ListDataListener;)V";
const PUBLIC_NATIVE: u16 = PUBLIC | NATIVE;

pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let interface = matches!(name, MODEL | BOX | MUTABLE | DATA_LISTENER);
    let access = if interface {
        f.access |= ABSTRACT | INTERFACE;
        PUBLIC | ABSTRACT
    } else {
        PUBLIC_NATIVE
    };
    match name {
        MODEL => {}
        BOX => f.interfaces.push(MODEL.into()),
        MUTABLE => f.interfaces.push(BOX.into()),
        BASE => {
            f.access |= ABSTRACT;
            f.interfaces
                .extend([MODEL.into(), "java/io/Serializable".into()]);
            f.declare_field(PRIVATE | TRANSIENT, "listeners", "Ljava/lang/Object;");
            f.declare_method(access, "<init>", "()V");
            f.declare_method(
                access,
                "getListDataListeners",
                "()[Ljavax/swing/event/ListDataListener;",
            );
            f.declare_method(
                access,
                "getListeners",
                "(Ljava/lang/Class;)[Ljava/util/EventListener;",
            );
            for key in FIRES {
                f.declare_method(PROTECTED | NATIVE, key, FIRE_DESC);
            }
        }
        LIST | COMBO => {
            f.super_class = Some(BASE.into());
            f.declare_field(PRIVATE, "items", "Ljava/util/Vector;");
            f.declare_method(access, "<init>", "()V");
            f.declare_method(access, "removeAllElements", "()V");
            f.declare_method(access, "addAll", "(Ljava/util/Collection;)V");
            f.declare_method(access, "addAll", "(ILjava/util/Collection;)V");
            if name == COMBO {
                f.interfaces
                    .extend([MUTABLE.into(), "java/io/Serializable".into()]);
                f.declare_field(PRIVATE, "selectedObject", "Ljava/lang/Object;");
                f.declare_method(access, "<init>", "([Ljava/lang/Object;)V");
                f.declare_method(access, "<init>", "(Ljava/util/Vector;)V");
                f.declare_method(access, "getIndexOf", INDEX);
            } else {
                for (key, desc) in [
                    ("copyInto", "([Ljava/lang/Object;)V"),
                    ("trimToSize", "()V"),
                    ("ensureCapacity", "(I)V"),
                    ("setSize", "(I)V"),
                    ("capacity", "()I"),
                    ("size", "()I"),
                    ("isEmpty", "()Z"),
                    ("elements", "()Ljava/util/Enumeration;"),
                    ("contains", "(Ljava/lang/Object;)Z"),
                    ("indexOf", INDEX),
                    ("indexOf", "(Ljava/lang/Object;I)I"),
                    ("lastIndexOf", INDEX),
                    ("lastIndexOf", "(Ljava/lang/Object;I)I"),
                    ("elementAt", GET),
                    ("firstElement", "()Ljava/lang/Object;"),
                    ("lastElement", "()Ljava/lang/Object;"),
                    ("setElementAt", INSERT),
                    ("removeElement", "(Ljava/lang/Object;)Z"),
                    ("toString", "()Ljava/lang/String;"),
                    ("toArray", "()[Ljava/lang/Object;"),
                    ("get", GET),
                    ("set", "(ILjava/lang/Object;)Ljava/lang/Object;"),
                    ("add", "(ILjava/lang/Object;)V"),
                    ("remove", GET),
                    ("clear", "()V"),
                    ("removeRange", "(II)V"),
                ] {
                    f.declare_method(access, key, desc);
                }
            }
        }
        DATA_LISTENER => {
            f.interfaces.push("java/util/EventListener".into());
            for key in CALLBACKS {
                f.declare_method(access, key, "(Ljavax/swing/event/ListDataEvent;)V");
            }
        }
        DATA => {
            f.declare_method(access, "toString", "()Ljava/lang/String;");
            f.super_class = Some("java/util/EventObject".into());
            f.declare_method(access, "<init>", "(Ljava/lang/Object;III)V");
            for (key, getter) in [
                ("type", "getType"),
                ("index0", "getIndex0"),
                ("index1", "getIndex1"),
            ] {
                f.declare_field(PRIVATE, key, "I");
                f.declare_method(access, getter, "()I");
            }
        }
        _ => return false,
    }
    if matches!(name, MODEL | BASE) {
        for key in ["addListDataListener", "removeListDataListener"] {
            f.declare_method(access, key, LISTEN);
        }
    }
    if matches!(name, MODEL | LIST | COMBO) {
        f.declare_method(access, "getSize", "()I");
        f.declare_method(access, "getElementAt", GET);
    }
    if matches!(name, BOX | COMBO) {
        f.declare_method(access, "getSelectedItem", "()Ljava/lang/Object;");
        f.declare_method(access, "setSelectedItem", PUT);
    }
    if matches!(name, MUTABLE | LIST | COMBO) {
        f.declare_method(access, "addElement", PUT);
        f.declare_method(access, "insertElementAt", INSERT);
        f.declare_method(access, "removeElementAt", "(I)V");
        if name != LIST {
            f.declare_method(access, "removeElement", PUT);
        }
    }
    true
}
