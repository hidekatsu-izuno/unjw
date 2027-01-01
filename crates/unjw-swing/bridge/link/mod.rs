//! Bind the primitive Rust models to Java object fields. References and
//! virtual calls (including subclass overrides) must stay in the guest heap.
use super::super::documents::{cast, field, nonnull, throw};
use super::*;
use W::*;
mod accessible;
mod action;
mod action_event;
mod ancestor;
#[cfg(test)]
mod audit;
mod basic_label;
mod basic_menu;
mod bounds;
mod button;
mod button_action;
mod component;
mod component_events;
mod component_paint;
mod defaults;
mod editor;
mod event_dispatch;
mod keyboard;
mod label_keys;
mod label_layout;
mod layers;
mod layout;
mod look_keys;
mod maps;
mod root;
use unjw_swing::api::button::*;
use unjw_swing::api::component::ABSTRACT_BUTTON;
mod accessor;
mod attributes;
mod autoscroll;
mod basic_borders;
mod basic_html;
mod basic_look;
mod bundle_aliases;
mod bundles;
mod button_ui;
mod cached_painter;
mod caption;
mod caret;
mod cell_editor;
mod chooser_extras;
mod color_ui;
mod colorchooser;
mod column;
mod combo;
mod component_description;
mod constraints;
mod css;
mod debug_graphics;
mod default_views;
mod description;
mod desktop_property;
mod document_roots;
mod dtd;
mod editor_kit;
mod element_attributes;
mod element_buffer;
mod element_cursor;
mod element_edit;
mod element_spec;
mod events;
mod filechooser;
mod filter;
mod focus;
mod formatter;
mod frame;
mod geometry;
mod group_layout;
mod hierarchy;
mod highlighter;
mod html;
mod html_actions;
mod html_component;
mod html_edit;
mod html_event;
mod html_hooks;
mod html_info;
mod html_iterator;
mod html_kit;
mod html_lookup;
mod html_nodes;
mod html_parser;
mod html_reader;
mod html_structure;
mod html_table_access;
mod html_views;
mod html_writer;
mod hyperlink;
mod icon;
mod icon_factory;
mod internal_support;
mod jlist;
mod laf;
mod layer;
mod layout_queue;
mod lazy_defaults;
mod list;
mod list_access;
mod list_ui;
mod lookup;
mod menu;
mod menu_access;
mod menu_item;
mod menu_layout;
mod menu_registration;
mod menu_ui;
mod metal_borders;
mod metal_buttons;
mod metal_theme;
mod metal_toolbar;
mod model_events;
mod nimbus;
mod option_pane;
mod painting;
mod panel_ui;
mod path;
mod popup_menu;
mod progress;
mod progress_ui;
mod properties;
mod range_controls;
mod raw_parser;
mod renderer;
mod repaint;
mod resources;
mod rows;
mod rtf;
mod scroll;
mod scroll_delegates;
mod scroll_ui;
mod scrollbar_ui;
mod separator_ui;
mod slider_labels;
mod slider_ui;
mod sorter;
mod spinner;
mod spinner_editor;
mod spinner_ui;
mod split;
mod spring;
mod spring_layout;
mod style;
mod style_context;
mod style_io;
mod style_listeners;
mod styled;
mod styled_actions;
mod submenu;
mod synth;
mod synth_buttons;
mod synth_containers;
mod synth_labels;
mod synth_menus;
mod synth_views;
mod tab_access;
mod tabbed;
mod table_access;
mod table_component;
mod table_edit;
mod table_header;
mod table_keys;
mod table_layout;
mod table_renderers;
mod table_sort;
mod table_ui;
mod text;
mod text_access;
mod text_actions;
mod text_ime;
mod text_io;
mod text_keys;
mod text_print;
mod text_table;
mod text_utilities;
mod text_views;
mod timer;
mod tip_ui;
mod toggle_focus;
mod toolbar;
mod tooltip;
mod top_level;
mod transfer;
mod tree_cache;
mod tree_selection;
mod tree_ui;
mod tree_widget;
mod utility_events;
mod view_array;
mod viewport;
mod views;
mod worker;

use unjw_swing::api::undo::*;
mod tree_events;
use unjw_swing::api::path::{PATH, TREE_ARRAY, TREE_EVENT, TREE_HELPER, TREE_LISTENER};
mod selection;
mod size;
use unjw_swing::api::selection::*;
mod table;
mod tree;
use unjw_swing::api::list::{BASE, COMBO, DATA, DATA_ARRAY, DATA_LISTENER, LIST};
use unjw_swing::api::table::*;
const EVENT: &str = "javax/swing/event/ChangeEvent";
const LISTENER: &str = "javax/swing/event/ChangeListener";
const NODE: &str = "javax/swing/UnjwListener";

