//! JComponent keyboard bindings and traversal of the focused component's ancestors.
use crate::{
    action::{Action, ActionMap, InputMap, KeyStroke},
    controls::JComponent,
    managers::KeyboardManager,
    utilities::SwingUtilities,
};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Condition {
    Focused,
    AncestorOfFocusedComponent,
    InFocusedWindow,
}
const CONDITIONS: [Condition; 3] = [
    Condition::Focused,
    Condition::AncestorOfFocusedComponent,
    Condition::InFocusedWindow,
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyboardActionEvent {
    pub source: usize,
    pub when: i64,
    pub stroke: KeyStroke,
    pub command: Option<String>,
}
#[derive(Clone)]
pub struct KeyboardAction {
    pub command: Option<String>,
    pub listener: Rc<dyn Action<KeyboardActionEvent>>,
}
#[derive(Default)]
pub struct KeyBindings {
    pub inputs: [InputMap<String>; 3],
    pub actions: ActionMap<String, KeyboardAction>,
}
impl JComponent {
    pub fn input_map(&mut self, condition: Condition) -> &mut InputMap<String> {
        &mut self.bindings.inputs[condition as usize]
    }
    pub fn register_keyboard_action(
        &mut self,
        stroke: KeyStroke,
        condition: Condition,
        action: KeyboardAction,
    ) {
        // A registration is local to one condition even when the same key
        // also occurs in an inherited look and feel input map.
        let name = format!("\0keyboard:{condition:?}:{stroke:?}");
        self.input_map(condition).put(stroke, Some(name.clone()));
        self.bindings.actions.put(name, Some(action))
    }
    pub fn unregister_keyboard_action(&mut self, stroke: &KeyStroke) {
        for input in &mut self.bindings.inputs {
            if let Some(name) = input.get(stroke) {
                self.bindings.actions.remove(&name)
            }
            input.remove(stroke)
        }
    }
    pub fn registered_key_strokes(&self) -> Vec<KeyStroke> {
        registered_strokes(|k| {
            Ok::<_, std::convert::Infallible>(self.bindings.inputs[k as usize].all_keys())
        })
        .unwrap()
    }
    fn binding_for_key_stroke(&self, stroke: &KeyStroke) -> Option<(Condition, String)> {
        first_binding(|k| {
            Ok::<_, std::convert::Infallible>(self.bindings.inputs[k as usize].get(stroke))
        })
        .unwrap()
    }
    pub fn condition_for_key_stroke(&self, stroke: &KeyStroke) -> Option<Condition> {
        self.binding_for_key_stroke(stroke).map(|(k, _)| k)
    }
    pub fn action_for_key_stroke(&self, stroke: &KeyStroke) -> Option<KeyboardAction> {
        self.bindings
            .actions
            .get(&self.binding_for_key_stroke(stroke)?.1)
    }
    pub fn reset_keyboard_actions(&mut self) {
        for map in &mut self.bindings.inputs {
            map.clear()
        }
        self.bindings.actions.clear();
    }
    pub fn process_key_binding(
        &self,
        id: usize,
        stroke: &KeyStroke,
        condition: Condition,
        when: i64,
    ) -> bool {
        self.resolve_key_binding(stroke, condition)
            .is_some_and(|binding| binding.invoke(id, stroke, when, |_| false))
    }
    /// Resolve before calling listeners so they can mutate their own component.
    pub fn resolve_key_binding(
        &self,
        stroke: &KeyStroke,
        condition: Condition,
    ) -> Option<KeyBinding> {
        if self.disabled {
            return None;
        }
        let name = self.bindings.inputs[condition as usize].get(stroke)?;
        Some(match self.bindings.actions.get(&name) {
            Some(action) => KeyBinding::Application(action),
            None => KeyBinding::Command(name),
        })
    }
}
pub enum KeyBinding {
    Application(KeyboardAction),
    Command(String),
}
impl KeyBinding {
    pub fn invoke(
        self,
        id: usize,
        stroke: &KeyStroke,
        when: i64,
        ui: impl FnOnce(&str) -> bool,
    ) -> bool {
        let action = match self {
            Self::Application(action) => action,
            Self::Command(name) => return ui(&name),
        };
        SwingUtilities::notify_action(
            action.listener.as_ref(),
            &KeyboardActionEvent {
                source: id,
                when,
                stroke: stroke.clone(),
                command: action.command,
            },
        )
    }
}
impl KeyboardManager {
    /// Replace a component's window registrations after a map or hierarchy change.
    pub fn update_window_bindings(&mut self, window: usize, id: usize, c: Option<&JComponent>) {
        self.unregister_component(window, id);
        if let Some(c) = c {
            for key in c.bindings.inputs[Condition::InFocusedWindow as usize].all_keys() {
                self.register(window, key, id);
            }
        }
    }
    /// The path starts at the focus owner. Each internal frame forms a
    /// window binding scope before traversal continues outside that frame.
    pub fn process_key_bindings<'a>(
        &self,
        window: usize,
        path: &[(usize, bool)],
        stroke: &KeyStroke,
        extended: Option<&KeyStroke>,
        when: i64,
        showing: impl Fn(usize) -> Option<&'a JComponent>,
    ) -> bool {
        self.dispatch_key_bindings(window, path, stroke, extended, |id, condition, key| {
            showing(id).is_some_and(|c| c.process_key_binding(id, key, condition, when))
        })
    }
    pub fn dispatch_key_bindings(
        &self,
        window: usize,
        path: &[(usize, bool)],
        stroke: &KeyStroke,
        extended: Option<&KeyStroke>,
        mut dispatch: impl FnMut(usize, Condition, &KeyStroke) -> bool,
    ) -> bool {
        let extended = extended.filter(|key| *key != stroke);
        let mut send = |id, condition| {
            if condition == Condition::InFocusedWindow {
                self.fire_keyboard_action(
                    id,
                    stroke,
                    extended,
                    |_| true,
                    |item, key| dispatch(item, condition, key),
                )
            } else {
                extended.is_some_and(|key| dispatch(id, condition, key))
                    || dispatch(id, condition, stroke)
            }
        };
        if let Some(&(owner, _)) = path.first()
            && send(owner, Condition::Focused)
        {
            return true;
        }
        for &(id, internal) in path {
            if send(id, Condition::AncestorOfFocusedComponent)
                || (internal && send(id, Condition::InFocusedWindow))
            {
                return true;
            }
        }
        send(window, Condition::InFocusedWindow)
    }
}

