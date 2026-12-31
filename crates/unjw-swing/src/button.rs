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

/// State mask exposed by the Swing ButtonModel. Preserve any private bits
/// stored by subclasses while applying the same updates as the Rust API.
impl ButtonState {
    pub fn from_mask(mask: i32, mnemonic: i32) -> Self {
        Self {
            armed: mask & 1 != 0,
            selected: mask & 2 != 0,
            pressed: mask & 4 != 0,
            enabled: mask & 8 != 0,
            rollover: mask & 16 != 0,
            mnemonic,
        }
    }
    pub fn mask(self) -> i32 {
        i32::from(self.armed)
            | i32::from(self.selected) << 1
            | i32::from(self.pressed) << 2
            | i32::from(self.enabled) << 3
            | i32::from(self.rollover) << 4
    }
}

/// On an armed toggle release, first return a request for a virtual
/// setSelected call. The caller re-reads the state after that callback.
pub fn update_button(
    mask: i32,
    mnemonic: i32,
    property: i32,
    value: i32,
    toggle: i32,
) -> (i32, i32, i32) {
    let old = ButtonState::from_mask(mask, mnemonic);
    let mut model = DefaultButtonModel {
        state: old,
        ..DefaultButtonModel::default()
    };
    let yes = value != 0;
    match property {
        1 => model.set_armed(yes),
        2 => model.set_selected(yes),
        4 => {
            if toggle != 0 && !yes && old.enabled && old.armed && old.pressed {
                return (mask, mnemonic, if old.selected { 4 } else { 5 });
            }
            model.set_pressed(yes, 0, 0);
        }
        8 => model.set_enabled(yes),
        16 => model.set_rollover(yes),
        32 => model.set_mnemonic(value),
        _ => return (mask, mnemonic, 0),
    }
    let state = model.state();
    let event = if state == old {
        0
    } else if property == 2 {
        2
    } else if property == 4 && !yes && state.armed {
        3
    } else {
        1
    };
    ((mask & !31) | state.mask(), state.mnemonic, event)
}
