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
