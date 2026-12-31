//! Actions and parent-linked input and action maps.
use crate::EventListenerList;
use std::{cell::RefCell, rc::Rc};
pub const DEFAULT: &str = "Default";
pub const NAME: &str = "Name";
pub const SHORT_DESCRIPTION: &str = "ShortDescription";
pub const LONG_DESCRIPTION: &str = "LongDescription";
pub const SMALL_ICON: &str = "SmallIcon";
pub const ACTION_COMMAND_KEY: &str = "ActionCommandKey";
pub const ACCELERATOR_KEY: &str = "AcceleratorKey";
pub const MNEMONIC_KEY: &str = "MnemonicKey";
pub const SELECTED_KEY: &str = "SwingSelectedKey";
pub const DISPLAYED_MNEMONIC_INDEX_KEY: &str = "SwingDisplayedMnemonicIndexKey";
pub const LARGE_ICON_KEY: &str = "SwingLargeIconKey";

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeyStroke {
    pub key_char: Option<u16>,
    pub key_code: i32,
    pub modifiers: i32,
    pub on_key_release: bool,
}
impl KeyStroke {
    fn normalize_modifiers(mut mask: i32) -> i32 {
        // AWT accepts only the extended mouse button masks for keystrokes.
        mask &= 0x3fef;
        for (legacy, down) in [(1, 64), (2, 128), (4, 256), (8, 512), (32, 8192)] {
            if mask & (legacy | down) != 0 {
                mask |= legacy | down
            }
        }
        mask
    }
    pub fn for_event(id: i32, key_char: u16, key_code: i32, modifiers: i32) -> Option<Self> {
        match id {
            400 => Some(Self::typed(key_char, modifiers)),
            401 | 402 => Some(Self::pressed(key_code, modifiers, id == 402)),
            _ => None,
        }
    }
    pub fn typed(key_char: u16, modifiers: i32) -> Self {
        Self {
            key_char: Some(key_char),
            key_code: 0,
            modifiers: Self::normalize_modifiers(modifiers),
            on_key_release: false,
        }
    }
    pub fn pressed(key_code: i32, modifiers: i32, on_key_release: bool) -> Self {
        Self {
            key_char: None,
            key_code,
            modifiers: Self::normalize_modifiers(modifiers),
            on_key_release,
        }
    }
}
#[derive(Clone)]
pub struct ArrayTable<K, V>(Vec<(K, V)>);
impl<K, V> Default for ArrayTable<K, V> {
    fn default() -> Self {
        Self(vec![])
    }
}
impl<K, V> ArrayTable<K, V> {
    /// Import a snapshot whose keys are already distinct according to the caller.
    pub fn from_unique_pairs(pairs: Vec<(K, V)>) -> Self {
        Self(pairs)
    }
    pub fn pairs(&self) -> impl Iterator<Item = &(K, V)> {
        self.0.iter()
    }
    /// Equality may dispatch to an application-defined Object.equals.
    pub fn try_index<E>(
        &self,
        key: &K,
        mut equal: impl FnMut(&K, &K) -> Result<bool, E>,
    ) -> Result<Option<usize>, E> {
        for (i, (stored, _)) in self.0.iter().enumerate() {
            if equal(stored, key)? {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }
    pub fn update_at(&mut self, index: Option<usize>, key: K, value: Option<V>) -> Option<V> {
        match (index, value) {
            (Some(i), Some(value)) => Some(std::mem::replace(&mut self.0[i].1, value)),
            (Some(i), None) => Some(self.0.remove(i).1),
            (None, Some(value)) => {
                self.0.push((key, value));
                None
            }
            (None, None) => None,
        }
    }
}
impl<K: PartialEq, V> ArrayTable<K, V> {
    pub fn size(&self) -> usize {
        self.0.len()
    }
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.0.iter().map(|(k, _)| k)
    }
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }
    pub fn get(&self, key: &K) -> Option<&V> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        let index = self.0.iter().position(|(k, _)| k == &key);
        self.update_at(index, key, Some(value))
    }
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let i = self.0.iter().position(|(k, _)| k == key)?;
        Some(self.0.remove(i).1)
    }
    pub fn clear(&mut self) {
        self.0.clear()
    }
}
/// Local keys shadow equal keys inherited from the parent. Guest equality
/// can invoke an application override and propagate its exception.
pub fn merge_map_keys<K, E>(
    mut local: Vec<K>,
    inherited: Vec<K>,
    mut equals: impl FnMut(&K, &K) -> Result<bool, E>,
) -> Result<Vec<K>, E> {
    'parent: for key in inherited {
        for existing in &local {
            if equals(existing, &key)? {
                continue 'parent;
            }
        }
        local.push(key);
    }
    Ok(local)
}
/// Locate the link between application bindings and look-and-feel bindings.
/// An explicitly installed UI parent need not implement UIResource.
pub fn ui_parent_link<M, E>(
    mut current: M,
    mut parent: impl FnMut(&M) -> Result<(Option<M>, bool), E>,
) -> Result<(M, Option<M>), E> {
    loop {
        let (next, installed) = parent(&current)?;
        match next {
            Some(next) if !installed => current = next,
            other => return Ok((current, other)),
        }
    }
}
pub struct ActionMap<K, V> {
    values: ArrayTable<K, V>,
    parent: Option<Rc<RefCell<Self>>>,
    ui_resource: bool,
    ui_parent: bool,
}
pub type InputMap<V> = ActionMap<KeyStroke, V>;
impl<K, V> Default for ActionMap<K, V> {
    fn default() -> Self {
        Self {
            values: Default::default(),
            ui_resource: false,
            ui_parent: false,
            parent: None,
        }
    }
}
impl<K: PartialEq + Clone, V: Clone> ActionMap<K, V> {
    pub(crate) fn set_ui_parent(&mut self, mut input: Self) {
        input.ui_resource = true;
        self.replace_ui_parent((input.size() > 0).then(|| Rc::new(RefCell::new(input))));
    }
    pub fn ui_resource() -> Self {
        Self {
            ui_resource: true,
            ..Default::default()
        }
    }
    fn parent_link(&self) -> (Option<Rc<RefCell<Self>>>, bool) {
        (
            self.parent.clone(),
            self.ui_parent || self.parent.as_ref().is_some_and(|p| p.borrow().ui_resource),
        )
    }
    fn ui_link(&self) -> (Option<Rc<RefCell<Self>>>, Option<Rc<RefCell<Self>>>) {
        let (parent, installed) = self.parent_link();
        if installed || parent.is_none() {
            return (None, parent);
        }
        let (last, ui) = ui_parent_link(parent.unwrap(), |p| {
            Ok::<_, std::convert::Infallible>(p.borrow().parent_link())
        })
        .unwrap();
        (Some(last), ui)
    }
    pub fn ui_parent(&self) -> Option<Rc<RefCell<Self>>> {
        self.ui_link().1
    }
    pub fn replace_ui_parent(&mut self, input: Option<Rc<RefCell<Self>>>) {
        let install = |map: &mut Self| {
            map.ui_parent = input.is_some();
            map.parent = input;
        };
        if let Some(last) = self.ui_link().0 {
            install(&mut last.borrow_mut())
        } else {
            install(self)
        }
    }
    pub fn set_parent(&mut self, parent: Option<Rc<RefCell<Self>>>) {
        self.ui_parent = false;
        self.parent = parent
    }
    pub fn parent(&self) -> Option<Rc<RefCell<Self>>> {
        self.parent.clone()
    }
    pub fn put(&mut self, key: K, value: Option<V>) {
        if let Some(v) = value {
            self.values.put(key, v);
        } else {
            self.remove(&key);
        }
    }
    pub fn get(&self, key: &K) -> Option<V> {
        self.values
            .get(key)
            .cloned()
            .or_else(|| self.parent.as_ref()?.borrow().get(key))
    }
    pub fn remove(&mut self, key: &K) {
        self.values.remove(key);
    }
    pub fn clear(&mut self) {
        self.values.clear()
    }
    pub fn keys(&self) -> Vec<K> {
        self.values.keys().cloned().collect()
    }
    pub fn size(&self) -> usize {
        self.values.size()
    }
    pub fn all_keys(&self) -> Vec<K> {
        let Some(parent) = &self.parent else {
            return self.keys();
        };
        merge_map_keys(self.keys(), parent.borrow().all_keys(), |a, b| {
            Ok::<_, std::convert::Infallible>(a == b)
        })
        .unwrap()
    }
}
pub struct ComponentInputMap<C, V> {
    component: Rc<C>,
    map: Rc<RefCell<InputMap<V>>>,
    parent: Option<Rc<RefCell<Self>>>,
    pub changes: EventListenerList<()>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct DifferentComponent;
impl<C, V: Clone> ComponentInputMap<C, V> {
    pub fn new(component: Rc<C>) -> Self {
        Self {
            component,
            map: Rc::default(),
            parent: None,
            changes: Default::default(),
        }
    }
    pub fn component(&self) -> &Rc<C> {
        &self.component
    }
    pub fn parent(&self) -> Option<Rc<RefCell<Self>>> {
        self.parent.clone()
    }
    pub fn set_parent(
        &mut self,
        parent: Option<Rc<RefCell<Self>>>,
    ) -> Result<(), DifferentComponent> {
        if let Some(p) = &parent {
            if !Rc::ptr_eq(&self.component, &p.borrow().component) {
                return Err(DifferentComponent);
            }
            if self.parent.as_ref().is_some_and(|old| Rc::ptr_eq(old, p)) {
                return Ok(());
            }
        } else if self.parent.is_none() {
            return Ok(());
        }
        self.map
            .borrow_mut()
            .set_parent(parent.as_ref().map(|p| p.borrow().map.clone()));
        self.parent = parent;
        self.changes.fire(());
        Ok(())
    }
    pub fn put(&mut self, key: KeyStroke, value: Option<V>) {
        self.map.borrow_mut().put(key, value);
        self.changes.fire(())
    }
    pub fn remove(&mut self, key: &KeyStroke) {
        self.map.borrow_mut().remove(key);
        self.changes.fire(())
    }
    pub fn get(&self, key: &KeyStroke) -> Option<V> {
        self.map.borrow().get(key)
    }
    pub fn keys(&self) -> Vec<KeyStroke> {
        self.map.borrow().keys()
    }
    pub fn all_keys(&self) -> Vec<KeyStroke> {
        self.map.borrow().all_keys()
    }
    pub fn size(&self) -> usize {
        self.map.borrow().size()
    }
    pub fn clear(&mut self) {
        if self.size() > 0 {
            self.map.borrow_mut().clear();
            self.changes.fire(())
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum ActionValue<T> {
    Bool(bool),
    Text(String),
    Integer(i32),
    Key(KeyStroke),
    Object(T),
}
#[derive(Clone, Debug)]
pub struct PropertyChange<T> {
    pub name: String,
    pub old_value: Option<T>,
    pub new_value: Option<T>,
}
pub trait Action<E> {
    fn accept(&self, _event: &E) -> bool {
        self.is_enabled()
    }
    fn action_performed(&self, event: &E);
    fn is_enabled(&self) -> bool;
}
pub struct AbstractAction<T> {
    enabled: bool,
    values: ArrayTable<String, ActionValue<T>>,
    has_properties: bool,
    pub changes: Rc<EventListenerList<PropertyChange<ActionValue<T>>>>,
}
impl<T: Clone> Clone for AbstractAction<T> {
    fn clone(&self) -> Self {
        // Java clones the value table but shares an existing change support object.
        Self {
            enabled: self.enabled,
            values: self.values.clone(),
            has_properties: self.has_properties,
            changes: if self.changes.0.borrow().is_empty() {
                Rc::default()
            } else {
                self.changes.clone()
            },
        }
    }
}
impl<T> Default for AbstractAction<T> {
    fn default() -> Self {
        Self {
            enabled: true,
            has_properties: false,
            values: Default::default(),
            changes: Default::default(),
        }
    }
}
impl<T: PartialEq + Clone> AbstractAction<T> {
    pub fn new(name: Option<String>, icon: Option<T>) -> Self {
        let mut action = Self::default();
        if let Some(name) = name {
            action.put_value(NAME, Some(ActionValue::Text(name)));
        }
        if let Some(icon) = icon {
            action.put_value(SMALL_ICON, Some(ActionValue::Object(icon)));
        }
        action
    }
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        self.put_value("enabled", Some(ActionValue::Bool(enabled)))
    }
    pub fn keys(&self) -> Vec<String> {
        self.values.keys().cloned().collect()
    }
    /// Java returns null until the first ordinary property is assigned.
    pub fn property_keys(&self) -> Option<Vec<String>> {
        self.has_properties.then(|| self.keys())
    }
    pub fn value(&self, key: &str) -> Option<ActionValue<T>> {
        if key == "enabled" {
            Some(ActionValue::Bool(self.enabled))
        } else {
            self.values.get(&key.to_owned()).cloned()
        }
    }
    pub fn put_value(&mut self, key: &str, mut value: Option<ActionValue<T>>) {
        let name = key.to_owned();
        self.has_properties |= key != "enabled";
        let old = if key == "enabled" {
            let previous = self.enabled;
            self.enabled = matches!(value, Some(ActionValue::Bool(true)));
            value = Some(ActionValue::Bool(self.enabled));
            Some(ActionValue::Bool(previous))
        } else if let Some(v) = value.clone() {
            self.values.put(name.clone(), v)
        } else {
            self.values.remove(&name)
        };
        if old.is_none() || old != value {
            self.changes.fire_property(PropertyChange {
                name,
                old_value: old,
                new_value: value,
            });
        }
    }
}

pub struct ActionPropertyChangeListener<C, T> {
    target: std::rc::Weak<C>,
    action: std::rc::Weak<RefCell<AbstractAction<T>>>,
    id: crate::ListenerId,
}
impl<C: 'static, T: 'static> ActionPropertyChangeListener<C, T> {
    pub fn install(
        target: &Rc<C>,
        action: &Rc<RefCell<AbstractAction<T>>>,
        notify: impl Fn(&C, &PropertyChange<ActionValue<T>>) + 'static,
    ) -> Self {
        let target = Rc::downgrade(target);
        let weak = target.clone();
        let id = action.borrow().changes.add(move |e| {
            if let Some(c) = weak.upgrade() {
                notify(&c, e)
            }
        });
        Self {
            target,
            action: Rc::downgrade(action),
            id,
        }
    }
    pub fn target(&self) -> Option<Rc<C>> {
        self.target.upgrade()
    }
    pub fn action(&self) -> Option<Rc<RefCell<AbstractAction<T>>>> {
        self.action.upgrade()
    }
    pub fn uninstall(&self) {
        if let Some(a) = self.action() {
            a.borrow().changes.remove(&self.id)
        }
    }
}

impl KeyStroke {
    pub fn parse(input: &str) -> Option<Self> {
        let mut words = input.split(' ').filter(|s| !s.is_empty());
        let key = words.next_back()?;
        let (mut modifiers, mut released, mut typed, mut mode) = (0, false, false, false);
        for word in words {
            if mode {
                return None;
            }
            match word {
                "ctrl" | "control" => modifiers |= 2 | 128,
                "shift" => modifiers |= 1 | 64,
                "alt" => modifiers |= 8 | 512,
                "meta" => modifiers |= 4 | 256,
                "altGraph" => modifiers |= 32 | 8192,
                "button1" => modifiers |= 1024,
                "button2" => modifiers |= 2048,
                "button3" => modifiers |= 4096,
                "released" => {
                    released = true;
                    mode = true
                }
                "pressed" => mode = true,
                "typed" => {
                    typed = true;
                    mode = true
                }
                _ => return None,
            }
        }
        if typed {
            let mut units = key.encode_utf16();
            let unit = units.next()?;
            return units.next().is_none().then(|| Self::typed(unit, modifiers));
        }
        let code = match key {
            "BACK_SPACE" => 8,
            "TAB" => 9,
            "ENTER" => 10,
            "ESCAPE" => 27,
            "SPACE" => 32,
            "PAGE_UP" => 33,
            "PAGE_DOWN" => 34,
            "END" => 35,
            "HOME" => 36,
            "LEFT" => 37,
            "UP" => 38,
            "RIGHT" => 39,
            "DOWN" => 40,
            "SLASH" => 47,
            "BACK_SLASH" => 92,
            "ADD" => 107,
            "SUBTRACT" => 109,
            "DELETE" => 127,
            "INSERT" => 155,
            "PRINTSCREEN" => 154,
            "PAUSE" => 19,
            "CAPS_LOCK" => 20,
            "SHIFT" => 16,
            "CONTROL" => 17,
            "ALT" => 18,
            "META" => 157,
            "ALT_GRAPH" => 65406,
            "COMMA" => 44,
            "MINUS" => 45,
            "PERIOD" => 46,
            "SEMICOLON" => 59,
            "EQUALS" => 61,
            "OPEN_BRACKET" => 91,
            "CLOSE_BRACKET" => 93,
            "MULTIPLY" => 106,
            "SEPARATOR" => 108,
            "DECIMAL" => 110,
            "DIVIDE" => 111,
            "NUM_LOCK" => 144,
            "SCROLL_LOCK" => 145,
            "BACK_QUOTE" => 192,
            "QUOTE" => 222,
            _ if key.starts_with("NUMPAD")
                && key.len() == 7
                && key.as_bytes()[6].is_ascii_digit() =>
            {
                96 + i32::from(key.as_bytes()[6] - b'0')
            }
            "KP_UP" => 224,
            "KP_DOWN" => 225,
            "KP_LEFT" => 226,
            "KP_RIGHT" => 227,
            "CONTEXT_MENU" => 525,
            "CUT" => 65489,
            "COPY" => 65485,
            "PASTE" => 65487,
            _ if matches!(key.as_bytes(), [b'0'..=b'9' | b'A'..=b'Z']) => {
                i32::from(key.as_bytes()[0])
            }
            _ => {
                let digits = key.strip_prefix('F')?;
                if !matches!(
                    digits.as_bytes(),
                    [b'1'..=b'9'] | [b'1'..=b'2', b'0'..=b'9']
                ) {
                    return None;
                }
                let n = digits.parse::<i32>().ok()?;
                match n {
                    1..=12 => 111 + n,
                    13..=24 => 61440 + n - 13,
                    _ => return None,
                }
            }
        };
        Some(Self::pressed(code, modifiers, released))
    }
}
