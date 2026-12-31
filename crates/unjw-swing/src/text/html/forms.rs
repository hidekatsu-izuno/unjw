//! Local form models. Submission creates an event for the editor and leaves
//! URL resolution and transport to the application.
use super::{Attributes, HTMLDocument, Node};
use crate::{
    DefaultListSelectionModel, SelectionMode,
    panes::{Dimension, Point},
};
use std::fmt::Write;
#[derive(Clone, Debug)]
pub struct HtmlOption {
    pub attributes: Attributes,
    pub label: String,
}
impl HtmlOption {
    pub fn value(&self) -> &str {
        self.attributes
            .get("value")
            .map_or(&self.label, String::as_str)
    }
    pub fn selected(&self) -> bool {
        self.attributes.contains_key("selected")
    }
}
pub struct OptionListModel {
    pub options: Vec<HtmlOption>,
    pub selection: DefaultListSelectionModel,
    initial: Vec<usize>,
}
impl OptionListModel {
    pub fn new(options: Vec<HtmlOption>, multiple: bool) -> Self {
        let mut selection = DefaultListSelectionModel::default();
        if !multiple {
            selection.set_mode(SelectionMode::Single)
        }
        let initial = options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| o.selected().then_some(i))
            .collect();
        let mut model = Self {
            options,
            selection,
            initial,
        };
        model.reset();
        model
    }
    pub fn reset(&mut self) {
        self.selection.clear();
        for &i in &self.initial {
            self.selection.add_interval(i, i)
        }
    }
    pub fn values(&self) -> impl Iterator<Item = &str> {
        self.selection
            .selected()
            .iter()
            .filter_map(|&i| self.options.get(i).map(HtmlOption::value))
    }
}
pub struct OptionComboBoxModel {
    pub options: Vec<HtmlOption>,
    pub selected: Option<usize>,
    initial: Option<usize>,
}
impl OptionComboBoxModel {
    pub fn new(options: Vec<HtmlOption>) -> Self {
        let initial = options
            .iter()
            .rposition(HtmlOption::selected)
            .or_else(|| (!options.is_empty()).then_some(0));
        Self {
            options,
            selected: initial,
            initial,
        }
    }
    pub fn reset(&mut self) {
        self.selected = self.initial
    }
    pub fn value(&self) -> Option<&str> {
        Some(self.options.get(self.selected?)?.value())
    }
}
pub struct TextAreaDocument {
    initial: String,
    pub text: String,
}
impl TextAreaDocument {
    pub fn new(text: String) -> Self {
        Self {
            initial: text.clone(),
            text,
        }
    }
    pub fn reset(&mut self) {
        self.text.clone_from(&self.initial)
    }
}
pub enum Control {
    Text(TextAreaDocument),
    Toggle(bool),
    List(OptionListModel),
    Combo(OptionComboBoxModel),
    Button,
}
pub struct FormControl {
    pub index: usize,
    pub attributes: Attributes,
    pub kind: String,
    pub model: Control,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}
