//! UIDefaults, application overrides and look and feel selection.
use crate::{
    EventListenerList, INSTALLED, Theme, action::PropertyChange, border::Insets, panes::Dimension,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Color(u32),
    Font {
        family: String,
        style: i32,
        size: i32,
    },
    Boolean(bool),
    Integer(i32),
    Float(f32),
    Icon(usize),
    Border(usize),
    Insets(Insets),
    Dimension(Dimension),
}
type Factory = Rc<dyn Fn(&mut UIDefaults) -> Option<Value>>;
#[derive(Clone)]
pub enum Entry {
    Ready(Value),
    Lazy(Factory),
    Active(Factory),
}
pub struct UIDefaults {
    entries: BTreeMap<String, Entry>,
    pub locale: String,
    bundles: Vec<(String, BTreeMap<(String, String), Value>)>,
    pub changes: EventListenerList<PropertyChange<Value>>,
}
impl Default for UIDefaults {
    fn default() -> Self {
        Self {
            entries: Default::default(),
            locale: "en".into(),
            bundles: vec![],
            changes: Default::default(),
        }
    }
}
impl UIDefaults {
    pub fn put(&mut self, key: &str, value: Option<Value>) -> Option<Value> {
        let old = match value.clone() {
            Some(v) => self.entries.insert(key.into(), Entry::Ready(v)),
            None => self.entries.remove(key),
        };
        let old = if let Some(Entry::Ready(v)) = old {
            Some(v)
        } else {
            None
        };
        if old.is_none() || old != value {
            self.changes.fire(PropertyChange {
                name: key.into(),
                old_value: old.clone(),
                new_value: value,
            });
        }
        old
    }
    pub fn put_defaults(&mut self, items: impl IntoIterator<Item = (String, Option<Entry>)>) {
        for (k, value) in items {
            if let Some(v) = value {
                self.entries.insert(k, v);
            } else {
                self.entries.remove(&k);
            }
        }
        self.changes.fire(PropertyChange {
            name: "UIDefaults".into(),
            old_value: None,
            new_value: None,
        });
    }
    pub fn add_resource_bundle(&mut self, name: String, values: BTreeMap<(String, String), Value>) {
        if !self.bundles.iter().any(|(k, _)| k == &name) {
            self.bundles.push((name, values));
        }
    }
    pub fn remove_resource_bundle(&mut self, name: &str) {
        self.bundles.retain(|(k, _)| k != name);
    }
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.entries.keys()
    }
    pub fn get(&mut self, key: &str) -> Option<Value> {
        let locale = self.locale.clone();
        self.get_localized(key, &locale)
    }
    pub fn get_localized(&mut self, key: &str, locale: &str) -> Option<Value> {
        let value = match self.entries.get(key).cloned() {
            Some(Entry::Ready(v)) => Some(v),
            Some(Entry::Active(make)) => make(self),
            Some(Entry::Lazy(make)) => {
                self.entries.remove(key);
                let v = make(self);
                if let Some(v) = &v {
                    self.entries.insert(key.into(), Entry::Ready(v.clone()));
                }
                v
            }
            None => None,
        };
        value.or_else(|| {
            let language = locale.split(['-', '_']).next().unwrap_or(locale);
            self.bundles.iter().rev().find_map(|(_, bundle)| {
                [locale, language, ""]
                    .iter()
                    .find_map(|l| bundle.get(&(l.to_string(), key.into())).cloned())
            })
        })
    }
    pub fn get_int(&mut self, key: &str) -> i32 {
        if let Some(Value::Integer(i)) = self.get(key) {
            i
        } else {
            0
        }
    }
    pub fn get_boolean(&mut self, key: &str) -> bool {
        matches!(self.get(key), Some(Value::Boolean(true)))
    }
    pub fn get_string(&mut self, key: &str) -> Option<String> {
        if let Value::Text(s) = self.get(key)? {
            Some(s)
        } else {
            None
        }
    }
    pub fn get_color(&mut self, key: &str) -> Option<u32> {
        if let Value::Color(c) = self.get(key)? {
            Some(c)
        } else {
            None
        }
    }
    pub fn get_dimension(&mut self, key: &str) -> Option<Dimension> {
        if let Value::Dimension(d) = self.get(key)? {
            Some(d)
        } else {
            None
        }
    }
    pub fn get_insets(&mut self, key: &str) -> Option<Insets> {
        if let Value::Insets(i) = self.get(key)? {
            Some(i)
        } else {
            None
        }
    }
}
#[derive(Default)]
pub struct MultiUIDefaults {
    pub overrides: UIDefaults,
    pub tables: Vec<UIDefaults>,
}
impl MultiUIDefaults {
    pub fn get(&mut self, key: &str) -> Option<Value> {
        self.overrides
            .get(key)
            .or_else(|| self.tables.iter_mut().find_map(|t| t.get(key)))
    }
    pub fn keys(&self) -> BTreeSet<String> {
        self.overrides
            .keys()
            .chain(self.tables.iter().flat_map(UIDefaults::keys))
            .cloned()
            .collect()
    }
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        let mut old = None;
        for table in self.tables.iter_mut().rev() {
            old = table.put(key, None).or(old);
        }
        self.overrides.put(key, None).or(old)
    }
}
pub struct UIManager {
    pub defaults: MultiUIDefaults,
    theme: Theme,
    auxiliary: Vec<Theme>,
    pub changes: EventListenerList<(Theme, Theme)>,
}
impl Default for UIManager {
    fn default() -> Self {
        Self {
            defaults: MultiUIDefaults {
                overrides: Default::default(),
                tables: vec![crate::plaf::metal::MetalTheme::ocean().defaults()],
            },
            theme: Theme::Metal,
            auxiliary: vec![],
            changes: Default::default(),
        }
    }
}
impl UIManager {
    pub fn installed_look_and_feels(&self) -> &'static [Theme] {
        &INSTALLED
    }
    pub fn look_and_feel(&self) -> Theme {
        self.theme
    }
    pub fn set_look_and_feel(&mut self, theme: Theme) -> bool {
        if !INSTALLED.contains(&theme) {
            return false;
        }
        let old = std::mem::replace(&mut self.theme, theme);
        self.defaults.tables = vec![match theme {
            Theme::Metal => crate::plaf::metal::MetalTheme::ocean().defaults(),
            Theme::Nimbus => crate::plaf::nimbus::defaults(),
            _ => unreachable!(),
        }];
        if old != theme {
            self.changes.fire((old, theme));
        }
        true
    }
    pub fn add_auxiliary_look_and_feel(&mut self, theme: Theme) {
        if !self.auxiliary.contains(&theme) {
            self.auxiliary.push(theme)
        }
    }
    pub fn remove_auxiliary_look_and_feel(&mut self, theme: Theme) -> bool {
        let n = self.auxiliary.len();
        self.auxiliary.retain(|&t| t != theme);
        n != self.auxiliary.len()
    }
    pub fn auxiliary_look_and_feels(&self) -> &[Theme] {
        &self.auxiliary
    }
    pub fn get(&mut self, key: &str) -> Option<Value> {
        self.defaults.get(key).or_else(|| {
            self.theme
                .string(&self.defaults.overrides.locale, key)
                .map(Value::Text)
        })
    }
    pub fn put(&mut self, key: &str, v: Option<Value>) -> Option<Value> {
        self.defaults.overrides.put(key, v)
    }
}