impl SwingUtilities {
    pub fn process_key_bindings<'a>(
        &self,
        manager: &KeyboardManager,
        owner: usize,
        stroke: &KeyStroke,
        extended: Option<&KeyStroke>,
        when: i64,
        component: impl Fn(usize) -> Option<&'a JComponent>,
    ) -> bool {
        self.dispatch_key_bindings(manager, owner, stroke, extended, |id, condition, key| {
            component(id).is_some_and(|c| c.process_key_binding(id, key, condition, when))
        })
    }
    pub fn dispatch_key_bindings(
        &self,
        manager: &KeyboardManager,
        owner: usize,
        stroke: &KeyStroke,
        extended: Option<&KeyStroke>,
        mut dispatch: impl FnMut(usize, Condition, &KeyStroke) -> bool,
    ) -> bool {
        use crate::utilities::ContainerKind;
        let mut path = vec![];
        let mut window = None;
        for id in self.ancestors(owner) {
            let node = &self.nodes[&id];
            if node.hidden {
                return false;
            }
            if matches!(node.kind, ContainerKind::Window | ContainerKind::Applet) {
                window = Some(id);
                break;
            }
            path.push((id, node.kind == ContainerKind::InternalFrame))
        }
        let Some(window) = window else { return false };
        manager.dispatch_key_bindings(window, &path, stroke, extended, |id, condition, key| {
            for ancestor in self.ancestors(id) {
                let node = &self.nodes[&ancestor];
                if node.hidden {
                    return false;
                }
                if ancestor == window {
                    return dispatch(id, condition, key);
                }
            }
            false
        })
    }
}

