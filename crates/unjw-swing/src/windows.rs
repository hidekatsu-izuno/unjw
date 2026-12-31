//! Root-pane windows and dialog state. The host handles AWT peers and exit.
use crate::{
    EventListenerList, Rectangle,
    desktop::{JRootPane, RootPaneContainer, WindowConstants, WindowDecorationStyle},
};
use std::rc::Rc;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WindowEvent {
    Opened,
    Closing,
    Closed,
    Activated,
    Deactivated,
    Shown,
    Hidden,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseResult {
    Ignored,
    Hidden,
    Disposed,
    ExitRequested,
}
pub struct JWindow<C> {
    pub owner: Option<usize>,
    pub root: JRootPane<C>,
    pub bounds: Rectangle,
    pub focusable: bool,
    pub root_pane_checking: bool,
    pub events: EventListenerList<WindowEvent>,
    displayable: bool,
    visible: bool,
    active: bool,
    opened: bool,
}
impl<C> JWindow<C> {
    pub fn new(owner: Option<usize>, content: Rc<C>, glass: Rc<C>) -> Self {
        Self {
            owner,
            root: JRootPane::new(content, glass),
            bounds: Default::default(),
            focusable: true,
            root_pane_checking: true,
            events: Default::default(),
            displayable: false,
            visible: false,
            active: false,
            opened: false,
        }
    }
    pub fn is_visible(&self) -> bool {
        self.visible
    }
    pub fn is_active(&self) -> bool {
        self.active
    }
    pub fn is_displayable(&self) -> bool {
        self.displayable
    }
    pub fn set_visible(&mut self, visible: bool) {
        if visible == self.visible {
            return;
        }
        self.visible = visible;
        if visible {
            self.displayable = true;
            self.events.fire(WindowEvent::Shown);
            if !self.opened {
                self.opened = true;
                self.events.fire(WindowEvent::Opened)
            }
        } else {
            self.set_active(false);
            self.events.fire(WindowEvent::Hidden)
        }
    }
    pub fn set_active(&mut self, active: bool) {
        let active = active && self.visible && self.focusable;
        if self.active != active {
            self.active = active;
            self.events.fire(if active {
                WindowEvent::Activated
            } else {
                WindowEvent::Deactivated
            })
        }
    }
    pub fn dispose(&mut self) {
        if self.displayable {
            self.set_visible(false);
            self.displayable = false;
            self.events.fire(WindowEvent::Closed)
        }
    }
    fn close(&mut self, operation: WindowConstants) -> CloseResult {
        self.events.fire(WindowEvent::Closing);
        match operation {
            WindowConstants::DoNothingOnClose => CloseResult::Ignored,
            WindowConstants::HideOnClose => {
                self.set_visible(false);
                CloseResult::Hidden
            }
            WindowConstants::DisposeOnClose => {
                self.dispose();
                CloseResult::Disposed
            }
            WindowConstants::ExitOnClose => CloseResult::ExitRequested,
        }
    }
}
impl<C> RootPaneContainer<C> for JWindow<C> {
    fn root_pane(&self) -> &JRootPane<C> {
        &self.root
    }
    fn root_pane_mut(&mut self) -> &mut JRootPane<C> {
        &mut self.root
    }
}
pub struct JFrame<C> {
    pub window: JWindow<C>,
    pub title: String,
    pub default_close_operation: WindowConstants,
    pub undecorated: bool,
    pub resizable: bool,
}
impl<C> JFrame<C> {
    pub fn new(title: String, content: Rc<C>, glass: Rc<C>, decorated_by_ui: bool) -> Self {
        let mut window = JWindow::new(None, content, glass);
        if decorated_by_ui {
            window.root.decoration_style = WindowDecorationStyle::Frame
        }
        Self {
            window,
            title,
            default_close_operation: Default::default(),
            undecorated: decorated_by_ui,
            resizable: true,
        }
    }
    pub fn close(&mut self) -> CloseResult {
        self.window.close(self.default_close_operation)
    }
}
pub struct JDialog<C> {
    pub window: JWindow<C>,
    pub title: String,
    pub modal: bool,
    pub undecorated: bool,
    pub resizable: bool,
    default_close_operation: WindowConstants,
}
impl<C> JDialog<C> {
    pub fn new(
        owner: Option<usize>,
        title: String,
        modal: bool,
        content: Rc<C>,
        glass: Rc<C>,
        decorated_by_ui: bool,
    ) -> Self {
        let mut window = JWindow::new(owner, content, glass);
        if decorated_by_ui {
            window.root.decoration_style = WindowDecorationStyle::PlainDialog
        }
        Self {
            window,
            title,
            modal,
            default_close_operation: Default::default(),
            undecorated: decorated_by_ui,
            resizable: true,
        }
    }
    pub fn default_close_operation(&self) -> WindowConstants {
        self.default_close_operation
    }
    pub fn set_default_close_operation(&mut self, op: WindowConstants) -> bool {
        if op == WindowConstants::ExitOnClose {
            return false;
        }
        self.default_close_operation = op;
        true
    }
    pub fn close(&mut self) -> CloseResult {
        self.window.close(self.default_close_operation)
    }
}
impl<C> RootPaneContainer<C> for JFrame<C> {
    fn root_pane(&self) -> &JRootPane<C> {
        &self.window.root
    }
    fn root_pane_mut(&mut self) -> &mut JRootPane<C> {
        &mut self.window.root
    }
}
impl<C> RootPaneContainer<C> for JDialog<C> {
    fn root_pane(&self) -> &JRootPane<C> {
        &self.window.root
    }
    fn root_pane_mut(&mut self) -> &mut JRootPane<C> {
        &mut self.window.root
    }
}
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MessageType {
    Plain = -1,
    Error = 0,
    #[default]
    Information = 1,
    Warning = 2,
    Question = 3,
}
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OptionType {
    #[default]
    Default = -1,
    YesNo = 0,
    YesNoCancel = 1,
    OkCancel = 2,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PaneValue<T> {
    #[default]
    Uninitialized,
    Closed,
    Standard(i32),
    Custom(T),
}
pub struct JOptionPane<T> {
    dialog_listener: Option<crate::ListenerId>,
    pub component: crate::controls::JComponent,
    pub focused_option: Option<usize>,
    pub input_focused: bool,
    pub pending_input: Option<T>,
    input_index: Option<usize>,
    pub(crate) first_input_row: usize,
    pub message: T,
    pub message_type: MessageType,
    pub option_type: OptionType,
    pub icon: Option<usize>,
    pub options: Option<Vec<T>>,
    pub initial_value: Option<T>,
    pub initial_selection_value: Option<T>,
    pub wants_input: bool,
    selection_values: Option<Vec<T>>,
    pub input_value: PaneValue<T>,
    pub value: PaneValue<T>,
    pub changes: EventListenerList<&'static str>,
}
impl<T: Clone + PartialEq> JOptionPane<T> {
    pub fn new(message: T) -> Self {
        Self {
            message,
            component: Default::default(),
            dialog_listener: None,
            focused_option: None,
            input_focused: false,
            pending_input: None,
            input_index: None,
            first_input_row: 0,
            message_type: Default::default(),
            option_type: Default::default(),
            icon: None,
            options: None,
            initial_value: None,
            initial_selection_value: None,
            wants_input: false,
            selection_values: None,
            input_value: Default::default(),
            value: Default::default(),
            changes: Default::default(),
        }
    }
    pub fn selection_values(&self) -> Option<&[T]> {
        self.selection_values.as_deref()
    }
    pub fn set_selection_values(&mut self, values: Option<Vec<T>>) {
        self.selection_values = values;
        self.pending_input = None;
        self.first_input_row = 0;
        self.input_index = None;
        self.changes.fire("selectionValues");
        if self.selection_values.is_some() && !self.wants_input {
            self.wants_input = true;
            self.changes.fire("wantsInput")
        }
    }
    pub fn decoration(&self) -> WindowDecorationStyle {
        use WindowDecorationStyle::*;
        match self.message_type {
            MessageType::Error => ErrorDialog,
            MessageType::Plain => PlainDialog,
            MessageType::Question => QuestionDialog,
            MessageType::Warning => WarningDialog,
            MessageType::Information => InformationDialog,
        }
    }
    pub fn create_dialog<C>(
        &mut self,
        owner: Option<usize>,
        title: String,
        content: Rc<C>,
        glass: Rc<C>,
        decorated: bool,
    ) -> JDialog<C> {
        self.value = PaneValue::Uninitialized;
        let mut dialog = JDialog::new(owner, title, true, content, glass, decorated);
        dialog.resizable = false;
        if decorated {
            dialog.window.root.decoration_style = self.decoration()
        }
        dialog
    }
    pub fn initial_index(&self) -> Option<usize> {
        match &self.options {
            Some(options) => self
                .initial_value
                .as_ref()
                .and_then(|v| options.iter().rposition(|o| o == v)),
            None => Some(0),
        }
    }
    pub fn reset_input(&mut self) {
        self.input_value = PaneValue::Uninitialized;
        self.first_input_row = 0;
        self.input_index = None;
        self.pending_input = None;
        if let Some(values) = self.selection_values() {
            let index = values
                .iter()
                .position(|v| Some(v) == self.initial_selection_value.as_ref())
                .or_else(|| (values.len() < 20).then_some(0));
            if let Some(index) = index {
                self.select_input(index);
            }
        } else {
            self.pending_input = self.initial_selection_value.clone()
        }
    }
    pub fn selected_input_index(&self) -> Option<usize> {
        let values = self.selection_values()?;
        self.input_index
            .filter(|&i| values.get(i) == self.pending_input.as_ref())
            .or_else(|| {
                values
                    .iter()
                    .position(|v| Some(v) == self.pending_input.as_ref())
            })
    }
    pub fn select_input(&mut self, index: usize) -> bool {
        let Some(value) = self.selection_values().and_then(|v| v.get(index)) else {
            return false;
        };
        self.pending_input = Some(value.clone());
        self.input_index = Some(index);
        self.first_input_row = self.first_input_row.clamp(index.saturating_sub(9), index);
        self.component.repaint();
        true
    }
    pub fn confirm_list_input(&mut self, index: usize) -> bool {
        if !self.select_input(index) {
            return false;
        }
        self.input_value = PaneValue::Custom(self.pending_input.clone().unwrap());
        self.changes.fire("inputValue");
        self.value = PaneValue::Standard(0);
        self.changes.fire("value");
        true
    }
    pub fn accept_input(&mut self, index: usize) -> bool {
        self.choose(index, self.pending_input.clone())
    }
    fn prepare_dialog(&mut self) {
        self.value = PaneValue::Uninitialized;
        self.reset_input();
        self.focused_option = self.initial_index();
        self.input_focused = self.wants_input;
    }
    pub fn show_option_dialog<C>(
        &mut self,
        mut dialog: JDialog<C>,
        host: impl FnOnce(&mut Self, &JDialog<C>),
    ) -> i32 {
        self.prepare_dialog();
        dialog.modal = true;
        dialog.resizable = false;
        if dialog.undecorated {
            dialog.window.root.decoration_style = self.decoration()
        }
        dialog.window.set_visible(true);
        host(self, &dialog);
        if self.value == PaneValue::Uninitialized {
            self.close()
        }
        dialog.window.dispose();
        self.result()
    }
    pub fn show_input_dialog<C>(
        &mut self,
        dialog: JDialog<C>,
        host: impl FnOnce(&mut Self, &JDialog<C>),
    ) -> Option<T> {
        self.wants_input = true;
        self.option_type = OptionType::OkCancel;
        self.show_option_dialog(dialog, host);
        match &self.input_value {
            PaneValue::Custom(value) => Some(value.clone()),
            _ => None,
        }
    }
    pub fn choose(&mut self, index: usize, input: Option<T>) -> bool {
        let value = if let Some(options) = &self.options {
            let Some(v) = options.get(index) else {
                return false;
            };
            PaneValue::Custom(v.clone())
        } else {
            let choices: &[i32] = match self.option_type {
                OptionType::Default => &[0],
                OptionType::YesNo => &[0, 1],
                OptionType::YesNoCancel => &[0, 1, 2],
                OptionType::OkCancel => &[0, 2],
            };
            let Some(&v) = choices.get(index) else {
                return false;
            };
            PaneValue::Standard(v)
        };
        if self.wants_input
            && (self.options.is_some() || self.option_type == OptionType::Default || index == 0)
        {
            self.input_value = input.map_or(PaneValue::Closed, PaneValue::Custom);
            self.changes.fire("inputValue")
        }
        self.value = value;
        self.changes.fire("value");
        true
    }
    pub fn close(&mut self) {
        self.value = PaneValue::Closed;
        self.changes.fire("value")
    }
    pub fn result(&self) -> i32 {
        match &self.value {
            PaneValue::Standard(i) => *i,
            PaneValue::Custom(v) => self
                .options
                .as_ref()
                .and_then(|opts| opts.iter().position(|o| o == v))
                .map_or(-1, |i| i as i32),
            _ => -1,
        }
    }
}

impl JOptionPane<String> {
    /// The host returns the pressed button index, or None for a window close.
    pub fn show_text_input_dialog<C>(
        &mut self,
        dialog: JDialog<C>,
        host: impl FnOnce(&JDialog<C>, &mut crate::text::components::JTextField) -> Option<usize>,
    ) -> Option<String> {
        self.set_selection_values(None);
        self.show_input_dialog(dialog, |pane, dialog| {
            let initial = pane
                .pending_input
                .as_deref()
                .unwrap_or_default()
                .encode_utf16()
                .collect::<Vec<_>>();
            let mut field = crate::text::components::JTextField::new(&initial, 20);
            field.text.select_all();
            if let Some(index) = host(dialog, &mut field) {
                pane.pending_input = Some(String::from_utf16_lossy(field.text.text()));
                pane.accept_input(index);
            }
        })
    }
}

pub struct JApplet<C> {
    pub root: JRootPane<C>,
    pub root_pane_checking_enabled: bool,
    pub transfer_handler: Option<usize>,
    pub children: Vec<Rc<C>>,
    pub content_children: Vec<Rc<C>>,
    pub layout: Option<usize>,
    pub content_layout: Option<usize>,
    pub changes: EventListenerList<&'static str>,
}
impl<C> JApplet<C> {
    pub fn new(content: Rc<C>, glass: Rc<C>) -> Self {
        Self {
            root: JRootPane::new(content, glass),
            root_pane_checking_enabled: true,
            transfer_handler: None,
            children: vec![],
            content_children: vec![],
            layout: None,
            content_layout: None,
            changes: Default::default(),
        }
    }
    pub fn set_transfer_handler(&mut self, handler: Option<usize>) {
        if self.transfer_handler != handler {
            self.transfer_handler = handler;
            self.changes.fire("transferHandler")
        }
    }
    pub fn set_menu_bar(&mut self, bar: Option<Rc<C>>) {
        self.root.set_menu_bar(bar)
    }
    pub fn add(&mut self, child: Rc<C>, index: Option<usize>) -> bool {
        let children = if self.root_pane_checking_enabled {
            &mut self.content_children
        } else {
            &mut self.children
        };
        let i = index.unwrap_or(children.len());
        if i > children.len() {
            return false;
        }
        children.insert(i, child);
        true
    }
    pub fn remove(&mut self, child: &Rc<C>) -> bool {
        for list in [&mut self.content_children, &mut self.children] {
            if let Some(i) = list.iter().position(|c| Rc::ptr_eq(c, child)) {
                list.remove(i);
                return true;
            }
        }
        false
    }
    pub fn set_layout(&mut self, layout: Option<usize>) {
        if self.root_pane_checking_enabled {
            self.content_layout = layout
        } else {
            self.layout = layout
        }
    }
}
impl<C> RootPaneContainer<C> for JApplet<C> {
    fn root_pane(&self) -> &JRootPane<C> {
        &self.root
    }
    fn root_pane_mut(&mut self) -> &mut JRootPane<C> {
        &mut self.root
    }
}

use crate::{
    desktop::{Frame, JDesktopPane, JInternalFrame},
    panes::{Dimension, JLayeredPane},
};
use std::cell::RefCell;

impl<T: Clone + PartialEq> JOptionPane<T> {
    /// Parent and visible bounds use desktop coordinates. A missing parent
    /// centers the frame in the visible portion of the desktop itself.
    pub fn create_internal_frame(
        &mut self,
        title: String,
        desktop: &mut JDesktopPane,
        preferred: Dimension,
        parent: Option<Rectangle>,
        visible: Rectangle,
    ) -> Frame {
        let area = if visible.width > 0 && visible.height > 0 {
            visible
        } else {
            Rectangle::new(0, 0, desktop.size.width, desktop.size.height)
        };
        let parent = parent.unwrap_or(area);
        let fit = |origin: i32, span: i32, start: i32, len: i32, size: i32| {
            let centered = origin + (span - size) / 2;
            centered.clamp(start, (start + len - size).max(start))
        };
        let mut frame = JInternalFrame::new(title, false, true, false, false);
        frame.bounds = Rectangle::new(
            fit(parent.x, parent.width, area.x, area.width, preferred.width),
            fit(
                parent.y,
                parent.height,
                area.y,
                area.height,
                preferred.height,
            ),
            preferred.width,
            preferred.height,
        );
        frame.component.bounds = frame.bounds;
        frame.component.put_client_property(
            "JInternalFrame.frameType".into(),
            Some("optionDialog".to_owned()),
        );
        frame.component.put_client_property(
            "JInternalFrame.messageType".into(),
            Some(self.message_type as i32),
        );
        let frame = Rc::new(RefCell::new(frame));
        desktop.add_frame(
            frame.clone(),
            JLayeredPane::<RefCell<JInternalFrame>>::MODAL_LAYER,
        );
        let weak = Rc::downgrade(&frame);
        if let Some(old) = self.dialog_listener.take() {
            self.changes.remove(&old)
        }
        let listener = self.changes.add(move |name| {
            if *name == "value"
                && let Some(frame) = weak.upgrade()
                && let Ok(mut f) = frame.try_borrow_mut()
                && f.visible
            {
                let _ = f.set_closed(true);
                f.visible = false
            }
        });
        self.dialog_listener = Some(listener);
        frame
    }
    /// Dispatch queued tasks without keeping a mutable borrow of the pane or
    /// desktop. The host routes input through EventQueue::accepts_input.
    pub fn show_modal_internal_dialog(
        pane: &Rc<RefCell<Self>>,
        desktop: &Rc<RefCell<JDesktopPane>>,
        frame: &Frame,
        queue: &crate::dispatch::EventQueue,
        desktop_id: usize,
        frame_id: usize,
    ) -> i32 {
        struct Restore<'a> {
            desktop: &'a RefCell<JDesktopPane>,
            frame: &'a Frame,
            previous: Option<Frame>,
        }
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                let mut desktop = self.desktop.borrow_mut();
                desktop.remove_frame(self.frame);
                if let Some(previous) = self.previous.as_ref()
                    && desktop.layers.index_of(previous).is_some()
                    && previous.borrow().visible
                {
                    let _ = desktop.activate(previous);
                }
            }
        }
        let previous = desktop.borrow().selected_frame().cloned();
        let _restore = Restore {
            desktop,
            frame,
            previous,
        };
        pane.borrow_mut().prepare_dialog();
        frame.borrow_mut().show();
        let _ = desktop.borrow_mut().activate(frame);
        queue.modal_loop(desktop_id, frame_id, || {
            frame.borrow().visible
                && desktop.borrow().layers.index_of(frame).is_some()
                && matches!(pane.borrow().value, PaneValue::Uninitialized)
        });
        if matches!(pane.borrow().value, PaneValue::Uninitialized) {
            pane.borrow_mut().close()
        }
        pane.borrow().result()
    }
}
