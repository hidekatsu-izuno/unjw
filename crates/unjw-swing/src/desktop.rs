//! Swing root panes, internal frame state, and desktop ordering.
pub mod frames;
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
    pub component: crate::controls::JComponent,
    pub content_pane: Rc<C>,
    pub glass_pane: Rc<C>,
    pub layered_pane: JLayeredPane<C>,
    pub menu_bar: Option<Rc<C>>,
    pub default_button: Option<Rc<C>>,
    initial_default: Option<Rc<C>>,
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
            component: Default::default(),
            glass_pane: glass,
            layered_pane: layers,
            menu_bar: None,
            default_button: None,
            initial_default: None,
            decoration_style: Default::default(),
            glass_visible: false,
        }
    }
    pub fn set_default_button(&mut self, button: Option<Rc<C>>)
    where
        C: 'static,
    {
        self.initial_default = button.clone();
        self.change_default_button(button)
    }
    pub fn button_focus_changed(
        &mut self,
        button: &Rc<C>,
        gained: bool,
        capable: bool,
        ui: &mut crate::defaults::UIManager,
    ) where
        C: 'static,
    {
        if !matches!(
            ui.get("Button.defaultButtonFollowsFocus"),
            Some(crate::defaults::Value::Boolean(true))
        ) {
            return;
        }
        if gained && capable {
            self.change_default_button(Some(button.clone()))
        } else if !gained
            && self
                .default_button
                .as_ref()
                .is_some_and(|b| Rc::ptr_eq(b, button))
        {
            self.change_default_button(self.initial_default.clone())
        }
    }
    fn change_default_button(&mut self, button: Option<Rc<C>>)
    where
        C: 'static,
    {
        let old = std::mem::replace(&mut self.default_button, button);
        match (&old, &self.default_button) {
            (Some(a), Some(b)) if Rc::ptr_eq(a, b) => return,
            (None, None) => return,
            _ => (),
        }
        self.component
            .changed("defaultButton", old, self.default_button.clone());
        self.component.repaint()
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
    pub component: crate::controls::JComponent,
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
            component: Default::default(),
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
    pub component: crate::controls::JComponent,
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

pub trait DesktopManager {
    fn open_frame(&self, desktop: &mut JDesktopPane, frame: Frame, layer: i32);
    fn close_frame(&self, desktop: &mut JDesktopPane, frame: &Frame) -> Result<(), PropertyVeto>;
    fn iconify_frame(&self, desktop: &mut JDesktopPane, frame: &Frame) -> Result<(), PropertyVeto>;
    fn deiconify_frame(
        &self,
        desktop: &mut JDesktopPane,
        frame: &Frame,
    ) -> Result<(), PropertyVeto>;
    fn activate_frame(&self, desktop: &mut JDesktopPane, frame: &Frame)
    -> Result<(), PropertyVeto>;
    fn deactivate_frame(
        &self,
        desktop: &mut JDesktopPane,
        frame: &Frame,
    ) -> Result<(), PropertyVeto>;
    fn maximize_frame(
        &self,
        desktop: &JDesktopPane,
        frame: &mut JInternalFrame,
    ) -> Result<(), PropertyVeto>;
    fn minimize_frame(&self, frame: &mut JInternalFrame) -> Result<(), PropertyVeto>;
    fn begin_dragging_frame(&mut self, frame: &JInternalFrame, mode: DragMode);
    fn drag_frame(&mut self, frame: &mut JInternalFrame, x: i32, y: i32);
    fn end_dragging_frame(&mut self, frame: &mut JInternalFrame);
    fn begin_resizing_frame(&mut self, frame: &JInternalFrame, mode: DragMode) {
        self.begin_dragging_frame(frame, mode)
    }
    fn resize_frame(&mut self, frame: &mut JInternalFrame, bounds: Rectangle);
    fn end_resizing_frame(&mut self, frame: &mut JInternalFrame) {
        self.end_dragging_frame(frame)
    }
    fn set_bounds_for_frame(&self, frame: &mut JInternalFrame, bounds: Rectangle) {
        frame.bounds = bounds
    }
}
impl DesktopManager for DefaultDesktopManager {
    fn open_frame(&self, d: &mut JDesktopPane, f: Frame, layer: i32) {
        if d.layers.index_of(&f).is_none() {
            d.add_frame(f.clone(), layer)
        }
        f.borrow_mut().show();
    }
    fn close_frame(&self, d: &mut JDesktopPane, f: &Frame) -> Result<(), PropertyVeto> {
        let active = d.selected.as_ref().is_some_and(|s| Rc::ptr_eq(s, f));
        f.borrow_mut().set_closed(true)?;
        d.remove_frame(f);
        if active {
            d.select_frame(true);
        }
        Ok(())
    }
    fn iconify_frame(&self, d: &mut JDesktopPane, f: &Frame) -> Result<(), PropertyVeto> {
        f.borrow_mut().set_icon(true)?;
        if d.selected.as_ref().is_some_and(|s| Rc::ptr_eq(s, f)) {
            d.select_frame(true);
        }
        Ok(())
    }
    fn deiconify_frame(&self, d: &mut JDesktopPane, f: &Frame) -> Result<(), PropertyVeto> {
        f.borrow_mut().set_icon(false)?;
        if f.borrow().is_maximum() {
            f.borrow_mut().bounds = Rectangle::new(0, 0, d.size.width, d.size.height)
        }
        d.activate(f)
    }
    fn activate_frame(&self, d: &mut JDesktopPane, f: &Frame) -> Result<(), PropertyVeto> {
        d.activate(f)
    }
    fn deactivate_frame(&self, d: &mut JDesktopPane, f: &Frame) -> Result<(), PropertyVeto> {
        f.borrow_mut().set_selected(false)?;
        if d.selected.as_ref().is_some_and(|s| Rc::ptr_eq(s, f)) {
            d.selected = None
        }
        Ok(())
    }
    fn maximize_frame(&self, d: &JDesktopPane, f: &mut JInternalFrame) -> Result<(), PropertyVeto> {
        DefaultDesktopManager::maximize_frame(self, d, f)
    }
    fn minimize_frame(&self, f: &mut JInternalFrame) -> Result<(), PropertyVeto> {
        DefaultDesktopManager::minimize_frame(self, f)
    }
    fn begin_dragging_frame(&mut self, f: &JInternalFrame, m: DragMode) {
        DefaultDesktopManager::begin_dragging_frame(self, f, m)
    }
    fn drag_frame(&mut self, f: &mut JInternalFrame, x: i32, y: i32) {
        DefaultDesktopManager::drag_frame(self, f, x, y)
    }
    fn end_dragging_frame(&mut self, f: &mut JInternalFrame) {
        DefaultDesktopManager::end_dragging_frame(self, f)
    }
    fn resize_frame(&mut self, f: &mut JInternalFrame, b: Rectangle) {
        DefaultDesktopManager::resize_frame(self, f, b)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RootPart {
    Content,
    Layered,
    Glass,
    Menu,
    LegacyMenu,
    DefaultButton,
}
pub trait RootParts {
    type Node: Copy;
    type Error;
    fn same(
        &mut self,
        old: Option<Self::Node>,
        new: Option<Self::Node>,
    ) -> Result<bool, Self::Error>;
    fn attached(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn remove(&mut self, node: Self::Node) -> Result<(), Self::Error>;
    fn store(&mut self, node: Option<Self::Node>) -> Result<(), Self::Error>;
    fn insert(&mut self, node: Self::Node, position: Option<i32>) -> Result<(), Self::Error>;
    fn visible(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn set_visible(&mut self, node: Self::Node, v: bool) -> Result<(), Self::Error>;
    fn update_ui(&mut self, node: Self::Node) -> Result<(), Self::Error>;
    fn repaint(&mut self, node: Option<Self::Node>) -> Result<(), Self::Error>;
    fn notify(
        &mut self,
        old: Option<Self::Node>,
        new: Option<Self::Node>,
    ) -> Result<(), Self::Error>;
    fn replace(
        &mut self,
        part: RootPart,
        old: Option<Self::Node>,
        new: Option<Self::Node>,
    ) -> Result<(), Self::Error> {
        use RootPart::*;
        if part == DefaultButton {
            if !self.same(old, new)? {
                self.store(new)?;
                for v in [old, new].into_iter().flatten() {
                    self.repaint(Some(v))?;
                }
            }
            return self.notify(old, new);
        }
        let mut visible = false;
        if let Some(v) = old
            && self.attached(v)?
        {
            self.remove(v)?;
            if part == Glass {
                visible = self.visible(v)?;
            }
        }
        if part == Glass
            && let Some(v) = new
        {
            self.set_visible(v, visible)?;
        }
        self.store(new)?;
        if let Some(v) = new {
            if part == Menu {
                self.update_ui(v)?;
            }
            self.insert(
                v,
                match part {
                    Glass => Some(0),
                    Layered => Some(-1),
                    _ => None,
                },
            )?;
            if visible {
                self.repaint(None)?;
            }
        }
        Ok(())
    }
}
impl RootLayout {
    pub fn content_size(content: Dimension, menu: Dimension, insets: Insets) -> Dimension {
        Dimension::new(
            content
                .width
                .max(menu.width)
                .wrapping_add(insets.left)
                .wrapping_add(insets.right),
            content
                .height
                .wrapping_add(menu.height)
                .wrapping_add(insets.top)
                .wrapping_add(insets.bottom),
        )
    }
    pub fn arrange(size: Dimension, insets: Insets, menu_height: i32) -> Self {
        let width = size
            .width
            .wrapping_sub(insets.left)
            .wrapping_sub(insets.right);
        let height = size
            .height
            .wrapping_sub(insets.top)
            .wrapping_sub(insets.bottom);
        let layer = Rectangle::new(insets.left, insets.top, width, height);
        Self {
            layered: layer,
            glass: layer,
            menu: Rectangle::new(0, 0, width, menu_height),
            content: Rectangle::new(0, menu_height, width, height.wrapping_sub(menu_height)),
        }
    }
}