fn method(class: &str, name: &str, descriptor: &str) -> MethodRef {
    MethodRef {
        class: class.into(),
        name: name.into(),
        descriptor: descriptor.into(),
    }
}
fn store(class: u32, index: u32) -> W<'static> {
    StructSet {
        struct_type_index: class,
        field_index: index,
    }
}
fn read_slot<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    owner: &str,
    key: &str,
    ty: &str,
) -> Result<u32> {
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: owner.into(),
            name: key.into(),
            descriptor: ty.into(),
        },
        false,
        false,
    )?
    .index)
}
fn slot<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    owner: &str,
    key: &str,
    ty: &str,
) -> Result<u32> {
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: owner.into(),
            name: key.into(),
            descriptor: ty.into(),
        },
        false,
        true,
    )?
    .index)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    {
        if unjw_swing::api::accessor::handles(&m.class, &m.name) {
            return accessor::bind(l, class, m);
        }
        use unjw_swing::api::{combo::BOX as KEY_COMBO, component::COMPONENT as KEY_COMPONENT};
        if matches!(
            (m.class.as_str(), m.name.as_str()),
            (
                KEY_COMPONENT,
                "processComponentKeyEvent"
                    | "processKeyEvent"
                    | "routeComponentKey"
                    | "readPressedKeys"
                    | "writePressedKeys"
            ) | (KEY_COMBO, "processKeyEvent" | "processKeyBinding")
        ) {
            return keyboard::dispatch(l, class, m);
        }
        if m.name == "paramString" && unjw_swing::api::description::binding(&m.class) {
            return description::bind(l, class, m);
        }
        if unjw_swing::api::separator_ui::handles(&m.class, &m.name) {
            return separator_ui::bind(l, class, m);
        }
        if m.class == unjw_swing::api::root::MENU
            && matches!(m.name.as_str(), "addNotify" | "removeNotify" | "routeMenus")
        {
            return menu_registration::bind(l, class, m);
        }
        if unjw_swing::api::toggle_focus::handles(&m.class, &m.name, &m.descriptor) {
            return toggle_focus::bind(l, class, m);
        }
        if unjw_swing::api::synth_views::handles(&m.class, &m.name) {
            return synth_views::bind(l, class, m);
        }
        if unjw_swing::api::synth_labels::handles(&m.class, &m.name) {
            return synth_labels::bind(l, class, m);
        }
        if unjw_swing::api::synth_buttons::handles(&m.class, &m.name) {
            return synth_buttons::bind(l, class, m);
        }
        if unjw_swing::api::synth_menus::handles(&m.class, &m.name) {
            return synth_menus::bind(l, class, m);
        }
        if unjw_swing::api::spinner_ui::handles(&m.class) {
            return spinner_ui::bind(l, class, m);
        }
        if unjw_swing::api::lazy_defaults::handles(&m.class, &m.name) {
            return lazy_defaults::bind(l, class, m);
        }
        if m.class == unjw_swing::api::model_events::LEGACY_BUTTON {
            return model_events::legacy(l, class, m);
        }
        if unjw_swing::api::basic_html::binding(&m.class) {
            return basic_html::bind(l, class, m);
        }
        if unjw_swing::api::default_views::handles(&m.class, &m.name) {
            return default_views::bind(l, class, m);
        }
        if unjw_swing::api::metal_theme::handles(&m.class, &m.name) {
            return metal_theme::bind(l, class, m);
        }
        if unjw_swing::api::icon_factory::binding(&m.class) {
            return icon_factory::bind(l, class, m);
        }
        if unjw_swing::api::synth_containers::handles(&m.class, &m.name) {
            return synth_containers::bind(l, class, m);
        }
        if unjw_swing::api::basic_look::handles(&m.class, &m.name) {
            return basic_look::bind(l, class, m);
        }
        if unjw_swing::api::caption::handles(&m.class, &m.name) {
            return caption::bind(l, class, m);
        }
        if unjw_swing::api::utility_events::handles(&m.class, &m.name) {
            return utility_events::bind(l, class, m);
        }
        if unjw_swing::api::chooser_extras::handles(&m.class, &m.name) {
            return chooser_extras::bind(l, class, m);
        }
        if unjw_swing::api::scrollbar_ui::handles(&m.class, &m.name) {
            return scrollbar_ui::bind(l, class, m);
        }
        if unjw_swing::api::progress_ui::handles(&m.class) {
            return progress_ui::bind(l, class, m);
        }
        if unjw_swing::api::scroll_delegates::handles(&m.class, &m.name) {
            return scroll_delegates::bind(l, class, m);
        }
        if unjw_swing::api::color_ui::handles(&m.class, &m.name) {
            return color_ui::bind(l, class, m);
        }
        if unjw_swing::api::bundles::binding(&m.class) {
            return bundles::bind(l, class, m);
        }
        if unjw_swing::api::menu_layout::binding(&m.class) {
            return menu_layout::bind(l, class, m);
        }
        if unjw_swing::api::cached_painter::binding(&m.class) {
            return cached_painter::bind(l, class, m);
        }
        if unjw_swing::api::html_component::handles(&m.class, &m.name, &m.descriptor) {
            return html_component::bind(l, class, m);
        }
        if unjw_swing::api::painting::binding(&m.class) {
            return painting::bind(l, class, m);
        }
        if unjw_swing::api::html_info::handles(&m.class, &m.name, &m.descriptor) {
            return html_info::bind(l, class, m);
        }
        if unjw_swing::api::html_nodes::binding(&m.class) {
            return html_nodes::bind(l, class, m);
        }
        if unjw_swing::api::lookup::binding(&m.class) {
            return lookup::bind(l, class, m);
        }
        if unjw_swing::api::html_table_access::binding(&m.class) {
            return html_table_access::bind(l, class, m);
        }
        if unjw_swing::api::internal_support::binding(&m.class) {
            return internal_support::bind(l, class, m);
        }
        if unjw_swing::api::desktop_property::binding(&m.class) {
            return desktop_property::bind(l, class, m);
        }
        if unjw_swing::api::slider_ui::handles(&m.class) {
            return slider_ui::bind(l, class, m);
        }
        if unjw_swing::api::slider_labels::handles(&m.class, &m.name) {
            return slider_labels::bind(l, class, m);
        }
        if unjw_swing::api::panel_ui::handles(&m.class, &m.name) {
            return panel_ui::bind(l, class, m);
        }
        if unjw_swing::api::top_level::binding(&m.class) {
            return top_level::bind(l, class, m);
        }
        if unjw_swing::api::editor::binding(&m.class) {
            return cell_editor::bind(l, class, m);
        }
        if unjw_swing::api::metal_borders::binding(&m.class) {
            return metal_borders::bind(l, class, m);
        }
        if unjw_swing::api::basic_borders::binding(&m.class) {
            return basic_borders::bind(l, class, m);
        }
        if unjw_swing::api::metal_toolbar::handles(&m.class, &m.name) {
            return metal_toolbar::bind(l, class, m);
        }
        if m.class == unjw_swing::api::component::COMPONENT && m.name == "paramString" {
            return component_description::bind(l, class, m);
        }
        if unjw_swing::api::autoscroll::handles(&m.class, &m.name) {
            return autoscroll::bind(l, class, m);
        }
        if unjw_swing::api::debug_graphics::handles(&m.class, &m.name) {
            return debug_graphics::bind(l, class, m);
        }
        if m.class == unjw_swing::api::tree::MUTABLE_NODE && m.name == "<clinit>" {
            return tree::bind(l, class, m, vec![]);
        }
        if unjw_swing::api::tree_widget::binding(&m.class) {
            return tree_widget::bind(l, class, m);
        }
        if unjw_swing::api::table_keys::handles(&m.class, &m.name) {
            return table_keys::bind(l, class, m);
        }
        if unjw_swing::api::timer::binding(&m.class) {
            return timer::bind(l, class, m);
        }
        if unjw_swing::api::option_pane::binding(&m.class) {
            return option_pane::bind(l, class, m);
        }
        if unjw_swing::api::progress::binding(&m.class) {
            return progress::bind(l, class, m);
        }
        if unjw_swing::api::layout_queue::binding(&m.class) {
            return layout_queue::bind(l, class, m);
        }
        if unjw_swing::api::focus::binding(&m.class) {
            return focus::bind(l, class, m);
        }
        if unjw_swing::api::text_table::binding(&m.class) {
            return text_table::bind(l, class, m);
        }
        if unjw_swing::api::async_box::binding(&m.class) || unjw_swing::api::zone::binding(&m.class)
        {
            return text_views::bind(l, class, m);
        }
        if unjw_swing::api::dtd::binding(&m.class) {
            return dtd::bind(l, class, m);
        }
        if unjw_swing::api::text_print::handles(&m.class, &m.name, &m.descriptor) {
            return text_print::bind(l, class, m);
        }
        if unjw_swing::api::text_ime::handles(&m.class, &m.name) {
            return text_ime::bind(l, class, m);
        }
        if unjw_swing::api::text_io::handles(&m.class, &m.name) {
            return text_io::bind(l, class, m);
        }
        if unjw_swing::api::text_utilities::binding(&m.class, &m.name) {
            return text_utilities::bind(l, class, m);
        }
        if unjw_swing::api::raw_parser::binding(&m.class) {
            return raw_parser::bind(l, class, m);
        }
        if unjw_swing::api::tree_cache::binding(&m.class) {
            return tree_cache::bind(l, class, m);
        }
        if unjw_swing::api::worker::binding(&m.class) {
            return worker::bind(l, class, m);
        }
        if unjw_swing::api::attributes::binding(&m.class) {
            return attributes::bind(l, class, m);
        }
        if unjw_swing::api::layer::binding(&m.class) {
            return layer::bind(l, class, m);
        }
        if unjw_swing::api::style_io::handles(&m.class, &m.name) {
            return style_io::bind(l, class, m);
        }
        if unjw_swing::api::style_context::binding(&m.class) {
            return style_context::bind(l, class, m);
        }
        if m.class == unjw_swing::api::element_cursor::ITER {
            return element_cursor::bind(l, class, m);
        }
        if unjw_swing::api::html_hooks::handles(&m.class, &m.name) {
            return html_hooks::bind(l, class, m);
        }
        if unjw_swing::api::html_structure::handles(&m.class, &m.name) {
            return html_structure::bind(l, class, m);
        }
        if unjw_swing::api::html_iterator::handles(&m.class, &m.name) {
            return html_iterator::bind(l, class, m);
        }
        if unjw_swing::api::html_writer::binding(&m.class) {
            return html_writer::bind(l, class, m);
        }
        if unjw_swing::api::html_lookup::handles(&m.class, &m.name) {
            return html_lookup::bind(l, class, m);
        }
        if unjw_swing::api::element_attributes::handles(&m.class, &m.name) {
            return element_attributes::bind(l, class, m);
        }
        if unjw_swing::api::element_buffer::handles(&m.class, &m.name) {
            return element_buffer::bind(l, class, m);
        }
        if unjw_swing::api::style_listeners::handles(&m.class, &m.name) {
            return style_listeners::bind(l, class, m);
        }
        if unjw_swing::api::styled::binding(&m.class) {
            return styled::bind(l, class, m);
        }
        if unjw_swing::api::caret::binding(&m.class)
            || (m.class == unjw_swing::api::text::TEXT_COMPONENT
                && unjw_swing::api::caret::component_method(&m.name))
        {
            return caret::bind(l, class, m);
        }
        if unjw_swing::api::highlighter::handles(&m.class, &m.name) {
            return highlighter::bind(l, class, m);
        }
        if unjw_swing::api::element_spec::binding(&m.class) {
            return element_spec::bind(l, class, m);
        }
        if unjw_swing::api::hyperlink::handles(&m.class, &m.name) {
            return hyperlink::bind(l, class, m);
        }
        if unjw_swing::api::editor_kit::binding(&m.class) {
            return editor_kit::bind(l, class, m);
        }
        if unjw_swing::api::text_views::binding(&m.class) {
            return text_views::bind(l, class, m);
        }
        if unjw_swing::api::text_actions::handles(&m.class, &m.name) {
            return text_actions::bind(l, class, m);
        }
        if unjw_swing::api::styled_actions::binding(&m.class) {
            return styled_actions::bind(l, class, m);
        }
        if unjw_swing::api::rtf::binding(&m.class) {
            return rtf::bind(l, class, m);
        }
        if unjw_swing::api::html::binding(&m.class) {
            return html::bind(l, class, m);
        }
        if unjw_swing::api::css::binding(&m.class) {
            return css::bind(l, class, m);
        }
        if unjw_swing::api::html_parser::binding(&m.class) {
            return html_parser::bind(l, class, m);
        }
        if unjw_swing::api::html_event::handles(&m.class, &m.name) {
            return html_event::bind(l, class, m);
        }
        if unjw_swing::api::html_views::binding(&m.class) {
            return html_views::bind(l, class, m);
        }
        if unjw_swing::api::html_actions::handles(&m.class, &m.name) {
            return html_actions::bind(l, class, m);
        }
        if unjw_swing::api::document_roots::handles(&m.class, &m.name) {
            return document_roots::bind(l, class, m);
        }
        if unjw_swing::api::table_access::handles(&m.class, &m.name) {
            return table_access::bind(l, class, m);
        }
        if unjw_swing::api::nimbus::handles(&m.class, &m.name) {
            return nimbus::bind(l, class, m);
        }
        if unjw_swing::api::synth::handles(&m.class, &m.name) {
            return synth::bind(l, class, m);
        }
        if unjw_swing::api::menu_ui::handles(&m.class, &m.name) {
            return menu_ui::bind(l, class, m);
        }
        if unjw_swing::api::metal_buttons::handles(&m.class, &m.name) {
            return metal_buttons::bind(l, class, m);
        }
        if unjw_swing::api::button_ui::handles(&m.class, &m.name) {
            return button_ui::bind(l, class, m);
        }
        if unjw_swing::api::element_edit::handles(&m.class, &m.name) {
            return element_edit::bind(l, class, m);
        }
        if unjw_swing::api::html_reader::handles(&m.class, &m.name) {
            return html_reader::bind(l, class, m);
        }
        if unjw_swing::api::text_keys::handles(&m.class, &m.name) {
            return text_keys::bind(l, class, m);
        }
        if unjw_swing::api::html_edit::handles(&m.class, &m.name) {
            return html_edit::bind(l, class, m);
        }
        if unjw_swing::api::html_kit::binding(&m.class) {
            return html_kit::bind(l, class, m);
        }
        if unjw_swing::api::tip_ui::binding(&m.class) {
            return tip_ui::bind(l, class, m);
        }
        if unjw_swing::api::tooltip::binding(&m.class) {
            return tooltip::bind(l, class, m);
        }
        if unjw_swing::api::transfer::handles(&m.class, &m.name) {
            return transfer::bind(l, class, m);
        }
        if unjw_swing::api::table_component::handles(&m.class, &m.name) {
            return table_component::bind(l, class, m);
        }
        if unjw_swing::api::table_ui::binding(&m.class)
            || (m.class == unjw_swing::api::views::TABLE
                && unjw_swing::api::table_ui::table_method(&m.name))
        {
            return table_ui::bind(l, class, m);
        }
        if unjw_swing::api::tree_ui::binding(&m.class) {
            return tree_ui::bind(l, class, m);
        }
        if unjw_swing::api::table_header::binding(&m.class)
            || (m.class == unjw_swing::api::views::TABLE
                && unjw_swing::api::table_header::table_method(&m.name))
        {
            return table_header::bind(l, class, m);
        }
        if m.class == unjw_swing::api::views::TABLE {
            if unjw_swing::api::table_sort::handles(&m.name) {
                return table_sort::bind(l, class, m);
            }
            if unjw_swing::api::table_layout::handles(&m.name) {
                return table_layout::bind(l, class, m);
            }
        }
        if unjw_swing::api::table_renderers::handles(&m.class, &m.name) {
            return table_renderers::bind(l, class, m);
        }
        if unjw_swing::api::table_edit::nested(&m.class)
            || (m.class == unjw_swing::api::views::TABLE
                && unjw_swing::api::table_edit::handles(&m.name))
        {
            return table_edit::bind(l, class, m);
        }
        if m.class == unjw_swing::api::views::ARRAY_MODEL {
            return view_array::bind(l, class, m);
        }
        if unjw_swing::api::views::binding(&m.class) {
            return views::bind(l, class, m);
        }
        use unjw_swing::api::editor::{EDITOR_BASE, UNSUPPORTED};
        if matches!(m.class.as_str(), EDITOR_BASE | UNSUPPORTED) {
            return editor::bind(l, class, m);
        }
        use unjw_swing::api::menu::{POPUP_BRIDGE, POPUP_PUBLIC};
        use unjw_swing::api::{
            component::POPUP_MENU,
            menu::{MENU_CHANGE, SUBMENU},
        };
        if m.class == POPUP_MENU && m.name.ends_with("DefaultLightWeightPopupEnabled") {
            return popup_menu::bind(l, class, m);
        }
        if m.class == POPUP_MENU
            && POPUP_PUBLIC
                .iter()
                .chain(POPUP_BRIDGE)
                .any(|(k, d)| *k == m.name && *d == m.descriptor)
        {
            return popup_menu::bind(l, class, m);
        }
        if matches!(m.class.as_str(), SUBMENU | POPUP_MENU)
            && (m.name == "processFocusEvent"
                || (m.name == "processKeyEvent" && m.descriptor == "(Ljava/awt/event/KeyEvent;)V"))
        {
            return menu::component_event(l, class, m);
        }
        use unjw_swing::api::menu::{ACTION_MENU_ITEM, ACTION_POPUP_ITEM, WIN_LISTENER};
        if matches!(
            m.class.as_str(),
            ACTION_MENU_ITEM | ACTION_POPUP_ITEM | WIN_LISTENER
        ) || (matches!(m.class.as_str(), SUBMENU | POPUP_MENU)
            && matches!(
                m.name.as_str(),
                "createActionComponent" | "createActionChangeListener"
            ))
            || (m.class == SUBMENU
                && m.name == "add"
                && m.descriptor == unjw_swing::api::menu::ACTION_FACTORY)
        {
            return submenu::factory(l, class, m);
        }
        if m.class == MENU_CHANGE {
            return submenu::changed(l, class, m);
        }
        if matches!(m.class.as_str(), SUBMENU | POPUP_MENU)
            && m.name != "createWinListener"
            && (matches!(m.name.as_str(), "processMenuKeyEvent" | "processKeyEvent")
                || m.name.starts_with("fire")
                || m.name.ends_with("Listener")
                || m.name.ends_with("Listeners"))
        {
            let mut c = vec![];
            nonnull(0, l, &mut c);
            return menu_item::bind(l, class, m, c);
        }
    }
    if m.class == unjw_swing::api::menu::SUBMENU && m.name != "getAccessibleContext" {
        if m.name == "doClick" {
            return menu_access::bind(l, class, m, &m.class);
        }
        return submenu::bind(l, class, m);
    }
    use unjw_swing::api::repaint::{COMPONENT_METHODS, MANAGER, TASK};
    use unjw_swing::api::{ACTION_API, SYNTH_ICON};
    if matches!(m.class.as_str(), MANAGER | TASK)
        || (m.class == unjw_swing::api::component::COMPONENT
            && COMPONENT_METHODS
                .iter()
                .any(|&(name, desc)| name == m.name && desc == m.descriptor))
    {
        return repaint::bind(l, class, m);
    }
    if m.class == unjw_swing::api::component_events::NOTIFIER {
        return ancestor::bind(l, class, m);
    }
    if m.name == "toString" && matches!(m.class.as_str(), DATA | SELECTION_EVENT | TREE_EVENT) {
        return event_string(l, class, m);
    }
    {
        use unjw_swing::api::{
            UTILITIES,
            component::{COMPONENT, POPUP_MENU, PUSH},
            root::{MENU, ROOT, ROOT_LAYOUT},
        };
        if (matches!(m.class.as_str(), ROOT | ROOT_LAYOUT | MENU)
            && m.name != "getAccessibleContext")
            || (m.class == POPUP_MENU
                && matches!(
                    m.name.as_str(),
                    "getSelectionModel"
                        | "setSelectionModel"
                        | "getComponentIndex"
                        | "getComponentAtIndex"
                        | "setSelected"
                        | "add"
                        | "insert"
                        | "remove"
                        | "addSeparator"
                        | "getSubElements"
                        | "getMargin"
                        | "setPopupSize"
                        | "processMouseEvent"
                        | "paintBorder"
                ))
            || (m.class == PUSH && matches!(m.name.as_str(), "isDefaultButton" | "removeNotify"))
            || (matches!(m.class.as_str(), UTILITIES | COMPONENT) && m.name == "getRootPane")
        {
            return root::bind(l, class, m);
        }
    }
    if m.class == unjw_swing::api::component::COMPONENT
        && (m.name == "isLightweightComponent"
            || unjw_swing::api::bounds::METHODS
                .iter()
                .any(|(key, desc)| *key == m.name && *desc == m.descriptor))
    {
        return bounds::bind(l, class, m);
    }
    {
        use unjw_swing::api::{jlist, tabbed as tabs};
        if m.class == tabs::PAGE || (m.class == tabs::ACCESS && m.name != "getAccessibleRole") {
            return tab_access::bind(l, class, m);
        }
        if m.class == jlist::CHILD || (m.class == jlist::ACCESS && m.name != "getAccessibleRole") {
            return list_access::bind(l, class, m);
        }
    }
    if unjw_swing::api::accessible::binding(&m.class)
        || (m.name == "getAccessibleContext"
            && unjw_swing::api::accessible::BINDINGS
                .iter()
                .any(|(o, _, _)| *o == m.class))
    {
        return accessible::bind(l, class, m);
    }
    if m.class == unjw_swing::api::renderer::PANE
        || (m.class == unjw_swing::api::UTILITIES && m.name == "paintComponent")
    {
        return renderer::bind(l, class, m);
    }
    // Default interface calls must dispatch to application overrides, including
    // overrides of the no-argument Icon methods in a SynthIcon implementation.
    if m.class == unjw_swing::api::UTILITIES {
        if matches!(m.name.as_str(), "processKeyBindings" | "isSwingComponent") {
            return keyboard::route(l, class, m);
        }
        use unjw_swing::api::maps::{UI_METHODS, UI_TESTS};
        if UI_METHODS
            .iter()
            .chain(UI_TESTS.iter())
            .any(|(key, _)| m.name == *key)
        {
            return maps::ui(l, class, m);
        }
    }
    if m.class == unjw_swing::api::keyboard::STANDIN {
        return keyboard::standin(l, class, m);
    }
    if m.class == unjw_swing::api::UTILITIES
        && (m.name == "notifyAction"
            || unjw_swing::api::keyboard::CALLBACKS
                .iter()
                .any(|(key, _)| m.name == *key))
    {
        return keyboard::notification(l, class, m);
    }
    if let Some(owner) = unjw_swing::api::maps::base(&m.class) {
        return maps::bind(l, class, m, owner);
    }
    if m.class == unjw_swing::api::action::STROKE {
        return action::stroke(l, class, m);
    }
    if m.class == unjw_swing::api::action::ACTION {
        return action::bind(l, class, m);
    }
    if matches!(m.class.as_str(), ACTION_API | SYNTH_ICON) {
        let mut c = vec![];
        nonnull(0, l, &mut c);
        let mut callback = |name: &str, desc: &str| -> Result<_> {
            Ok(Call(
                l.virtual_call(class, &method(&m.class, name, desc), true)?
                    .0,
            ))
        };
        c.push(LocalGet(0));
        match m.name.as_str() {
            "accept" => c.push(callback("isEnabled", "()Z")?),
            "getIconWidth" | "getIconHeight" => c.extend([
                RefNull(NULL_REF),
                callback(&m.name, "(Ljavax/swing/plaf/synth/SynthContext;)I")?,
            ]),
            "paintIcon" => c.extend([
                RefNull(NULL_REF),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(0),
                callback("getIconWidth", "()I")?,
                LocalGet(0),
                callback("getIconHeight", "()I")?,
                callback(
                    "paintIcon",
                    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;IIII)V",
                )?,
            ]),
            _ => bail!("unsupported Swing callback {m:?}"),
        }
        c.push(End);
        return Ok(Body::new([], c));
    }
    if unjw_swing::api::range_controls::binding(&m.class) {
        if matches!(
            m.name.as_str(),
            "addChangeListener"
                | "removeChangeListener"
                | "getChangeListeners"
                | "fireStateChanged"
        ) {
            return spinner::bind(l, class, m);
        }
        return range_controls::bind(l, class, m);
    }
    if unjw_swing::api::spinner::binding(&m.class) {
        return spinner::bind(l, class, m);
    }
    if unjw_swing::api::rows::binding(&m.class) {
        return rows::bind(l, class, m);
    }
    if unjw_swing::api::frame::binding(&m.class) {
        return frame::bind(l, class, m);
    }
    if m.class == unjw_swing::api::tree_selection::CHOICE
        || m.class == unjw_swing::api::tree_selection::extras::PLACE
    {
        return tree_selection::bind(l, class, m);
    }
    if unjw_swing::api::formatter::binding(&m.class) {
        return formatter::bind(l, class, m);
    }
    if unjw_swing::api::colorchooser::binding(&m.class) {
        return colorchooser::bind(l, class, m);
    }
    if unjw_swing::api::icon::binding(&m.class) {
        return icon::bind(l, class, m);
    }
    if unjw_swing::api::filechooser::binding(&m.class) {
        return filechooser::bind(l, class, m);
    }
    if unjw_swing::api::filter::binding(&m.class) {
        return filter::bind(l, class, m);
    }
    if unjw_swing::api::sorter::binding(&m.class) {
        return sorter::bind(l, class, m);
    }
    if unjw_swing::api::menu::binding(&m.class) {
        return menu::bind(l, class, m);
    }
    if m.class == unjw_swing::api::UTILITIES
        && matches!(
            m.name.as_str(),
            "invokeLater" | "invokeAndWait" | "isEventDispatchThread"
        )
    {
        let mut c = vec![];
        let key = if m.name != "isEventDispatchThread" {
            c.push(LocalGet(0));
            m.name.as_str()
        } else {
            "isDispatchThread"
        };
        c.extend([
            Call(l.call(
                class,
                &method("java/awt/EventQueue", key, &m.descriptor),
                false,
            )?),
            End,
        ]);
        return Ok(Body::new([], c));
    }
    if unjw_swing::api::column::binding(&m.class) {
        return column::bind(l, class, m);
    }
    if unjw_swing::api::events::binding(&m.class) {
        return events::bind(l, class, m);
    }
    if m.class == unjw_swing::api::combo::RELAY
        || m.class == unjw_swing::api::component::FIELD_RELAY
        || (matches!(
            m.class.as_str(),
            unjw_swing::api::combo::BOX | unjw_swing::api::text::INPUT
        ) && matches!(
            m.name.as_str(),
            "setAction"
                | "getAction"
                | "createActionPropertyChangeListener"
                | "configurePropertiesFromAction"
                | "actionPropertyChanged"
                | "removeActionListener"
        ))
    {
        let mut code = vec![];
        nonnull(0, l, &mut code);
        return button_action::bind(l, class, m, code);
    }
    if unjw_swing::api::undo::binding(&m.class) || unjw_swing::api::text::binding(&m.class) {
        return text::bind(l, class, m);
    }
    {
        use unjw_swing::api::tabbed as tabs;
        if tabs::ui::handles(&m.class, &m.name, &m.descriptor) {
            return tabbed::ui::bind(l, class, m);
        }
        if m.class == tabs::LAYOUT
            || (m.class == tabs::BASIC && !matches!(m.name.as_str(), "<init>" | "createUI"))
        {
            return tabbed::layout(l, class, m);
        }
        if matches!(m.class.as_str(), tabs::PANE | tabs::RELAY) {
            return tabbed::bind(l, class, m);
        }
        use unjw_swing::api::split as sp;
        if sp::binding(&m.class)
            || (matches!(m.class.as_str(), sp::BASIC | sp::METAL | sp::SYNTH) && m.name != "<init>")
        {
            return split::bind(l, class, m);
        }
        use unjw_swing::api::scroll::{BASIC, HANDLER};
        if m.class == HANDLER
            || (m.class == BASIC && !matches!(m.name.as_str(), "<init>" | "createUI"))
        {
            return scroll_ui::bind(l, class, m);
        }
    }
    {
        use unjw_swing::api::combo as cb;
        if cb::binding(&m.class)
            || (matches!(m.class.as_str(), cb::BASIC | cb::METAL) && m.name != "<init>")
        {
            return combo::bind(l, class, m);
        }
    }
    if unjw_swing::api::jlist::binding(&m.class) {
        return jlist::bind(l, class, m);
    }
    if m.class == unjw_swing::api::jlist::BASIC && m.name != "<init>" {
        return list_ui::scroll(l, class, m, vec![]);
    }
    if unjw_swing::api::style::binding(&m.class)
        || (m.name == "getLayoutStyle"
            && matches!(
                m.class.as_str(),
                unjw_swing::api::laf::LAF | unjw_swing::api::laf::METAL
            ))
    {
        return style::bind(l, class, m);
    }
    {
        use unjw_swing::api::{laf, look_keys::BINDING};
        if (m.class == laf::LAF && m.name == "installProperty")
            || (m.class == unjw_swing::api::component::COMPONENT
                && m.name == "setFocusTraversalKeys")
        {
            return properties::bind(l, class, m);
        }
        if m.class == BINDING
            || (matches!(m.class.as_str(), laf::LAF | laf::METAL)
                && matches!(
                    m.name.as_str(),
                    "makeInputMap"
                        | "makeKeyBindings"
                        | "loadKeyBindings"
                        | "makeComponentInputMap"
                        | "getDesktopPropertyValue"
                        | "provideErrorFeedback"
                        | "toString"
                        | "getSupportsWindowDecorations"
                ))
        {
            return look_keys::bind(l, class, m);
        }
    }
    if unjw_swing::api::laf::binding(&m.class) {
        return laf::bind(l, class, m);
    }
    if m.class == unjw_swing::api::UTILITIES {
        if matches!(m.name.as_str(), "layoutCompoundLabel" | "clippedText") {
            return label_layout::bind(l, class, m);
        }
        use unjw_swing::api::hierarchy::{HELPERS, METHODS};
        if METHODS
            .iter()
            .chain(HELPERS.iter())
            .any(|(key, _)| m.name == *key)
        {
            return hierarchy::bind(l, class, m);
        }
        return geometry::bind(l, class, m);
    }
    if unjw_swing::api::resources::binding(&m.class) {
        return resources::bind(l, class, m);
    }
    if matches!(
        m.class.as_str(),
        unjw_swing::api::size::BOX | unjw_swing::api::size::FILLER
    ) {
        return layout::box_component(l, class, m);
    }
    if m.class == unjw_swing::api::layers::LAYERS {
        return layers::bind(l, class, m);
    }
    if unjw_swing::api::scroll::binding(&m.class) {
        return scroll::bind(l, class, m);
    }
    if unjw_swing::api::toolbar::binding(&m.class) {
        return toolbar::bind(l, class, m);
    }
    if unjw_swing::api::viewport::binding(&m.class) {
        return viewport::bind(l, class, m);
    }
    if unjw_swing::api::group_layout::binding(&m.class) {
        return group_layout::bind(l, class, m);
    }
    if unjw_swing::api::spring::binding(&m.class) {
        return spring::bind(l, class, m);
    }
    if m.class == unjw_swing::api::size::SEQUENCE {
        return size::sequence(l, class, m);
    }
    if matches!(
        m.class.as_str(),
        unjw_swing::api::size::BOX_LAYOUT | unjw_swing::api::size::OVERLAY
    ) {
        return layout::bind(l, class, m);
    }
    if m.class == unjw_swing::api::size::SIZE {
        return size::bind(l, class, m);
    }
    let mut code = vec![];
    if m.class == unjw_swing::api::component::COMPONENT
        && matches!(m.name.as_str(), "getDefaultLocale" | "setDefaultLocale")
    {
        return component::bind(l, class, m, code);
    }
    nonnull(0, l, &mut code);
    let model = unjw_swing::api::model_events::registry(&m.class);
    if m.name == "<init>" && (model || matches!(m.class.as_str(), LIST | COMBO | TOGGLE)) {
        model_events::initialize(l, class, m, 0, &mut code)?;
    }
    if model
        && (m.name.contains("Listener")
            || matches!(m.name.as_str(), "fireStateChanged" | "toString"))
    {
        return model_events::bind(l, class, m, code);
    }
    if unjw_swing::api::component::binding(&m.class) {
        if m.class == unjw_swing::api::component::ACTION_RELAY
            || (m.class == ABSTRACT_BUTTON
                && matches!(
                    m.name.as_str(),
                    "getAction"
                        | "setAction"
                        | "getHideActionText"
                        | "setHideActionText"
                        | "configurePropertiesFromAction"
                        | "actionPropertyChanged"
                        | "createActionPropertyChangeListener"
                        | "refreshActionText"
                ))
        {
            return button_action::bind(l, class, m, code);
        }
        if m.class == ABSTRACT_BUTTON {
            if m.name.starts_with("create") && m.name.ends_with("Listener") {
                return component::bind(l, class, m, code);
            }
            if m.name.contains("Listener") || m.name == "fireStateChanged" {
                return listeners(l, class, m, code);
            }
            if m.name.starts_with("fire") {
                return button::bind(l, class, m, code);
            }
        }
        return component::bind(l, class, m, code);
    }
    if matches!(m.class.as_str(), BUTTON | TOGGLE | GROUP) {
        if m.name.contains("Listener") || m.name == "fireStateChanged" {
            return listeners(l, class, m, code);
        }
        return button::bind(l, class, m, code);
    }
    if matches!(m.class.as_str(), SELECTION | SELECTION_EVENT) {
        if m.name.contains("Listener") {
            return listeners(l, class, m, code);
        }
        return selection::bind(l, class, m, code);
    }
    if matches!(m.class.as_str(), PATH | TREE_EVENT) {
        return path::bind(l, class, m, code);
    }
    if matches!(m.class.as_str(), tree::MUTABLE_NODE | tree::TREE)
        || unjw_swing::api::tree::navigation::binding(&m.class)
    {
        return tree::bind(l, class, m, code);
    }
    if matches!(m.class.as_str(), LIST | COMBO | DATA)
        || m.class == BASE && (m.name == "<init>" || m.name.starts_with("fire"))
    {
        return list::bind(l, class, m, code);
    }
    if matches!(m.class.as_str(), TABLE | TABLE_BASE | TABLE_EVENT) {
        return table::bind(l, class, m, code);
    }
    if m.class == EVENT {
        let parent = l.classes.load("java/util/EventObject")?;
        let target = method("java/util/EventObject", "<init>", "(Ljava/lang/Object;)V");
        let init = l
            .construct(class, &target, parent, class)?
            .context("EventObject constructor")?;
        code.extend([LocalGet(0), LocalGet(1), Call(init), End]);
        return Ok(Body::new([], code));
    }
    let key = m.name.as_str();
    if m.class == BASE
        || matches!(
            key,
            "addChangeListener"
                | "removeChangeListener"
                | "fireStateChanged"
                | "getChangeListeners"
                | "getListeners"
        )
    {
        return listeners(l, class, m, code);
    }
    if m.class == unjw_swing::api::SINGLE {
        let index = slot(l, class, m, &m.class, "index", "I")?;
        let mut locals = vec![];
        match key {
            "<init>" => code.extend([LocalGet(0), cast(class), I32Const(-1), store(class, index)]),
            "getSelectedIndex" => field(class, index, 0, &mut code),
            "isSelected" => {
                let getter = l
                    .virtual_call(class, &method(&m.class, "getSelectedIndex", "()I"), false)?
                    .0;
                code.extend([LocalGet(0), Call(getter), I32Const(-1), I32Ne]);
            }
            "clearSelection" => {
                let setter = l
                    .virtual_call(class, &method(&m.class, "setSelectedIndex", "(I)V"), false)?
                    .0;
                code.extend([LocalGet(0), I32Const(-1), Call(setter)]);
            }
            "setSelectedIndex" => {
                let fire = l
                    .virtual_call(class, &method(&m.class, "fireStateChanged", "()V"), false)?
                    .0;
                locals.push(ValType::I32);
                code.extend([LocalGet(0), cast(class)]);
                field(class, index, 0, &mut code);
                code.extend([
                    LocalGet(1),
                    Call(l.import(Import::SwingSingleSelection)),
                    LocalSet(2),
                    store(class, index),
                    LocalGet(2),
                    If(BlockType::Empty),
                    LocalGet(0),
                    Call(fire),
                    End,
                ]);
            }
            _ => bail!("unknown selection method {key}"),
        }
        code.push(End);
        return Ok(Body::new(locals, code));
    }
    let mut fields = [0; 5];
    for (i, name) in ["value", "extent", "min", "max", "isAdjusting"]
        .iter()
        .enumerate()
    {
        fields[i] = slot(l, class, m, &m.class, name, if i == 4 { "Z" } else { "I" })?;
    }
    let properties = ["Value", "Extent", "Minimum", "Maximum", "ValueIsAdjusting"];
    if let Some(get) = key.strip_prefix("get") {
        let i = properties
            .iter()
            .position(|&s| s == get)
            .context("range getter")?;
        field(class, fields[i], 0, &mut code);
        code.push(End);
        return Ok(Body::new([], code));
    }
    let (op, args) = match key {
        "<init>" => (0, if m.descriptor == "()V" { 0 } else { 4 }),
        "setRangeProperties" => (6, 5),
        _ => (
            1 + properties
                .iter()
                .position(|&s| Some(s) == key.strip_prefix("set"))
                .context("range setter")? as i32,
            1,
        ),
    };
    code.push(I32Const(op));
    for i in fields {
        field(class, i, 0, &mut code);
    }
    for i in 1..=5 {
        code.push(if i <= args {
            LocalGet(i)
        } else if args == 0 && i == 4 {
            I32Const(100)
        } else {
            I32Const(0)
        });
    }
    code.push(Call(l.import(Import::SwingRange)));
    let base = args + 1;
    let status = base + 5;
    for i in (base..=status).rev() {
        code.push(LocalSet(i));
    }
    if op == 0 {
        code.extend([LocalGet(status), If(BlockType::Empty)]);
        throw(Builtin::IllegalArgumentException, l, &mut code);
        code.push(End);
    }
    for (i, index) in fields.into_iter().enumerate() {
        code.extend([
            LocalGet(0),
            cast(class),
            LocalGet(base + i as u32),
            store(class, index),
        ]);
    }
    if op != 0 {
        let fire = l
            .virtual_call(class, &method(&m.class, "fireStateChanged", "()V"), false)?
            .0;
        code.extend([
            LocalGet(status),
            If(BlockType::Empty),
            LocalGet(0),
            Call(fire),
            End,
        ]);
    }
    code.push(End);
    Ok(Body::new([ValType::I32; 6], code))
}

