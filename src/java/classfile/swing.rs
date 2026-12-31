//! Signatures for the Rust-backed Swing models. No bytecode or Java source
//! is needed for these declarations. An application library takes precedence.
use super::*;
pub(crate) mod button;
pub(crate) mod column;
pub(crate) mod component;
pub(crate) mod events;
pub(crate) mod filter;
pub(crate) mod frame;
pub(crate) mod laf;
pub(crate) mod list;
pub(crate) mod menu;
pub(crate) mod path;
pub(crate) mod resources;
pub(crate) mod rows;
pub(crate) mod selection;
pub(crate) mod size;
pub(crate) mod sorter;
pub(crate) mod table;
pub(crate) mod text;
pub(crate) mod tree;
pub(crate) mod tree_selection;
pub(crate) mod undo;

pub(crate) const UTILITIES: &str = "javax/swing/SwingUtilities";
pub(crate) const SINGLE: &str = "javax/swing/DefaultSingleSelectionModel";
const SINGLE_MODEL: &str = "javax/swing/SingleSelectionModel";
const RANGE: &str = "javax/swing/DefaultBoundedRangeModel";
const MODEL: &str = "javax/swing/BoundedRangeModel";
const LISTENER: &str = "javax/swing/event/ChangeListener";
const EVENT: &str = "javax/swing/event/ChangeEvent";
const NODE: &str = "javax/swing/UnjwListener";

