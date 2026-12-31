//! UIDefaults, application overrides and look and feel selection.
pub mod properties;
pub mod runtime;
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
    Painter(usize),
    KeyBindings(Vec<(crate::action::KeyStroke, String)>),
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
    pub(crate) metal_theme: crate::plaf::metal::MetalTheme,
    auxiliary: Vec<Theme>,
    pub changes: EventListenerList<(Theme, Theme)>,
}
impl Default for UIManager {
    fn default() -> Self {
        Self {
            defaults: MultiUIDefaults {
                overrides: Default::default(),
                tables: vec![crate::plaf::metal::MetalLookAndFeel::default().defaults()],
            },
            theme: Theme::Metal,
            metal_theme: crate::plaf::metal::OCEAN_THEME,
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
        self.metal_theme = crate::plaf::metal::OCEAN_THEME;
        self.defaults.tables = vec![match theme {
            Theme::Metal => crate::plaf::metal::MetalLookAndFeel::default().defaults(),
            Theme::Nimbus => crate::plaf::nimbus::NimbusLookAndFeel.defaults(),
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

use crate::{
    action::{ComponentInputMap, InputMap, KeyStroke},
    border::Border,
    controls::JComponent,
};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedLookAndFeelException(pub String);
impl std::fmt::Display for UnsupportedLookAndFeelException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for UnsupportedLookAndFeelException {}
pub trait LookAndFeel {
    fn theme(&self) -> Theme;
    fn name(&self) -> &str {
        self.theme().name()
    }
    fn id(&self) -> &str {
        self.theme().id()
    }
    fn description(&self) -> &str {
        self.theme().description()
    }
    fn is_native(&self) -> bool {
        false
    }
    fn is_supported(&self) -> bool {
        INSTALLED.contains(&self.theme())
    }
    fn supports_window_decorations(&self) -> bool {
        self.theme() == Theme::Metal
    }
    fn metal_theme(&self) -> crate::plaf::metal::MetalTheme {
        crate::plaf::metal::OCEAN_THEME
    }
    fn defaults(&self) -> UIDefaults;
}
impl dyn LookAndFeel {
    pub fn make_input_map<V: Clone>(
        bindings: impl IntoIterator<Item = (KeyStroke, V)>,
    ) -> InputMap<V> {
        let mut map = InputMap::default();
        for (k, v) in bindings {
            map.put(k, Some(v))
        }
        map
    }
    pub fn make_component_input_map<C, V: Clone>(
        c: Rc<C>,
        bindings: impl IntoIterator<Item = (KeyStroke, V)>,
    ) -> ComponentInputMap<C, V> {
        let mut map = ComponentInputMap::new(c);
        for (k, v) in bindings {
            map.put(k, Some(v))
        }
        map
    }
    pub fn install_colors(c: &mut JComponent, defaults: &mut UIDefaults, bg: &str, fg: &str) {
        if c.background.is_none() {
            c.background = defaults.get_color(bg)
        }
        if c.foreground.is_none() {
            c.foreground = defaults.get_color(fg)
        }
    }
    pub fn install_border(c: &mut JComponent, border: Rc<dyn Border>) {
        if c.border.is_none() || Self::owns_border(c) {
            c.set_border(Some(border.clone()));
            c.put_client_property("LookAndFeel.border".into(), Some(Rc::downgrade(&border)))
        }
    }
    fn owns_border(c: &JComponent) -> bool {
        c.client_property::<std::rc::Weak<dyn Border>>("LookAndFeel.border")
            .and_then(|w| w.upgrade())
            .is_some_and(|b| c.border.as_ref().is_some_and(|v| Rc::ptr_eq(v, &b)))
    }
    pub fn uninstall_border(c: &mut JComponent) {
        if Self::owns_border(c) {
            c.border = None
        }
        c.client_properties.remove("LookAndFeel.border");
    }
}
impl UIManager {
    pub fn set_look_and_feel_class(
        &mut self,
        class: &str,
    ) -> Result<(), UnsupportedLookAndFeelException> {
        let theme = INSTALLED
            .iter()
            .find(|t| t.class() == class)
            .ok_or_else(|| UnsupportedLookAndFeelException(class.to_string()))?;
        self.set_look_and_feel(*theme);
        Ok(())
    }
    pub fn install_look_and_feel(
        &mut self,
        laf: &dyn LookAndFeel,
    ) -> Result<(), UnsupportedLookAndFeelException> {
        if !laf.is_supported() || !INSTALLED.contains(&laf.theme()) {
            return Err(UnsupportedLookAndFeelException(laf.name().to_owned()));
        }
        let old = self.theme;
        self.theme = laf.theme();
        self.metal_theme = laf.metal_theme();
        self.defaults.tables = vec![laf.defaults()];
        if old != self.theme {
            self.changes.fire((old, self.theme))
        }
        Ok(())
    }
}

impl UIDefaults {
    pub fn input_map(&mut self, key: &str) -> Option<crate::action::InputMap<String>> {
        let Value::KeyBindings(bindings) = self.get(key)? else {
            return None;
        };
        let mut map = crate::action::InputMap::default();
        for (key, action) in bindings {
            map.put(key, Some(action))
        }
        Some(map)
    }
}

impl MultiUIDefaults {
    /// Preserve lazy and active values when installing a delegate. Application
    /// overrides take precedence over the look and feel and resource bundles.
    pub fn snapshot(&self) -> UIDefaults {
        let mut result = UIDefaults {
            locale: self.overrides.locale.clone(),
            ..Default::default()
        };
        for table in self
            .tables
            .iter()
            .rev()
            .chain(std::iter::once(&self.overrides))
        {
            result.entries.extend(table.entries.clone());
            result.bundles.extend(table.bundles.clone());
        }
        result
    }
}

impl UIDefaults {
    pub(crate) fn overlay_for(&self, prefix: &str, overrides: &Self, inherit: bool) -> Self {
        let mut result = Self {
            locale: self.locale.clone(),
            ..Self::default()
        };
        for (key, value) in &self.entries {
            if inherit || !key.starts_with(prefix) {
                result.entries.insert(key.clone(), value.clone());
            }
        }
        result.entries.extend(
            overrides
                .entries
                .iter()
                .filter(|(k, _)| k.starts_with(prefix))
                .map(|(k, v)| (k.clone(), v.clone())),
        );
        result
    }
}