fn listeners<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let (head_name, button_type) = if m.name.contains("ActionListener") {
        ("actions", Some((ACTION_LISTENER, ACTION_ARRAY)))
    } else if m.name.contains("ItemListener") {
        ("items", Some((ITEM_LISTENER, ITEM_ARRAY)))
    } else {
        ("listeners", None)
    };
    if matches!(m.class.as_str(), BUTTON | ABSTRACT_BUTTON) && m.name == "getListeners" {
        for (ty, array, key) in [
            (ACTION_LISTENER, ACTION_ARRAY, "getActionListeners"),
            (ITEM_LISTENER, ITEM_ARRAY, "getItemListeners"),
        ] {
            let id = l.classes.load(ty)?;
            let getter = l
                .virtual_call(class, &method(&m.class, key, &format!("(){array}")), false)?
                .0;
            c.extend([
                LocalGet(1),
                Call(l.class_mirror(id).1),
                RefEq,
                If(BlockType::Empty),
                LocalGet(0),
                Call(getter),
                Return,
                End,
            ]);
        }
    }
    if m.class == ABSTRACT_BUTTON && m.name == "getListeners" {
        let id = l.classes.load(LISTENER)?;
        c.extend([
            LocalGet(1),
            Call(l.class_mirror(id).1),
            RefEq,
            I32Eqz,
            If(BlockType::Empty),
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(
                    class,
                    &method(
                        unjw_swing::api::component::COMPONENT,
                        "getListeners",
                        &m.descriptor,
                    ),
                    false,
                )?
                .0,
            ),
            Return,
            End,
        ]);
    }
    let head = slot(l, class, m, &m.class, head_name, "Ljava/lang/Object;")?;
    let helper = if m.class == tree::TREE {
        TREE_HELPER
    } else if m.class == TABLE_BASE {
        TABLE_NODE
    } else {
        NODE
    };
    let node = l.allocate(class, helper)?;
    let listener = slot(l, class, m, helper, "listener", "Ljava/lang/Object;")?;
    let next = slot(l, class, m, helper, "next", "Ljava/lang/Object;")?;
    match m.name.as_str() {
        "addUndoableEditListener"
        | "addDocumentListener"
        | "addActionListener"
        | "addItemListener"
        | "addTreeModelListener"
        | "addListSelectionListener"
        | "addTableModelListener"
        | "addChangeListener"
        | "addListDataListener" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(BlockType::Empty),
                Return,
                End,
                l.new_object(node),
                LocalSet(2),
                LocalGet(2),
                cast(node),
                LocalGet(1),
                store(node, listener),
                LocalGet(2),
                cast(node),
            ]);
            field(class, head, 0, &mut c);
            c.extend([
                store(node, next),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, head),
                End,
            ]);
            Ok(Body::new([PAYLOAD], c))
        }
        "removeUndoableEditListener"
        | "removeDocumentListener"
        | "removeActionListener"
        | "removeItemListener"
        | "removeTreeModelListener"
        | "removeListSelectionListener"
        | "removeTableModelListener"
        | "removeChangeListener"
        | "removeListDataListener" => {
            if m.class == ABSTRACT_BUTTON && m.name == "removeActionListener" {
                let get = l
                    .virtual_call(
                        class,
                        &method(ABSTRACT_BUTTON, "getAction", "()Ljavax/swing/Action;"),
                        false,
                    )?
                    .0;
                let clear = l
                    .virtual_call(
                        class,
                        &method(ABSTRACT_BUTTON, "setAction", "(Ljavax/swing/Action;)V"),
                        false,
                    )?
                    .0;
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    LocalGet(0),
                    Call(get),
                    LocalGet(1),
                    RefEq,
                    I32And,
                    If(BlockType::Empty),
                    LocalGet(0),
                    RefNull(NULL_REF),
                    Call(clear),
                    Return,
                    End,
                ]);
            }
            let equals = l
                .virtual_call(
                    class,
                    &method("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                    false,
                )?
                .0;
            c.extend([LocalGet(1), RefIsNull, If(BlockType::Empty), Return, End]);
            field(class, head, 0, &mut c);
            c.extend([
                LocalSet(2),
                Block(BlockType::Empty),
                Loop(BlockType::Empty),
                LocalGet(2),
                RefIsNull,
                BrIf(1),
            ]);
            field(node, listener, 2, &mut c);
            c.extend([
                LocalGet(1),
                Call(equals),
                If(BlockType::Empty),
                LocalGet(3),
                RefIsNull,
                If(BlockType::Empty),
                LocalGet(0),
                cast(class),
            ]);
            field(node, next, 2, &mut c);
            c.extend([store(class, head), Else, LocalGet(3), cast(node)]);
            field(node, next, 2, &mut c);
            c.extend([
                store(node, next),
                End,
                Return,
                End,
                LocalGet(2),
                LocalSet(3),
            ]);
            field(node, next, 2, &mut c);
            c.extend([LocalSet(2), Br(0), End, End, End]);
            Ok(Body::new([PAYLOAD; 2], c))
        }
        "getUndoableEditListeners"
        | "getDocumentListeners"
        | "getActionListeners"
        | "getItemListeners"
        | "getTreeModelListeners"
        | "getListSelectionListeners"
        | "getTableModelListeners"
        | "getListDataListeners"
        | "getChangeListeners"
        | "getListeners"
        | "fireStateChanged" => {
            let typed = m.name == "getListeners";
            let dispatch = m.name == "fireStateChanged";
            let (listener_type, array_type) = if let Some(pair) = button_type {
                pair
            } else if m.class == BASE {
                (DATA_LISTENER, DATA_ARRAY)
            } else if m.class == TABLE_BASE {
                (TABLE_LISTENER, TABLE_ARRAY)
            } else if m.class == SELECTION {
                (SELECTION_LISTENER, SELECTION_ARRAY)
            } else if m.class == tree::TREE {
                (TREE_LISTENER, TREE_ARRAY)
            } else {
                (LISTENER, "[Ljavax/swing/event/ChangeListener;")
            };
            let array = l.classes.load(array_type)?;
            if typed {
                nonnull(1, l, &mut c);
                let ty = l.classes.load(listener_type)?;
                let other = l.call(
                    class,
                    &method(
                        "java/lang/reflect/Array",
                        "newInstance",
                        "(Ljava/lang/Class;I)Ljava/lang/Object;",
                    ),
                    false,
                )?;
                c.extend([
                    LocalGet(1),
                    Call(l.class_mirror(ty).1),
                    RefEq,
                    I32Eqz,
                    If(BlockType::Empty),
                    LocalGet(1),
                    I32Const(0),
                    Call(other),
                    Return,
                    End,
                ]);
            }
            // Snapshot in reverse registration order before invoking application
            // code. A listener may change the registration list reentrantly.
            let cursor = if typed { 2 } else { 1 };
            let snapshot = cursor + 1;
            let count = cursor + 2;
            let locals = vec![PAYLOAD, PAYLOAD, ValType::I32];
            field(class, head, 0, &mut c);
            c.push(LocalSet(cursor));
            for copy in [false, true] {
                if copy {
                    c.extend([
                        LocalGet(count),
                        l.new_array(array),
                        LocalSet(snapshot),
                        I32Const(0),
                        LocalSet(count),
                    ]);
                    field(class, head, 0, &mut c);
                    c.push(LocalSet(cursor));
                }
                c.extend([
                    Block(BlockType::Empty),
                    Loop(BlockType::Empty),
                    LocalGet(cursor),
                    RefIsNull,
                    BrIf(1),
                ]);
                if copy {
                    c.extend([LocalGet(snapshot), cast(array), LocalGet(count)]);
                    field(node, listener, cursor, &mut c);
                    c.push(ArraySet(array));
                }
                field(node, next, cursor, &mut c);
                c.extend([
                    LocalSet(cursor),
                    LocalGet(count),
                    I32Const(1),
                    I32Add,
                    LocalSet(count),
                    Br(0),
                    End,
                    End,
                ]);
                if !copy && dispatch {
                    c.extend([LocalGet(count), I32Eqz, If(BlockType::Empty), Return, End]);
                }
            }
            if !dispatch {
                c.extend([LocalGet(snapshot), End]);
                return Ok(Body::new(locals, c));
            }
            change_callbacks(l, class, m, c, array)
        }
        _ => bail!("unknown change listener method"),
    }
}