use crate::{
    ButtonEvent, ListenerId,
    action::{ActionPropertyChangeListener, *},
    controls::AbstractButton,
};
use std::cell::RefCell;

#[derive(Default)]
struct ButtonProperties {
    large: Option<usize>,
    small: Option<usize>,
}
impl ButtonProperties {
    fn apply(&mut self, b: &mut AbstractButton, name: &str, value: Option<ActionValue<usize>>) {
        use ActionValue::*;
        match name {
            NAME if !b.hide_action_text => b.set_text(if let Some(Text(v)) = value {
                Some(v)
            } else {
                None
            }),
            "enabled" => b.set_enabled(matches!(value, Some(Bool(true)))),
            MNEMONIC_KEY => b.set_mnemonic(if let Some(Integer(n)) = value { n } else { 0 }),
            DISPLAYED_MNEMONIC_INDEX_KEY => {
                let index = if let Some(Integer(n)) = value {
                    usize::try_from(n).ok()
                } else {
                    None
                };
                if !b.label.set_displayed_mnemonic_index(index) {
                    b.label.set_displayed_mnemonic_index(None);
                }
            }
            SHORT_DESCRIPTION => {
                b.label
                    .component
                    .set_tool_tip_text(if let Some(Text(v)) = value {
                        Some(v)
                    } else {
                        None
                    })
            }
            ACTION_COMMAND_KEY => {
                b.model.borrow_mut().action_command = if let Some(Text(v)) = value {
                    Some(v)
                } else {
                    None
                }
            }
            SMALL_ICON | LARGE_ICON_KEY => {
                let slot = if name == LARGE_ICON_KEY {
                    &mut self.large
                } else {
                    &mut self.small
                };
                *slot = if let Some(Object(id)) = value {
                    Some(id)
                } else {
                    None
                };
                b.label.set_icon(self.large.or(self.small))
            }
            SELECTED_KEY => b
                .model
                .borrow_mut()
                .update_from_action(matches!(value, Some(Bool(true)))),
            _ => (),
        }
    }
}

/// Keep this registration while a button is connected to an Action.
/// Observers hold weak references so a shared Action does not retain buttons.
pub struct ButtonActionBinding {
    properties: ActionPropertyChangeListener<RefCell<AbstractButton>, usize>,
    events: Rc<crate::EventListenerList<ButtonEvent>>,
    id: ListenerId,
}
impl ButtonActionBinding {
    pub fn install(
        button: &Rc<RefCell<AbstractButton>>,
        action: &Rc<RefCell<AbstractAction<usize>>>,
        perform: impl Fn(&ButtonEvent) + 'static,
    ) -> Self {
        let mut props = ButtonProperties::default();
        let mut b = button.borrow_mut();
        let values = action.borrow();
        if b.hide_action_text {
            b.set_text(None)
        }
        for key in [
            MNEMONIC_KEY,
            NAME,
            SHORT_DESCRIPTION,
            SMALL_ICON,
            LARGE_ICON_KEY,
            ACTION_COMMAND_KEY,
            "enabled",
            SELECTED_KEY,
            DISPLAYED_MNEMONIC_INDEX_KEY,
        ] {
            let value = values.value(key);
            if value.is_some() || !matches!(key, SELECTED_KEY | DISPLAYED_MNEMONIC_INDEX_KEY) {
                props.apply(&mut b, key, value)
            }
        }
        let toggle = b.model.borrow().is_toggle();
        let events = b.events.clone();
        drop(values);
        drop(b);
        let props = RefCell::new(props);
        let reflecting = Rc::new(std::cell::Cell::new(false));
        let from_button = reflecting.clone();
        let properties = ActionPropertyChangeListener::install(button, action, move |b, change| {
            if change.name == SELECTED_KEY && from_button.get() {
                return;
            }
            props
                .borrow_mut()
                .apply(&mut b.borrow_mut(), &change.name, change.new_value.clone());
        });
        let source = Rc::downgrade(action);
        let id = events.add(move |e| match e {
            ButtonEvent::Action { .. } => perform(e),
            ButtonEvent::Item(selected) if toggle => {
                if let Some(action) = source.upgrade()
                    && let Ok(mut a) = action.try_borrow_mut()
                    && a.value(SELECTED_KEY).is_some()
                {
                    reflecting.set(true);
                    a.put_value(SELECTED_KEY, Some(ActionValue::Bool(*selected)));
                    reflecting.set(false);
                }
            }
            _ => (),
        });
        Self {
            properties,
            events,
            id,
        }
    }
}
impl Drop for ButtonActionBinding {
    fn drop(&mut self) {
        self.properties.uninstall();
        self.events.remove(&self.id)
    }
}

