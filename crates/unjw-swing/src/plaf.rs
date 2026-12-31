//! Public delegate contracts, UI resources, and multiplexing support.
mod installed;
pub use installed::*;
pub mod basic;
pub mod metal;
pub mod multi;
pub mod nimbus;
pub mod synth;
use crate::{
    Rectangle,
    action::{ActionMap, ComponentInputMap, InputMap},
    border::{Border, Graphics, Insets},
    panes::{Dimension, Point},
};
use std::{path::Path, rc::Rc};
pub trait UIResource {}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resource<T>(pub T);
impl<T> UIResource for Resource<T> {}
impl<T> std::ops::Deref for Resource<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T> std::ops::DerefMut for Resource<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}
pub type ColorUIResource = Resource<u32>;
pub type DimensionUIResource = Resource<Dimension>;
pub type InsetsUIResource = Resource<Insets>;
pub type FontUIResource<F> = Resource<F>;
pub type IconUIResource<I> = Resource<I>;
pub type ActionMapUIResource<K, A> = Resource<ActionMap<K, A>>;
pub type InputMapUIResource<V> = Resource<InputMap<V>>;
pub type ComponentInputMapUIResource<C, V> = Resource<ComponentInputMap<C, V>>;
pub type BorderUIResource<B> = Resource<B>;
impl<B: Border> Border for Resource<B> {
    fn title(&self) -> Option<&str> {
        self.0.title()
    }
    fn is_titled(&self) -> bool {
        self.0.is_titled()
    }
    fn insets(&self) -> Insets {
        self.0.insets()
    }
    fn is_opaque(&self) -> bool {
        self.0.is_opaque()
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rectangle) {
        self.0.paint(g, r)
    }
}
pub trait Component {
    fn size(&self) -> Dimension;
    fn opaque_background(&self) -> Option<u32>;
    fn accessible_children(&self) -> &[usize] {
        &[]
    }
}
pub trait ComponentUI<C: Component> {
    fn install_ui(&self, _: &mut C) {}
    fn uninstall_ui(&self, _: &mut C) {}
    fn paint(&self, g: &mut dyn Graphics, c: &C);
    fn update(&self, g: &mut dyn Graphics, c: &C) {
        if let Some(color) = c.opaque_background() {
            let s = c.size();
            g.fill(color, Rectangle::new(0, 0, s.width, s.height));
        }
        self.paint(g, c);
    }
    fn preferred_size(&self, _: &C) -> Option<Dimension> {
        None
    }
    fn minimum_size(&self, c: &C) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn maximum_size(&self, c: &C) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn contains(&self, c: &C, x: i32, y: i32) -> bool {
        let s = c.size();
        x >= 0 && y >= 0 && x < s.width && y < s.height
    }
    fn baseline(&self, _: &C, _: Dimension) -> Option<i32> {
        None
    }
    fn accessible_children_count(&self, c: &C) -> usize {
        c.accessible_children().len()
    }
    fn accessible_child(&self, c: &C, index: usize) -> Option<usize> {
        c.accessible_children().get(index).copied()
    }
}
// These classes in javax.swing.plaf add no methods beyond ComponentUI.
pub trait ButtonUI<C: Component>: ComponentUI<C> {}
pub trait ColorChooserUI<C: Component>: ComponentUI<C> {}
pub trait DesktopIconUI<C: Component>: ComponentUI<C> {}
pub trait DesktopPaneUI<C: Component>: ComponentUI<C> {}
pub trait InternalFrameUI<C: Component>: ComponentUI<C> {}
pub trait LabelUI<C: Component>: ComponentUI<C> {}
pub trait MenuBarUI<C: Component>: ComponentUI<C> {}
pub trait MenuItemUI<C: Component>: ButtonUI<C> {}
pub trait PanelUI<C: Component>: ComponentUI<C> {}
pub trait ProgressBarUI<C: Component>: ComponentUI<C> {}
pub trait RootPaneUI<C: Component>: ComponentUI<C> {}
pub trait ScrollBarUI<C: Component>: ComponentUI<C> {}
pub trait ScrollPaneUI<C: Component>: ComponentUI<C> {}
pub trait SeparatorUI<C: Component>: ComponentUI<C> {}
pub trait SliderUI<C: Component>: ComponentUI<C> {}
pub trait SpinnerUI<C: Component>: ComponentUI<C> {}
pub trait TableHeaderUI<C: Component>: ComponentUI<C> {}
pub trait TableUI<C: Component>: ComponentUI<C> {}
pub trait ToolBarUI<C: Component>: ComponentUI<C> {}
pub trait ToolTipUI<C: Component>: ComponentUI<C> {}
pub trait ViewportUI<C: Component>: ComponentUI<C> {}
pub trait ComboBoxUI<C: Component>: ComponentUI<C> {
    fn set_popup_visible(&self, c: &mut C, visible: bool);
    fn is_popup_visible(&self, c: &C) -> bool;
    fn is_focus_traversable(&self, c: &C) -> bool;
}
pub trait FileChooserUI<C: Component>: ComponentUI<C> {
    fn accept_all_file_filter(&self, c: &C) -> Rc<dyn crate::filechooser::FileFilter>;
    fn file_view(&self, c: &C) -> Rc<dyn crate::filechooser::FileView>;
    fn approve_button_text(&self, c: &C) -> String;
    fn dialog_title(&self, c: &C) -> String;
    fn rescan_current_directory(&self, c: &mut C);
    fn ensure_file_is_visible(&self, c: &mut C, path: &Path);
    fn default_button(&self, _: &C) -> Option<usize> {
        None
    }
}
pub trait ListUI<C: Component>: ComponentUI<C> {
    fn location_to_index(&self, c: &C, p: Point) -> Option<usize>;
    fn index_to_location(&self, c: &C, i: usize) -> Option<Point>;
    fn cell_bounds(&self, c: &C, a: usize, b: usize) -> Option<Rectangle>;
}
pub trait OptionPaneUI<C: Component>: ComponentUI<C> {
    fn select_initial_value(&self, c: &mut C);
    fn contains_custom_components(&self, c: &C) -> bool;
}
pub trait PopupMenuUI<C: Component>: ComponentUI<C> {
    fn is_popup_trigger(&self, trigger: bool) -> bool {
        trigger
    }
    fn popup(&self, c: &C, p: Point) -> usize;
}
pub trait SplitPaneUI<C: Component>: ComponentUI<C> {
    fn reset_to_preferred_sizes(&self, c: &mut C);
    fn set_divider_location(&self, c: &mut C, value: i32);
    fn divider_location(&self, c: &C) -> i32;
    fn minimum_divider_location(&self, c: &C) -> i32;
    fn maximum_divider_location(&self, c: &C) -> i32;
    fn finished_painting_children(&self, c: &C, g: &mut dyn Graphics);
}
pub trait TabbedPaneUI<C: Component>: ComponentUI<C> {
    fn tab_for_coordinate(&self, c: &C, p: Point) -> Option<usize>;
    fn tab_bounds(&self, c: &C, i: usize) -> Rectangle;
    fn tab_run_count(&self, c: &C) -> usize;
}
pub trait TreeUI<C: Component, P>: ComponentUI<C> {
    fn path_bounds(&self, c: &C, path: &P) -> Option<Rectangle>;
    fn path_for_row(&self, c: &C, row: usize) -> Option<P>;
    fn row_for_path(&self, c: &C, path: &P) -> Option<usize>;
    fn row_count(&self, c: &C) -> usize;
    fn closest_path_for_location(&self, c: &C, p: Point) -> Option<P>;
    fn is_editing(&self, c: &C) -> bool;
    fn stop_editing(&self, c: &mut C) -> bool;
    fn cancel_editing(&self, c: &mut C);
    fn start_editing_at_path(&self, c: &mut C, path: &P);
    fn editing_path(&self, c: &C) -> Option<P>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bias {
    Forward,
    Backward,
}
pub trait TextUI<C: Component>: ComponentUI<C> {
    fn model_to_view(&self, c: &C, pos: usize, bias: Bias) -> Option<Rectangle>;
    fn view_to_model(&self, c: &C, point: Point) -> Option<(usize, Bias)>;
    fn next_visual_position_from(
        &self,
        c: &C,
        pos: usize,
        bias: Bias,
        direction: i32,
    ) -> Option<(usize, Bias)>;
    fn damage_range(&self, c: &mut C, start: usize, end: usize, a: Bias, b: Bias);
    fn editor_kit(&self, c: &C) -> usize;
    fn root_view(&self, c: &C) -> usize;
    fn tooltip_text(&self, c: &C, point: Point) -> Option<String>;
}
pub use crate::layer::LayerUI;

/// Delegate callbacks may re-enter the component. Uninstall sees the old
/// delegate and install sees the replacement, even on a same-instance reset.
pub fn replace_ui<C, U: Copy, E>(
    component: &mut C,
    current: Option<U>,
    next: Option<U>,
    uninstall: impl FnOnce(&mut C, U) -> Result<(), E>,
    assign: impl FnOnce(&mut C, Option<U>) -> Result<(), E>,
    install: impl FnOnce(&mut C, U) -> Result<(), E>,
) -> Result<(), E> {
    if let Some(ui) = current {
        uninstall(component, ui)?;
    }
    assign(component, next)?;
    if let Some(ui) = next {
        install(component, ui)?;
    }
    Ok(())
}
