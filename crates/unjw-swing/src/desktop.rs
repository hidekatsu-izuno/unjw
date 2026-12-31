//! Swing root panes, internal frame state, and desktop ordering.
use crate::{
    EventListenerList, Rectangle,
    border::Insets,
    panes::{Dimension, JLayeredPane},
};
use std::{cell::RefCell, rc::Rc};
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WindowConstants {
    DoNothingOnClose = 0,
    #[default]
    HideOnClose = 1,
    DisposeOnClose = 2,
    ExitOnClose = 3,
}
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WindowDecorationStyle {
    #[default]
    None,
    Frame,
    PlainDialog,
    InformationDialog,
    ErrorDialog,
    ColorChooserDialog,
    FileChooserDialog,
    QuestionDialog,
    WarningDialog,
}
pub trait RootPaneContainer<C> {
    fn root_pane(&self) -> &JRootPane<C>;
    fn root_pane_mut(&mut self) -> &mut JRootPane<C>;
}
pub struct JRootPane<C> {
    pub content_pane: Rc<C>,
    pub glass_pane: Rc<C>,
    pub layered_pane: JLayeredPane<C>,
    pub menu_bar: Option<Rc<C>>,
    pub default_button: Option<Rc<C>>,
    pub decoration_style: WindowDecorationStyle,
    pub glass_visible: bool,
}
impl<C> JRootPane<C> {
    pub fn new(content: Rc<C>, glass: Rc<C>) -> Self {
        let mut layers = JLayeredPane::default();
        layers.set_layer(
            content.clone(),
            JLayeredPane::<C>::FRAME_CONTENT_LAYER,
            None,
        );
        Self {
            content_pane: content,
            glass_pane: glass,
            layered_pane: layers,
            menu_bar: None,
            default_button: None,
            decoration_style: Default::default(),
            glass_visible: false,
        }
    }
    fn remove_child(&mut self, old: &Rc<C>) {
        if let Some(i) = self.layered_pane.index_of(old) {
            self.layered_pane.remove(i);
        }
    }
    pub fn set_content_pane(&mut self, content: Rc<C>) {
        let old = std::mem::replace(&mut self.content_pane, content.clone());
        self.remove_child(&old);
        self.layered_pane
            .set_layer(content, JLayeredPane::<C>::FRAME_CONTENT_LAYER, None);
    }
    pub fn set_menu_bar(&mut self, menu: Option<Rc<C>>) {
        if let Some(old) = self.menu_bar.take() {
            self.remove_child(&old);
        }
        if let Some(bar) = &menu {
            self.layered_pane
                .set_layer(bar.clone(), JLayeredPane::<C>::FRAME_CONTENT_LAYER, None);
        }
        self.menu_bar = menu;
    }
    pub fn set_layered_pane(&mut self, mut layers: JLayeredPane<C>) {
        layers.set_layer(
            self.content_pane.clone(),
            JLayeredPane::<C>::FRAME_CONTENT_LAYER,
            None,
        );
        if let Some(bar) = &self.menu_bar {
            layers.set_layer(bar.clone(), JLayeredPane::<C>::FRAME_CONTENT_LAYER, None);
        }
        self.layered_pane = layers;
    }
    pub fn layout(&self, size: Dimension, insets: Insets, menu_height: i32) -> RootLayout {
        let layer = insets.interior(Rectangle::new(0, 0, size.width, size.height));
        let height = if self.menu_bar.is_some() {
            menu_height
        } else {
            0
        };
        RootLayout {
            layered: layer,
            glass: layer,
            menu: Rectangle::new(0, 0, layer.width, height),
            content: Rectangle::new(0, height, layer.width, layer.height - height),
        }
    }
}
pub struct RootLayout {
    pub layered: Rectangle,
    pub glass: Rectangle,
    pub menu: Rectangle,
    pub content: Rectangle,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum FrameEvent {
    Opened = 25549,
    Closing,
    Closed,
    Iconified,
    Deiconified,
    Activated,
    Deactivated,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameProperty {
    Closed,
    Icon,
    Maximum,
    Selected,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyVeto(pub FrameProperty);
type Veto = Rc<dyn Fn(FrameProperty, bool) -> bool>;
pub struct JInternalFrame {
    pub title: String,
    pub bounds: Rectangle,
    pub normal_bounds: Option<Rectangle>,
    pub closable: bool,
    pub maximizable: bool,
    pub iconifiable: bool,
    pub resizable: bool,
    pub default_close_operation: WindowConstants,
    pub visible: bool,
    opened: bool,
    closed: bool,
    closed_event_sent: bool,
    icon: bool,
    maximum: bool,
    selected: bool,
    pub events: EventListenerList<FrameEvent>,
    pub changes: EventListenerList<(FrameProperty, bool)>,
    pub veto: Option<Veto>,
}
impl Default for JInternalFrame {
    fn default() -> Self {
        Self::new(String::new(), false, false, false, false)
    }
}
impl JInternalFrame {
    pub fn new(
        title: String,
        resizable: bool,
        closable: bool,
        maximizable: bool,
        iconifiable: bool,
    ) -> Self {
        Self {
            title,
            bounds: Default::default(),
            normal_bounds: None,
            closable,
            maximizable,
            iconifiable,
            resizable,
            default_close_operation: WindowConstants::DisposeOnClose,
            visible: false,
            opened: false,
            closed: false,
            closed_event_sent: false,
            icon: false,
            maximum: false,
            selected: false,
            events: Default::default(),
            changes: Default::default(),
            veto: None,
        }
    }
    pub fn is_closed(&self) -> bool {
        self.closed
    }
    pub fn is_selected(&self) -> bool {
        self.selected
    }
    pub fn is_resizable(&self) -> bool {
        self.resizable && !self.maximum
    }
    pub fn is_maximum(&self) -> bool {
        self.maximum
    }
    pub fn is_icon(&self) -> bool {
        self.icon
    }
    fn check(&self, k: FrameProperty, b: bool) -> Result<(), PropertyVeto> {
        if self.veto.as_ref().is_some_and(|f| f(k, b)) {
            Err(PropertyVeto(k))
        } else {
            Ok(())
        }
    }
    pub fn set_closed(&mut self, b: bool) -> Result<(), PropertyVeto> {
        if b == self.closed {
            return Ok(());
        }
        if b {
            self.events.fire(FrameEvent::Closing);
        }
        self.check(FrameProperty::Closed, b)?;
        self.closed = b;
        if !b {
            self.closed_event_sent = false;
        } else {
            self.visible = false;
        }
        self.changes.fire((FrameProperty::Closed, b));
        if b {
            self.dispose();
        }
        Ok(())
    }
    pub fn set_maximum(&mut self, b: bool) -> Result<(), PropertyVeto> {
        if b != self.maximum {
            self.check(FrameProperty::Maximum, b)?;
            self.maximum = b;
            self.changes.fire((FrameProperty::Maximum, b));
        }
        Ok(())
    }
    pub fn set_icon(&mut self, b: bool) -> Result<(), PropertyVeto> {
        if b != self.icon {
            self.check(FrameProperty::Icon, b)?;
            self.icon = b;
            self.changes.fire((FrameProperty::Icon, b));
            self.events.fire(if b {
                FrameEvent::Iconified
            } else {
                FrameEvent::Deiconified
            });
        }
        Ok(())
    }
    pub fn set_selected(&mut self, b: bool) -> Result<(), PropertyVeto> {
        if self.selected != b && (!b || self.visible) {
            self.check(FrameProperty::Selected, b)?;
            self.selected = b;
            self.changes.fire((FrameProperty::Selected, b));
            self.events.fire(if b {
                FrameEvent::Activated
            } else {
                FrameEvent::Deactivated
            });
        }
        Ok(())
    }
    pub fn show(&mut self) {
        if self.visible {
            return;
        }
        if !self.opened {
            self.events.fire(FrameEvent::Opened);
            self.opened = true;
        }
        self.visible = true;
        if !self.icon {
            let _ = self.set_selected(true);
        }
    }
    pub fn do_default_close_action(&mut self) {
        self.events.fire(FrameEvent::Closing);
        match self.default_close_operation {
            WindowConstants::HideOnClose => {
                self.visible = false;
                let _ = self.set_selected(false);
            }
            WindowConstants::DisposeOnClose => {
                if self.check(FrameProperty::Closed, true).is_ok() {
                    self.dispose();
                }
            }
            _ => {}
        }
    }
    pub fn dispose(&mut self) {
        self.visible = false;
        if self.closed_event_sent {
            return;
        }
        self.closed_event_sent = true;
        if !self.closed {
            self.closed = true;
            self.changes.fire((FrameProperty::Closed, true));
        }
        self.events.fire(FrameEvent::Closed);
    }
}
pub type Frame = Rc<RefCell<JInternalFrame>>;
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum DragMode {
    #[default]
    Live,
    Outline,
}
#[derive(Default)]
pub struct JDesktopPane {
    pub layers: JLayeredPane<RefCell<JInternalFrame>>,
    pub drag_mode: DragMode,
    pub size: Dimension,
    selected: Option<Frame>,
    traversal: Vec<Frame>,
}
impl JDesktopPane {
    pub fn all_frames(&self) -> Vec<Frame> {
        self.layers.children().cloned().collect()
    }
    pub fn selected_frame(&self) -> Option<&Frame> {
        self.selected.as_ref()
    }
    pub fn add_frame(&mut self, frame: Frame, layer: i32) {
        self.layers.set_layer(frame, layer, None);
        self.traversal = self.all_frames();
    }
    pub fn remove_frame(&mut self, frame: &Frame) {
        if let Some(i) = self.layers.index_of(frame) {
            self.layers.remove(i);
        }
        if self.selected.as_ref().is_some_and(|f| Rc::ptr_eq(f, frame)) {
            self.selected = None;
        }
        self.traversal = self.all_frames();
    }
    pub fn activate(&mut self, frame: &Frame) -> Result<(), PropertyVeto> {
        if let Some(old) = &self.selected
            && !Rc::ptr_eq(old, frame)
        {
            old.borrow_mut().set_selected(false)?;
        }
        frame.borrow_mut().set_selected(true)?;
        self.selected = Some(frame.clone());
        self.layers.move_to_front(frame);
        Ok(())
    }
    pub fn select_frame(&mut self, forward: bool) -> Option<Frame> {
        let n = self.traversal.len();
        if n == 0 {
            return None;
        }
        let index = if let Some(old) = &self.selected {
            if n == 1 {
                return None;
            }
            let i = self.traversal.iter().position(|f| Rc::ptr_eq(f, old))?;
            if forward {
                self.layers.move_to_back(old);
                (i + 1) % n
            } else {
                (i + n - 1) % n
            }
        } else {
            0
        };
        let next = self.traversal[index].clone();
        let _ = self.activate(&next);
        Some(next)
    }
}
#[derive(Default)]
pub struct DefaultDesktopManager {
    outline: Option<Rectangle>,
}
impl DefaultDesktopManager {
    pub fn maximize_frame(
        &self,
        desktop: &JDesktopPane,
        frame: &mut JInternalFrame,
    ) -> Result<(), PropertyVeto> {
        if frame.is_icon() {
            frame.set_icon(false)?;
        }
        frame.set_maximum(true)?;
        frame.normal_bounds.get_or_insert(frame.bounds);
        frame.bounds = Rectangle::new(0, 0, desktop.size.width, desktop.size.height);
        frame.set_selected(true)
    }
    pub fn minimize_frame(&self, frame: &mut JInternalFrame) -> Result<(), PropertyVeto> {
        frame.set_maximum(false)?;
        if let Some(old) = frame.normal_bounds.take() {
            frame.bounds = old;
        }
        frame.set_selected(true)
    }
    pub fn begin_dragging_frame(&mut self, frame: &JInternalFrame, mode: DragMode) {
        self.outline = (mode == DragMode::Outline).then_some(frame.bounds);
    }
    pub fn drag_frame(&mut self, frame: &mut JInternalFrame, x: i32, y: i32) {
        let b = self.outline.as_mut().unwrap_or(&mut frame.bounds);
        b.x = x;
        b.y = y;
    }
    pub fn resize_frame(&mut self, frame: &mut JInternalFrame, bounds: Rectangle) {
        *self.outline.as_mut().unwrap_or(&mut frame.bounds) = bounds;
    }
    pub fn end_dragging_frame(&mut self, frame: &mut JInternalFrame) {
        if let Some(b) = self.outline.take() {
            frame.bounds = b;
        }
    }
}