impl crate::defaults::UIManager {
    /// Attach look and feel inputs below local keys. RTL maps override only
    /// the direction-dependent strokes in the standard map.
    pub fn install_input_map(&mut self, c: &mut JComponent, condition: Condition, name: &str) {
        use crate::defaults::Value;
        let mut input = InputMap::default();
        for key in [
            Some(name.to_owned()),
            c.right_to_left.then(|| format!("{name}.RightToLeft")),
        ]
        .into_iter()
        .flatten()
        {
            if let Some(Value::KeyBindings(bindings)) = self.get(&key) {
                for (stroke, command) in bindings {
                    input.put(stroke, Some(command))
                }
            }
        }
        c.input_map(condition).set_ui_parent(input)
    }
}
impl JComponent {
    pub fn ui_command(&self, stroke: &KeyStroke, condition: Condition) -> Option<String> {
        match self.resolve_key_binding(stroke, condition)? {
            KeyBinding::Command(name) => Some(name),
            KeyBinding::Application(_) => None,
        }
    }
}

/// Track pressed key codes per application context. Typed events have no
/// corresponding release. Auto-repeat presses only register a code once.
pub fn process_key_state(pressed: &mut Vec<i32>, event_id: i32, code: i32) -> bool {
    match event_id {
        400 => true,
        401 => {
            if !pressed.contains(&code) {
                pressed.push(code);
            }
            true
        }
        402 => {
            if let Some(i) = pressed.iter().position(|&v| v == code) {
                pressed.swap_remove(i);
                true
            } else {
                // Windows can deliver Print Screen without a preceding press.
                code == 154
            }
        }
        _ => false,
    }
}
impl crate::internal::SwingContext {
    pub fn should_process_key(&self, key: &KeyStroke) -> bool {
        let id = if key.key_char.is_some() {
            400
        } else if key.on_key_release {
            402
        } else {
            401
        };
        process_key_state(&mut self.pressed_keys.borrow_mut(), id, key.key_code)
    }
}
impl crate::dispatch::EventQueue {
    /// One call per AWT key event, before nesting into ancestor and window maps.
    pub fn dispatch_key_event(
        &self,
        tree: &SwingUtilities,
        manager: &KeyboardManager,
        owner: usize,
        stroke: &KeyStroke,
        extended: Option<&KeyStroke>,
        dispatch: impl FnMut(usize, Condition, &KeyStroke) -> bool,
    ) -> bool {
        if !self.accepts_input(tree, owner) {
            return true;
        }
        self.context.should_process_key(stroke)
            && tree.dispatch_key_bindings(manager, owner, stroke, extended, dispatch)
    }
}