fn string_constant(f: &mut ClassFile, access: u16, key: &str, value: &str) {
    let text = f.pool.entries.len() as u16;
    f.pool.entries.push(Constant::AsciiText(value.into()));
    f.pool.entries.push(Constant::String(text));
    f.declare_field(access | STATIC | FINAL, key, "Ljava/lang/String;");
    f.fields.last_mut().unwrap().constant = Some(text + 1);
}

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
        NODE | text::DOC_NODE | table::TABLE_NODE | path::TREE_HELPER => {
            f.access = FINAL;
            f.declare_field(0, "listener", "Ljava/lang/Object;");
            f.declare_field(0, "next", "Ljava/lang/Object;");
        }
        UTILITIES => {
            f.interfaces.push("javax/swing/SwingConstants".into());
            for (key, desc) in [
                ("isEventDispatchThread", "()Z"),
                ("invokeLater", "(Ljava/lang/Runnable;)V"),
                (
                    "isRectangleContainingRectangle",
                    "(Ljava/awt/Rectangle;Ljava/awt/Rectangle;)Z",
                ),
                (
                    "computeIntersection",
                    "(IIIILjava/awt/Rectangle;)Ljava/awt/Rectangle;",
                ),
                (
                    "computeUnion",
                    "(IIIILjava/awt/Rectangle;)Ljava/awt/Rectangle;",
                ),
                (
                    "computeDifference",
                    "(Ljava/awt/Rectangle;Ljava/awt/Rectangle;)[Ljava/awt/Rectangle;",
                ),
            ] {
                f.declare_method(PUBLIC | STATIC | NATIVE, key, desc);
            }
        }
        "javax/swing/SwingConstants" => {
            f.access |= INTERFACE | ABSTRACT;
        }
        size::SIZE => size::declare(&mut f),
        _ if column::declare(&mut f, name) => {}
        _ if filter::declare(&mut f, name) => {}
        _ if tree_selection::declare(&mut f, name) => {}
        _ if frame::declare(&mut f, name) => {}
        _ if rows::declare(&mut f, name) => {}
        _ if sorter::declare(&mut f, name) => {}
        _ if menu::declare(&mut f, name) => {}
        _ if events::declare(&mut f, name) => {}
        _ if undo::declare(&mut f, name) => {}
        _ if text::declare(&mut f, name) => {}
        _ if laf::declare(&mut f, name) => {}
        _ if component::declare(&mut f, name) => {}
        _ if button::declare(&mut f, name) => {}
        _ if resources::declare(&mut f, name) => {}
        _ if path::declare(&mut f, name) => {}
        _ if selection::declare(&mut f, name) => {}
        _ if tree::declare(&mut f, name) => {}
        _ if table::declare(&mut f, name) => {}
        _ if list::declare(&mut f, name) => {}
        _ => return None,
    }
    let constants: &[(&str, i32)] = match name {
        tree_selection::CONTRACT => &[
            ("SINGLE_TREE_SELECTION", 1),
            ("CONTIGUOUS_TREE_SELECTION", 2),
            ("DISCONTIGUOUS_TREE_SELECTION", 4),
        ],
        frame::CLOSE => &[
            ("DO_NOTHING_ON_CLOSE", 0),
            ("HIDE_ON_CLOSE", 1),
            ("DISPOSE_ON_CLOSE", 2),
            ("EXIT_ON_CLOSE", 3),
        ],
        frame::EVENT_CLASS => &[
            ("INTERNAL_FRAME_FIRST", 25549),
            ("INTERNAL_FRAME_LAST", 25555),
            ("INTERNAL_FRAME_OPENED", 25549),
            ("INTERNAL_FRAME_CLOSING", 25550),
            ("INTERNAL_FRAME_CLOSED", 25551),
            ("INTERNAL_FRAME_ICONIFIED", 25552),
            ("INTERNAL_FRAME_DEICONIFIED", 25553),
            ("INTERNAL_FRAME_ACTIVATED", 25554),
            ("INTERNAL_FRAME_DEACTIVATED", 25555),
        ],
        events::ANCESTOR => &[
            ("ANCESTOR_ADDED", 1),
            ("ANCESTOR_REMOVED", 2),
            ("ANCESTOR_MOVED", 3),
        ],
        "javax/swing/SwingConstants" => &[
            ("CENTER", 0),
            ("TOP", 1),
            ("LEFT", 2),
            ("BOTTOM", 3),
            ("RIGHT", 4),
            ("NORTH", 1),
            ("NORTH_EAST", 2),
            ("EAST", 3),
            ("SOUTH_EAST", 4),
            ("SOUTH", 5),
            ("SOUTH_WEST", 6),
            ("WEST", 7),
            ("NORTH_WEST", 8),
            ("HORIZONTAL", 0),
            ("VERTICAL", 1),
            ("LEADING", 10),
            ("TRAILING", 11),
            ("NEXT", 12),
            ("PREVIOUS", 13),
        ],
        button::BUTTON => &[
            ("ARMED", 1),
            ("SELECTED", 2),
            ("PRESSED", 4),
            ("ENABLED", 8),
            ("ROLLOVER", 16),
        ],
        list::DATA => &[
            ("CONTENTS_CHANGED", 0),
            ("INTERVAL_ADDED", 1),
            ("INTERVAL_REMOVED", 2),
        ],
        table::TABLE_EVENT => &[
            ("INSERT", 1),
            ("UPDATE", 0),
            ("DELETE", -1),
            ("HEADER_ROW", -1),
            ("ALL_COLUMNS", -1),
        ],
        "javax/swing/ListSelectionModel" => &[
            ("SINGLE_SELECTION", 0),
            ("SINGLE_INTERVAL_SELECTION", 1),
            ("MULTIPLE_INTERVAL_SELECTION", 2),
        ],
        _ => &[],
    };
    for &(key, value) in constants {
        let index = f.pool.entries.len() as u16;
        f.pool.entries.push(Constant::Number(Number::Int(value)));
        f.declare_field(PUBLIC | STATIC | FINAL, key, "I");
        f.fields.last_mut().unwrap().constant = Some(index);
    }
    Some(f)
}

impl ClassFile {
    pub(crate) fn swing_binding(&self) -> bool {
        // A real class file must also have at least its own class and
        // UTF-8 name in the constant pool.
        self.pool.entries.iter().skip(1).all(|entry| {
            matches!(
                entry,
                Constant::Number(Number::Int(_)) | Constant::AsciiText(_) | Constant::String(_)
            )
        }) && (filter::binding(&self.name)
            || self.name == tree_selection::CHOICE
            || frame::binding(&self.name)
            || rows::binding(&self.name)
            || sorter::binding(&self.name)
            || menu::binding(&self.name)
            || column::binding(&self.name)
            || events::binding(&self.name)
            || undo::binding(&self.name)
            || text::binding(&self.name)
            || laf::binding(&self.name)
            || component::binding(&self.name)
            || resources::binding(&self.name)
            || matches!(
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
                    | selection::SELECTION
                    | selection::SELECTION_EVENT
                    | UTILITIES
                    | size::SIZE
                    | path::PATH
                    | path::TREE_EVENT
                    | button::BUTTON
                    | button::TOGGLE
                    | button::GROUP
            ))
    }
}

#[cfg(test)]
mod inventory;
