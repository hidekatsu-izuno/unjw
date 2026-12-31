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
    pub fn typed(key_char: u16, modifiers: i32) -> Self {
        Self {
            key_char: Some(key_char),
            key_code: 0,
            modifiers,
            on_key_release: false,
        }
    }
    pub fn pressed(key_code: i32, modifiers: i32, on_key_release: bool) -> Self {
        Self {
            key_char: None,
            key_code,
            modifiers,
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
        if let Some((_, v)) = self.0.iter_mut().find(|(k, _)| k == &key) {
            return Some(std::mem::replace(v, value));
        }
        self.0.push((key, value));
        None
    }
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let i = self.0.iter().position(|(k, _)| k == key)?;
        Some(self.0.remove(i).1)
    }
    pub fn clear(&mut self) {
        self.0.clear()
    }
}
pub struct ActionMap<K, V> {
    values: ArrayTable<K, V>,
    parent: Option<Rc<RefCell<Self>>>,
}
pub type InputMap<V> = ActionMap<KeyStroke, V>;
impl<K, V> Default for ActionMap<K, V> {
    fn default() -> Self {
        Self {
            values: Default::default(),
            parent: None,
        }
    }
}
impl<K: PartialEq + Clone, V: Clone> ActionMap<K, V> {
    pub fn set_parent(&mut self, parent: Option<Rc<RefCell<Self>>>) {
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
        let mut result = self.keys();
        if let Some(parent) = &self.parent {
            for k in parent.borrow().all_keys() {
                if !result.contains(&k) {
                    result.push(k);
                }
            }
        }
        result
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
    fn action_performed(&self, event: &E);
    fn is_enabled(&self) -> bool;
}
pub struct AbstractAction<T> {
    enabled: bool,
    values: ArrayTable<String, ActionValue<T>>,
    pub changes: EventListenerList<PropertyChange<ActionValue<T>>>,
}
impl<T> Default for AbstractAction<T> {
    fn default() -> Self {
        Self {
            enabled: true,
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
    pub fn value(&self, key: &str) -> Option<ActionValue<T>> {
        if key == "enabled" {
            Some(ActionValue::Bool(self.enabled))
        } else {
            self.values.get(&key.to_owned()).cloned()
        }
    }
    pub fn put_value(&mut self, key: &str, mut value: Option<ActionValue<T>>) {
        let name = key.to_owned();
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
            self.changes.fire(PropertyChange {
                name,
                old_value: old,
                new_value: value,
            });
        }
    }
}
