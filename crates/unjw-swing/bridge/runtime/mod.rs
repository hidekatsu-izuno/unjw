//! Keep guest references in the caller store while remapping rows and text.
use super::*;
mod action;
mod ancestor;
mod basic_label;
mod border;
mod buffer;
mod button_action;
mod colorchooser;
mod combo;
mod component;
mod constraints;
mod content;
mod defaults;
mod bundle_aliases;
mod desktop;
mod editor;
mod element_cursor;
mod event_string;
mod filechooser;
mod formatter;
mod group_layout;
mod hierarchy;
mod highlighter;
mod icon;
mod jlist;
mod label;
mod label_layout;
mod layer;
mod text_view;
mod text_actions;
mod editor_kit;
mod rtf;
mod css;
mod html_parser;
mod html_edit;
mod html_kit;
mod html_structure;
mod html_table_access;
mod html_writer;
mod focus;
mod text_table;
mod zone;
mod dtd;
mod text_flow;
mod document_roots;
mod synth;
mod metal_borders;
mod slider_ui;
mod menu_layout;
mod scrollbar_ui;
mod basic_borders;
mod nimbus;
mod layers;
mod layout;
mod list_input;
mod menu_access;
mod menu_bar;
mod menu_routing;
mod multi;
mod option_pane;
mod popup_menu;
mod range_controls;
mod renderer;
mod repaint;
mod root;
mod rows;
mod scroll;
mod spinner;
mod split;
mod spring;
mod spring_layout;
mod style;
mod styled;
mod tabbed;
mod table_component;
mod table_edit;
mod table_header;
mod table_keys;
mod table_layout;
mod table_renderers;
mod table_sort;
mod table_ui;
mod tabs;
mod toolbar;
mod transfer;
mod tree_selection;
mod tree_ui;
mod tree_widget;
mod viewport;
mod views;

