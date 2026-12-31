use super::EventListenerList;
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

type ButtonRef = Rc<RefCell<DefaultButtonModel>>;
#[derive(Default)]
pub(crate) struct GroupSelection(RefCell<Option<ButtonRef>>);
impl GroupSelection {
    pub fn selection(&self) -> Option<ButtonRef> {
        self.0.borrow().clone()
    }
    pub fn clear(&self) -> Option<ButtonRef> {
        self.0.take()
    }
    pub fn select(&self, model: &ButtonRef) {
        if self.selection().is_some_and(|old| Rc::ptr_eq(model, &old)) {
            return;
        }
        let previous = self.0.replace(Some(model.clone()));
        if let Some(old) = previous {
            old.borrow_mut().set_selected(false)
        }
    }
}
struct GroupMembership {
    group: Weak<GroupSelection>,
    model: Weak<RefCell<DefaultButtonModel>>,
}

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
    membership: Option<GroupMembership>,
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
            membership: None,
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
        self.set_navigation_armed(armed, false);
    }
    pub fn set_navigation_armed(&mut self, armed: bool, allow_disabled: bool) {
        if (self.state.enabled || allow_disabled) && self.state.armed != armed {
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
    pub(crate) fn set_group(&mut self, group: Option<&Rc<GroupSelection>>, model: &ButtonRef) {
        self.membership = group.map(|group| GroupMembership {
            group: Rc::downgrade(group),
            model: Rc::downgrade(model),
        });
    }
    pub(crate) fn update_from_action(&mut self, selected: bool) {
        if !self.toggle || self.state.selected == selected {
            return;
        }
        if !selected
            && let Some(m) = &self.membership
            && let Some(group) = m.group.upgrade()
            && group
                .selection()
                .is_some_and(|old| Weak::ptr_eq(&Rc::downgrade(&old), &m.model))
        {
            group.clear();
        }
        self.set_selected(selected)
    }
    pub fn is_toggle(&self) -> bool {
        self.toggle
    }
    pub fn set_selected(&mut self, mut selected: bool) {
        if self.toggle
            && let Some(member) = &self.membership
            && let (Some(group), Some(model)) = (member.group.upgrade(), member.model.upgrade())
        {
            if selected {
                group.select(&model)
            }
            selected = group
                .selection()
                .is_some_and(|current| Rc::ptr_eq(&current, &model))
        }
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
        1 => model.set_navigation_armed(yes, toggle == 2),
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

pub trait ButtonModel {
    fn state(&self) -> ButtonState;
    fn set_armed(&mut self, value: bool);
    fn set_selected(&mut self, value: bool);
    fn set_enabled(&mut self, value: bool);
    fn set_pressed(&mut self, value: bool, when: i64, modifiers: i32);
    fn set_rollover(&mut self, value: bool);
    fn set_mnemonic(&mut self, key: i32);
    fn set_action_command(&mut self, command: Option<String>);
    fn action_command(&self) -> Option<&str>;
    fn listeners(&self) -> &EventListenerList<ButtonEvent>;
    fn is_armed(&self) -> bool {
        self.state().armed
    }
    fn is_selected(&self) -> bool {
        self.state().selected
    }
    fn is_enabled(&self) -> bool {
        self.state().enabled
    }
    fn is_pressed(&self) -> bool {
        self.state().pressed
    }
    fn is_rollover(&self) -> bool {
        self.state().rollover
    }
    fn mnemonic(&self) -> i32 {
        self.state().mnemonic
    }
}
impl ButtonModel for DefaultButtonModel {
    fn state(&self) -> ButtonState {
        self.state
    }
    fn set_armed(&mut self, value: bool) {
        self.set_armed(value)
    }
    fn set_selected(&mut self, value: bool) {
        self.set_selected(value)
    }
    fn set_enabled(&mut self, value: bool) {
        self.set_enabled(value)
    }
    fn set_pressed(&mut self, value: bool, when: i64, modifiers: i32) {
        self.set_pressed(value, when, modifiers)
    }
    fn set_rollover(&mut self, value: bool) {
        self.set_rollover(value)
    }
    fn set_mnemonic(&mut self, key: i32) {
        self.set_mnemonic(key)
    }
    fn set_action_command(&mut self, command: Option<String>) {
        self.action_command = command
    }
    fn action_command(&self) -> Option<&str> {
        self.action_command.as_deref()
    }
    fn listeners(&self) -> &EventListenerList<ButtonEvent> {
        &self.events
    }
}

#[test]
fn disabled_navigation_never_enables_a_click() {
    let mut m = DefaultButtonModel::default();
    m.set_enabled(false);
    m.set_armed(true);
    assert!(!m.state().armed);
    m.set_navigation_armed(true, true);
    m.set_pressed(true, 1, 0);
    assert!(m.state().armed && !m.state().pressed && !m.state().enabled);
    m.set_navigation_armed(false, true);
    assert!(!m.state().armed);
}
