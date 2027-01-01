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
pub mod accessor;
pub mod action;
pub mod async_box;
pub mod attributes;
pub mod autoscroll;
pub mod basic_borders;
pub mod basic_html;
pub mod basic_look;
pub mod bounds;
pub mod bundles;
pub mod button;
pub mod button_ui;
pub mod cached_painter;
pub mod caption;
pub mod caret;
pub mod chooser_extras;
pub mod color_ui;
pub mod colorchooser;
pub mod column;
pub mod combo;
pub mod component;
pub mod component_events;
mod container_annotation;
pub mod css;
pub mod debug_graphics;
pub mod default_views;
pub mod defaults;
pub mod description;
pub mod desktop_property;
pub mod document_roots;
pub mod dtd;
pub mod editor;
pub mod editor_kit;
pub mod element_attributes;
pub mod element_buffer;
pub mod element_cursor;
pub mod element_edit;
pub mod element_spec;
pub mod events;
pub mod filechooser;
pub mod filter;
pub mod focus;
pub mod formatter;
pub mod frame;
pub mod group_layout;
pub mod hierarchy;
pub mod highlighter;
pub mod html;
pub mod html_actions;
pub mod html_component;
pub mod html_edit;
pub mod html_event;
pub mod html_hooks;
pub mod html_info;
pub mod html_iterator;
pub mod html_kit;
pub mod html_lookup;
pub mod html_nodes;
pub mod html_parser;
pub mod html_reader;
pub mod html_structure;
pub mod html_table_access;
pub mod html_views;
pub mod html_writer;
pub mod hyperlink;
pub mod icon;
pub mod icon_factory;
mod interfaces;
pub mod internal_support;
pub mod jlist;
pub mod keyboard;
pub mod label_layout;
pub mod laf;
pub mod layer;
pub mod layers;
pub mod layout_queue;
pub mod lazy_defaults;
pub mod list;
pub mod look_keys;
pub mod lookup;
pub mod maps;
pub mod menu;
pub mod menu_layout;
pub mod menu_ui;
pub mod metal_borders;
pub mod metal_buttons;
pub mod metal_theme;
pub mod metal_toolbar;
pub mod model_events;
pub mod nimbus;
pub mod option_pane;
pub mod painting;
pub mod panel_ui;
pub mod path;
pub mod progress;
pub mod progress_ui;
pub mod range_controls;
pub mod raw_parser;
pub mod renderer;
pub mod repaint;
pub mod resources;
pub mod root;
pub mod rows;
pub mod rtf;
pub mod scroll;
pub mod scroll_delegates;
pub mod scrollbar_ui;
pub mod selection;
pub mod separator_ui;
pub mod size;
pub mod slider_labels;
pub mod slider_ui;
pub mod sorter;
pub mod spinner;
pub mod spinner_editor;
pub mod spinner_ui;
pub mod split;
pub mod spring;
pub mod style;
pub mod style_context;
pub mod style_io;
pub mod style_listeners;
pub mod styled;
pub mod styled_actions;
pub mod synth;
pub mod synth_buttons;
pub mod synth_containers;
pub mod synth_labels;
pub mod synth_menus;
pub mod synth_views;
pub mod tabbed;
pub mod table;
pub mod table_access;
pub mod table_component;
pub mod table_edit;
pub mod table_header;
pub mod table_keys;
pub mod table_layout;
pub mod table_renderers;
pub mod table_sort;
pub mod table_ui;
pub mod text;
pub mod text_actions;
pub mod text_ime;
pub mod text_io;
pub mod text_keys;
pub mod text_print;
pub mod text_table;
pub mod text_utilities;
pub mod text_views;
pub mod timer;
pub mod tip_ui;
pub mod toggle_focus;
pub mod toolbar;
pub mod tooltip;
pub mod top_level;
pub mod transfer;
pub mod tree;
pub mod tree_cache;
pub mod tree_selection;
pub mod tree_ui;
pub mod tree_widget;
pub mod undo;
pub mod utility_events;
pub mod viewport;
pub mod views;
pub mod worker;
pub mod zone;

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

/// The multi-resolution painter inherits an AWT type introduced in Java 9.
/// CachedPainter uses its single-image path on earlier runtimes.
pub fn available(name: &str, release: u16) -> bool {
    name != cached_painter::MULTI || release >= 9
}