use unjw_swing::{TableChange, TableEdit, TableModelEvent};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, Rooted, Val};

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::SwingCellEditorEvent.name(),
        editor::event,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingCellEditorValue.name(),
        editor::set_value::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLabelPosition.name(),
        label::placement::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLabelIcons.name(),
        label::icons::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingOceanPixel.name(),
        unjw_swing::plaf::metal::ocean_disabled_pixel,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLabelKeys.name(),
        basic_label::keys::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLabelPaint.name(),
        basic_label::paint::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingUnderline.name(),
        basic_label::underline::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLabelSize.name(),
        basic_label::size,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingBuffer.name(), buffer::buffer::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTrimBuffers.name(),
        buffer::trim::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPlacement.name(),
        unjw_swing::controls::valid_placement,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingCreateUIs.name(),
        multi::create::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingDispatchUI.name(),
        multi::dispatch::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingUIUpdate.name(),
        multi::update::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMultiDefaults.name(),
        multi::defaults::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPopupTrigger.name(),
        unjw_swing::plaf::basic::BasicPopupMenuUI::popup_trigger,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingVisual.name(),
        component::visual::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingVisibility.name(),
        component::visibility::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingRepaintTarget.name(),
        repaint::target::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPaintDirty.name(),
        repaint::paint::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingImmediate.name(),
        repaint::immediate::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPaintRegion.name(),
        repaint::region::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLabelProperty.name(),
        label::change::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingGroupMembers.name(),
        component::group_members::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingAccessibleClick.name(),
        |index: i32| i32::from(unjw_swing::accessible::accessible_button_click(index)),
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingAccessibleButton.name(),
        component::accessible_button::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingComboAccessible.name(),
        combo::access::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingComboFinish.name(),
        combo::finish::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingToolBarIcon.name(),
        toolbar::action_icon::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingToolBarAxis.name(), toolbar::axis)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingToolBarChildren.name(),
        toolbar::children::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTabTip.name(),
        tabbed::tooltip::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTabValue.name(),
        tabbed::accessible_value::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTabbedEdit.name(),
        tabbed::edit::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTabbedMnemonic.name(),
        tabbed::mnemonic::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTabbedLayout.name(),
        tabbed::layout::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingDefaultsLookup.name(),
        defaults::lookup::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingInstallProperty.name(),
        |mut caller: Caller<'_, T>,
         name: Rooted<ArrayRef>,
         explicit: i32,
         available: i32|
         -> Result<i32> {
            let text = super::http::units(&mut caller, &name)?;
            Ok(unjw_swing::defaults::properties::install(
                &text, explicit, available,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingKeyEvent.name(),
        action::key_event::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingComboKey.name(), combo::key::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingComboSelection.name(),
        combo::selection::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingCommandConfigure.name(),
        button_action::command::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingButtonConfigure.name(),
        button_action::configure::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingButtonAction.name(),
        button_action::replace::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingButtonSelected.name(),
        button_action::selected::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingButtonIcon.name(),
        component::button_icon::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingDisabledButtonIcon.name(),
        component::disabled_button_icon::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingObservedIcon.name(),
        component::observed_icon::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLayerChange.name(),
        layers::change::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLayerQuery.name(),
        layers::query::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingMenuInput.name(), menu_bar::route)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableEditorValue.name(),
        table_edit::value::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableCellBounds.name(),
        table_edit::cell_bounds::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeRows.name(),
        tree_widget::rows::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeExpansion.name(),
        tree_widget::expansion::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeChildren.name(),
        tree_widget::children::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeMap.name(),
        tree_widget::map::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableEditStart.name(),
        table_edit::start::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableEditFinish.name(),
        table_edit::finish::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableHeaderGeometry.name(),
        table_header::geometry::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingExampleTree.name(),
        views::example::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableChange.name(),
        views::change::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableAll.name(),
        views::select_all::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTablePrepare.name(),
        views::prepare::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableSelected.name(),
        views::selected::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableOwner.name(),
        views::owner::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableUpdate.name(),
        views::update::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingBuildColumns.name(),
        views::columns::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingComboOpening.name(),
        menu_bar::combo_opening::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMenuDispatch.name(),
        menu_bar::dispatch::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPopupInsert.name(),
        menu_bar::insert::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMenuHierarchy.name(),
        menu_bar::hierarchy::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingMenuDrag.name(), menu_bar::drag)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPopupLifecycle.name(),
        popup_menu::lifecycle::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPopupPosition.name(),
        popup_menu::position,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPopupOrigin.name(),
        popup_menu::origin,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMenuAccess.name(),
        menu_access::access::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMenuPath.name(),
        menu_routing::path::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMenuRoute.name(),
        menu_routing::route::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMenuState.name(),
        menu_access::state::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMenuBindings.name(),
        menu_routing::bindings::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMenuMouse.name(),
        menu_routing::mouse::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMenuChildren.name(),
        menu_bar::children::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMenuProperty.name(),
        menu_bar::property::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingRootReplace.name(),
        root::replace::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingRootLayout.name(),
        root::layout::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingFiller.name(), layout::filler)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLayoutMeasure.name(),
        layout::measure::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLayoutApply.name(),
        layout::apply::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingButtonModel.name(),
        component::model::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingButtonMargin.name(),
        component::button_margin::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingButtonMnemonic.name(),
        unjw_swing::controls::button_mnemonic_key,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMnemonicKey.name(),
        unjw_swing::controls::mnemonic_key,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingSetUI.name(),
        component::set_ui::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingComponentPopup.name(),
        component::popup_menu::<T>,
    )?;
    formatter::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPreview.name(),
        colorchooser::preview::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPreviewSize.name(),
        colorchooser::preview_size,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPaint.name(),
        component::paint::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingPaintChildren.name(),
        component::paint_children::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingChannelColor.name(),
        unjw_swing::colorchooser::channel_color,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLayoutLabel.name(),
        label_layout::layout::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingAncestor.name(),
        ancestor::observe::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingAlignment.name(),
        unjw_swing::validate_alignment,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingComponentTree.name(),
        hierarchy::tree::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingHierarchy.name(),
        hierarchy::hierarchy::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMouseButton.name(),
        hierarchy::mouse,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingRenderCell.name(),
        renderer::render::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingScrollRectangle.name(),
        renderer::scroll::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingRouteKey.name(),
        action::route::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingUIParent.name(),
        action::ui_parent::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingNotifyAction.name(),
        action::notify::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingKeyBindings.name(),
        action::bindings::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingActionProperties.name(),
        action::properties::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingVisibleRectangle.name(),
        component::visible_rectangle::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingComponentSize.name(),
        component::component_size::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingGrayPixel.name(), icon::gray_pixel)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingGrayVariants.name(),
        icon::gray_variants::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTrackImage.name(),
        icon::track::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingChooserPanels.name(),
        colorchooser::panels::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingNotifyPanels.name(),
        colorchooser::notify::<T>,
    )?;
    filechooser::link(linker)?;
    event_string::link(linker)?;
    border::link(linker)?;
    range_controls::link(linker)?;
    spinner::link(linker)?;
    tree_selection::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeMatch.name(),
        tree_ui::find::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreePrefix.name(),
        tree_ui::prefix::<T>,
    )?;

    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeTransfer.name(),
        tree_ui::transfer::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingListTransfer.name(),
        transfer::list::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingListInput.name(),
        list_input::input::<T>,
    )?;

    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableTransfer.name(),
        transfer::table::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeMouse.name(),
        tree_ui::mouse::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeControl.name(),
        unjw_swing::tree_view::ui::mouse::control,
    )?;

    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableMouse.name(),
        table_ui::mouse::input::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingTreeKey.name(), tree_ui::key::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTransferAllowed.name(),
        transfer::allowed,
    )?;

    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableTip.name(),
        table_component::tooltip::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTablePane.name(),
        table_component::configure::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingDropText.name(),
        table_component::drop_text::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreePaint.name(),
        tree_ui::paint::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTablePaint.name(),
        table_ui::paint::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableKeyNavigate.name(),
        table_keys::navigate::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableKeyCommand.name(),
        table_keys::command::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableKeyAccept.name(),
        table_keys::accept,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableKeyPage.name(),
        table_keys::page,
    )?;

    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeRender.name(),
        tree_widget::render::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeBounds.name(),
        tree_widget::bounds::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeEditorGeometry.name(),
        tree_widget::geometry,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableHeaderKey.name(),
        unjw_swing::table_view::header::keys::action,
    )?;

    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableRendererLookup.name(),
        table_renderers::lookup::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableRendererLabel.name(),
        table_renderers::label::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableRendererCheck.name(),
        table_renderers::check::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreeEdit.name(),
        tree_widget::edit::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableHeaderPaint.name(),
        table_header::paint::paint::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableHeaderSize.name(),
        table_header::paint::size::<T>,
    )?;

    linker.func_wrap(
        abi::MODULE,
        Import::SwingColumnName.name(),
        column_name::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingSortRows.name(), rows::sort::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTreePrune.name(),
        tree_widget::prune::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableLayout.name(),
        table_layout::layout::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableExtent.name(),
        table_layout::extent::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableScroll.name(),
        table_layout::scroll::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableSortRemap.name(),
        table_sort::remap::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableSortRestore.name(),
        table_sort::restore::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTableSortNotify.name(),
        table_sort::notify::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingLines.name(),
        |mut caller: Caller<'_, T>,
         data: Rooted<ArrayRef>,
         sample: Rooted<ArrayRef>,
         old: Rooted<ArrayRef>,
         offset: i32,
         inserted: i32|
         -> Result<(Rooted<ArrayRef>, Rooted<ArrayRef>, i32, i32, i32)> {
            let doc =
                unjw_swing::PlainDocument::from_units(super::http::units(&mut caller, &data)?);
            let edges: Vec<_> = doc.element_boundaries().collect();
            let n = edges.len() - 1;
            let previous = old.len(&caller)? as usize;
            let changed = unjw_swing::replacement_lines(&edges, previous, offset, inserted);
            let ty = sample.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            let values: Vec<_> = edges.into_iter().map(Val::I32).collect();
            let bounds = ArrayRef::new_fixed(&mut caller, &pre, &values)?;
            if changed.is_empty() {
                return Ok((bounds, old, 0, 0, 0));
            }
            let ty = old.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            let children = ArrayRef::new(&mut caller, &pre, &Val::AnyRef(None), n as u32)?;
            for i in (0..changed.start).chain(changed.end..n) {
                let src = if i < changed.start {
                    i
                } else {
                    i + previous - n
                };
                let mut scope = wasmtime::RootScope::new(&mut caller);
                let mut child = old.get(&mut scope, src as u32)?;
                child.ensure_rooted(&mut scope)?;
                children.set(&mut scope, i as u32, child)?;
            }
            let removed = previous - (n - changed.len());
            Ok((
                bounds,
                children,
                changed.start as i32,
                removed as i32,
                changed.len() as i32,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingParagraph.name(),
        |mut caller: Caller<'_, T>, edges: Rooted<ArrayRef>, offset: i32| -> Result<i32> {
            unjw_swing::paragraph_index(edges.len(&caller)? as i32 - 1, offset, |i| {
                let Val::I32(bound) = edges.get(&mut caller, i as u32)? else {
                    wasmtime::bail!("invalid line boundary")
                };
                Ok(bound)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingColumn.name(),
        unjw_swing::update_column,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingNumericFilter.name(),
        |mut caller: Caller<'_, T>,
         left: Rooted<ArrayRef>,
         right: Rooted<ArrayRef>|
         -> Result<i32> {
            use super::http::units;
            let a = String::from_utf16_lossy(&units(&mut caller, &left)?);
            let b = String::from_utf16_lossy(&units(&mut caller, &right)?);
            match unjw_swing::compare_filter_numbers(&a, &b) {
                Some(result) => Ok(result as i32),
                None => wasmtime::bail!("invalid numeric row filter value"),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingHistory.name(),
        unjw_swing::history_window,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingCaret.name(),
        unjw_swing::update_caret,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingText.name(),
        |mut caller: Caller<'_, T>,
         data: Rooted<ArrayRef>,
         op: i32,
         offset: i32,
         length: i32,
         addition: Option<Rooted<ArrayRef>>,
         filter: i32|
         -> Result<(Rooted<ArrayRef>, i32, i32)> {
            use super::http::{char_array, units};
            let previous = units(&mut caller, &data)?;
            let added = addition
                .as_ref()
                .map(|a| units(&mut caller, a))
                .transpose()?
                .unwrap_or_default();
            match unjw_swing::document_operation(previous, op, offset, length, &added, filter != 0)
            {
                Ok(result) => {
                    let snapshot = match result.units {
                        Some(text) => char_array(&mut caller, &data, text)?,
                        None => data,
                    };
                    Ok((snapshot, result.value, 0))
                }
                Err(requested) => Ok((data, requested, 1)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingResource.name(),
        |mut caller: Caller<'_, T>,
         key: Rooted<ArrayRef>,
         locale: Rooted<ArrayRef>,
         synth: i32|
         -> Result<Option<Rooted<ArrayRef>>> {
            use super::http::{char_array, units};
            use unjw_swing::Theme;
            let name = String::from_utf16_lossy(&units(&mut caller, &key)?);
            let language = String::from_utf16_lossy(&units(&mut caller, &locale)?);
            let theme = if synth != 0 {
                Theme::Nimbus
            } else {
                Theme::Metal
            };
            theme
                .string(&language, &name)
                .map(|value| char_array(&mut caller, &key, value.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingButton.name(),
        unjw_swing::update_button,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingRectangle.name(),
        unjw_swing::rectangle_operation,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingProgressPopup.name(),
        unjw_swing::progress::popup,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingDesktopFrames.name(),
        desktop::frames::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingChooserDirectory.name(),
        filechooser::widget::directory::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingChooserFilter.name(),
        filechooser::widget::filter::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingOptionPaneButton.name(),
        option_pane::button,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingOptionPaneCheck.name(),
        option_pane::check,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingLayerEvent.name(), layer::event)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingOptionPaneLayout.name(),
        option_pane::layout::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingOptionPaneText.name(),
        option_pane::text::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingChooserApprove.name(),
        unjw_swing::filechooser::widget::actions::approve,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingChooserGlob.name(),
        filechooser::widget::glob::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingElementTraverse.name(),
        element_cursor::traverse::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingContentChange.name(),
        content::change::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingHighlightPaint.name(),
        highlighter::paint::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingStyledRuns.name(),
        styled::update::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingTextViewForward.name(), text_view::forward::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingTextViewVertical.name(), text_view::vertical::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingGlyphSpan.name(), text_view::span::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingEditorRead.name(), editor_kit::read::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingTextAction.name(), text_actions::range::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingRtfRead.name(), rtf::read::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingRtfWrite.name(), rtf::write::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingCssParse.name(), css::parse::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingCssNumber.name(), css::number::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingHtmlParse.name(), html_parser::parse::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingHtmlContent.name(), html_kit::content::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingHtmlGrid.name(), html_table_access::query::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingHtmlTree.name(), html_structure::build::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingWriterBreak.name(), html_writer::line::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingWriterEntities.name(), html_writer::entities::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingHtmlEdit.name(), html_edit::splice::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingFocusCycle.name(), focus::cycle::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingTextTableGrid.name(), text_table::grid::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingZoneSplit.name(), zone::split::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingCssFormat.name(), css::format::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingDtdNumber.name(), dtd::number::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingDtdModel.name(), dtd::model::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingDtdRead.name(), dtd::read::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingTextFlowRow.name(), text_flow::row::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingBidiElements.name(), document_roots::bidi::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingSliderGeometry.name(),slider_ui::apply::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingScrollGeometry.name(),scrollbar_ui::apply::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingScrollDrag.name(),scrollbar_ui::drag)?;
    linker.func_wrap(abi::MODULE, Import::SwingMenuLayout.name(),menu_layout::apply::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingBundleAliases.name(), bundle_aliases::expand::<T>)?;
    metal_borders::link(linker)?;
    basic_borders::link(linker)?;
    linker.func_wrap(abi::MODULE, Import::SwingTreeLeg.name(), tree_ui::segment)?;
    linker.func_wrap(abi::MODULE, Import::SwingNimbusPrefix.name(), nimbus::prefix::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingNimbusPixels.name(), nimbus::pixels::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingNimbusOverride.name(), nimbus::overrides::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingNimbusCoordinate.name(), nimbus::coordinate)?;
    linker.func_wrap(abi::MODULE, Import::SwingNimbusDerive.name(), nimbus::derive)?;
    linker.func_wrap(abi::MODULE, Import::SwingNimbusBlend.name(), nimbus::blend)?;
    linker.func_wrap(abi::MODULE, Import::SwingSynthValue.name(), synth::value::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingSynthImage.name(), synth::image::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingSize.name(), size::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingConstraints.name(),
        constraints::constraints::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingBaselineMap.name(),
        constraints::map::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingScrollPart.name(),
        scroll::part::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingScrollLayout.name(),
        scroll::layout::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingViewportBlit.name(),
        viewport::blit,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingViewportVisible.name(),
        viewport::visible,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingViewportLayout.name(),
        viewport::layout,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingGroupEdit.name(),
        group_layout::edit::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingGroupLayout.name(),
        group_layout::layout::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingSplitBorder.name(),
        split::paint::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingSplitLayout.name(),
        split::layout::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingSplitFraction.name(),
        |length: i32, divider: i32, ratio: f64| {
            let n = unjw_swing::panes::split::fraction(length, divider, ratio);
            (n.unwrap_or(0), i32::from(n.is_none()))
        },
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingTabQuery.name(), tabs::query::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTabHash.name(),
        |position: f32, alignment: i32, leader: i32| {
            unjw_swing::text::style::TabStop {
                position,
                alignment,
                leader,
            }
            .hash_code()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingAccessibleTextRange.name(),
        accessible_text::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingDefaultValue.name(),
        defaults::get::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingFieldWidth.name(),
        |count: i32, unit: i32, before: i32, after: i32, minimum: i32| {
            unjw_swing::text::scrolling::field_width(count, unit, before, after).max(minimum)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingFieldOffset.name(),
        |x: i32, w: i32, inset: i32, value: i32, extent: i32| {
            let offset = unjw_swing::text::scrolling::field_offset(x, w, inset, value, extent);
            (offset.unwrap_or_default(), i32::from(offset.is_some()))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingListQuery.name(),
        jlist::query::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingListGeometry.name(),
        jlist::geometry::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingSpringLayout.name(),
        spring_layout::layout::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingComponentGap.name(),
        style::gap::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingSpring.name(), spring::spring::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingScrollSync.name(),
        scroll::sync::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingSequence.name(), sequence::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingSelection.name(),
        |mut caller: Caller<'_, T>,
         data: Rooted<ArrayRef>,
         op: i32,
         a: i32,
         b: i32,
         c: i32|
         -> Result<(Rooted<ArrayRef>, i32, i32, i32, i32)> {
            let mut state = Vec::new();
            for i in 0..data.len(&caller)? {
                let Val::I32(value) = data.get(&mut caller, i)? else {
                    wasmtime::bail!("invalid list selection");
                };
                state.push(value);
            }
            let Some(update) = unjw_swing::selection_update(&state, op, a, b, c) else {
                wasmtime::bail!("invalid list selection state");
            };
            let result = if let Some(runs) = update.indices {
                let ty = data.ty(&caller)?;
                let pre = ArrayRefPre::new(&mut caller, ty);
                let array = ArrayRef::new(&mut caller, &pre, &Val::I32(0), update.result as u32)?;
                for (i, value) in runs.into_iter().flat_map(|(x, y)| x..=y).enumerate() {
                    array.set(&mut caller, i as u32, Val::I32(value))?;
                }
                array
            } else if state == update.state {
                data
            } else {
                let ty = data.ty(&caller)?;
                let pre = ArrayRefPre::new(&mut caller, ty);
                let values: Vec<_> = update.state.into_iter().map(Val::I32).collect();
                ArrayRef::new_fixed(&mut caller, &pre, &values)?
            };
            Ok((
                result,
                update.result,
                update.first,
                update.last,
                update.adjusting,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTree.name(),
        unjw_swing::tree_insert_status,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingRange.name(),
        unjw_swing::update_range,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingSingleSelection.name(),
        unjw_swing::update_single_selection,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingSpinnerList.name(),
        unjw_swing::spinner::list_transition,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingList.name(),
        unjw_swing::list_transition,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingTable.name(),
        |mut caller: Caller<'_, T>,
         cells: Rooted<ArrayRef>,
         op: i32,
         rows: i32,
         cols: i32,
         a: i32,
         b: i32,
         c: i32,
         insert: Option<Rooted<ArrayRef>>|
         -> Result<(Rooted<ArrayRef>, i32, i32, i32, i32, i32)> {
            let Some(change) = TableChange::new(op, rows, cols, a, b, c) else {
                return Ok((cells, rows, cols, -3, 0, 0));
            };
            wasmtime::ensure!(
                cells.len(&caller)? == (rows * cols) as u32,
                "invalid table dimensions"
            );
            let (kind, first, last) = match change.event {
                None if op != TableEdit::Init as i32 => return Ok((cells, rows, cols, -2, 0, 0)),
                None => (-2, 0, 0),
                Some(TableModelEvent::Structure) => (0, -1, -1),
                Some(TableModelEvent::Insert(x, y)) => (1, x as i32, y as i32),
                Some(TableModelEvent::Delete(x, y)) => (-1, x as i32, y as i32),
                Some(TableModelEvent::Update { first, last, .. }) => (0, first as i32, last as i32),
            };
            let ty = cells.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            let n = (change.rows * change.columns) as u32;
            let result = ArrayRef::new(&mut caller, &pre, &Val::AnyRef(None), n)?;
            let supplied = insert
                .as_ref()
                .map(|v| v.len(&caller))
                .transpose()?
                .unwrap_or(0);
            if op != TableEdit::Init as i32 {
                for dst in 0..n {
                    let row = dst as i32 / change.columns;
                    let col = dst as i32 % change.columns;
                    // Array reads yield unrooted values. Keep each reference live
                    // only until the destination array takes ownership.
                    let mut scope = wasmtime::RootScope::new(&mut caller);
                    let mut val = if let Some(src) = change.source(row, col) {
                        cells.get(&mut scope, src as u32)?
                    } else if let Some(input) = &insert
                        && op == TableEdit::AddColumn as i32
                        && col == cols
                        && (row as u32) < supplied
                    {
                        input.get(&mut scope, row as u32)?
                    } else if let Some(input) = &insert
                        && op == TableEdit::Insert as i32
                        && row == a
                        && (col as u32) < supplied
                    {
                        input.get(&mut scope, col as u32)?
                    } else {
                        continue;
                    };
                    val.ensure_rooted(&mut scope)?;
                    result.set(&mut scope, dst, val)?;
                }
            }
            Ok((result, change.rows, change.columns, kind, first, last))
        },
    )?;
    Ok(())
}

// The guest supplies resolved field slots, including inherited object fields.
// Keep the actual arithmetic shared with Rust BoxLayout and OverlayLayout.
fn size<T: 'static>(
    mut caller: Caller<'_, T>,
    mode: i32,
    allocated: i32,
    alignment: f32,
    normal: i32,
    children: Rooted<ArrayRef>,
    offsets: Option<Rooted<ArrayRef>>,
    spans: Option<Rooted<ArrayRef>>,
    min: i32,
    pref: i32,
    max: i32,
    align: i32,
) -> Result<(i32, i32, i32, f32, i32)> {
    use super::object::{Payload as _, RootedGcExt as _};
    use unjw_swing::SizeRequirements as Size;
    let count = children.len(&caller)?;
    let mut sizes = Vec::new();
    for i in 0..count {
        let mut scope = wasmtime::RootScope::new(&mut caller);
        let child = children.get(&mut scope, i)?;
        let Some(value) = child.unwrap_anyref() else {
            return Ok((0, 0, 0, 0., 1));
        };
        let obj = value.unwrap_rooted_struct(&mut scope)?;
        let (Val::I32(minimum), Val::I32(preferred), Val::I32(maximum), Val::F32(bits)) = (
            obj.payload_field(&mut scope, min as usize)?,
            obj.payload_field(&mut scope, pref as usize)?,
            obj.payload_field(&mut scope, max as usize)?,
            obj.payload_field(&mut scope, align as usize)?,
        ) else {
            wasmtime::bail!("invalid size requirements");
        };
        sizes.push(Size {
            minimum,
            preferred,
            maximum,
            alignment: f32::from_bits(bits),
        });
    }
    if mode < 2 {
        let total = if mode == 0 {
            Size::tiled(&sizes)
        } else {
            Size::aligned(&sizes)
        };
        return Ok((
            total.minimum,
            total.preferred,
            total.maximum,
            total.alignment,
            0,
        ));
    }
    let (Some(offsets), Some(spans)) = (offsets, spans) else {
        return Ok((0, 0, 0, 0., 1));
    };
    let n = if mode == 2 {
        spans.len(&caller)?
    } else {
        count
    };
    if n > count || n > offsets.len(&caller)? || n > spans.len(&caller)? {
        return Ok((0, 0, 0, 0., 2));
    }
    let positions = if mode == 2 {
        Size::tiled_positions(allocated, &sizes, normal != 0)
    } else {
        Size {
            minimum: 0,
            preferred: 0,
            maximum: 0,
            alignment,
        }
        .aligned_positions(allocated, &sizes, normal != 0)
    };
    for (i, p) in positions.into_iter().take(n as usize).enumerate() {
        offsets.set(&mut caller, i as u32, Val::I32(p.offset))?;
        spans.set(&mut caller, i as u32, Val::I32(p.span))?;
    }
    Ok((0, 0, 0, 0., 0))
}

struct GuestRows<'a, 'b, T: 'static> {
    caller: &'a mut Caller<'b, T>,
    arrays: [Rooted<ArrayRef>; 2],
    lengths: [usize; 2],
}
impl<T: 'static> unjw_swing::RowBuffers for GuestRows<'_, '_, T> {
    type Error = wasmtime::Error;
    fn len(&self, scratch: bool) -> usize {
        self.lengths[usize::from(scratch)]
    }
    fn read(&mut self, scratch: bool, i: usize) -> Result<i32> {
        let Val::I32(x) = self.arrays[usize::from(scratch)].get(&mut *self.caller, i as u32)?
        else {
            wasmtime::bail!("invalid Swing row")
        };
        Ok(x)
    }
    fn write(&mut self, scratch: bool, i: usize, x: i32) -> Result<()> {
        self.arrays[usize::from(scratch)].set(&mut *self.caller, i as u32, Val::I32(x))?;
        Ok(())
    }
}

fn column_name<T: 'static>(
    mut caller: Caller<'_, T>,
    sample: Rooted<ArrayRef>,
    index: i32,
) -> Result<Rooted<ArrayRef>> {
    let name = usize::try_from(index)
        .map(unjw_swing::default_column_name)
        .unwrap_or_default();
    let values: Vec<_> = name
        .encode_utf16()
        .map(|x| Val::I32(i32::from(x)))
        .collect();
    let ty = sample.ty(&caller)?;
    let pre = ArrayRefPre::new(&mut caller, ty);
    Ok(ArrayRef::new_fixed(&mut caller, &pre, &values)?)
}

fn sequence<T: 'static>(
    mut caller: Caller<'_, T>,
    data: Rooted<ArrayRef>,
    op: i32,
    a: i32,
    b: i32,
    c: i32,
) -> Result<(Rooted<ArrayRef>, i32, i32)> {
    use unjw_swing::size_sequence::{self, SequenceOp as Op, SizeSequence};
    let Some(op) = Op::decode(op) else {
        wasmtime::bail!("invalid Swing sequence operation")
    };
    let len = data.len(&caller)? as usize;
    let mut read = |i: usize| -> Result<i32> {
        let Val::I32(x) = data.get(&mut caller, i as u32)? else {
            wasmtime::bail!("invalid Swing sequence entry")
        };
        Ok(x)
    };
    let position = |index: i32| index.max(0) as usize;
    match op {
        Op::Position => return Ok((data, size_sequence::position(len, position(a), read)?, 0)),
        Op::Index => return Ok((data, size_sequence::index(len, a, read)? as i32, 0)),
        Op::Size | Op::Set => {
            let size = size_sequence::position(len, position(a.wrapping_add(1)), &mut read)?
                .wrapping_sub(size_sequence::position(len, position(a), read)?);
            if op == Op::Set {
                let delta = b.wrapping_sub(size);
                size_sequence::change(len, position(a), |i| -> Result<()> {
                    let Val::I32(x) = data.get(&mut caller, i as u32)? else {
                        wasmtime::bail!("invalid Swing sequence entry")
                    };
                    data.set(&mut caller, i as u32, Val::I32(x.wrapping_add(delta)))?;
                    Ok(())
                })?;
            }
            return Ok((data, size, 0));
        }
        _ => (),
    }
    let count = match op {
        Op::Fill => a,
        Op::Insert => (len as i32).wrapping_add(b),
        Op::Remove => (len as i32).wrapping_sub(b),
        _ => len as i32,
    };
    if count < 0 {
        return Ok((data, 0, 1));
    }
    if matches!(op, Op::Insert | Op::Remove)
        && (a < 0 || b < 0 || a as usize > len || (op == Op::Remove && a > count))
    {
        return Ok((data, 0, 2));
    }
    let ty = data.ty(&caller)?;
    let pre = ArrayRefPre::new(&mut caller, ty);
    let out = ArrayRef::new(&mut caller, &pre, &Val::I32(0), count as u32)?;
    let values = if op == Op::Fill {
        SizeSequence::new(count as usize, b).into_partial_sums()
    } else {
        let mut values = Vec::with_capacity(len);
        for i in 0..len {
            let Val::I32(x) = data.get(&mut caller, i as u32)? else {
                wasmtime::bail!("invalid Swing sequence entry")
            };
            values.push(x)
        }
        if op == Op::Load {
            SizeSequence::from_sizes(values).into_partial_sums()
        } else {
            let mut seq = SizeSequence::from_partial_sums(values);
            match op {
                Op::Insert => seq.insert_entries(a as usize, b as usize, c),
                Op::Remove => seq.remove_entries(a as usize, b as usize),
                Op::Sizes => (),
                _ => unreachable!(),
            }
            if op == Op::Sizes {
                seq.sizes()
            } else {
                seq.into_partial_sums()
            }
        }
    };
    for (i, value) in values.into_iter().enumerate() {
        out.set(&mut caller, i as u32, Val::I32(value))?
    }
    Ok((out, 0, 0))
}
fn accessible_text<T: 'static>(
    mut caller: Caller<'_, T>,
    chars: Rooted<ArrayRef>,
    range: i32,
    part: i32,
    index: i32,
    direction: i32,
    echo: i32,
) -> Result<(i32, i32, i32)> {
    let text = super::http::units(&mut caller, &chars)?;
    let mask = u16::try_from(echo).ok();
    let result = if range != 0 {
        // AccessibleEditableText.getTextRange accepts endpoints in either order.
        let start = index.min(direction);
        let end = index.max(direction);
        if start == end {
            return Ok((-1, 0, 0));
        }
        if start < 0 || end as usize > text.len() {
            return Ok((-2, 0, 0));
        }
        let len = (end - start) as usize;
        unjw_swing::accessible::AccessibleTextSequence {
            start_index: start as usize,
            end_index: end as usize,
            text: if let Some(ch) = mask {
                vec![ch; len]
            } else {
                text[start as usize..end as usize].to_vec()
            },
        }
    } else {
        let Some(out) = unjw_swing::accessible::indexed_text(&text, part, index, direction, mask)
        else {
            return Ok((-1, 0, 0));
        };
        out
    };
    // chars is a fresh toCharArray copy. Never modify the document's storage.
    if mask.is_some() {
        for (i, &u) in result.text.iter().enumerate() {
            chars.set(
                &mut caller,
                (result.start_index + i) as u32,
                Val::I32(i32::from(u)),
            )?;
        }
    }
    Ok((
        result.start_index as i32,
        result.end_index as i32,
        result.text.len() as i32,
    ))
}
