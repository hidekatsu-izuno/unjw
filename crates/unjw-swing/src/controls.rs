//! Swing controls backed by the local range and button models.
use crate::{
    DefaultBoundedRangeModel, DefaultButtonModel, EventListenerList, Range, Rectangle,
    border::{Border, Insets},
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    Left,
    Right,
    #[default]
    Center,
    Leading,
    Trailing,
    Top,
    Bottom,
}
#[derive(Default)]
pub struct JComponent {
    pub name: Option<String>,
    pub bounds: Rectangle,
    pub opaque: bool,
    pub background: Option<u32>,
    pub foreground: Option<u32>,
    pub right_to_left: bool,
    pub disabled: bool,
    pub children: Vec<usize>,
    pub double_buffered: bool,
    pub autoscrolls: bool,
    pub tooltip: Option<String>,
    pub border: Option<Rc<dyn Border>>,
    pub client_properties: BTreeMap<String, Rc<dyn std::any::Any>>,
}
impl JComponent {
    pub fn insets(&self) -> Insets {
        self.border
            .as_ref()
            .map_or_else(Insets::default, |b| b.insets())
    }
    pub fn visible_rect(&self, clip: Rectangle) -> Rectangle {
        let b = self.bounds;
        let x = b.x.max(clip.x);
        let y = b.y.max(clip.y);
        Rectangle::new(
            x - b.x,
            y - b.y,
            (b.x + b.width)
                .min(clip.x + clip.width)
                .saturating_sub(x)
                .max(0),
            (b.y + b.height)
                .min(clip.y + clip.height)
                .saturating_sub(y)
                .max(0),
        )
    }
    pub fn put_client_property<T: 'static>(&mut self, key: String, value: Option<T>) {
        if let Some(value) = value {
            self.client_properties.insert(key, Rc::new(value));
        } else {
            self.client_properties.remove(&key);
        }
    }
    pub fn client_property<T: 'static>(&self, key: &str) -> Option<&T> {
        self.client_properties.get(key)?.downcast_ref()
    }
}
pub struct JProgressBar {
    pub component: JComponent,
    pub orientation: Orientation,
    pub model: DefaultBoundedRangeModel,
    pub string_painted: bool,
    pub progress_string: Option<String>,
    pub border_painted: bool,
    pub indeterminate: bool,
}
impl Default for JProgressBar {
    fn default() -> Self {
        Self::new(Orientation::Horizontal, 0, 100).unwrap()
    }
}
impl JProgressBar {
    pub fn new(orientation: Orientation, min: i32, max: i32) -> Option<Self> {
        Some(Self {
            component: Default::default(),
            orientation,
            model: DefaultBoundedRangeModel::new(min, 0, min, max)?,
            string_painted: false,
            progress_string: None,
            border_painted: true,
            indeterminate: false,
        })
    }
    pub fn percent_complete(&self) -> f64 {
        let r = self.model.state();
        (f64::from(r.value) - f64::from(r.min)) / f64::from(r.max.wrapping_sub(r.min))
    }
    pub fn string(&self) -> String {
        self.progress_string
            .clone()
            .unwrap_or_else(|| format!("{:.0}%", self.percent_complete() * 100.))
    }
    pub fn set_model(&mut self, mut model: DefaultBoundedRangeModel) {
        model.set_extent(0);
        self.model = model;
    }
    pub fn set_value(&mut self, value: i32) {
        self.model.set_value(value)
    }
    pub fn value(&self) -> i32 {
        self.model.state().value
    }
}
pub struct JScrollBar {
    pub component: JComponent,
    pub orientation: Orientation,
    pub model: DefaultBoundedRangeModel,
    pub unit_increment: i32,
    pub block_increment: i32,
}
impl Default for JScrollBar {
    fn default() -> Self {
        Self::new(Orientation::Vertical, 0, 10, 0, 100).unwrap()
    }
}
impl JScrollBar {
    pub fn new(
        orientation: Orientation,
        value: i32,
        extent: i32,
        min: i32,
        max: i32,
    ) -> Option<Self> {
        Some(Self {
            component: Default::default(),
            orientation,
            model: DefaultBoundedRangeModel::new(value, extent, min, max)?,
            unit_increment: 1,
            block_increment: if extent == 0 { 1 } else { extent },
        })
    }
    pub fn set_values(&mut self, value: i32, extent: i32, min: i32, max: i32) {
        self.model.set_range_properties(Range {
            value,
            extent,
            min,
            max,
            adjusting: self.model.state().adjusting,
        })
    }
    pub fn visible_amount(&self) -> i32 {
        self.model.state().extent
    }
    pub fn set_visible_amount(&mut self, amount: i32) {
        self.model.set_extent(amount)
    }
    pub fn set_value(&mut self, value: i32) {
        self.model.set_value(value)
    }
    pub fn value(&self) -> i32 {
        self.model.state().value
    }
}
pub struct JSlider {
    pub component: JComponent,
    pub orientation: Orientation,
    pub model: DefaultBoundedRangeModel,
    pub inverted: bool,
    pub major_tick_spacing: i32,
    pub minor_tick_spacing: i32,
    pub snap_to_ticks: bool,
    pub paint_ticks: bool,
    pub paint_track: bool,
    pub paint_labels: bool,
    pub labels: BTreeMap<i32, String>,
}
impl Default for JSlider {
    fn default() -> Self {
        Self::new(Orientation::Horizontal, 0, 100, 50).unwrap()
    }
}
impl JSlider {
    pub fn new(orientation: Orientation, min: i32, max: i32, value: i32) -> Option<Self> {
        Some(Self {
            component: Default::default(),
            orientation,
            model: DefaultBoundedRangeModel::new(value, 0, min, max)?,
            inverted: false,
            major_tick_spacing: 0,
            minor_tick_spacing: 0,
            snap_to_ticks: false,
            paint_ticks: false,
            paint_track: true,
            paint_labels: false,
            labels: Default::default(),
        })
    }
    pub fn set_value(&mut self, value: i32) {
        self.model.set_value(value)
    }
    pub fn value(&self) -> i32 {
        self.model.state().value
    }
    pub fn create_standard_labels(
        &self,
        increment: i32,
        start: i32,
    ) -> Option<BTreeMap<i32, String>> {
        let r = self.model.state();
        if increment <= 0 || start < r.min || start > r.max {
            return None;
        }
        Some(
            (start..=r.max)
                .step_by(increment as usize)
                .map(|v| (v, v.to_string()))
                .collect(),
        )
    }
    fn ensure_labels(&mut self) {
        if self.paint_labels && self.major_tick_spacing > 0 && self.labels.is_empty() {
            self.labels = self
                .create_standard_labels(self.major_tick_spacing, self.model.state().min)
                .unwrap_or_default();
        }
    }
    pub fn set_paint_labels(&mut self, paint: bool) {
        self.paint_labels = paint;
        self.ensure_labels()
    }
    pub fn set_major_tick_spacing(&mut self, spacing: i32) {
        self.major_tick_spacing = spacing;
        self.ensure_labels()
    }
}
pub struct JLabel {
    pub component: JComponent,
    pub text: Option<String>,
    pub icon: Option<usize>,
    pub disabled_icon: Option<usize>,
    pub horizontal_alignment: Alignment,
    pub vertical_alignment: Alignment,
    pub horizontal_text_position: Alignment,
    pub vertical_text_position: Alignment,
    pub icon_text_gap: i32,
    pub displayed_mnemonic: i32,
    pub displayed_mnemonic_index: Option<usize>,
}
impl Default for JLabel {
    fn default() -> Self {
        Self::new(Some(String::new()), None, Alignment::Leading)
    }
}
impl JLabel {
    pub fn new(text: Option<String>, icon: Option<usize>, horizontal_alignment: Alignment) -> Self {
        Self {
            component: Default::default(),
            text,
            icon,
            disabled_icon: None,
            horizontal_alignment,
            vertical_alignment: Alignment::Center,
            horizontal_text_position: Alignment::Trailing,
            vertical_text_position: Alignment::Center,
            icon_text_gap: 4,
            displayed_mnemonic: 0,
            displayed_mnemonic_index: None,
        }
    }
    pub fn set_text(&mut self, text: Option<String>) {
        self.text = text;
        self.set_displayed_mnemonic(self.displayed_mnemonic)
    }
    pub fn set_displayed_mnemonic(&mut self, key: i32) {
        self.displayed_mnemonic = key;
        self.displayed_mnemonic_index = self.text.as_ref().and_then(|text| {
            let target = char::from_u32(key as u32)?.to_ascii_lowercase();
            let i = text.find(|c: char| c.to_ascii_lowercase() == target)?;
            Some(text[..i].encode_utf16().count())
        })
    }
    pub fn set_displayed_mnemonic_index(&mut self, index: Option<usize>) -> bool {
        if index.is_some_and(|i| i >= self.text.as_deref().unwrap_or("").encode_utf16().count()) {
            return false;
        }
        self.displayed_mnemonic_index = index;
        true
    }
}
pub struct AbstractButton {
    pub label: JLabel,
    pub model: Rc<RefCell<DefaultButtonModel>>,
    pub border_painted: bool,
    pub content_area_filled: bool,
    pub focus_painted: bool,
    pub rollover_enabled: bool,
    pub hide_action_text: bool,
    pub multi_click_threshold: u64,
    pub margin: Insets,
}
impl AbstractButton {
    pub fn new(text: Option<String>, toggle: bool, selected: bool) -> Self {
        let mut model = if toggle {
            DefaultButtonModel::toggle()
        } else {
            DefaultButtonModel::default()
        };
        model.set_selected(selected);
        Self {
            label: JLabel::new(text, None, Alignment::Center),
            model: Rc::new(RefCell::new(model)),
            border_painted: true,
            content_area_filled: true,
            focus_painted: true,
            rollover_enabled: false,
            hide_action_text: false,
            multi_click_threshold: 0,
            margin: Default::default(),
        }
    }
    pub fn do_click(&self, when: i64, modifiers: i32) {
        let mut m = self.model.borrow_mut();
        m.set_armed(true);
        m.set_pressed(true, when, modifiers);
        m.set_pressed(false, when, modifiers);
        m.set_armed(false);
    }
    pub fn set_mnemonic(&mut self, key: i32) {
        self.model.borrow_mut().set_mnemonic(key);
        self.label.set_displayed_mnemonic(key)
    }
    pub fn action_command(&self) -> Option<String> {
        self.model
            .borrow()
            .action_command
            .clone()
            .or_else(|| self.label.text.clone())
    }
    pub fn is_selected(&self) -> bool {
        self.model.borrow().state().selected
    }
    pub fn set_selected(&self, selected: bool) {
        self.model.borrow_mut().set_selected(selected)
    }
}
pub struct JButton {
    pub button: AbstractButton,
    pub default_capable: bool,
}
impl JButton {
    pub fn new(text: Option<String>) -> Self {
        Self {
            button: AbstractButton::new(text, false, false),
            default_capable: true,
        }
    }
}
pub struct JToggleButton(pub AbstractButton);
impl JToggleButton {
    pub fn new(text: Option<String>, selected: bool) -> Self {
        Self(AbstractButton::new(text, true, selected))
    }
}
pub struct JRadioButton(pub AbstractButton);
impl JRadioButton {
    pub fn new(text: Option<String>, selected: bool) -> Self {
        let mut b = AbstractButton::new(text, true, selected);
        b.border_painted = false;
        b.label.horizontal_alignment = Alignment::Leading;
        Self(b)
    }
}
pub struct JCheckBox {
    pub button: AbstractButton,
    pub border_painted_flat: bool,
}
impl JCheckBox {
    pub fn new(text: Option<String>, selected: bool) -> Self {
        Self {
            button: JRadioButton::new(text, selected).0,
            border_painted_flat: false,
        }
    }
}
#[derive(Default)]
pub struct ButtonGroup {
    buttons: Vec<Rc<RefCell<DefaultButtonModel>>>,
    selected: Option<Rc<RefCell<DefaultButtonModel>>>,
}
impl ButtonGroup {
    pub fn add(&mut self, b: &AbstractButton) {
        if b.is_selected() {
            if self.selected.is_none() {
                self.selected = Some(b.model.clone())
            } else {
                b.set_selected(false);
            }
        }
        self.buttons.push(b.model.clone());
    }
    pub fn remove(&mut self, b: &AbstractButton) {
        if let Some(i) = self.buttons.iter().position(|x| Rc::ptr_eq(&b.model, x)) {
            self.buttons.remove(i);
        }
        if self.is_selected(b) {
            self.selected = None;
        }
    }
    pub fn clear_selection(&mut self) {
        if let Some(old) = self.selected.take() {
            old.borrow_mut().set_selected(false);
        }
    }
    pub fn set_selected(&mut self, b: &AbstractButton, value: bool) {
        if value && !self.is_selected(b) {
            self.clear_selection();
            self.selected = Some(b.model.clone());
            b.set_selected(true);
        }
    }
    pub fn is_selected(&self, b: &AbstractButton) -> bool {
        self.selected
            .as_ref()
            .is_some_and(|old| Rc::ptr_eq(&b.model, old))
    }
    pub fn selection(&self) -> Option<Rc<RefCell<DefaultButtonModel>>> {
        self.selected.clone()
    }
    pub fn button_count(&self) -> usize {
        self.buttons.len()
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Editing {
    Stopped,
    Canceled,
}
#[derive(Default)]
pub struct AbstractCellEditor {
    pub listeners: EventListenerList<Editing>,
}
impl AbstractCellEditor {
    pub fn is_cell_editable(&self) -> bool {
        true
    }
    pub fn should_select_cell(&self) -> bool {
        true
    }
    pub fn stop_cell_editing(&self) -> bool {
        self.listeners.fire(Editing::Stopped);
        true
    }
    pub fn cancel_cell_editing(&self) {
        self.listeners.fire(Editing::Canceled);
    }
}

pub struct JPanel {
    pub component: JComponent,
}
impl Default for JPanel {
    fn default() -> Self {
        Self {
            component: JComponent {
                opaque: true,
                double_buffered: true,
                ..Default::default()
            },
        }
    }
}
#[derive(Default)]
pub struct JSeparator {
    pub component: JComponent,
    pub orientation: Orientation,
}
#[derive(Default)]
pub struct JToolTip {
    pub component: JComponent,
    pub owner: Option<usize>,
    pub tip_text: Option<String>,
}
pub struct JToolBar {
    pub component: JComponent,
    pub orientation: Orientation,
    pub floatable: bool,
    pub border_painted: bool,
    pub margin: Insets,
    pub rollover: bool,
    pub separators: BTreeMap<usize, (Orientation, Option<crate::panes::Dimension>)>,
}
impl Default for JToolBar {
    fn default() -> Self {
        Self {
            component: Default::default(),
            orientation: Orientation::Horizontal,
            floatable: true,
            border_painted: true,
            margin: Default::default(),
            rollover: false,
            separators: Default::default(),
        }
    }
}
impl JToolBar {
    pub fn component_index(&self, id: usize) -> Option<usize> {
        self.component.children.iter().position(|&v| v == id)
    }
    pub fn component_at_index(&self, index: usize) -> Option<usize> {
        self.component.children.get(index).copied()
    }
    pub fn add_separator(&mut self, id: usize, size: Option<crate::panes::Dimension>) {
        let axis = if self.orientation == Orientation::Horizontal {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        };
        self.separators.insert(id, (axis, size));
        self.component.children.push(id)
    }
    pub fn remove(&mut self, id: usize) {
        self.component.children.retain(|&c| c != id);
        self.separators.remove(&id);
    }
}
