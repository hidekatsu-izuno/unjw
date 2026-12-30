//! Signatures for the Rust-backed Swing models. No bytecode or Java source
//! is needed for these declarations. An application library takes precedence.
use super::*;
pub(crate) mod list;
pub(crate) mod table;
pub(crate) mod tree;

pub(crate) const SINGLE: &str = "javax/swing/DefaultSingleSelectionModel";
const SINGLE_MODEL: &str = "javax/swing/SingleSelectionModel";
const RANGE: &str = "javax/swing/DefaultBoundedRangeModel";
const MODEL: &str = "javax/swing/BoundedRangeModel";
const LISTENER: &str = "javax/swing/event/ChangeListener";
const EVENT: &str = "javax/swing/event/ChangeEvent";
const NODE: &str = "javax/swing/UnjwListener";

pub(crate) fn declaration(name: &str) -> Option<ClassFile> {
    let mut f = ClassFile::native_declaration(name);
    match name {
        RANGE | MODEL | SINGLE | SINGLE_MODEL => {
            let single = matches!(name, SINGLE | SINGLE_MODEL);
            let access = if matches!(name, MODEL | SINGLE_MODEL) {
                f.access |= INTERFACE | ABSTRACT;
                PUBLIC | ABSTRACT
            } else {
                let interface = if single { SINGLE_MODEL } else { MODEL };
                f.interfaces
                    .extend([interface.into(), "java/io/Serializable".into()]);
                if single {
                    f.declare_field(PRIVATE, "index", "I");
                } else {
                    for key in ["value", "extent", "min", "max"] {
                        f.declare_field(PRIVATE, key, "I");
                    }
                    f.declare_field(PRIVATE, "isAdjusting", "Z");
                    f.declare_method(PUBLIC | NATIVE, "<init>", "(IIII)V");
                }
                f.declare_field(PRIVATE | TRANSIENT, "listeners", "Ljava/lang/Object;");
                f.declare_field(
                    PROTECTED | TRANSIENT,
                    "changeEvent",
                    "Ljavax/swing/event/ChangeEvent;",
                );
                f.declare_method(PUBLIC | NATIVE, "<init>", "()V");
                f.declare_method(PROTECTED | NATIVE, "fireStateChanged", "()V");
                f.declare_method(
                    PUBLIC | NATIVE,
                    "getChangeListeners",
                    "()[Ljavax/swing/event/ChangeListener;",
                );
                f.declare_method(
                    PUBLIC | NATIVE,
                    "getListeners",
                    "(Ljava/lang/Class;)[Ljava/util/EventListener;",
                );
                PUBLIC | NATIVE
            };
            if single {
                for (key, desc) in [
                    ("getSelectedIndex", "()I"),
                    ("setSelectedIndex", "(I)V"),
                    ("isSelected", "()Z"),
                    ("clearSelection", "()V"),
                ] {
                    f.declare_method(access, key, desc);
                }
            } else {
                for key in ["Value", "Extent", "Minimum", "Maximum"] {
                    f.declare_method(access, &format!("set{key}"), "(I)V");
                    f.declare_method(access, &format!("get{key}"), "()I");
                }
                f.declare_method(access, "setValueIsAdjusting", "(Z)V");
                f.declare_method(access, "getValueIsAdjusting", "()Z");
                f.declare_method(access, "setRangeProperties", "(IIIIZ)V");
            }
            for key in ["addChangeListener", "removeChangeListener"] {
                f.declare_method(access, key, "(Ljavax/swing/event/ChangeListener;)V");
            }
        }
        LISTENER => {
            f.access |= INTERFACE | ABSTRACT;
            f.interfaces.push("java/util/EventListener".into());
            f.declare_method(
                PUBLIC | ABSTRACT,
                "stateChanged",
                "(Ljavax/swing/event/ChangeEvent;)V",
            );
        }
        EVENT => {
            f.super_class = Some("java/util/EventObject".into());
            f.declare_method(PUBLIC | NATIVE, "<init>", "(Ljava/lang/Object;)V");
        }
        NODE | table::TABLE_NODE => {
            f.access = FINAL;
            f.declare_field(0, "listener", "Ljava/lang/Object;");
            f.declare_field(0, "next", "Ljava/lang/Object;");
        }
        _ if tree::declare(&mut f, name) => {}
        _ if table::declare(&mut f, name) => {}
        _ if list::declare(&mut f, name) => {}
        _ => return None,
    }
    Some(f)
}

impl ClassFile {
    pub(crate) fn swing_binding(&self) -> bool {
        self.pool.entries.len() == 1
            && matches!(
                self.name.as_str(),
                RANGE
                    | SINGLE
                    | EVENT
                    | list::BASE
                    | list::LIST
                    | list::COMBO
                    | list::DATA
                    | table::TABLE
                    | table::TABLE_BASE
                    | table::TABLE_EVENT
                    | tree::MUTABLE_NODE
                    | tree::TREE
            )
    }
}