use crate::{
    choice::{ComboEvent, JComboBox},
    text::components::JTextField,
};
/// Shared Action properties used by both text fields and combo boxes.
pub trait CommandSource {
    type Event;
    fn command_events(&self) -> Rc<crate::EventListenerList<Self::Event>>;
    fn action_event(event: &Self::Event) -> bool;
    fn component(&mut self) -> &mut JComponent;
    fn set_enabled(&mut self, value: bool);
    fn set_command(&mut self, command: Option<String>);
    fn update_property(&mut self, key: &str, value: Option<ActionValue<usize>>) {
        if key == "enabled" {
            self.set_enabled(matches!(value, Some(ActionValue::Bool(true))));
            return;
        }
        let text = if let Some(ActionValue::Text(text)) = value {
            Some(text)
        } else {
            None
        };
        match key {
            SHORT_DESCRIPTION => self.component().set_tool_tip_text(text),
            ACTION_COMMAND_KEY => self.set_command(text),
            _ => (),
        }
    }
}
impl CommandSource for JTextField {
    type Event = Vec<u16>;
    fn command_events(&self) -> Rc<crate::EventListenerList<Self::Event>> {
        self.actions.clone()
    }
    fn action_event(_: &Self::Event) -> bool {
        true
    }
    fn component(&mut self) -> &mut JComponent {
        &mut self.text.component
    }
    fn set_enabled(&mut self, value: bool) {
        self.text.set_enabled(value)
    }
    fn set_command(&mut self, command: Option<String>) {
        self.action_command = command.map(|v| v.encode_utf16().collect())
    }
}
impl<T> CommandSource for JComboBox<T> {
    type Event = ComboEvent<T>;
    fn command_events(&self) -> Rc<crate::EventListenerList<Self::Event>> {
        self.events.clone()
    }
    fn action_event(event: &Self::Event) -> bool {
        matches!(event, ComboEvent::Action(_))
    }
    fn component(&mut self) -> &mut JComponent {
        &mut self.component
    }
    fn set_enabled(&mut self, value: bool) {
        self.component.set_enabled(value)
    }
    fn set_command(&mut self, command: Option<String>) {
        self.action_command = command
    }
}
pub const COMMAND_KEYS: [&str; 3] = ["enabled", SHORT_DESCRIPTION, ACTION_COMMAND_KEY];

pub struct CommandActionBinding<C: CommandSource + 'static> {
    properties: ActionPropertyChangeListener<RefCell<C>, usize>,
    events: Rc<crate::EventListenerList<C::Event>>,
    id: ListenerId,
}
impl<C: CommandSource + 'static> CommandActionBinding<C> {
    pub fn install(
        target: &Rc<RefCell<C>>,
        action: &Rc<RefCell<AbstractAction<usize>>>,
        perform: impl Fn(&C::Event) + 'static,
    ) -> Self {
        let events = target.borrow().command_events();
        for name in COMMAND_KEYS {
            let value = action.borrow().value(name);
            target.borrow_mut().update_property(name, value);
        }
        let properties = ActionPropertyChangeListener::install(target, action, |c, change| {
            c.borrow_mut()
                .update_property(&change.name, change.new_value.clone());
        });
        let id = events.add(move |e| {
            if C::action_event(e) {
                perform(e)
            }
        });
        Self {
            events,
            properties,
            id,
        }
    }
}
impl<C: CommandSource + 'static> Drop for CommandActionBinding<C> {
    fn drop(&mut self) {
        self.events.remove(&self.id);
        self.properties.uninstall()
    }
}

