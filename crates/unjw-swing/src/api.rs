//! Swing class definitions for runtimes embedding this crate. These describe
//! the public ABI and private state, without any dependency on the VM.
#[derive(Debug)]
pub struct Definition {
    pub access: u16,
    pub super_class: Option<String>,
    pub signature: Option<String>,
    pub interfaces: Vec<String>,
    pub fields: Vec<FieldDefinition>,
    pub methods: Vec<MethodDefinition>,
    pub constants: Vec<Literal>,
    pub visible_annotations: Option<Vec<u8>>,
}
#[derive(Debug)]
pub enum Literal {
    Integer(i32),
    Text(String),
    String(u16),
}
#[derive(Debug)]
pub struct FieldDefinition {
    pub access: u16,
    pub name: String,
    pub descriptor: String,
    pub constant: Option<u16>,
}
#[derive(Debug)]
pub struct MethodDefinition {
    pub access: u16,
    pub name: String,
    pub descriptor: String,
    pub annotation_default: Option<Vec<u8>>,
}
impl Definition {
    fn new() -> Self {
        Self {
            access: PUBLIC,
            super_class: Some("java/lang/Object".into()),
            signature: None,
            interfaces: vec![],
            fields: vec![],
            methods: vec![],
            constants: vec![],
            visible_annotations: None,
        }
    }
    fn declare_field(&mut self, access: u16, name: &str, descriptor: &str) {
        self.fields.push(FieldDefinition {
            access,
            name: name.into(),
            descriptor: descriptor.into(),
            constant: None,
        });
    }
    fn declare_method(&mut self, access: u16, name: &str, descriptor: &str) {
        self.methods.push(MethodDefinition {
            access,
            name: name.into(),
            descriptor: descriptor.into(),
            annotation_default: None,
        });
    }
    // JVM annotation values and ConstantValue attributes use one-based indices.
    fn literal(&mut self, value: Literal) -> u16 {
        self.constants.push(value);
        self.constants
            .len()
            .try_into()
            .expect("Swing constant table overflow")
    }
}
const PUBLIC: u16 = 0x0001;
const PRIVATE: u16 = 0x0002;
const STATIC: u16 = 0x0008;
const TRANSIENT: u16 = 0x0080;
const FINAL: u16 = 0x0010;
const SYNCHRONIZED: u16 = 0x0020;
const BRIDGE: u16 = 0x0040;
const VARARGS: u16 = 0x0080;
const NATIVE: u16 = 0x0100;
const INTERFACE: u16 = 0x0200;
const ABSTRACT: u16 = 0x0400;
const PROTECTED: u16 = 0x0004;
const SYNTHETIC: u16 = 0x1000;
const ANNOTATION: u16 = 0x2000;
const ENUM: u16 = 0x4000;
pub mod accessible;
pub mod action;
pub mod bounds;
pub mod button;
pub mod colorchooser;
pub mod column;
pub mod combo;
pub mod component;
pub mod component_events;
mod container_annotation;
pub mod defaults;
pub mod editor;
pub mod events;
pub mod filechooser;
pub mod filter;
pub mod formatter;
pub mod frame;
pub mod group_layout;
pub mod hierarchy;
pub mod icon;
mod interfaces;
pub mod jlist;
pub mod keyboard;
pub mod label_layout;
pub mod laf;
pub mod layers;
pub mod list;
pub mod look_keys;
pub mod maps;
pub mod menu;
pub mod path;
pub mod range_controls;
pub mod renderer;
pub mod repaint;
pub mod resources;
pub mod root;
pub mod rows;
pub mod scroll;
pub mod selection;
pub mod size;
pub mod sorter;
pub mod spinner;
pub mod split;
pub mod spring;
pub mod style;
pub mod tabbed;
pub mod table;
pub mod text;
pub mod toolbar;
pub mod tree;
pub mod tree_selection;
pub mod undo;
pub mod viewport;
pub mod views;

