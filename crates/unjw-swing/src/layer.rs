//! JLayer and LayerUI. Layer events travel from the innermost layer outward.
use crate::{
    EventListenerList, Rectangle,
    border::Graphics,
    controls::{JComponent, JPanel, Orientation},
    panes::{Dimension, Scrollable},
    plaf::{Component, ComponentUI},
};
use std::rc::Rc;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerEvent {
    pub id: i32,
    pub source: usize,
    pub consumed: bool,
}
impl LayerEvent {
    pub fn mask(&self) -> u64 {
        match self.id {
            100..=103 => 1,
            300..=301 => 2,
            1004..=1005 => 4,
            400..=402 => 8,
            503 | 506 => 32,
            507 => 1 << 17,
            500..=505 => 16,
            1100..=1101 => 1 << 11,
            1400 => 1 << 15,
            1401..=1402 => 1 << 16,
            _ => 0,
        }
    }
    pub fn is_input(&self) -> bool {
        matches!(self.id,400..=402|500..=507)
    }
}
pub trait LayerEventTarget {
    fn active_mask(&self) -> u64;
    fn dispatch(&self, event: &mut LayerEvent);
}
pub struct LayerEventController;
impl LayerEventController {
    pub fn combined_mask(layers: &[&dyn LayerEventTarget]) -> u64 {
        layers.iter().fold(0, |m, l| m | l.active_mask()) & (63 | (1 << 11) | (7 << 15))
    }
    pub fn dispatch(layers: &[&dyn LayerEventTarget], event: &mut LayerEvent) {
        for layer in layers {
            if event.is_input() && event.consumed {
                break;
            }
            if layer.active_mask() & event.mask() != 0 {
                layer.dispatch(event)
            }
        }
    }
}
type Handler<V> = Rc<dyn Fn(&mut LayerEvent, &JLayer<V>)>;
type Overlay<V> = Rc<dyn Fn(&mut dyn Graphics, &JLayer<V>)>;
pub struct LayerUI<V: Component> {
    pub handler: Option<Handler<V>>,
    pub overlay: Option<Overlay<V>>,
    pub changes: EventListenerList<String>,
}
impl<V: Component> Default for LayerUI<V> {
    fn default() -> Self {
        Self {
            handler: None,
            overlay: None,
            changes: Default::default(),
        }
    }
}
impl<V: Component> LayerUI<V> {
    pub fn event_dispatched(&self, event: &mut LayerEvent, layer: &JLayer<V>) {
        if let Some(handler) = &self.handler {
            handler(event, layer)
        }
    }
    pub fn do_layout(&self, layer: &mut JLayer<V>) {
        let s = layer.size();
        let r = Rectangle::new(0, 0, s.width, s.height);
        layer.view_bounds = r;
        if let Some(g) = &mut layer.glass_pane {
            g.component.bounds = r
        }
    }
}
pub struct JLayer<V: Component> {
    pub component: JComponent,
    pub view: Option<V>,
    pub view_bounds: Rectangle,
    pub view_ui: Rc<dyn ComponentUI<V>>,
    pub ui: Rc<LayerUI<V>>,
    pub glass_pane: Option<JPanel>,
    pub glass_visible: bool,
    pub glass_painter: Option<Rc<dyn Fn(&mut dyn Graphics, &JPanel)>>,
    pub scrollable: Option<fn(&V) -> &dyn Scrollable>,
    event_mask: u64,
    pub displayable: bool,
    pub changes: EventListenerList<&'static str>,
}
impl<V: Component> JLayer<V> {
    pub fn new(view: Option<V>, view_ui: Rc<dyn ComponentUI<V>>) -> Self {
        let mut pane = JPanel::default();
        pane.component.opaque = false;
        Self {
            component: Default::default(),
            view,
            view_bounds: Default::default(),
            view_ui,
            ui: Default::default(),
            glass_pane: Some(pane),
            glass_visible: false,
            glass_painter: None,
            scrollable: None,
            event_mask: 0,
            displayable: false,
            changes: Default::default(),
        }
    }
    pub fn set_view(&mut self, view: Option<V>) -> Option<V> {
        let old = std::mem::replace(&mut self.view, view);
        self.changes.fire("view");
        old
    }
    pub fn set_glass_pane(&mut self, pane: Option<JPanel>) -> Option<JPanel> {
        if self.glass_pane.is_none() || pane.is_none() {
            self.glass_visible = false
        }
        let old = std::mem::replace(&mut self.glass_pane, pane);
        self.changes.fire("glassPane");
        old
    }
    pub fn remove_all(&mut self) {
        self.set_view(None);
        self.set_glass_pane(None);
    }
    pub fn set_ui(&mut self, ui: Rc<LayerUI<V>>) {
        self.ui = ui;
        self.changes.fire("UI")
    }
    pub fn layer_event_mask(&self) -> u64 {
        self.event_mask
    }
    pub fn set_layer_event_mask(&mut self, mask: u64) {
        if mask != self.event_mask {
            self.event_mask = mask;
            self.changes.fire("layerEventMask")
        }
    }
    pub fn do_layout(&mut self) {
        self.ui.clone().do_layout(self)
    }
    pub fn paint_children(&self, g: &mut dyn Graphics) {
        if let Some(view) = &self.view {
            self.view_ui.update(g, view)
        }
        if self.glass_visible {
            if let (Some(pane), Some(paint)) = (&self.glass_pane, &self.glass_painter) {
                paint(g, pane)
            }
        }
    }
    fn scrolling(&self) -> Option<&dyn Scrollable> {
        Some((self.scrollable?)(self.view.as_ref()?))
    }
}
impl<V: Component> Component for JLayer<V> {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
impl<V: Component> ComponentUI<JLayer<V>> for LayerUI<V> {
    fn paint(&self, g: &mut dyn Graphics, l: &JLayer<V>) {
        l.paint_children(g);
        if let Some(f) = &self.overlay {
            f(g, l)
        }
    }
    fn preferred_size(&self, l: &JLayer<V>) -> Option<Dimension> {
        l.view_ui.preferred_size(l.view.as_ref()?)
    }
    fn minimum_size(&self, l: &JLayer<V>) -> Option<Dimension> {
        l.view_ui.minimum_size(l.view.as_ref()?)
    }
    fn maximum_size(&self, l: &JLayer<V>) -> Option<Dimension> {
        l.view_ui.maximum_size(l.view.as_ref()?)
    }
    fn baseline(&self, l: &JLayer<V>, s: Dimension) -> Option<i32> {
        l.view_ui.baseline(l.view.as_ref()?, s)
    }
}
impl<V: Component> LayerEventTarget for JLayer<V> {
    fn active_mask(&self) -> u64 {
        if self.displayable { self.event_mask } else { 0 }
    }
    fn dispatch(&self, event: &mut LayerEvent) {
        self.ui.event_dispatched(event, self)
    }
}
impl<V: Component> Scrollable for JLayer<V> {
    fn preferred_scrollable_viewport_size(&self) -> Dimension {
        self.scrolling().map_or_else(
            || self.ui.preferred_size(self).unwrap_or_else(|| self.size()),
            |v| v.preferred_scrollable_viewport_size(),
        )
    }
    fn unit_increment(&self, r: Rectangle, o: Orientation, d: i32) -> i32 {
        self.scrolling().map_or(1, |v| v.unit_increment(r, o, d))
    }
    fn block_increment(&self, r: Rectangle, o: Orientation, d: i32) -> i32 {
        self.scrolling().map_or(
            if o == Orientation::Vertical {
                r.height
            } else {
                r.width
            },
            |v| v.block_increment(r, o, d),
        )
    }
    fn tracks_viewport_width(&self) -> bool {
        self.scrolling().is_some_and(|v| v.tracks_viewport_width())
    }
    fn tracks_viewport_height(&self) -> bool {
        self.scrolling().is_some_and(|v| v.tracks_viewport_height())
    }
}