// All state change callbacks consume a snapshot in reverse registration
// order. Reuse the same event on the next dispatch from the same model.
fn change_callbacks<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
    array: u32,
) -> Result<Body> {
    let (cursor, snapshot, count) = (1, 2, 3);
    let mut locals = vec![PAYLOAD, PAYLOAD, ValType::I32];
    let current = slot(
        l,
        class,
        m,
        &m.class,
        "changeEvent",
        "Ljavax/swing/event/ChangeEvent;",
    )?;
    let event = l.allocate(class, EVENT)?;
    let ctor = method(EVENT, "<init>", "(Ljava/lang/Object;)V");
    let init = l
        .construct(class, &ctor, event, event)?
        .context("ChangeEvent constructor")?;
    let notify = l
        .virtual_call(
            class,
            &method(
                LISTENER,
                "stateChanged",
                "(Ljavax/swing/event/ChangeEvent;)V",
            ),
            true,
        )?
        .0;
    field(class, current, 0, &mut c);
    c.extend([
        LocalTee(cursor),
        RefIsNull,
        If(BlockType::Empty),
        l.new_object(event),
        LocalTee(cursor),
        LocalGet(0),
        Call(init),
        LocalGet(0),
        cast(class),
        LocalGet(cursor),
        store(class, current),
        End,
    ]);
    let index = count + 1;
    locals.push(ValType::I32);
    c.extend([
        Loop(BlockType::Empty),
        LocalGet(snapshot),
        cast(array),
        LocalGet(index),
        ArrayGet(array),
        LocalGet(cursor),
        Call(notify),
        LocalGet(index),
        I32Const(1),
        I32Add,
        LocalTee(index),
        LocalGet(count),
        I32LtU,
        BrIf(0),
        End,
        End,
    ]);
    Ok(Body::new(locals, c))
}
fn event_string<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let chars = l.classes.load("[C")?;
    let string = "java/lang/String";
    let to_chars = l
        .virtual_call(class, &method(string, "toCharArray", "()[C"), false)?
        .0;
    macro_rules! read {
        ($name:expr,$ty:expr) => {
            field(class, slot(l, class, m, &m.class, $name, $ty)?, 0, &mut c)
        };
    }
    macro_rules! virtual_fn {
        ($ty:expr,$key:expr,$desc:expr) => {
            l.virtual_call(class, &method($ty, $key, $desc), false)?.0
        };
    }
    c.extend([
        LocalGet(0),
        Call(virtual_fn!(
            "java/lang/Object",
            "getClass",
            "()Ljava/lang/Class;"
        )),
        Call(virtual_fn!(
            "java/lang/Class",
            "getName",
            "()Ljava/lang/String;"
        )),
        Call(to_chars),
        cast(chars),
    ]);
    match m.class.as_str() {
        DATA => {
            c.push(I32Const(0));
            for prop in ["index0", "index1", "type"] {
                read!(prop, "I");
            }
            c.extend((0..3).map(|_| RefNull(NULL_REF)));
        }
        SELECTION_EVENT => {
            c.push(I32Const(1));
            read!("firstIndex", "I");
            read!("lastIndex", "I");
            read!("isAdjusting", "Z");
            c.extend([
                LocalGet(0),
                Call(virtual_fn!(
                    "java/util/EventObject",
                    "getSource",
                    "()Ljava/lang/Object;"
                )),
                RefNull(NULL_REF),
                RefNull(NULL_REF),
            ]);
        }
        TREE_EVENT => {
            c.extend([
                I32Const(2),
                I32Const(0),
                I32Const(0),
                LocalGet(0),
                Call(virtual_fn!("java/lang/Object", "hashCode", "()I")),
            ]);
            read!("path", "Ljavax/swing/tree/TreePath;");
            read!("childIndices", "[I");
            read!("children", "[Ljava/lang/Object;");
        }
        _ => unreachable!(),
    }
    c.extend([
        RefFunc(virtual_fn!(
            "java/lang/Object",
            "toString",
            "()Ljava/lang/String;"
        )),
        RefFunc(to_chars),
        Call(l.import(Import::SwingEventString)),
        Call(l.call(
            class,
            &method(string, "valueOf", "([C)Ljava/lang/String;"),
            false,
        )?),
        End,
    ]);
    Ok(Body::new(vec![], c))
}