pub const ACTION_API: &str = "javax/swing/Action";
pub const SYNTH_ICON: &str = "javax/swing/plaf/synth/SynthIcon";
pub const UTILITIES: &str = "javax/swing/SwingUtilities";
pub const SINGLE: &str = "javax/swing/DefaultSingleSelectionModel";
const SINGLE_MODEL: &str = "javax/swing/SingleSelectionModel";
const RANGE: &str = "javax/swing/DefaultBoundedRangeModel";
const MODEL: &str = "javax/swing/BoundedRangeModel";
const LISTENER: &str = "javax/swing/event/ChangeListener";
const EVENT: &str = "javax/swing/event/ChangeEvent";
const NODE: &str = "javax/swing/UnjwListener";

fn string_constant(f: &mut Definition, access: u16, key: &str, value: &str) {
    let text = f.literal(Literal::Text(value.into()));
    let index = f.literal(Literal::String(text));
    f.declare_field(access | STATIC | FINAL, key, "Ljava/lang/String;");
    f.fields.last_mut().unwrap().constant = Some(index);
}

pub fn definition(name: &str) -> Option<Definition> {
    let mut f = Definition::new();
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
        keyboard::STANDIN => keyboard::standin(&mut f),
        _ if accessible::declare(&mut f, name) => {}
        repaint::MANAGER | repaint::TASK => repaint::declare(&mut f, name),
        component_events::NOTIFIER => component_events::notifier(&mut f),
        renderer::PANE => renderer::declare(&mut f),
        UTILITIES => {
            label_layout::declare(&mut f);
            hierarchy::declare(&mut f);
            for desc in [renderer::RECT, renderer::COORDS] {
                f.declare_method(PUBLIC | STATIC | NATIVE, "paintComponent", desc);
            }
            f.declare_method(
                PUBLIC | STATIC | NATIVE,
                "processKeyBindings",
                keyboard::PROCESS,
            );
            f.declare_method(
                STATIC | NATIVE,
                "isSwingComponent",
                keyboard::CHECK_COMPONENT,
            );
            for (key, desc) in maps::UI_METHODS {
                f.declare_method(PUBLIC | STATIC | NATIVE, key, desc);
            }
            for (key, desc) in maps::UI_TESTS {
                f.declare_method(PRIVATE | STATIC | NATIVE, key, desc);
            }
            f.declare_method(PUBLIC | STATIC | NATIVE, "notifyAction", keyboard::NOTIFY);
            for (key, desc) in keyboard::CALLBACKS {
                f.declare_method(PRIVATE | STATIC | NATIVE, key, desc);
            }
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
        size::SEQUENCE => size::declare_sequence(&mut f),
        root::ROOT | root::ROOT_LAYOUT | root::MENU => root::declare(&mut f, name),
        layers::LAYERS => layers::declare(&mut f),
        size::BOX | size::FILLER => size::box_component(&mut f, name == size::FILLER),
        size::BOX_LAYOUT | size::OVERLAY => size::layout(&mut f, name == size::BOX_LAYOUT),
        _ if toolbar::binding(name) => toolbar::declare(&mut f, name),
        _ if views::binding(name) => views::declare(&mut f, name),
        tabbed::PANE | tabbed::RELAY | tabbed::LAYOUT | tabbed::PAGE => {
            tabbed::declare(&mut f, name)
        }
        _ if combo::binding(name) => combo::declare(&mut f, name),
        _ if jlist::binding(name) => jlist::declare(&mut f, name),
        _ if group_layout::binding(name) => group_layout::declare(&mut f, name),
        _ if spring::binding(name) => spring::declare(&mut f, name),
        scroll::HANDLER => scroll::handler(&mut f),
        _ if split::binding(name) => split::declare(&mut f, name),
        _ if scroll::binding(name) => scroll::declare(&mut f, name),
        _ if style::binding(name) => style::declare(&mut f, name),
        _ if viewport::binding(name) => viewport::declare(&mut f, name),
        size::SIZE => size::declare(&mut f),
        look_keys::BINDING => look_keys::declare(&mut f),
        _ if editor::binding(name) => editor::default_editor(&mut f, name),
        editor::EDITOR_BASE | editor::UNSUPPORTED | editor::CONTAINER_ANNOTATION => {
            editor::declare(&mut f, name)
        }
        _ if column::declare(&mut f, name) => {}
        _ if maps::declare(&mut f, name) => {}
        _ if action::declare(&mut f, name) => {}
        _ if colorchooser::declare(&mut f, name) => {}
        _ if icon::declare(&mut f, name) => {}
        _ if filechooser::declare(&mut f, name) => {}
        _ if filter::declare(&mut f, name) => {}
        _ if tree_selection::declare(&mut f, name) => {}
        _ if frame::declare(&mut f, name) => {}
        _ if rows::declare(&mut f, name) => {}
        _ if range_controls::declare(&mut f, name) => {}
        _ if spinner::declare(&mut f, name) => {}
        _ if sorter::declare(&mut f, name) => {}
        _ if menu::declare(&mut f, name) => {}
        _ if events::declare(&mut f, name) => {}
        _ if undo::declare(&mut f, name) => {}
        _ if formatter::declare(&mut f, name) => {}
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
        _ if interfaces::declare(&mut f, name) => {}
        _ => return None,
    }
    let properties: &[(&str, &str)] = match name {
        component::COMPONENT => &[("TOOL_TIP_TEXT_KEY", "ToolTipText")],
        component::ABSTRACT_BUTTON => &[
            ("MODEL_CHANGED_PROPERTY", "model"),
            ("TEXT_CHANGED_PROPERTY", "text"),
            ("MNEMONIC_CHANGED_PROPERTY", "mnemonic"),
            ("MARGIN_CHANGED_PROPERTY", "margin"),
            ("VERTICAL_ALIGNMENT_CHANGED_PROPERTY", "verticalAlignment"),
            (
                "HORIZONTAL_ALIGNMENT_CHANGED_PROPERTY",
                "horizontalAlignment",
            ),
            (
                "VERTICAL_TEXT_POSITION_CHANGED_PROPERTY",
                "verticalTextPosition",
            ),
            (
                "HORIZONTAL_TEXT_POSITION_CHANGED_PROPERTY",
                "horizontalTextPosition",
            ),
            ("BORDER_PAINTED_CHANGED_PROPERTY", "borderPainted"),
            ("FOCUS_PAINTED_CHANGED_PROPERTY", "focusPainted"),
            ("ROLLOVER_ENABLED_CHANGED_PROPERTY", "rolloverEnabled"),
            ("CONTENT_AREA_FILLED_CHANGED_PROPERTY", "contentAreaFilled"),
            ("ICON_CHANGED_PROPERTY", "icon"),
            ("PRESSED_ICON_CHANGED_PROPERTY", "pressedIcon"),
            ("SELECTED_ICON_CHANGED_PROPERTY", "selectedIcon"),
            ("ROLLOVER_ICON_CHANGED_PROPERTY", "rolloverIcon"),
            (
                "ROLLOVER_SELECTED_ICON_CHANGED_PROPERTY",
                "rolloverSelectedIcon",
            ),
            ("DISABLED_ICON_CHANGED_PROPERTY", "disabledIcon"),
            (
                "DISABLED_SELECTED_ICON_CHANGED_PROPERTY",
                "disabledSelectedIcon",
            ),
        ],
        component::CHECK => &[("BORDER_PAINTED_FLAT_CHANGED_PROPERTY", "borderPaintedFlat")],
        text::INPUT => &[("notifyAction", "notify-field-accept")],
        text::TEXT_COMPONENT => &[
            ("FOCUS_ACCELERATOR_KEY", "focusAcceleratorKey"),
            ("DEFAULT_KEYMAP", "default"),
        ],
        text::BASE_DOC => {
            string_constant(
                &mut f,
                PROTECTED,
                "BAD_LOCATION",
                "document location failure",
            );
            &[
                ("ParagraphElementName", "paragraph"),
                ("ContentElementName", "content"),
                ("SectionElementName", "section"),
                ("BidiElementName", "bidi level"),
                ("ElementNameAttribute", "$ename"),
            ]
        }
        text::PLAIN => &[
            ("tabSizeAttribute", "tabSize"),
            ("lineLimitAttribute", "lineLimit"),
        ],
        _ => &[],
    };
    for &(key, value) in properties {
        string_constant(&mut f, PUBLIC, key, value)
    }
    let constants: &[(&str, i32)] = match name {
        formatter::FORMATTED => &[
            ("COMMIT", 0),
            ("COMMIT_OR_REVERT", 1),
            ("REVERT", 2),
            ("PERSIST", 3),
        ],
        component::COMPONENT => &[
            ("WHEN_FOCUSED", 0),
            ("WHEN_ANCESTOR_OF_FOCUSED_COMPONENT", 1),
            ("WHEN_IN_FOCUSED_WINDOW", 2),
            ("UNDEFINED_CONDITION", -1),
        ],
        tabbed::PANE => &[("WRAP_TAB_LAYOUT", 0), ("SCROLL_TAB_LAYOUT", 1)],
        "javax/swing/ScrollPaneConstants" => &[
            ("VERTICAL_SCROLLBAR_AS_NEEDED", 20),
            ("VERTICAL_SCROLLBAR_NEVER", 21),
            ("VERTICAL_SCROLLBAR_ALWAYS", 22),
            ("HORIZONTAL_SCROLLBAR_AS_NEEDED", 30),
            ("HORIZONTAL_SCROLLBAR_NEVER", 31),
            ("HORIZONTAL_SCROLLBAR_ALWAYS", 32),
        ],
        "javax/swing/plaf/synth/SynthConstants" => &[
            ("ENABLED", 1),
            ("MOUSE_OVER", 2),
            ("PRESSED", 4),
            ("DISABLED", 8),
            ("FOCUSED", 256),
            ("SELECTED", 512),
            ("DEFAULT", 1024),
        ],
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
        resources::TITLED => &[
            ("DEFAULT_POSITION", 0),
            ("ABOVE_TOP", 1),
            ("TOP", 2),
            ("BELOW_TOP", 3),
            ("ABOVE_BOTTOM", 4),
            ("BOTTOM", 5),
            ("BELOW_BOTTOM", 6),
            ("DEFAULT_JUSTIFICATION", 0),
            ("LEFT", 1),
            ("CENTER", 2),
            ("RIGHT", 3),
            ("LEADING", 4),
            ("TRAILING", 5),
        ],
        resources::BEVEL | resources::ETCH => &[("RAISED", 0), ("LOWERED", 1)],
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
        let index = f.literal(Literal::Integer(value));
        f.declare_field(PUBLIC | STATIC | FINAL, key, "I");
        f.fields.last_mut().unwrap().constant = Some(index);
    }
    accessible::context_accessor(&mut f, name);
    container_annotation::attach(&mut f, name);
    Some(f)
}

