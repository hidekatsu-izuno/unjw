use super::EventListenerList;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ButtonState {
    pub armed: bool,
    pub pressed: bool,
    pub enabled: bool,
    pub selected: bool,
    pub rollover: bool,
    pub mnemonic: i32,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ButtonEvent {
    Change(ButtonState),
    Item(bool),
    Action {
        command: Option<String>,
        when: i64,
        modifiers: i32,
    },
}

pub struct DefaultButtonModel {
    state: ButtonState,
    toggle: bool,
    pub action_command: Option<String>,
    pub events: EventListenerList<ButtonEvent>,
}
impl Default for DefaultButtonModel {
    fn default() -> Self {
        Self {
            state: ButtonState {
                enabled: true,
                pressed: false,
                selected: false,
                armed: false,
                rollover: false,
                mnemonic: 0,
            },
            toggle: false,
            action_command: None,
            events: Default::default(),
        }
    }
}
impl DefaultButtonModel {
    pub fn toggle() -> Self {
        Self {
            toggle: true,
            ..Self::default()
        }
    }
    pub fn state(&self) -> ButtonState {
        self.state
    }
    fn change(&self) {
        self.events.fire(ButtonEvent::Change(self.state));
    }
    pub fn set_armed(&mut self, armed: bool) {
        if self.state.enabled && self.state.armed != armed {
            self.state.armed = armed;
            self.change();
        }
    }
    pub fn set_rollover(&mut self, rollover: bool) {
        if self.state.enabled && self.state.rollover != rollover {
            self.state.rollover = rollover;
            self.change();
        }
    }
    pub fn set_mnemonic(&mut self, mnemonic: i32) {
        if self.state.mnemonic != mnemonic {
            self.state.mnemonic = mnemonic;
            self.change();
        }
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        if self.state.enabled == enabled {
            return;
        }
        self.state.enabled = enabled;
        if !enabled {
            self.state.armed = false;
            self.state.pressed = false;
        }
        self.change();
    }
    pub fn set_selected(&mut self, selected: bool) {
        if self.state.selected == selected {
            return;
        }
        self.state.selected = selected;
        if self.toggle {
            self.change();
        }
        self.events.fire(ButtonEvent::Item(selected));
        if !self.toggle {
            self.change();
        }
    }
    pub fn set_pressed(&mut self, pressed: bool, when: i64, modifiers: i32) {
        if !self.state.enabled || self.state.pressed == pressed {
            return;
        }
        let activate = !pressed && self.state.armed;
        if activate && self.toggle {
            self.set_selected(!self.state.selected);
        }
        self.state.pressed = pressed;
        // JToggleButton and DefaultButtonModel dispatch in different orders.
        if self.toggle {
            self.change();
        }
        if activate {
            self.events.fire(ButtonEvent::Action {
                command: self.action_command.clone(),
                when,
                modifiers,
            });
        }
        if !self.toggle {
            self.change();
        }
    }
}