#[derive(Debug, PartialEq, Eq)]
pub struct FormSubmitEvent {
    pub method: Method,
    pub target: String,
    pub action: String,
    pub data: String,
}
#[derive(Debug, PartialEq, Eq)]
pub enum FormAction {
    FocusNext,
    Reset,
    Toggle,
    Submit(FormSubmitEvent),
}
impl FormSubmitEvent {
    pub fn destination(
        &self,
        base: Option<&str>,
        resolve: impl FnOnce(Option<&str>, &str) -> Option<String>,
    ) -> Option<String> {
        let url = if self.action.is_empty() {
            base?.split('#').next()?.to_owned()
        } else {
            resolve(base, &self.action)?
        };
        if self.method == Method::Post {
            return Some(url);
        }
        let (resource, fragment) = url.split_at(url.find('#').unwrap_or(url.len()));
        Some(format!(
            "{}?{}{}",
            resource.split('?').next()?,
            self.data,
            fragment
        ))
    }
    pub fn dispatch(
        self,
        queue: &crate::dispatch::EventQueue,
        auto: bool,
        frame: bool,
        url: Option<String>,
        notify: impl FnOnce(Self, Option<String>) + 'static,
        load: impl FnOnce(Option<String>, Option<String>) + 'static,
    ) {
        queue.invoke_later(move |_| {
            if frame || !auto {
                notify(self, url)
            } else {
                load(url, (self.method == Method::Post).then_some(self.data))
            }
        })
    }
}
fn fits(attrs: &Attributes, value: &str) -> bool {
    attrs
        .get("maxlength")
        .and_then(|s| s.parse::<i32>().ok())
        .is_none_or(|n| n <= 0 || value.encode_utf16().count() <= n as usize)
}
pub struct FormView {
    pub attributes: Attributes,
    pub controls: Vec<FormControl>,
}
pub(super) fn encode(value: &str) -> String {
    let mut result = String::new();
    for byte in value.bytes() {
        match byte {
            b' ' => result.push('+'),
            b'-' | b'_' | b'.' | b'*' | b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' => {
                result.push(byte as char)
            }
            _ => write!(result, "%{byte:02X}").unwrap(),
        }
    }
    result
}
impl FormView {
    pub fn new(doc: &HTMLDocument, form: usize) -> Option<Self> {
        let (tag, attrs) = doc.nodes().get(form)?.element()?;
        if tag.0 != "form" {
            return None;
        }
        let mut controls = Vec::new();
        let content = |i| -> Option<String> {
            Some(
                doc.nodes()[doc.range(i)?]
                    .iter()
                    .filter_map(|node| {
                        if let Node::Text(s) = node {
                            Some(s.as_str())
                        } else {
                            None
                        }
                    })
                    .collect(),
            )
        };
        for i in doc.range(form)? {
            let Some((tag, a)) = doc.nodes()[i].element() else {
                continue;
            };
            let kind = match tag.0.as_str() {
                "input" => a
                    .get("type")
                    .map_or("text", String::as_str)
                    .to_ascii_lowercase(),
                "textarea" | "select" => tag.0.clone(),
                _ => continue,
            };
            let model = match kind.as_str() {
                "text" | "password" => Control::Text(TextAreaDocument::new(
                    a.get("value")
                        .filter(|s| fits(a, s))
                        .cloned()
                        .unwrap_or_default(),
                )),
                "file" => Control::Text(TextAreaDocument::new(String::new())),
                "textarea" => Control::Text(TextAreaDocument::new(content(i)?)),
                "checkbox" | "radio" => Control::Toggle(a.contains_key("checked")),
                "select" => {
                    let mut options = vec![];
                    for j in doc.range(i)? {
                        if let Some((t, oa)) = doc.nodes()[j].element() {
                            if t.0 == "option" {
                                options.push(HtmlOption {
                                    attributes: oa.clone(),
                                    label: content(j)?,
                                })
                            }
                        }
                    }
                    let multiple = a.contains_key("multiple");
                    if multiple
                        || a.get("size")
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(1)
                            > 1
                    {
                        Control::List(OptionListModel::new(options, multiple))
                    } else {
                        Control::Combo(OptionComboBoxModel::new(options))
                    }
                }
                _ => Control::Button,
            };
            controls.push(FormControl {
                index: i,
                attributes: a.clone(),
                kind,
                model,
            })
        }
        let mut view = Self {
            attributes: attrs.clone(),
            controls,
        };
        view.normalize_radios();
        Some(view)
    }
    fn normalize_radios(&mut self) {
        let mut selected = std::collections::BTreeSet::new();
        for c in self.controls.iter_mut().rev() {
            if c.kind == "radio"
                && matches!(c.model, Control::Toggle(true))
                && !selected.insert(c.attributes.get("name").cloned())
            {
                c.model = Control::Toggle(false)
            }
        }
    }
    pub fn set_text(&mut self, index: usize, value: String) -> bool {
        let Some(c) = self.controls.iter_mut().find(|c| c.index == index) else {
            return false;
        };
        let Control::Text(model) = &mut c.model else {
            return false;
        };
        if matches!(c.kind.as_str(), "text" | "password") && !fits(&c.attributes, &value) {
            return false;
        }
        model.text = value;
        true
    }
    pub fn activate(&mut self, index: usize, point: Option<Point>) -> Option<FormAction> {
        let i = self.controls.iter().position(|c| c.index == index)?;
        let control = &self.controls[i];
        Some(match control.kind.as_str() {
            "text" | "password"
                if self.controls[i + 1..]
                    .iter()
                    .any(|c| matches!(c.kind.as_str(), "text" | "password")) =>
            {
                FormAction::FocusNext
            }
            "reset" => {
                self.reset();
                FormAction::Reset
            }
            "checkbox" => {
                if let Control::Toggle(value) = &mut self.controls[i].model {
                    *value = !*value
                }
                FormAction::Toggle
            }
            "radio" => {
                let group = control.attributes.get("name").cloned();
                for c in &mut self.controls {
                    if c.kind == "radio" && c.attributes.get("name") == group.as_ref() {
                        c.model = Control::Toggle(c.index == index)
                    }
                }
                FormAction::Toggle
            }
            "text" | "password" | "submit" | "image" => {
                FormAction::Submit(self.submit(index, point))
            }
            _ => return None,
        })
    }
    pub fn reset(&mut self) {
        for c in &mut self.controls {
            match &mut c.model {
                Control::Text(t) => t.reset(),
                Control::Toggle(t) => *t = c.attributes.contains_key("checked"),
                Control::List(l) => l.reset(),
                Control::Combo(c) => c.reset(),
                Control::Button => (),
            }
        }
        self.normalize_radios()
    }
    pub fn submit(&self, trigger: usize, point: Option<Point>) -> FormSubmitEvent {
        let mut pairs = vec![];
        let mut coords = None;
        for c in &self.controls {
            let name = c.attributes.get("name");
            if c.kind == "image" && c.index == trigger {
                if let Some(p) = point {
                    let prefix = name
                        .filter(|s| !s.is_empty())
                        .map_or(String::new(), |n| format!("{}.", encode(n)));
                    coords = Some(format!("{prefix}x={}&{prefix}y={}", p.x, p.y))
                }
                continue;
            }
            let Some(name) = name else { continue };
            let mut append = |v: &str| pairs.push(format!("{}={}", encode(name), encode(v)));
            let value = c.attributes.get("value").map(String::as_str);
            match &c.model {
                Control::Text(t) if c.kind != "file" || !t.text.is_empty() => append(&t.text),
                Control::Toggle(true) => append(value.unwrap_or("on")),
                Control::List(l) => l.values().for_each(append),
                Control::Combo(c) => {
                    if let Some(v) = c.value() {
                        append(v)
                    }
                }
                Control::Button
                    if c.kind == "hidden" || (c.kind == "submit" && trigger == c.index) =>
                {
                    append(value.unwrap_or(""))
                }
                _ => (),
            }
        }
        pairs.extend(coords);
        FormSubmitEvent {
            method: if self
                .attributes
                .get("method")
                .is_some_and(|s| s.eq_ignore_ascii_case("post"))
            {
                Method::Post
            } else {
                Method::Get
            },
            target: self
                .attributes
                .get("target")
                .cloned()
                .unwrap_or_else(|| "_self".into()),
            action: self.attributes.get("action").cloned().unwrap_or_default(),
            data: pairs.join("&"),
        }
    }
}
#[derive(Default)]
pub struct Map {
    pub name: Option<String>,
    areas: Vec<Attributes>,
}
impl Map {
    pub fn add_area(&mut self, a: Attributes) {
        self.areas.push(a)
    }
    pub fn remove_area(&mut self, a: &Attributes) {
        self.areas.retain(|v| v != a)
    }
    pub fn areas(&self) -> &[Attributes] {
        &self.areas
    }
    pub fn area(&self, p: Point, d: Dimension) -> Option<&Attributes> {
        self.areas
            .iter()
            .find(|a| Self::contains(a, p, d).unwrap_or(false))
    }
    fn contains(a: &Attributes, p: Point, d: Dimension) -> Option<bool> {
        let shape = a
            .get("shape")
            .map_or("rect", String::as_str)
            .to_ascii_lowercase();
        if shape == "default" {
            // Local Map.DefaultRegionContainment uses width for both axes.
            return Some((0..=d.width).contains(&p.x) && (0..=d.width).contains(&p.y));
        }
        let mut coords = vec![];
        for (i, token) in a
            .get("coords")?
            .split(|c: char| c == ',' || c.is_ascii_whitespace())
            .filter(|s| !s.is_empty())
            .enumerate()
        {
            let length = if shape == "circle" && i == 2 {
                d.width.min(d.height)
            } else if i % 2 == 0 {
                d.width
            } else {
                d.height
            };
            let n = if let Some(percent) = token.strip_suffix('%') {
                (percent.parse::<i32>().ok()? as f32 / 100. * length as f32) as i32
            } else {
                token.parse().ok()?
            };
            coords.push(n)
        }
        Some(match (shape.as_str(), coords.as_slice()) {
            ("rect", [x, y, u, v]) => (*x..=*u).contains(&p.x) && (*y..=*v).contains(&p.y),
            ("circle", [x, y, r]) => {
                (p.x as f64 - *x as f64).powi(2) + (p.y as f64 - *y as f64).powi(2)
                    <= (*r as f64).powi(2)
            }
            ("poly", v) if v.len() >= 6 && v.len() % 2 == 0 => {
                let mut prev = &v[v.len() - 2..];
                let mut inside = false;
                for next in v.chunks_exact(2) {
                    if (prev[1] > p.y) != (next[1] > p.y) {
                        let slope =
                            (next[0] as f64 - prev[0] as f64) / (next[1] as f64 - prev[1] as f64);
                        if (p.x as f64) < prev[0] as f64 + slope * (p.y as f64 - prev[1] as f64) {
                            inside = !inside
                        }
                    }
                    prev = next
                }
                inside
            }
            _ => false,
        })
    }
}