pub fn binding(name: &str) -> bool {
    matches!(name, action::ACTION | action::STROKE)
        || accessible::binding(name)
        || matches!(name, repaint::MANAGER | repaint::TASK)
        || name == component_events::NOTIFIER
        || name == renderer::PANE
        || name == keyboard::STANDIN
        || maps::base(name).is_some()
        || colorchooser::binding(name)
        || icon::binding(name)
        || filechooser::binding(name)
        || filter::binding(name)
        || matches!(name, ACTION_API | SYNTH_ICON)
        || name == tree_selection::CHOICE
        || frame::binding(name)
        || rows::binding(name)
        || range_controls::binding(name)
        || spinner::binding(name)
        || sorter::binding(name)
        || menu::binding(name)
        || matches!(
            name,
            tabbed::PANE | tabbed::RELAY | tabbed::LAYOUT | tabbed::PAGE
        )
        || toolbar::binding(name)
        || views::binding(name)
        || editor::binding(name)
        || combo::binding(name)
        || jlist::binding(name)
        || group_layout::binding(name)
        || spring::binding(name)
        || name == scroll::HANDLER
        || split::binding(name)
        || scroll::binding(name)
        || style::binding(name)
        || viewport::binding(name)
        || matches!(
            name,
            look_keys::BINDING
                | editor::EDITOR_BASE
                | editor::UNSUPPORTED
                | editor::CONTAINER_ANNOTATION
        )
        || column::binding(name)
        || events::binding(name)
        || undo::binding(name)
        || formatter::binding(name)
        || text::binding(name)
        || laf::binding(name)
        || component::binding(name)
        || resources::binding(name)
        || matches!(
            name,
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
                | root::ROOT
                | root::ROOT_LAYOUT
                | root::MENU
                | layers::LAYERS
                | size::BOX
                | size::FILLER
                | size::BOX_LAYOUT
                | size::OVERLAY
                | size::SIZE
                | size::SEQUENCE
                | path::PATH
                | path::TREE_EVENT
                | button::BUTTON
                | button::TOGGLE
                | button::GROUP
        )
}