impl JTextField {
    pub fn post_action_shared(field: &Rc<RefCell<Self>>) {
        let (events, command) = {
            let f = field.borrow();
            (
                f.actions.clone(),
                f.action_command
                    .clone()
                    .unwrap_or_else(|| f.text.text().to_vec()),
            )
        };
        events.fire(command)
    }
}
impl<T: PartialEq> JComboBox<T> {
    pub fn select_shared(combo: &Rc<RefCell<Self>>, index: Option<usize>) -> bool {
        let (events, old, new) = {
            let mut c = combo.borrow_mut();
            let new = match index {
                Some(i) => match c.model.list().items().get(i) {
                    Some(v) => Some(v.clone()),
                    None => return false,
                },
                None => None,
            };
            let old = c.model.selected().cloned();
            c.model.select(new.clone());
            if c.is_popup_visible() {
                c.popup_index = c.selected_index()
            }
            (c.events.clone(), old, new)
        };
        if old != new {
            if let Some(v) = old {
                events.fire(ComboEvent::Deselected(v))
            }
            if let Some(v) = new {
                events.fire(ComboEvent::Selected(v))
            }
        }
        let command = combo.borrow().action_command.clone();
        events.fire(ComboEvent::Action(command));
        true
    }
}

/// The first input binding shadows later conditions even when there is no
/// corresponding action. The callbacks may dispatch to application maps.
pub fn first_binding<V, E>(
    mut lookup: impl FnMut(Condition) -> Result<Option<V>, E>,
) -> Result<Option<(Condition, V)>, E> {
    for condition in CONDITIONS {
        if let Some(value) = lookup(condition)? {
            return Ok(Some((condition, value)));
        }
    }
    Ok(None)
}
pub fn registered_strokes<K, E>(
    mut keys: impl FnMut(Condition) -> Result<Vec<K>, E>,
) -> Result<Vec<K>, E> {
    let mut out = Vec::new();
    for condition in CONDITIONS {
        out.extend(keys(condition)?);
    }
    Ok(out)
}
pub fn for_each_condition<E>(mut remove: impl FnMut(Condition) -> Result<(), E>) -> Result<(), E> {
    for condition in CONDITIONS {
        remove(condition)?;
    }
    Ok(())
}

/// Public AWT and Action callbacks used by SwingUtilities.notifyAction.
/// Query the event source after delivery, since listeners can change it.
pub trait ActionDelivery {
    type Error;
    type Command;
    fn accepts_sender(&mut self) -> Result<bool, Self::Error>;
    fn command(&mut self) -> Result<Option<Self::Command>, Self::Error>;
    fn is_standin(&self) -> bool;
    fn character_command(&mut self) -> Result<Option<Self::Command>, Self::Error>;
    fn perform(&mut self, command: Option<Self::Command>) -> Result<(), Self::Error>;
    fn update_toggle_source(&mut self) -> Result<(), Self::Error>;
}
pub fn notify_action<D: ActionDelivery>(delivery: &mut D) -> Result<bool, D::Error> {
    if !delivery.accepts_sender()? {
        return Ok(false);
    }
    let command = match delivery.command()? {
        None if !delivery.is_standin() => delivery.character_command()?,
        other => other,
    };
    delivery.perform(command)?;
    delivery.update_toggle_source()?;
    Ok(true)
}