/// Reflection resolves all parameter types when inspecting a component.
/// Java 8 has no FocusEvent.Cause, including for inherited overloads.
pub fn definition_for(name: &str, release: u16) -> Option<Definition> {
    if !available(name, release) {
        return None;
    }
    let mut spec = definition(name)?;
    if release < 9 && matches!(name, component::COMPONENT | component::SWITCH) {
        spec.methods.retain(|m| {
            !matches!(
                m.descriptor.as_str(),
                toggle_focus::REQUEST | toggle_focus::WINDOW
            )
        });
    }
    Some(spec)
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
                ("invokeAndWait", "(Ljava/lang/Runnable;)V"),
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
        _ if tree_widget::binding(name) => tree_widget::declare(&mut f, name),
        timer::TIMER => timer::declare(&mut f),
        _ if timer::binding(name) => timer::adapter(&mut f, name),
        _ if option_pane::binding(name) => option_pane::declare(&mut f, name),
        _ if progress::binding(name) => progress::declare(&mut f, name),
        _ if worker::binding(name) => worker::declare(&mut f, name),
        _ if attributes::binding(name) => attributes::declare(&mut f, name),
        _ if layer::declare(&mut f, name) => {}
        _ if style_context::binding(name) => style_context::declare(&mut f, name),
        element_cursor::ITER => element_cursor::declare(&mut f),
        element_attributes::ERROR => element_attributes::declare(&mut f, name),
        style_listeners::WATCH => style_listeners::declare(&mut f, name),
        _ if styled::binding(name) => styled::declare(&mut f, name),
        _ if caret::binding(name) => caret::declare(&mut f, name),
        _ if highlighter::declare(&mut f, name) => {}
        _ if element_spec::binding(name) => element_spec::declare(&mut f, name),
        _ if editor_kit::binding(name) => editor_kit::declare(&mut f, name),
        _ if text_views::binding(name) => text_views::declare(&mut f, name),
        _ if text_actions::binding(name) => text_actions::declare(&mut f, name),
        _ if styled_actions::binding(name) => styled_actions::declare(&mut f, name),
        _ if rtf::binding(name) => rtf::declare(&mut f, name),
        _ if html::binding(name) => html::declare(&mut f, name),
        _ if css::binding(name) => css::declare(&mut f, name),
        _ if html_parser::binding(name) => html_parser::declare(&mut f, name),
        _ if html_kit::binding(name) => {
            html_kit::declare(&mut f, name);
            html_hooks::extend(&mut f, name);
        }
        _ if html_structure::binding(name) => html_structure::declare(&mut f, name),
        _ if html_iterator::binding(name) => html_iterator::declare(&mut f, name),
        _ if html_writer::binding(name) => html_writer::declare(&mut f, name),
        _ if html_event::binding(name) => html_event::declare(&mut f, name),
        _ if html_views::binding(name) => html_views::declare(&mut f, name),
        _ if layout_queue::binding(name) => layout_queue::declare(&mut f, name),
        _ if focus::binding(name) => focus::declare(&mut f, name),
        _ if text_table::binding(name) => text_table::declare(&mut f, name),
        _ if zone::binding(name) => zone::declare(&mut f, name),
        _ if async_box::binding(name) => async_box::declare(&mut f, name),
        _ if dtd::binding(name) => dtd::declare(&mut f, name),
        text_utilities::UTILS => text_utilities::declare(&mut f, name),
        _ if raw_parser::binding(name) => raw_parser::declare(&mut f, name),
        _ if html_actions::binding(name) => html_actions::declare(&mut f, name),
        _ if element_edit::binding(name) => element_edit::declare(&mut f, name),
        _ if html_reader::binding(name) => html_reader::declare(&mut f, name),
        _ if text_print::binding(name) => text_print::declare(&mut f, name),
        text_ime::HANDLER => text_ime::declare(&mut f),
        _ if text_keys::binding(name) => text_keys::declare(&mut f, name),
        _ if tree_cache::binding(name) => tree_cache::declare(&mut f, name),
        _ if element_buffer::binding(name) => element_buffer::declare(&mut f, name),
        _ if document_roots::binding(name) => document_roots::declare(&mut f, name),
        _ if table_access::binding(name) => table_access::declare(&mut f, name),
        _ if nimbus::binding(name) => nimbus::declare(&mut f, name),
        autoscroll::AUTO => autoscroll::declare(&mut f),
        _ if metal_borders::binding(name) => metal_borders::declare(&mut f, name),
        _ if basic_borders::binding(name) => basic_borders::declare(&mut f, name),
        _ if metal_toolbar::binding(name) => metal_toolbar::declare(&mut f, name),
        debug_graphics::DEBUG => debug_graphics::declare(&mut f),
        _ if synth::binding(name) => synth::declare(&mut f, name),
        _ if menu_ui::binding(name) => menu_ui::declare(&mut f, name),
        _ if button_ui::binding(name) => button_ui::declare(&mut f, name),
        _ if tip_ui::binding(name) => tip_ui::declare(&mut f, name),
        _ if tooltip::binding(name) => tooltip::declare(&mut f, name),
        _ if transfer::owns(name) => transfer::declare(&mut f, name),
        _ if table_component::nested(name) => table_component::declare(&mut f, name),
        _ if table_ui::binding(name) => table_ui::declare(&mut f, name),
        _ if tree_ui::binding(name) => tree_ui::declare(&mut f, name),
        _ if name == table_keys::ACTIONS => table_keys::action(&mut f),
        _ if table_header::binding(name) => table_header::declare(&mut f, name),
        _ if table_renderers::nested(name) => table_renderers::declare_nested(&mut f, name),
        _ if table_edit::nested(name) => table_edit::declare_nested(&mut f, name),
        _ if views::binding(name) => views::declare(&mut f, name),
        _ if tabbed::ui::binding(name) => tabbed::ui::declare(&mut f, name),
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
        _ if synth_menus::binding(name) => synth_menus::declare(&mut f, name),
        _ if basic_html::binding(name) => basic_html::declare(&mut f, name),
        _ if default_views::binding(name) => default_views::extend(&mut f, name),
        _ if metal_theme::binding(name) => metal_theme::extend(&mut f, name),
        _ if icon_factory::binding(name) => icon_factory::declare(&mut f, name),
        _ if synth_containers::binding(name) => synth_containers::declare(&mut f, name),
        basic_look::AUDIO => basic_look::extend(&mut f, name),
        _ if spinner_ui::binding(name) => spinner_ui::declare(&mut f, name),
        _ if lazy_defaults::binding(name) => lazy_defaults::extend(&mut f, name),
        model_events::LEGACY_BUTTON => model_events::legacy(&mut f),
        _ if scrollbar_ui::binding(name) => scrollbar_ui::declare(&mut f, name),
        _ if progress_ui::binding(name) => progress_ui::declare(&mut f, name),
        _ if scroll_delegates::binding(name) => scroll_delegates::declare(&mut f, name),
        _ if color_ui::binding(name) => color_ui::declare(&mut f, name),
        _ if bundles::binding(name) => bundles::declare(&mut f, name),
        _ if menu_layout::binding(name) => menu_layout::declare(&mut f, name),
        _ if cached_painter::binding(name) => cached_painter::declare(&mut f, name),
        _ if html_component::binding(name) => html_component::declare(&mut f, name),
        _ if painting::binding(name) => painting::declare(&mut f, name),
        _ if html_info::binding(name) => html_info::declare(&mut f, name),
        _ if html_nodes::binding(name) => html_nodes::declare(&mut f, name),
        _ if lookup::binding(name) => lookup::declare(&mut f, name),
        _ if html_table_access::binding(name) => html_table_access::declare(&mut f, name),
        _ if internal_support::binding(name) => internal_support::declare(&mut f, name),
        _ if accessor::binding(name) => accessor::declare(&mut f, name),
        _ if desktop_property::binding(name) => desktop_property::declare(&mut f, name),
        _ if slider_ui::binding(name) => slider_ui::declare(&mut f, name),
        _ if slider_labels::binding(name) => slider_labels::extend(&mut f, name),
        _ if name == top_level::HAS_TRANSFER || top_level::binding(name) => {
            top_level::declare(&mut f, name)
        }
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
        frame::desktop::PANE => &[("LIVE_DRAG_MODE", 0), ("OUTLINE_DRAG_MODE", 1)],
        highlighter::VIEW => &[
            ("BadBreakWeight", 0),
            ("GoodBreakWeight", 1000),
            ("ExcellentBreakWeight", 2000),
            ("ForcedBreakWeight", 3000),
            ("X_AXIS", 0),
            ("Y_AXIS", 1),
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
    if matches!(name, views::TABLE | table_header::HEADER) {
        table_access::accessor(&mut f);
    }
    accessible::context_accessor(&mut f, name);
    if matches!(name, range_controls::SLIDER | range_controls::BAR) {
        slider_labels::extend(&mut f, name);
    }
    description::extend(&mut f, name);
    model_events::extend(&mut f, name);
    toggle_focus::extend(&mut f, name);
    caption::extend(&mut f, name);
    if name == laf::BASIC {
        basic_look::extend(&mut f, name);
    }
    if name == laf::METAL {
        metal_theme::extend(&mut f, name);
    }
    if matches!(name, defaults::LAYERS | laf::DEFAULTS) {
        default_views::extend(&mut f, name);
    }
    chooser_extras::extend(&mut f, name);
    utility_events::extend(&mut f, name);
    if matches!(name, laf::LAF | laf::INFO | laf::DEFAULTS) {
        lazy_defaults::extend(&mut f, name);
    }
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
        || metal_borders::binding(name)
        || basic_borders::binding(name)
        || metal_toolbar::binding(name)
        || name == autoscroll::AUTO
        || name == tree_selection::extras::PLACE
        || name == tree_selection::CHOICE
        || synth_menus::binding(name)
        || basic_html::binding(name)
        || default_views::binding(name)
        || metal_theme::binding(name)
        || icon_factory::binding(name)
        || synth_containers::binding(name)
        || name == basic_look::AUDIO
        || spinner_ui::binding(name)
        || lazy_defaults::binding(name)
        || name == model_events::LEGACY_BUTTON
        || scrollbar_ui::binding(name)
        || progress_ui::binding(name)
        || scroll_delegates::binding(name)
        || color_ui::binding(name)
        || bundles::binding(name)
        || menu_layout::binding(name)
        || cached_painter::binding(name)
        || html_component::binding(name)
        || painting::binding(name)
        || html_info::binding(name)
        || html_nodes::binding(name)
        || lookup::binding(name)
        || html_table_access::binding(name)
        || internal_support::binding(name)
        || accessor::binding(name)
        || desktop_property::binding(name)
        || slider_ui::binding(name)
        || tabbed::ui::binding(name)
        || slider_labels::binding(name)
        || top_level::binding(name)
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
        || tree_widget::binding(name)
        || timer::binding(name)
        || option_pane::binding(name)
        || progress::binding(name)
        || worker::binding(name)
        || attributes::binding(name)
        || layer::binding(name)
        || style_context::binding(name)
        || name == element_cursor::ITER
        || element_attributes::binding(name)
        || name == style_listeners::WATCH
        || styled::binding(name)
        || caret::binding(name)
        || highlighter::binding(name)
        || element_spec::binding(name)
        || editor_kit::binding(name)
        || text_views::binding(name)
        || text_actions::binding(name)
        || styled_actions::binding(name)
        || rtf::binding(name)
        || html::binding(name)
        || css::binding(name)
        || html_parser::binding(name)
        || html_kit::binding(name)
        || html_structure::binding(name)
        || html_iterator::binding(name)
        || html_writer::binding(name)
        || html_event::binding(name)
        || html_views::binding(name)
        || layout_queue::binding(name)
        || focus::binding(name)
        || text_table::binding(name)
        || zone::binding(name)
        || async_box::binding(name)
        || dtd::binding(name)
        || name == text_utilities::UTILS
        || raw_parser::binding(name)
        || html_actions::binding(name)
        || element_edit::binding(name)
        || html_reader::binding(name)
        || text_print::binding(name)
        || name == text_ime::HANDLER
        || text_keys::binding(name)
        || tree_cache::binding(name)
        || element_buffer::binding(name)
        || document_roots::binding(name)
        || table_access::binding(name)
        || nimbus::binding(name)
        || synth::binding(name)
        || menu_ui::binding(name)
        || button_ui::binding(name)
        || tip_ui::binding(name)
        || tooltip::binding(name)
        || transfer::owns(name)
        || table_component::nested(name)
        || table_ui::binding(name)
        || tree_ui::binding(name)
        || name == table_keys::ACTIONS
        || table_header::binding(name)
        || table_renderers::nested(name)
        || table_edit::nested(name)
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
        || name == debug_graphics::DEBUG
        || tree::navigation::binding(name)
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
