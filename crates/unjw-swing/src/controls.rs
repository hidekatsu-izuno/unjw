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
/// Validate the integer constants used by Swing property setters.
pub fn valid_placement(axis: i32, value: i32) -> i32 {
    i32::from(match axis {
        0 => matches!(value, 0 | 1),
        1 => matches!(value, 0 | 2 | 4 | 10 | 11),
        2 => matches!(value, 0 | 1 | 3),
        _ => false,
    })
}
pub type ComponentPropertyChange = crate::action::PropertyChange<Rc<dyn std::any::Any>>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentRequest {
    Revalidate,
    Repaint(Rectangle),
    RegisterToolTip(bool),
}
#[derive(Default)]
pub struct JComponent {
    pub changes: EventListenerList<ComponentPropertyChange>,
    pub requests: EventListenerList<ComponentRequest>,
    pub input_verifier: Option<Rc<dyn crate::utilities::InputVerifier<JComponent>>>,
    pub skip_input_verification: bool,
    pub request_focus_disabled: bool,
    pub opaque_set: bool,
    pub bindings: crate::bindings::KeyBindings,
    pub name: Option<String>,
    pub bounds: Rectangle,
    pub preferred_size: Option<crate::panes::Dimension>,
    pub minimum_size: Option<crate::panes::Dimension>,
    pub maximum_size: Option<crate::panes::Dimension>,
    pub alignment_x: Option<f32>,
    pub alignment_y: Option<f32>,
    pub opaque: bool,
    pub background: Option<u32>,
    pub foreground: Option<u32>,
    pub right_to_left: bool,
    pub disabled: bool,
    pub children: Vec<usize>,
    pub double_buffered: bool,
    pub autoscrolls: bool,
    pub tooltip: Option<String>,
    pub inherits_popup_menu: bool,
    pub popup_menu: Option<Rc<crate::menu::JPopupMenu>>,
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
        Rectangle::visible_in_hierarchy(&[
            Rectangle::new(
                self.bounds.x.wrapping_sub(clip.x),
                self.bounds.y.wrapping_sub(clip.y),
                self.bounds.width,
                self.bounds.height,
            ),
            clip,
        ])
        .unwrap()
    }
    pub fn revalidate(&self) {
        self.requests.fire(ComponentRequest::Revalidate)
    }
    pub fn repaint(&self) {
        self.requests.fire(ComponentRequest::Repaint(Rectangle::new(
            0,
            0,
            self.bounds.width,
            self.bounds.height,
        )))
    }
    pub fn set_border(&mut self, border: Option<Rc<dyn Border>>) {
        let old = std::mem::replace(&mut self.border, border);
        match (&old, &self.border) {
            (None, None) => return,
            (Some(a), Some(b)) if Rc::ptr_eq(a, b) => return,
            _ => (),
        }
        let validate = old.as_ref().map(|b| b.insets()) != self.border.as_ref().map(|b| b.insets());
        self.changed("border", old, self.border.clone());
        if validate {
            self.revalidate()
        }
        self.repaint()
    }
    pub(crate) fn changed<T: 'static>(&self, name: &str, old: Option<T>, new: Option<T>) {
        let wrap = |v: T| Rc::new(v) as Rc<dyn std::any::Any>;
        self.changes.fire_property(ComponentPropertyChange {
            name: name.into(),
            old_value: old.map(wrap),
            new_value: new.map(wrap),
        })
    }
    pub fn set_request_focus_enabled(&mut self, enabled: bool) {
        self.request_focus_disabled = !enabled
    }
    pub fn is_request_focus_enabled(&self) -> bool {
        !self.request_focus_disabled
    }
    pub fn verify_input_when_focus_target(&self) -> bool {
        !self.skip_input_verification
    }
    pub fn set_input_verifier(
        &mut self,
        verifier: Option<Rc<dyn crate::utilities::InputVerifier<JComponent>>>,
    ) {
        let old = std::mem::replace(&mut self.input_verifier, verifier);
        match (&old, &self.input_verifier) {
            (None, None) => return,
            (Some(a), Some(b)) if Rc::ptr_eq(a, b) => return,
            _ => self.changed("inputVerifier", old, self.input_verifier.clone()),
        }
    }
    pub fn set_verify_input_when_focus_target(&mut self, verify: bool) {
        let old = !std::mem::replace(&mut self.skip_input_verification, !verify);
        if old != verify {
            self.changed("verifyInputWhenFocusTarget", Some(old), Some(verify))
        }
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        let old = !std::mem::replace(&mut self.disabled, !enabled);
        if old != enabled {
            self.changed("enabled", Some(old), Some(enabled));
            self.repaint()
        }
    }
    pub fn set_background(&mut self, color: Option<u32>) {
        let old = std::mem::replace(&mut self.background, color);
        if old != color {
            self.changed("background", old, color);
            self.repaint()
        }
    }
    pub fn set_foreground(&mut self, color: Option<u32>) {
        let old = std::mem::replace(&mut self.foreground, color);
        if old != color {
            self.changed("foreground", old, color);
            self.repaint()
        }
    }
    pub fn set_opaque(&mut self, value: bool) {
        self.opaque_set = true;
        let old = std::mem::replace(&mut self.opaque, value);
        if old != value {
            self.changed("opaque", Some(old), Some(value))
        }
    }
    pub fn install_opaque(&mut self, value: bool) {
        if !self.opaque_set {
            self.set_opaque(value);
            self.opaque_set = false
        }
    }
    pub fn set_inherits_popup_menu(&mut self, value: bool) {
        let old = std::mem::replace(&mut self.inherits_popup_menu, value);
        if old != value {
            self.changed("inheritsPopupMenu", Some(old), Some(value))
        }
    }
    pub fn set_component_popup_menu(&mut self, menu: Option<Rc<crate::menu::JPopupMenu>>) {
        let old = std::mem::replace(&mut self.popup_menu, menu);
        match (&old, &self.popup_menu) {
            (Some(a), Some(b)) if Rc::ptr_eq(a, b) => {}
            (None, None) => {}
            _ => self.changed("componentPopupMenu", old, self.popup_menu.clone()),
        }
    }
    pub fn set_tool_tip_text(&mut self, text: Option<String>) {
        let register = text.is_some();
        let was_registered = self.tooltip.is_some();
        self.put_client_property("ToolTipText".into(), text);
        if !register || !was_registered {
            self.requests
                .fire(ComponentRequest::RegisterToolTip(register))
        }
    }
    pub fn put_client_property<T: 'static>(&mut self, key: String, value: Option<T>) {
        let value = value.map(|v| Rc::new(v) as Rc<dyn std::any::Any>);
        if key == "ToolTipText" {
            self.tooltip = value
                .as_deref()
                .and_then(|v| v.downcast_ref::<String>())
                .cloned()
        }
        let old = if let Some(v) = &value {
            self.client_properties.insert(key.clone(), v.clone())
        } else {
            self.client_properties.remove(&key)
        };
        if old.is_some() || value.is_some() {
            self.changes.fire_property(ComponentPropertyChange {
                name: key,
                old_value: old,
                new_value: value,
            });
        }
    }
    pub fn client_property<T: 'static>(&self, key: &str) -> Option<&T> {
        self.client_properties.get(key)?.downcast_ref()
    }
}
fn forward_range_changes(model: &DefaultBoundedRangeModel, changes: &Rc<EventListenerList<Range>>) {
    let weak = Rc::downgrade(changes);
    model.changes.add(move |r| {
        if let Some(changes) = weak.upgrade() {
            changes.fire(*r)
        }
    });
}
/// Constructor defaults for range widgets. Two-argument sliders compute
/// the midpoint with Java int addition, including signed overflow.
pub fn range_initial(bar: i32, count: i32, a: i32, b: i32, c: i32, d: i32) -> (i32, i32, i32, i32) {
    let (orientation, min, max, value) = match count {
        1 => (a, 0, 100, 50),
        2 => (0, a, b, a.wrapping_add(b) / 2),
        3 if bar != 0 => (a, b, c, b),
        3 => (0, a, b, c),
        4 => (a, b, c, d),
        _ => (0, 0, 100, 50),
    };
    (orientation, min, max, if bar != 0 { min } else { value })
}
/// The two reads of minimum are observable for application-defined models.
pub fn progress_fraction(max: i32, low: i32, value: i32, current_min: i32) -> f64 {
    (f64::from(value) - f64::from(current_min)) / f64::from(max.wrapping_sub(low))
}
pub struct JProgressBar {
    pub component: JComponent,
    pub orientation: Orientation,
    pub model: DefaultBoundedRangeModel,
    pub changes: Rc<EventListenerList<Range>>,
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
fn change_property<T: Copy + PartialEq + 'static>(
    c: &JComponent,
    name: &str,
    current: &mut T,
    value: T,
) -> bool {
    let old = std::mem::replace(current, value);
    if old == value {
        return false;
    }
    c.changed(name, Some(old), Some(value));
    true
}
impl JProgressBar {
    pub fn set_orientation(&mut self, value: Orientation) {
        if change_property(&self.component, "orientation", &mut self.orientation, value) {
            self.component.revalidate();
        }
    }
    pub fn set_minimum(&mut self, value: i32) {
        self.model.set_minimum(value)
    }
    pub fn set_maximum(&mut self, value: i32) {
        self.model.set_maximum(value)
    }
    pub fn new(orientation: Orientation, min: i32, max: i32) -> Option<Self> {
        let model = DefaultBoundedRangeModel::new(min, 0, min, max)?;
        let changes = Rc::new(EventListenerList::default());
        forward_range_changes(&model, &changes);
        Some(Self {
            component: Default::default(),
            orientation,
            model,
            changes,
            string_painted: false,
            progress_string: None,
            border_painted: true,
            indeterminate: false,
        })
    }
    pub fn percent_complete(&self) -> f64 {
        let r = self.model.state();
        progress_fraction(r.max, r.min, r.value, r.min)
    }
    pub fn string(&self) -> String {
        self.progress_string
            .clone()
            .unwrap_or_else(|| format!("{:.0}%", self.percent_complete() * 100.))
    }
    pub fn set_string(&mut self, text: Option<String>) {
        let old = std::mem::replace(&mut self.progress_string, text);
        if old != self.progress_string || old.is_none() {
            self.component
                .changed("string", old, self.progress_string.clone());
            self.component.repaint()
        }
    }
    pub fn set_string_painted(&mut self, value: bool) {
        let old = std::mem::replace(&mut self.string_painted, value);
        if old != value {
            self.component
                .changed("stringPainted", Some(old), Some(value));
            self.component.revalidate();
            self.component.repaint()
        }
    }
    pub fn set_indeterminate(&mut self, value: bool) {
        let old = std::mem::replace(&mut self.indeterminate, value);
        if old != value {
            self.component
                .changed("indeterminate", Some(old), Some(value))
        }
    }
    pub fn set_border_painted(&mut self, value: bool) {
        let old = std::mem::replace(&mut self.border_painted, value);
        if old != value {
            self.component
                .changed("borderPainted", Some(old), Some(value));
            self.component.repaint()
        }
    }
    pub fn set_model(&mut self, mut model: DefaultBoundedRangeModel) {
        forward_range_changes(&model, &self.changes);
        model.set_extent(0);
        self.model = model;
        self.component.repaint();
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
    pub changes: Rc<EventListenerList<Range>>,
    pub unit_increment: i32,
    pub block_increment: i32,
}
impl Default for JScrollBar {
    fn default() -> Self {
        Self::new(Orientation::Vertical, 0, 10, 0, 100).unwrap()
    }
}
impl JScrollBar {
    pub fn set_orientation(&mut self, value: Orientation) {
        if change_property(&self.component, "orientation", &mut self.orientation, value) {
            self.component.revalidate();
        }
    }
    pub fn set_unit_increment(&mut self, value: i32) {
        change_property(
            &self.component,
            "unitIncrement",
            &mut self.unit_increment,
            value,
        );
    }
    pub fn set_block_increment(&mut self, value: i32) {
        change_property(
            &self.component,
            "blockIncrement",
            &mut self.block_increment,
            value,
        );
    }
    pub fn set_minimum(&mut self, value: i32) {
        self.model.set_minimum(value)
    }
    pub fn set_maximum(&mut self, value: i32) {
        self.model.set_maximum(value)
    }
    pub fn new(
        orientation: Orientation,
        value: i32,
        extent: i32,
        min: i32,
        max: i32,
    ) -> Option<Self> {
        let model = DefaultBoundedRangeModel::new(value, extent, min, max)?;
        let changes = Rc::new(EventListenerList::default());
        forward_range_changes(&model, &changes);
        Some(Self {
            component: JComponent {
                request_focus_disabled: true,
                ..Default::default()
            },
            orientation,
            model,
            changes,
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
    pub fn set_model(&mut self, model: DefaultBoundedRangeModel) {
        forward_range_changes(&model, &self.changes);
        let old = std::mem::replace(&mut self.model, model);
        self.component
            .changed("model", Some(old.state()), Some(self.model.state()));
        self.component.revalidate();
        self.component.repaint()
    }
    pub fn set_value_is_adjusting(&mut self, value: bool) {
        self.model.set_adjusting(value)
    }
    pub fn set_value(&mut self, value: i32) {
        self.model.set_value(value)
    }
    pub fn value(&self) -> i32 {
        self.model.state().value
    }
}
struct StandardLabels {
    increment: i32,
    start: i32,
    at_min: bool,
    max: i32,
}
impl StandardLabels {
    fn generated(&self, key: i32, label: &str) -> bool {
        (self.start..=self.max).contains(&key)
            && (i64::from(key) - i64::from(self.start)) % i64::from(self.increment) == 0
            && label == key.to_string()
    }
}
pub struct JSlider {
    pub component: JComponent,
    pub orientation: Orientation,
    pub model: DefaultBoundedRangeModel,
    pub changes: Rc<EventListenerList<Range>>,
    pub inverted: bool,
    pub major_tick_spacing: i32,
    pub minor_tick_spacing: i32,
    pub snap_to_ticks: bool,
    pub paint_ticks: bool,
    pub paint_track: bool,
    pub paint_labels: bool,
    standard_labels: Option<StandardLabels>,
    pub labels: BTreeMap<i32, String>,
}
impl Default for JSlider {
    fn default() -> Self {
        Self::new(Orientation::Horizontal, 0, 100, 50).unwrap()
    }
}
impl JSlider {
    pub fn set_orientation(&mut self, value: Orientation) {
        if change_property(&self.component, "orientation", &mut self.orientation, value) {
            self.component.revalidate();
        }
    }
    pub fn set_minor_tick_spacing(&mut self, spacing: i32) {
        if change_property(
            &self.component,
            "minorTickSpacing",
            &mut self.minor_tick_spacing,
            spacing,
        ) && self.paint_ticks
        {
            self.component.repaint();
        }
    }
    pub fn set_paint_ticks(&mut self, value: bool) {
        if change_property(&self.component, "paintTicks", &mut self.paint_ticks, value) {
            self.component.revalidate();
            self.component.repaint();
        }
    }
    pub fn set_paint_track(&mut self, value: bool) {
        if change_property(&self.component, "paintTrack", &mut self.paint_track, value) {
            self.component.repaint();
        }
    }
    pub fn set_inverted(&mut self, value: bool) {
        if change_property(&self.component, "inverted", &mut self.inverted, value) {
            self.component.repaint();
        }
    }
    pub fn set_snap_to_ticks(&mut self, value: bool) {
        change_property(
            &self.component,
            "snapToTicks",
            &mut self.snap_to_ticks,
            value,
        );
    }
    pub fn set_extent(&mut self, value: i32) {
        self.model.set_extent(value)
    }
    pub fn extent(&self) -> i32 {
        self.model.state().extent
    }
    pub fn new(orientation: Orientation, min: i32, max: i32, value: i32) -> Option<Self> {
        let model = DefaultBoundedRangeModel::new(value, 0, min, max)?;
        let changes = Rc::new(EventListenerList::default());
        forward_range_changes(&model, &changes);
        Some(Self {
            component: Default::default(),
            orientation,
            model,
            changes,
            inverted: false,
            major_tick_spacing: 0,
            minor_tick_spacing: 0,
            snap_to_ticks: false,
            paint_ticks: false,
            paint_track: true,
            paint_labels: false,
            labels: Default::default(),
            standard_labels: None,
        })
    }
    pub fn set_model(&mut self, model: DefaultBoundedRangeModel) {
        forward_range_changes(&model, &self.changes);
        let old = std::mem::replace(&mut self.model, model);
        self.component
            .changed("model", Some(old.state()), Some(self.model.state()));
        self.component.revalidate();
        self.component.repaint()
    }
    pub fn set_value_is_adjusting(&mut self, value: bool) {
        self.model.set_adjusting(value)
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
    pub fn set_standard_labels(&mut self, increment: i32, start: i32) -> bool {
        let Some(labels) = self.create_standard_labels(increment, start) else {
            return false;
        };
        self.standard_labels = Some(StandardLabels {
            increment,
            start,
            at_min: start == self.model.state().min,
            max: self.model.state().max,
        });
        self.labels = labels;
        self.component.revalidate();
        self.component.repaint();
        true
    }
    fn refresh_labels(&mut self, minimum_changed: bool) {
        let Some(old) = self.standard_labels.take() else {
            return;
        };
        let StandardLabels {
            increment,
            mut start,
            at_min,
            ..
        } = old;
        if minimum_changed && at_min {
            start = self.model.state().min
        }
        let mut labels: BTreeMap<_, _> = (start..=self.model.state().max)
            .step_by(increment as usize)
            .map(|x| (x, x.to_string()))
            .collect();
        self.standard_labels = Some(StandardLabels {
            increment,
            start,
            at_min,
            max: self.model.state().max,
        });
        for (key, value) in std::mem::take(&mut self.labels) {
            if !old.generated(key, &value) {
                labels.insert(key, value);
            }
        }
        self.labels = labels;
        self.component.revalidate();
        self.component.repaint()
    }
    pub fn set_minimum(&mut self, value: i32) {
        let old = self.model.state().min;
        self.model.set_minimum(value);
        if value != old {
            self.refresh_labels(true);
            self.component.changed("minimum", Some(old), Some(value))
        }
    }
    pub fn set_maximum(&mut self, value: i32) {
        let old = self.model.state().max;
        self.model.set_maximum(value);
        if value != old {
            self.refresh_labels(false);
            self.component.changed("maximum", Some(old), Some(value))
        }
    }
    fn ensure_labels(&mut self) {
        if self.paint_labels
            && self.major_tick_spacing > 0
            && self.labels.is_empty()
            && self.standard_labels.is_none()
        {
            self.set_standard_labels(self.major_tick_spacing, self.model.state().min);
        }
    }
    pub fn set_paint_labels(&mut self, paint: bool) {
        let old = std::mem::replace(&mut self.paint_labels, paint);
        self.ensure_labels();
        if old != paint {
            self.component
                .changed("paintLabels", Some(old), Some(paint));
            self.component.revalidate();
            self.component.repaint()
        }
    }
    pub fn set_major_tick_spacing(&mut self, spacing: i32) {
        let old = std::mem::replace(&mut self.major_tick_spacing, spacing);
        self.ensure_labels();
        if old != spacing {
            self.component
                .changed("majorTickSpacing", Some(old), Some(spacing));
            if self.paint_ticks {
                self.component.repaint()
            }
        }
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
        let mut component = JComponent::default();
        if let Some(raw) = text
            .as_deref()
            .filter(|s| crate::plaf::basic::BasicHTML::is_html_string(s))
        {
            crate::plaf::basic::BasicHTML::update_renderer(&mut component, raw);
        }
        Self {
            component,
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
    fn refresh_label(&self) {
        self.component.revalidate();
        self.component.repaint()
    }
    pub fn set_text(&mut self, text: Option<String>) {
        let old = std::mem::replace(&mut self.text, text);
        let changed = old != self.text || old.is_none();
        if changed {
            self.component.changed("text", old, self.text.clone());
            crate::plaf::basic::BasicHTML::update_renderer(
                &mut self.component,
                self.text.as_deref().unwrap_or_default(),
            )
        }
        self.refresh_mnemonic();
        if changed {
            self.refresh_label()
        }
    }
    pub fn set_icon(&mut self, icon: Option<usize>) {
        let old = std::mem::replace(&mut self.icon, icon);
        if old != icon {
            self.component.changed("icon", old, icon);
            self.refresh_label()
        }
    }
    pub fn set_icon_text_gap(&mut self, gap: i32) {
        let old = std::mem::replace(&mut self.icon_text_gap, gap);
        if old != gap {
            self.component.changed("iconTextGap", Some(old), Some(gap));
            self.refresh_label()
        }
    }
    fn refresh_mnemonic(&mut self) {
        let index = crate::utilities::SwingUtilities::displayed_mnemonic_index(
            self.text.as_deref(),
            self.displayed_mnemonic,
        );
        self.set_displayed_mnemonic_index(index);
    }
    pub fn set_displayed_mnemonic(&mut self, key: i32) {
        let old = std::mem::replace(&mut self.displayed_mnemonic, key);
        if key != old {
            self.component
                .changed("displayedMnemonic", Some(old), Some(key))
        }
        self.refresh_mnemonic();
        if key != old {
            self.refresh_label()
        }
    }
    pub fn set_displayed_mnemonic_index(&mut self, index: Option<usize>) -> bool {
        if index.is_some_and(|i| i >= self.text.as_deref().unwrap_or("").encode_utf16().count()) {
            return false;
        }
        let old = std::mem::replace(&mut self.displayed_mnemonic_index, index);
        if index != old {
            let value = |i: Option<usize>| Some(i.map_or(-1, |i| i as i32));
            self.component
                .changed("displayedMnemonicIndex", value(old), value(index));
            self.refresh_label()
        }
        true
    }
}
/// Hold the model for a single transition. Release its borrow before
/// dispatching to the button, whose listeners may change the model.
pub(crate) struct ButtonTransition {
    model: Rc<RefCell<DefaultButtonModel>>,
    events: Rc<EventListenerList<crate::ButtonEvent>>,
    pending: Rc<RefCell<Option<Vec<crate::ButtonEvent>>>>,
}
impl ButtonTransition {
    pub(crate) fn change(&self, change: impl FnOnce(&mut DefaultButtonModel)) {
        struct Reset<'a>(&'a RefCell<Option<Vec<crate::ButtonEvent>>>);
        impl Drop for Reset<'_> {
            fn drop(&mut self) {
                self.0.take();
            }
        }
        self.pending.replace(Some(Vec::new()));
        let reset = Reset(&self.pending);
        change(&mut self.model.borrow_mut());
        let events = self.pending.take().unwrap_or_default();
        drop(reset);
        for event in events {
            self.events.fire(event)
        }
    }
}
struct ButtonForwarder {
    pending: Rc<RefCell<Option<Vec<crate::ButtonEvent>>>>,
    model: std::rc::Weak<RefCell<DefaultButtonModel>>,
    id: crate::ListenerId,
}
impl Drop for ButtonForwarder {
    fn drop(&mut self) {
        if let Some(model) = self.model.upgrade()
            && let Ok(model) = model.try_borrow()
        {
            model.events.remove(&self.id)
        }
    }
}
impl ButtonForwarder {
    fn install(
        model: &Rc<RefCell<DefaultButtonModel>>,
        events: &Rc<EventListenerList<crate::ButtonEvent>>,
        text: &Rc<RefCell<Option<String>>>,
    ) -> Self {
        let pending = Rc::new(RefCell::new(None::<Vec<crate::ButtonEvent>>));
        let queue = pending.clone();
        let target = Rc::downgrade(events);
        let text = Rc::downgrade(text);
        let id = model.borrow().events.add(move |event| {
            if let Some(events) = target.upgrade() {
                let mut event = event.clone();
                if let crate::ButtonEvent::Action { command, .. } = &mut event
                    && command.is_none()
                {
                    *command = text.upgrade().and_then(|s| s.borrow().clone())
                }
                if let Some(batch) = queue.borrow_mut().as_mut() {
                    batch.push(event);
                    return;
                }
                events.fire(event)
            }
        });
        Self {
            pending,
            model: Rc::downgrade(model),
            id,
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct ButtonIcons {
    pub selected: Option<usize>,
    pub pressed: Option<usize>,
    pub rollover: Option<usize>,
    pub rollover_selected: Option<usize>,
    pub disabled_selected: Option<usize>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonIconStyle {
    Push,
    Toggle,
    Synth,
}
impl ButtonIcons {
    pub fn resolve(
        self,
        b: &AbstractButton,
        normal: Option<usize>,
        style: ButtonIconStyle,
    ) -> Option<usize> {
        let s = b.model.borrow().state();
        let selected = if s.selected { self.selected } else { None };
        let special = if !s.enabled {
            if s.selected {
                self.disabled_selected
                    .or(selected)
                    .or(b.label.disabled_icon)
            } else {
                b.label.disabled_icon
            }
        } else if s.pressed && s.armed {
            self.pressed.or(if style == ButtonIconStyle::Push {
                selected
            } else {
                self.selected
            })
        } else if b.rollover_enabled && s.rollover {
            if s.selected {
                self.rollover_selected.or(selected).or_else(|| {
                    if style == ButtonIconStyle::Toggle {
                        None
                    } else {
                        self.rollover
                    }
                })
            } else {
                self.rollover.or_else(|| {
                    if style == ButtonIconStyle::Synth {
                        self.selected
                    } else {
                        None
                    }
                })
            }
        } else {
            selected
        };
        special.or(normal)
    }
}
pub struct AbstractButton {
    pub icons: ButtonIcons,
    pub events: Rc<EventListenerList<crate::ButtonEvent>>,
    forwarder: ButtonForwarder,
    command_text: Rc<RefCell<Option<String>>>,
    pub label: JLabel,
    pub model: Rc<RefCell<DefaultButtonModel>>,
    pub border_painted: bool,
    pub content_area_filled: bool,
    pub focus_painted: bool,
    pub rollover_enabled: bool,
    pub hide_action_text: bool,
    pub multi_click_threshold: u64,
    default_margin: Insets,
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
        let model = Rc::new(RefCell::new(model));
        let events = Rc::default();
        let command_text = Rc::new(RefCell::new(text.clone()));
        let forwarder = ButtonForwarder::install(&model, &events, &command_text);
        Self {
            events,
            forwarder,
            icons: Default::default(),
            command_text,
            label: JLabel::new(text, None, Alignment::Center),
            model,
            border_painted: true,
            content_area_filled: true,
            focus_painted: true,
            rollover_enabled: false,
            hide_action_text: false,
            multi_click_threshold: 0,
            default_margin: Default::default(),
            margin: Default::default(),
        }
    }
    pub fn state_icon(&self, style: ButtonIconStyle) -> Option<usize> {
        if style != ButtonIconStyle::Synth && self.label.icon.is_none() {
            return None;
        }
        self.icons.resolve(self, self.label.icon, style)
    }
    pub fn set_rollover_enabled(&mut self, enabled: bool) {
        let old = std::mem::replace(&mut self.rollover_enabled, enabled);
        if old != enabled {
            self.label
                .component
                .changed("rolloverEnabled", Some(old), Some(enabled));
            self.label.component.repaint();
        }
    }
    fn icon_changed(&self, name: &str, old: Option<usize>, new: Option<usize>) {
        if old != new {
            self.label.component.changed(name, old, new);
            self.label.component.repaint();
        }
    }
    pub fn set_selected_icon(&mut self, id: Option<usize>) {
        let old = std::mem::replace(&mut self.icons.selected, id);
        self.icon_changed("selectedIcon", old, id)
    }
    pub fn set_pressed_icon(&mut self, id: Option<usize>) {
        let old = std::mem::replace(&mut self.icons.pressed, id);
        self.icon_changed("pressedIcon", old, id)
    }
    pub fn set_disabled_selected_icon(&mut self, id: Option<usize>) {
        let old = std::mem::replace(&mut self.icons.disabled_selected, id);
        self.icon_changed("disabledSelectedIcon", old, id)
    }
    pub fn set_rollover_selected_icon(&mut self, id: Option<usize>) {
        let old = std::mem::replace(&mut self.icons.rollover_selected, id);
        self.icon_changed("rolloverSelectedIcon", old, id);
        self.set_rollover_enabled(true)
    }
    pub fn set_rollover_icon(&mut self, id: Option<usize>) {
        let old = std::mem::replace(&mut self.icons.rollover, id);
        self.icon_changed("rolloverIcon", old, id);
        self.set_rollover_enabled(true)
    }
    pub fn set_model(&mut self, model: Rc<RefCell<DefaultButtonModel>>) {
        if Rc::ptr_eq(&self.model, &model) {
            return;
        }
        self.forwarder = ButtonForwarder::install(&model, &self.events, &self.command_text);
        let state = model.borrow().state();
        self.model = model;
        self.label.component.disabled = !state.enabled;
        self.label.set_displayed_mnemonic(state.mnemonic)
    }
    pub fn set_text(&mut self, text: Option<String>) {
        self.command_text.replace(text.clone());
        self.label.set_text(text)
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        self.label.component.set_enabled(enabled);
        let mut m = self.model.borrow_mut();
        if !enabled {
            m.set_rollover(false)
        }
        m.set_enabled(enabled)
    }
    /// Dispatch between model transitions so callbacks can edit a shared
    /// button or change the Action that is currently being invoked.
    pub fn click_shared(button: &Rc<RefCell<Self>>, when: i64, modifiers: i32) {
        Self::press_shared(button, true, when, modifiers);
        Self::press_shared(button, false, when, modifiers);
    }
    pub(crate) fn transition(&self) -> ButtonTransition {
        self.command_text.replace(self.label.text.clone());
        ButtonTransition {
            model: self.model.clone(),
            events: self.events.clone(),
            pending: self.forwarder.pending.clone(),
        }
    }
    pub fn press_shared(button: &Rc<RefCell<Self>>, pressed: bool, when: i64, modifiers: i32) {
        let next = || button.borrow().transition();
        if pressed {
            next().change(|m| m.set_armed(true))
        }
        next().change(|m| m.set_pressed(pressed, when, modifiers));
        if !pressed {
            next().change(|m| m.set_armed(false))
        }
    }
    pub fn do_click(&self, when: i64, modifiers: i32) {
        let step = self.transition();
        step.change(|m| m.set_armed(true));
        step.change(|m| m.set_pressed(true, when, modifiers));
        step.change(|m| m.set_pressed(false, when, modifiers));
        step.change(|m| m.set_armed(false));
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
    selected: Rc<crate::button::GroupSelection>,
}
impl ButtonGroup {
    pub fn add(&mut self, b: &AbstractButton) {
        if b.is_selected() {
            if self.selection().is_none() {
                self.selected.select(&b.model)
            } else {
                b.set_selected(false)
            }
        }
        self.buttons.push(b.model.clone());
        b.model
            .borrow_mut()
            .set_group(Some(&self.selected), &b.model);
    }
    pub fn remove(&mut self, b: &AbstractButton) {
        if let Some(i) = self.buttons.iter().position(|x| Rc::ptr_eq(&b.model, x)) {
            self.buttons.remove(i);
        }
        if self.is_selected(b) {
            self.selected.clear();
        }
        b.model.borrow_mut().set_group(None, &b.model);
    }
    pub fn clear_selection(&mut self) {
        if let Some(old) = self.selected.clear() {
            old.borrow_mut().set_selected(false)
        }
    }
    pub fn set_selected(&mut self, b: &AbstractButton, value: bool) {
        if value && !self.is_selected(b) {
            self.selected.select(&b.model);
            b.set_selected(true)
        }
    }
    pub fn is_selected(&self, b: &AbstractButton) -> bool {
        self.selection()
            .is_some_and(|old| Rc::ptr_eq(&b.model, &old))
    }
    pub fn selection(&self) -> Option<Rc<RefCell<DefaultButtonModel>>> {
        self.selected.selection()
    }
    /// The host provides visibility, concrete button kind and focus traversal.
    pub fn navigate(
        &self,
        active: &AbstractButton,
        forward: bool,
        visible: impl Fn(usize) -> bool,
        radio: impl Fn(usize) -> bool,
        mut focus: impl FnMut(usize),
        when: i64,
        modifiers: i32,
    ) -> Option<usize> {
        let eligible = |i: usize| {
            let b = self.buttons[i].borrow();
            b.is_toggle() && b.state().enabled && visible(i)
        };
        let start = self
            .buttons
            .iter()
            .position(|m| Rc::ptr_eq(m, &active.model))?;
        if !eligible(start) {
            return None;
        }
        let n = self.buttons.len();
        let next = (1..n)
            .map(|step| {
                if forward {
                    (start + step) % n
                } else {
                    (start + n - step) % n
                }
            })
            .find(|&i| eligible(i))?;
        let target = &self.buttons[next];
        let press = radio(next);
        if press {
            let mut m = target.borrow_mut();
            m.set_pressed(true, when, modifiers);
            m.set_armed(true);
        }
        focus(next);
        let mut m = target.borrow_mut();
        m.set_selected(true);
        if press {
            m.set_pressed(false, when, modifiers);
            m.set_armed(false);
        }
        Some(next)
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
        Self::new(true)
    }
}
impl JPanel {
    pub fn new(double_buffered: bool) -> Self {
        Self {
            component: JComponent {
                opaque: true,
                double_buffered,
                ..Default::default()
            },
        }
    }
}
impl JSeparator {
    pub fn new(orientation: Orientation) -> Self {
        Self {
            orientation,
            ..Default::default()
        }
    }
    pub fn set_orientation(&mut self, orientation: Orientation) {
        let old = std::mem::replace(&mut self.orientation, orientation);
        if old != orientation {
            self.component
                .changed("orientation", Some(old), Some(orientation));
            self.component.revalidate();
            self.component.repaint();
        }
    }
}
impl JComponent {
    pub fn create_tool_tip(&self, owner: usize) -> JToolTip {
        JToolTip {
            owner: Some(owner),
            ..Default::default()
        }
    }
}
impl JToolTip {
    pub fn set_tip_text(&mut self, text: Option<String>) {
        let old = std::mem::replace(&mut self.tip_text, text);
        if old != self.tip_text {
            self.component
                .changed("tiptext", old, self.tip_text.clone());
            crate::plaf::basic::BasicHTML::update_renderer(
                &mut self.component,
                self.tip_text.as_deref().unwrap_or_default(),
            );
            self.component.revalidate();
            self.component.repaint();
        }
    }
    pub fn set_component(&mut self, owner: Option<usize>) {
        let old = std::mem::replace(&mut self.owner, owner);
        if old != owner {
            self.component.changed("component", old, owner)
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
impl JToolBar {
    pub fn set_orientation(&mut self, orientation: Orientation) {
        self.orientation = orientation;
        for (axis, _) in self.separators.values_mut() {
            *axis = if orientation == Orientation::Horizontal {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            }
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ClientPropertyKey {
    InputVerifier,
    TransferHandler,
    AncestorNotifier,
    ForceHeavyweightPopup,
}
impl ClientPropertyKey {
    pub fn report_value_not_serializable(self) -> bool {
        matches!(
            self,
            Self::InputVerifier
                | Self::TransferHandler
                | Self::AncestorNotifier
                | Self::ForceHeavyweightPopup
        )
    }
}
pub trait UIClientPropertyKey {}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwingContainer {
    pub value: bool,
    pub delegate: String,
}
impl Default for SwingContainer {
    fn default() -> Self {
        Self {
            value: true,
            delegate: String::new(),
        }
    }
}

impl JLabel {
    pub fn set_disabled_icon(&mut self, icon: Option<usize>) {
        let old = std::mem::replace(&mut self.disabled_icon, icon);
        if old != icon {
            self.component.changed("disabledIcon", old, icon);
            self.component.revalidate();
            if self.component.disabled {
                self.component.repaint()
            }
        }
    }
    fn update_position(&mut self, value: Alignment, vertical: bool, text: bool) -> bool {
        use Alignment::*;
        if !matches!(value, Center) && (matches!(value, Top | Bottom) != vertical) {
            return false;
        }
        let (slot, key) = match (vertical, text) {
            (false, false) => (&mut self.horizontal_alignment, "horizontalAlignment"),
            (true, false) => (&mut self.vertical_alignment, "verticalAlignment"),
            (false, true) => (&mut self.horizontal_text_position, "horizontalTextPosition"),
            (true, true) => (&mut self.vertical_text_position, "verticalTextPosition"),
        };
        let old = std::mem::replace(slot, value);
        if old != value {
            self.component.changed(key, Some(old), Some(value));
            if text {
                self.component.revalidate()
            }
            self.component.repaint()
        }
        true
    }
    pub fn set_horizontal_alignment(&mut self, value: Alignment) -> bool {
        self.update_position(value, false, false)
    }
    pub fn set_vertical_alignment(&mut self, value: Alignment) -> bool {
        self.update_position(value, true, false)
    }
    pub fn set_horizontal_text_position(&mut self, value: Alignment) -> bool {
        self.update_position(value, false, true)
    }
    pub fn set_vertical_text_position(&mut self, value: Alignment) -> bool {
        self.update_position(value, true, true)
    }
}
impl AbstractButton {
    pub fn set_margin(&mut self, value: Option<Insets>) {
        let value = value.unwrap_or(self.default_margin);
        let old = std::mem::replace(&mut self.margin, value);
        if old != value {
            self.label
                .component
                .changed("margin", Some(old), Some(value));
            self.label.refresh_label()
        }
    }
    pub fn install_margin(&mut self, margin: Insets) {
        self.default_margin = margin;
        self.set_margin(None)
    }
    pub fn set_border_painted(&mut self, value: bool) {
        let old = std::mem::replace(&mut self.border_painted, value);
        if old != value {
            self.label
                .component
                .changed("borderPainted", Some(old), Some(value));
            self.label.refresh_label()
        }
    }
    pub fn set_focus_painted(&mut self, value: bool, focused: bool) {
        let old = std::mem::replace(&mut self.focus_painted, value);
        if old != value {
            self.label
                .component
                .changed("focusPainted", Some(old), Some(value));
            if focused {
                self.label.refresh_label()
            }
        }
    }
    pub fn set_content_area_filled(&mut self, value: bool) {
        let old = std::mem::replace(&mut self.content_area_filled, value);
        if old != value {
            self.label
                .component
                .changed("contentAreaFilled", Some(old), Some(value));
            self.label.component.repaint()
        }
    }
    pub fn set_multi_click_threshold(&mut self, millis: i64) -> bool {
        let Ok(value) = u64::try_from(millis) else {
            return false;
        };
        self.multi_click_threshold = value;
        true
    }
}

/// Label methods that may be overridden by the application or re-entered
/// from a property-change listener.
pub trait LabelProperties {
    type Object: Copy;
    type Error;
    fn text(&mut self) -> Result<Option<Self::Object>, Self::Error>;
    fn text_units(&mut self, text: Self::Object) -> Result<Vec<u16>, Self::Error>;
    fn mnemonic(&mut self) -> Result<i32, Self::Error>;
    fn store_int(&mut self, value: i32) -> Result<i32, Self::Error>;
    fn store_object(
        &mut self,
        value: Option<Self::Object>,
    ) -> Result<Option<Self::Object>, Self::Error>;
    fn fire_int(&mut self, old: i32, value: i32) -> Result<(), Self::Error>;
    fn fire_object(
        &mut self,
        old: Option<Self::Object>,
        value: Option<Self::Object>,
    ) -> Result<(), Self::Error>;
    fn accessible_name(&mut self) -> Result<Option<Self::Object>, Self::Error>;
    fn notify_accessible_name(&mut self, old: Option<Self::Object>) -> Result<(), Self::Error>;
    fn set_index(&mut self, index: i32) -> Result<(), Self::Error>;
    fn refresh(&mut self) -> Result<(), Self::Error>;
    fn notify_object_change(
        &mut self,
        old: Option<Self::Object>,
        next: Option<Self::Object>,
    ) -> Result<(), Self::Error>;

    fn update_index(&mut self, text: Option<Self::Object>, key: i32) -> Result<(), Self::Error> {
        let index = if let Some(text) = text {
            let units = self.text_units(text)?;
            crate::utilities::SwingUtilities::mnemonic_in_units(units, key)
        } else {
            None
        };
        self.set_index(index.map_or(-1, |i| i as i32))
    }
    fn change_mnemonic(&mut self, key: i32) -> Result<(), Self::Error> {
        let old = self.store_int(key)?;
        self.fire_int(old, key)?;
        let text = self.text()?;
        let current = self.mnemonic()?;
        self.update_index(text, current)?;
        if old != key {
            self.refresh()?;
        }
        Ok(())
    }
    fn sync_button_mnemonic(&mut self, key: i32) -> Result<(), Self::Error> {
        let old = self.store_int(key)?;
        if old != key {
            self.fire_int(old, key)?;
            let text = self.text()?;
            let current = self.mnemonic()?;
            self.update_index(text, current)?;
            self.refresh()?;
        }
        Ok(())
    }
    fn change_button_text(&mut self, next: Option<Self::Object>) -> Result<(), Self::Error> {
        let old = self.store_object(next)?;
        self.fire_object(old, next)?;
        let key = self.mnemonic()?;
        self.update_index(next, key)?;
        self.notify_object_change(old, next)?;
        self.refresh_changed_text(old, next)
    }
    fn change_index(&mut self, index: i32) -> Result<bool, Self::Error> {
        if index != -1 {
            let Some(text) = self.text()? else {
                return Ok(false);
            };
            if index < 0 || index as usize >= self.text_units(text)?.len() {
                return Ok(false);
            }
        }
        let old = self.store_int(index)?;
        self.fire_int(old, index)?;
        if old != index {
            self.refresh()?;
        }
        Ok(true)
    }
    fn change_text(&mut self, next: Option<Self::Object>) -> Result<(), Self::Error> {
        let old_name = self.accessible_name()?;
        let old = self.store_object(next)?;
        self.fire_object(old, next)?;
        let key = self.mnemonic()?;
        self.update_index(next, key)?;
        self.notify_accessible_name(old_name)?;
        self.refresh_changed_text(old, next)
    }
    fn refresh_changed_text(
        &mut self,
        old: Option<Self::Object>,
        next: Option<Self::Object>,
    ) -> Result<(), Self::Error> {
        let same = match (old, next) {
            (Some(a), Some(b)) => self.text_units(a)? == self.text_units(b)?,
            _ => false,
        };
        if !same {
            self.refresh()?;
        }
        Ok(())
    }
    fn change_target(&mut self, next: Option<Self::Object>) -> Result<(), Self::Error> {
        let old = self.store_object(next)?;
        self.fire_object(old, next)?;
        self.notify_object_change(old, next)
    }
}

/// Preserve the most recent UI margin while an application overrides it.
/// The equality check follows notification, since listeners can edit the insets.
pub fn change_button_margin<T: Copy, H, E>(
    host: &mut H,
    current: Option<T>,
    current_ui: bool,
    proposed: Option<T>,
    proposed_ui: bool,
    default: Option<T>,
    assign: impl FnOnce(&mut H, Option<T>, Option<T>) -> Result<(), E>,
    notify: impl FnOnce(&mut H, Option<T>, Option<T>) -> Result<(), E>,
    equal: impl FnOnce(&mut H, T, Option<T>) -> Result<bool, E>,
    refresh: impl FnOnce(&mut H) -> Result<(), E>,
) -> Result<(), E> {
    let cached = if proposed_ui {
        proposed
    } else if current_ui {
        current
    } else {
        default
    };
    let next = proposed.or(cached);
    assign(host, cached, next)?;
    notify(host, current, next)?;
    if let Some(old) = current {
        if equal(host, old, next)? {
            return Ok(());
        }
    }
    refresh(host)
}

pub fn button_mnemonic_key(unit: i32) -> i32 {
    match unit {
        97..=122 => unit - 32,
        _ => unit,
    }
}

/// Key codes for printable US keyboard characters, control keys and
/// Unicode letters with an extended key code.
pub fn mnemonic_key(unit: i32) -> i32 {
    match unit {
        97..=122 => unit - 32,
        8 | 9 | 10 | 27 | 32 | 44..=47 | 48..=57 | 59 | 61 | 65..=93 | 127 => unit,
        33 => 517,
        34 => 152,
        35 => 520,
        36 => 515,
        38 => 150,
        39 => 222,
        40 => 519,
        41 => 522,
        42 => 151,
        43 => 521,
        58 => 513,
        60 => 153,
        62 => 160,
        64 => 512,
        94 => 514,
        95 => 523,
        96 => 192,
        123 => 161,
        125 => 162,
        161 => 518,
        8364 => 516,
        _ => char::from_u32(unit as u32)
            .filter(|c| c.is_alphabetic())
            .and_then(|c| c.to_lowercase().next())
            .map_or(0, |c| 0x0100_0000 | c as i32),
    }
}

/// The L&F owns lazily generated disabled icons until the application
/// supplies one. A property callback can change the icon again.
pub trait LabelIcons {
    type Icon: Copy;
    type Error;
    fn icon(&mut self, disabled: bool) -> Result<Option<Self::Icon>, Self::Error>;
    fn assign(&mut self, disabled: bool, icon: Option<Self::Icon>) -> Result<(), Self::Error>;
    fn explicit(&mut self) -> Result<bool, Self::Error>;
    fn mark_explicit(&mut self, explicit: bool) -> Result<(), Self::Error>;
    fn same(&mut self, a: Option<Self::Icon>, b: Option<Self::Icon>) -> Result<bool, Self::Error>;
    fn generate(&mut self, icon: Self::Icon) -> Result<Option<Self::Icon>, Self::Error>;
    fn fire(&mut self, old: Option<Self::Icon>, new: Option<Self::Icon>)
    -> Result<(), Self::Error>;
    fn accessible(
        &mut self,
        old: Option<Self::Icon>,
        new: Option<Self::Icon>,
    ) -> Result<(), Self::Error>;
    fn width(&mut self, icon: Self::Icon) -> Result<i32, Self::Error>;
    fn height(&mut self, icon: Self::Icon) -> Result<i32, Self::Error>;
    fn enabled(&mut self) -> Result<bool, Self::Error>;
    fn validate(&mut self) -> Result<(), Self::Error>;
    fn paint(&mut self) -> Result<(), Self::Error>;
    fn disabled(&mut self) -> Result<Option<Self::Icon>, Self::Error> {
        if !self.explicit()?
            && self.icon(true)?.is_none()
            && let Some(normal) = self.icon(false)?
        {
            let icon = self.generate(normal)?;
            self.assign(true, icon)?;
            if icon.is_some() {
                self.fire(None, icon)?;
            }
        }
        self.icon(true)
    }
    fn change(&mut self, disabled: bool, new: Option<Self::Icon>) -> Result<(), Self::Error> {
        let old = self.icon(disabled)?;
        self.assign(disabled, new)?;
        if disabled {
            self.mark_explicit(new.is_some())?;
        } else if !self.same(old, new)? && !self.explicit()? {
            self.assign(true, None)?;
        }
        self.fire(old, new)?;
        if !disabled {
            let now = self.icon(false)?;
            if !self.same(old, now)? {
                self.accessible(old, now)?;
            }
        }
        let now = if disabled { new } else { self.icon(false)? };
        if !self.same(old, now)? {
            let resize = match (now, old) {
                (Some(n), Some(o)) => {
                    self.width(n)? != self.width(o)? || self.height(n)? != self.height(o)?
                }
                _ => true,
            };
            if resize {
                self.validate()?;
            }
            if !disabled || !self.enabled()? {
                self.paint()?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod icon_tests {
    use super::LabelIcons;
    #[derive(Default)]
    struct View {
        icons: [Option<i32>; 2],
        explicit: bool,
        generated: i32,
        layouts: i32,
        paints: i32,
    }
    impl LabelIcons for View {
        type Icon = i32;
        type Error = ();
        fn icon(&mut self, d: bool) -> Result<Option<i32>, ()> {
            Ok(self.icons[usize::from(d)])
        }
        fn assign(&mut self, d: bool, new: Option<i32>) -> Result<(), ()> {
            self.icons[usize::from(d)] = new;
            Ok(())
        }
        fn explicit(&mut self) -> Result<bool, ()> {
            Ok(self.explicit)
        }
        fn mark_explicit(&mut self, e: bool) -> Result<(), ()> {
            self.explicit = e;
            Ok(())
        }
        fn same(&mut self, a: Option<i32>, b: Option<i32>) -> Result<bool, ()> {
            Ok(a == b)
        }
        fn generate(&mut self, icon: i32) -> Result<Option<i32>, ()> {
            self.generated += 1;
            Ok(Some(-icon))
        }
        fn fire(&mut self, _: Option<i32>, _: Option<i32>) -> Result<(), ()> {
            Ok(())
        }
        fn accessible(&mut self, _: Option<i32>, _: Option<i32>) -> Result<(), ()> {
            Ok(())
        }
        fn width(&mut self, _: i32) -> Result<i32, ()> {
            Ok(4)
        }
        fn height(&mut self, _: i32) -> Result<i32, ()> {
            Ok(3)
        }
        fn enabled(&mut self) -> Result<bool, ()> {
            Ok(true)
        }
        fn validate(&mut self) -> Result<(), ()> {
            self.layouts += 1;
            Ok(())
        }
        fn paint(&mut self) -> Result<(), ()> {
            self.paints += 1;
            Ok(())
        }
    }
    #[test]
    fn disabled_icon_reuse_and_invalidation() {
        let mut v = View::default();
        v.change(false, Some(1)).unwrap();
        assert_eq!(v.disabled(), Ok(Some(-1)));
        assert_eq!(v.disabled(), Ok(Some(-1)));
        assert_eq!(v.generated, 1);
        v.change(false, Some(2)).unwrap();
        assert_eq!(v.disabled(), Ok(Some(-2)));
        v.change(true, Some(3)).unwrap();
        v.change(false, Some(4)).unwrap();
        assert_eq!(v.disabled(), Ok(Some(3)));
        assert_eq!((v.generated, v.layouts, v.paints), (2, 1, 3));
        v.change(true, None).unwrap();
        assert_eq!(v.disabled(), Ok(Some(-4)));
        assert_eq!((v.generated, v.layouts, v.paints), (3, 2, 3));
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LabelPlacementProperty {
    Alignment,
    VerticalText,
    HorizontalText,
    Gap,
}
impl LabelPlacementProperty {
    pub fn update<H, E>(
        self,
        host: &mut H,
        old: i32,
        proposed: i32,
        check: impl FnOnce(&mut H, i32) -> Result<i32, E>,
        assign: impl FnOnce(&mut H, i32) -> Result<(), E>,
        notify: impl FnOnce(&mut H, i32, i32) -> Result<(), E>,
        validate: impl FnOnce(&mut H) -> Result<(), E>,
        repaint: impl FnOnce(&mut H) -> Result<(), E>,
    ) -> Result<(), E> {
        if old == proposed && matches!(self, Self::VerticalText | Self::Alignment) {
            return Ok(());
        }
        let value = if self == Self::Gap {
            proposed
        } else {
            check(host, proposed)?
        };
        assign(host, value)?;
        notify(host, old, value)?;
        if self != Self::Gap || old != proposed {
            if self != Self::Alignment {
                validate(host)?;
            }
            repaint(host)?;
        }
        Ok(())
    }
}

/// The icon being replaced determines whether the button's layout, paint
/// or disabled image cache is affected.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonIcon {
    Normal,
    Pressed,
    Selected,
    Rollover,
    RolloverSelected,
    Disabled,
    DisabledSelected,
}
impl ButtonIcon {
    pub fn replace<H, E>(
        self,
        host: &mut H,
        changed: bool,
        assign: impl FnOnce(&mut H, bool) -> Result<(), E>,
        notify: impl FnOnce(&mut H) -> Result<(), E>,
        rollover: impl FnOnce(&mut H) -> Result<(), E>,
        resize: impl FnOnce(&mut H) -> Result<(), E>,
        enabled: impl FnOnce(&mut H) -> Result<bool, E>,
        selected: impl FnOnce(&mut H) -> Result<bool, E>,
        pressed: impl FnOnce(&mut H) -> Result<bool, E>,
        paint: impl FnOnce(&mut H) -> Result<(), E>,
    ) -> Result<(), E> {
        use ButtonIcon::*;
        assign(host, changed && matches!(self, Normal | Selected))?;
        notify(host)?;
        if matches!(self, Rollover | RolloverSelected) {
            rollover(host)?
        }
        if !changed {
            return Ok(());
        }
        if matches!(self, Normal | DisabledSelected) {
            resize(host)?
        }
        let visible = match self {
            Normal | Rollover => true,
            Selected | RolloverSelected => selected(host)?,
            Disabled => !enabled(host)?,
            DisabledSelected => !enabled(host)? && selected(host)?,
            Pressed => pressed(host)?,
        };
        if visible {
            paint(host)?
        }
        Ok(())
    }
    pub fn disabled<T: Copy, H, E>(
        host: &mut H,
        selected: bool,
        has_selected: bool,
        read: impl Fn(&mut H) -> Result<Option<T>, E>,
        fallback: impl FnOnce(&mut H) -> Result<Option<T>, E>,
        generate: impl FnOnce(&mut H) -> Result<Option<T>, E>,
        assign: impl FnOnce(&mut H, Option<T>) -> Result<(), E>,
        fire: impl FnOnce(&mut H, T) -> Result<(), E>,
    ) -> Result<Option<T>, E> {
        if let Some(icon) = read(host)? {
            return Ok(Some(icon));
        }
        if selected && !has_selected {
            return fallback(host);
        }
        let image = generate(host)?;
        assign(host, image)?;
        if !selected && let Some(icon) = image {
            fire(host, icon)?;
        }
        read(host)
    }
}

/// AbstractButton installs application-provided listeners on its model.
/// All three factories run before the first registration.
pub fn replace_button_model<H, N: Copy, E>(
    host: &mut H,
    old: Option<N>,
    new: Option<N>,
    remove: impl Fn(&mut H, N, usize) -> Result<(), E>,
    assign: impl Fn(&mut H, Option<N>) -> Result<(), E>,
    create: impl Fn(&mut H, usize, bool) -> Result<(), E>,
    add: impl Fn(&mut H, N, usize) -> Result<(), E>,
    update: impl FnOnce(&mut H, Option<N>, Option<N>) -> Result<(), E>,
) -> Result<(), E> {
    if let Some(previous) = old {
        for index in 0..3 {
            remove(host, previous, index)?;
        }
        for index in 0..3 {
            create(host, index, false)?;
        }
    }
    assign(host, new)?;
    if let Some(model) = new {
        for index in 0..3 {
            create(host, index, true)?;
        }
        for index in [0, 2, 1] {
            add(host, model, index)?;
        }
    }
    update(host, old, new)
}

impl ButtonIcon {
    /// imageUpdate observes only the current state icon. In particular, an
    /// absent pressed icon falls back to the normal icon even on a toggle.
    pub fn observed<H, V, E>(
        host: &mut H,
        enabled: impl FnOnce(&mut H) -> Result<bool, E>,
        selected: impl FnOnce(&mut H) -> Result<bool, E>,
        pressed: impl FnOnce(&mut H) -> Result<bool, E>,
        armed: impl FnOnce(&mut H) -> Result<bool, E>,
        rollover: impl FnOnce(&mut H) -> Result<bool, E>,
        icon: impl Fn(&mut H, Self) -> Result<Option<V>, E>,
    ) -> Result<Option<V>, E> {
        use ButtonIcon::*;
        let state = if !enabled(host)? {
            if selected(host)? {
                DisabledSelected
            } else {
                Disabled
            }
        } else if pressed(host)? && armed(host)? {
            Pressed
        } else if rollover(host)? {
            if selected(host)? {
                RolloverSelected
            } else {
                Rollover
            }
        } else if selected(host)? {
            Selected
        } else {
            Normal
        };
        if state != Normal
            && let Some(value) = icon(host, state)?
        {
            return Ok(Some(value));
        }
        icon(host, Normal)
    }
}