/// Traverse live component parents. AWT containers participate in traversal
/// but have no Swing input map. A callback can reparent the current component.
pub trait KeyRoute {
    type Node: Copy;
    type Error;
    fn is_swing(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn parent(&mut self, node: Self::Node) -> Result<Option<Self::Node>, Self::Error>;
    fn dispatch(&mut self, node: Self::Node, condition: Condition) -> Result<bool, Self::Error>;
}
pub fn route_key<R: KeyRoute>(route: &mut R, mut node: Option<R::Node>) -> Result<bool, R::Error> {
    let mut focused = true;
    while let Some(current) = node {
        if route.is_swing(current)? {
            if focused && route.dispatch(current, Condition::Focused)? {
                return Ok(true);
            }
            focused = false;
            if route.dispatch(current, Condition::AncestorOfFocusedComponent)? {
                return Ok(true);
            }
        }
        node = route.parent(current)?;
    }
    Ok(false)
}

/// Property keys are the same interned strings passed to Action.getValue.
pub const BUTTON_KEYS: [&str; 9] = [
    MNEMONIC_KEY,
    NAME,
    SHORT_DESCRIPTION,
    LARGE_ICON_KEY,
    SMALL_ICON,
    ACTION_COMMAND_KEY,
    "enabled",
    SELECTED_KEY,
    DISPLAYED_MNEMONIC_INDEX_KEY,
];

/// An Action may be supplied by the application. Read each property only
/// when needed so changes made by an earlier setter are visible.
pub trait ButtonActionProperties {
    fn menu_item(&self) -> bool {
        false
    }
    type Object: Copy;
    type Error;
    fn get(&mut self, name: &str) -> Result<Option<Self::Object>, Self::Error>;
    fn integer(&mut self, n: Self::Object) -> Result<i32, Self::Error>;
    fn boolean(&mut self, b: Self::Object) -> Result<bool, Self::Error>;
    fn enabled(&mut self) -> Result<bool, Self::Error>;
    fn hidden(&mut self) -> Result<bool, Self::Error>;
    fn text_length(&mut self) -> Result<i32, Self::Error>;
    fn set_object(&mut self, key: &str, value: Option<Self::Object>) -> Result<(), Self::Error>;
    fn set_number(&mut self, key: &str, value: i32) -> Result<(), Self::Error>;
    fn text_from_action(&mut self, changed: bool) -> Result<(), Self::Error> {
        if self.hidden()? {
            if !changed {
                self.set_object(NAME, None)?;
            }
        } else {
            let name = self.get(NAME)?;
            self.set_object(NAME, name)?;
        }
        Ok(())
    }
    fn configure(
        &mut self,
        changed: Option<&str>,
        toggle: bool,
        icons: bool,
    ) -> Result<(), Self::Error> {
        let apply = |key| changed.is_none() || changed == Some(key);
        if apply(MNEMONIC_KEY) {
            let key = match self.get(MNEMONIC_KEY)? {
                Some(n) => self.integer(n)?,
                None => 0,
            };
            self.set_number(MNEMONIC_KEY, key)?;
        }
        if apply(NAME) {
            self.text_from_action(changed.is_some())?;
        }
        if apply(SHORT_DESCRIPTION) {
            let tip = self.get(SHORT_DESCRIPTION)?;
            self.set_object(SHORT_DESCRIPTION, tip)?;
        }
        if self.menu_item() {
            if apply(SMALL_ICON) {
                let icon = self.get(SMALL_ICON)?;
                self.set_object(SMALL_ICON, icon)?;
            }
        } else if icons && (apply(SMALL_ICON) || apply(LARGE_ICON_KEY)) {
            match self.get(LARGE_ICON_KEY)? {
                Some(large) if changed != Some(SMALL_ICON) => {
                    self.set_object(SMALL_ICON, Some(large))?
                }
                Some(_) => (),
                None => {
                    let icon = self.get(SMALL_ICON)?;
                    self.set_object(SMALL_ICON, icon)?;
                }
            }
        }
        if apply(ACTION_COMMAND_KEY) {
            let command = self.get(ACTION_COMMAND_KEY)?;
            self.set_object(ACTION_COMMAND_KEY, command)?;
        }
        if apply("enabled") {
            let enabled = self.enabled()?;
            self.set_number("enabled", i32::from(enabled))?;
        }
        if apply(SELECTED_KEY)
            && let Some(value) = self.get(SELECTED_KEY)?
            && toggle
        {
            let selected = self.boolean(value)?;
            self.set_number(SELECTED_KEY, i32::from(selected))?;
        }
        if apply(DISPLAYED_MNEMONIC_INDEX_KEY) {
            let index = match self.get(DISPLAYED_MNEMONIC_INDEX_KEY)? {
                Some(index) => {
                    let i = self.integer(index)?;
                    if i >= self.text_length()? { -1 } else { i }
                }
                None if changed.is_some() => -1,
                None => return Ok(()),
            };
            self.set_number(DISPLAYED_MNEMONIC_INDEX_KEY, index)?;
        }
        Ok(())
    }
}

pub trait ButtonActionLink {
    type Node: Copy;
    type Error;
    fn action(&mut self) -> Result<Option<Self::Node>, Self::Error>;
    fn equals(&mut self, old: Self::Node, new: Option<Self::Node>) -> Result<bool, Self::Error>;
    fn store_action(&mut self, action: Option<Self::Node>) -> Result<(), Self::Error>;
    fn disconnect(&mut self, old: Self::Node) -> Result<(), Self::Error>;
    fn configure_button(&mut self, action: Option<Self::Node>) -> Result<(), Self::Error>;
    fn listens(&mut self, action: Self::Node) -> Result<bool, Self::Error>;
    fn register(&mut self, action: Self::Node) -> Result<(), Self::Error>;
    fn subscribe(&mut self, action: Self::Node) -> Result<(), Self::Error>;
    fn notify(
        &mut self,
        old: Option<Self::Node>,
        new: Option<Self::Node>,
    ) -> Result<(), Self::Error>;
    fn replace(&mut self, next: Option<Self::Node>) -> Result<(), Self::Error> {
        let old = self.action()?;
        if let Some(action) = old
            && self.equals(action, next)?
        {
            return Ok(());
        }
        self.store_action(next)?;
        if let Some(action) = old {
            self.disconnect(action)?;
        }
        let current = self.action()?;
        self.configure_button(current)?;
        if let Some(action) = self.action()? {
            if !self.listens(action)? {
                self.register(action)?;
            }
            self.subscribe(action)?;
        }
        let current = self.action()?;
        self.notify(old, current)
    }
}
/// Only an action which defines SELECTED_KEY participates in toggle updates.
pub fn sync_action_selection<H, V, E>(
    host: &mut H,
    read: impl FnOnce(&mut H) -> Result<Option<V>, E>,
    selected: impl FnOnce(&mut H) -> Result<bool, E>,
    boolean: impl FnOnce(&mut H, V) -> Result<bool, E>,
    write: impl FnOnce(&mut H, bool) -> Result<(), E>,
) -> Result<(), E> {
    if let Some(value) = read(host)? {
        let checked = selected(host)?;
        if checked != boolean(host, value)? {
            write(host, checked)?;
        }
    }
    Ok(())
}

/// All callbacks may run application code. Read the current pressed keys
/// after listeners return and publish changes before entering the action.
pub trait KeyEventRuntime {
    type Error;
    fn notify_listeners(&mut self) -> Result<(), Self::Error>;
    fn consumed(&mut self) -> Result<bool, Self::Error>;
    fn component_key(&mut self) -> Result<(), Self::Error>;
    fn key(&mut self) -> Result<(i32, i32), Self::Error>;
    fn pressed_keys(&mut self) -> Result<Vec<i32>, Self::Error>;
    fn replace_pressed_keys(&mut self, codes: Vec<i32>) -> Result<(), Self::Error>;
    fn process_bindings(&mut self) -> Result<bool, Self::Error>;
    fn consume(&mut self) -> Result<(), Self::Error>;

    fn process_key_event(&mut self) -> Result<(), Self::Error> {
        self.notify_listeners()?;
        if !self.consumed()? {
            self.component_key()?;
        }
        // A consumed press still pairs with its eventual release.
        let (id, code) = self.key()?;
        let mut pressed = self.pressed_keys()?;
        let before = pressed.len();
        let process = process_key_state(&mut pressed, id, code);
        if before != pressed.len() {
            self.replace_pressed_keys(pressed)?;
        }
        if process && !self.consumed()? && self.process_bindings()? {
            self.consume()?;
        }
        Ok(())
    }
}
