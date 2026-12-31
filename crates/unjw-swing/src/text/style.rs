//! Character attributes, paragraph attributes, named styles and tab stops.
use crate::EventListenerList;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabStop {
    pub position: f32,
    pub alignment: i32,
    pub leader: i32,
}
impl TabStop {
    pub const ALIGN_LEFT: i32 = 0;
    pub const ALIGN_RIGHT: i32 = 1;
    pub const ALIGN_CENTER: i32 = 2;
    pub const ALIGN_DECIMAL: i32 = 4;
    pub const ALIGN_BAR: i32 = 5;
    pub const LEAD_NONE: i32 = 0;
    pub const LEAD_DOTS: i32 = 1;
    pub const LEAD_HYPHENS: i32 = 2;
    pub const LEAD_UNDERLINE: i32 = 3;
    pub const LEAD_THICKLINE: i32 = 4;
    pub const LEAD_EQUALS: i32 = 5;
    pub fn new(position: f32) -> Self {
        Self {
            position,
            alignment: 0,
            leader: 0,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TabSet(pub Vec<Rc<TabStop>>);
impl TabSet {
    pub fn tab_index(&self, tab: &Rc<TabStop>) -> Option<usize> {
        self.0.iter().rposition(|t| Rc::ptr_eq(t, tab))
    }
    pub fn tab_index_after(&self, x: f32) -> Option<usize> {
        let index = super::tabs::first_after(self.0.len() as i32, x, |i| {
            Ok::<_, std::convert::Infallible>(self.0[i as usize].position)
        })
        .unwrap();
        usize::try_from(index).ok()
    }
    pub fn tab_after(&self, x: f32) -> Option<&TabStop> {
        Some(&self.0[self.tab_index_after(x)?])
    }
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum StyleConstants {
    Name,
    Model,
    BidiLevel,
    FontFamily,
    FontSize,
    Bold,
    Italic,
    Underline,
    StrikeThrough,
    Superscript,
    Subscript,
    Foreground,
    Background,
    Component,
    Icon,
    ComposedText,
    FirstLineIndent,
    LeftIndent,
    RightIndent,
    LineSpacing,
    SpaceAbove,
    SpaceBelow,
    Alignment,
    TabSet,
    Orientation,
    ElementName,
    Custom(String),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i32),
    Float(f32),
    Text(String),
    Color(u32),
    Object(usize),
    Tabs(TabSet),
}
pub trait AttributeSet {
    fn get_attribute(&self, key: &StyleConstants) -> Option<Value>;
    fn is_defined(&self, key: &StyleConstants) -> bool;
    fn attribute_count(&self) -> usize;
    fn contains_attribute(&self, key: &StyleConstants, value: &Value) -> bool {
        self.get_attribute(key).as_ref() == Some(value)
    }
    fn contains_attributes(&self, other: &SimpleAttributeSet) -> bool {
        other
            .values
            .iter()
            .all(|(k, v)| self.contains_attribute(k, v))
            && other
                .parent
                .as_ref()
                .is_none_or(|p| self.resolve_parent().is_some_and(|s| Rc::ptr_eq(&s, p)))
    }
    fn resolve_parent(&self) -> Option<Rc<Style>>;
}
pub trait MutableAttributeSet: AttributeSet {
    fn add_attribute(&mut self, key: StyleConstants, value: Value);
    fn remove_attribute(&mut self, key: &StyleConstants);
    fn add_attributes(&mut self, other: &SimpleAttributeSet);
    fn remove_attributes(&mut self, other: &SimpleAttributeSet);
    fn set_resolve_parent(&mut self, parent: Option<Rc<Style>>);
}
#[derive(Default, Clone)]
pub struct SimpleAttributeSet {
    values: BTreeMap<StyleConstants, Value>,
    parent: Option<Rc<Style>>,
}
impl PartialEq for SimpleAttributeSet {
    fn eq(&self, other: &Self) -> bool {
        self.values == other.values
            && match (&self.parent, &other.parent) {
                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            }
    }
}
impl AttributeSet for SimpleAttributeSet {
    fn get_attribute(&self, key: &StyleConstants) -> Option<Value> {
        self.values
            .get(key)
            .cloned()
            .or_else(|| self.parent.as_ref()?.attributes.borrow().get_attribute(key))
    }
    fn is_defined(&self, key: &StyleConstants) -> bool {
        self.values.contains_key(key)
    }
    fn attribute_count(&self) -> usize {
        self.values.len() + usize::from(self.parent.is_some())
    }
    fn resolve_parent(&self) -> Option<Rc<Style>> {
        self.parent.clone()
    }
}
impl MutableAttributeSet for SimpleAttributeSet {
    fn add_attribute(&mut self, key: StyleConstants, value: Value) {
        self.values.insert(key, value);
    }
    fn remove_attribute(&mut self, key: &StyleConstants) {
        self.values.remove(key);
    }
    fn add_attributes(&mut self, other: &SimpleAttributeSet) {
        self.values.extend(other.values.clone());
        if other.parent.is_some() {
            self.parent = other.parent.clone()
        }
    }
    fn remove_attributes(&mut self, other: &SimpleAttributeSet) {
        for (k, v) in &other.values {
            if self.contains_attribute(k, v) {
                self.values.remove(k);
            }
        }
        if let (Some(a), Some(b)) = (&self.parent, &other.parent) {
            if Rc::ptr_eq(a, b) {
                self.parent = None
            }
        }
    }
    fn set_resolve_parent(&mut self, parent: Option<Rc<Style>>) {
        self.parent = parent
    }
}
impl SimpleAttributeSet {
    pub fn names(&self) -> impl Iterator<Item = &StyleConstants> {
        self.values.keys()
    }
    pub fn set_object(&mut self, key: StyleConstants, handle: usize) {
        let name = match key {
            StyleConstants::Icon => Some("icon"),
            StyleConstants::Component => Some("component"),
            _ => None,
        };
        if let Some(name) = name {
            self.add_attribute(StyleConstants::ElementName, Value::Text(name.into()))
        }
        self.add_attribute(key, Value::Object(handle))
    }
    pub fn flag(&self, key: StyleConstants) -> bool {
        self.get_attribute(&key) == Some(Value::Bool(true))
    }
    pub fn spacing(&self, key: StyleConstants) -> f32 {
        match self.get_attribute(&key) {
            Some(Value::Float(f)) => f,
            _ => 0.,
        }
    }
    pub fn color(&self, key: StyleConstants) -> u32 {
        match self.get_attribute(&key) {
            Some(Value::Color(c)) => c,
            _ => 0xff000000,
        }
    }
    pub fn integer(&self, key: StyleConstants) -> i32 {
        match self.get_attribute(&key) {
            Some(Value::Int(i)) => i,
            _ if key == StyleConstants::FontSize => 12,
            _ => 0,
        }
    }
    pub fn font_family(&self) -> String {
        match self.get_attribute(&StyleConstants::FontFamily) {
            Some(Value::Text(f)) => f,
            _ => "Monospaced".into(),
        }
    }
    pub fn font(&self) -> Font {
        use StyleConstants::*;
        let size = self.integer(FontSize)
            - if self.flag(Superscript) || self.flag(Subscript) {
                2
            } else {
                0
            };
        Font {
            family: self.font_family(),
            size,
            bold: self.flag(Bold),
            italic: self.flag(Italic),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Font {
    pub family: String,
    pub size: i32,
    pub bold: bool,
    pub italic: bool,
}
#[derive(Default)]
pub struct Style {
    attributes: RefCell<SimpleAttributeSet>,
    pub changes: EventListenerList<()>,
}
impl Style {
    pub fn name(&self) -> Option<String> {
        match self
            .attributes
            .borrow()
            .get_attribute(&StyleConstants::Name)
        {
            Some(Value::Text(name)) => Some(name),
            _ => None,
        }
    }
    pub fn copy_attributes(&self) -> SimpleAttributeSet {
        self.attributes.borrow().clone()
    }
    pub fn update(&self, change: impl FnOnce(&mut SimpleAttributeSet)) {
        change(&mut self.attributes.borrow_mut());
        self.changes.fire(())
    }
}
pub struct StyleContext {
    styles: BTreeMap<String, Rc<Style>>,
    pub changes: EventListenerList<()>,
}
impl Default for StyleContext {
    fn default() -> Self {
        let mut context = Self {
            styles: BTreeMap::new(),
            changes: Default::default(),
        };
        context.add_style(Some("default"), None);
        context
    }
}
impl StyleContext {
    pub fn add_style(&mut self, name: Option<&str>, parent: Option<Rc<Style>>) -> Rc<Style> {
        let style = Rc::new(Style::default());
        style.attributes.borrow_mut().parent = parent;
        if let Some(name) = name {
            style
                .attributes
                .borrow_mut()
                .add_attribute(StyleConstants::Name, Value::Text(name.into()));
            self.styles.insert(name.into(), style.clone());
            self.changes.fire(())
        }
        style
    }
    pub fn remove_style(&mut self, name: &str) {
        self.styles.remove(name);
        self.changes.fire(())
    }
    pub fn style(&self, name: &str) -> Option<Rc<Style>> {
        self.styles.get(name).cloned()
    }
    pub fn style_names(&self) -> impl Iterator<Item = &str> {
        self.styles.keys().map(String::as_str)
    }
}
