//! Nimbus color offsets and painter coordinate decoding.
mod dispatch;
mod painters;
pub mod selectors;
pub use dispatch::*;
pub use painters::*;
mod effects;
use crate::{
    border::Insets,
    colorchooser::ColorModel,
    defaults::{UIDefaults, Value},
    panes::Dimension,
};
pub use effects::*;
#[derive(Debug, Clone, Copy)]
pub struct DerivedColor {
    pub hue: f32,
    pub saturation: f32,
    pub brightness: f32,
    pub alpha: i32,
}
impl DerivedColor {
    pub fn derive(&self, parent: Option<u32>) -> u32 {
        let argb = parent.unwrap_or(0);
        let [h, s, v, _, _] = ColorModel::Hsv.components(argb);
        let h = (h + self.hue).rem_euclid(1.) * 6.;
        let s = (s + self.saturation).clamp(0., 1.);
        let v = (v + self.brightness).clamp(0., 1.);
        let f = h.fract();
        let p = v * (1. - s);
        let q = v * (1. - s * f);
        let t = v * (1. - s * (1. - f));
        let rgb = match h as i32 {
            0 => [v, t, p],
            1 => [q, v, p],
            2 => [p, v, t],
            3 => [p, q, v],
            4 => [t, p, v],
            _ => [v, p, q],
        };
        let [r, g, b] = rgb.map(|v| (255. * v + 0.5) as u8);
        let a = ((argb >> 24) as i32)
            .saturating_add(self.alpha)
            .clamp(0, 255) as u8;
        u32::from_be_bytes([a, r, g, b])
    }
}
pub fn derive_argb(first: u32, second: u32, midpoint: f32) -> u32 {
    let a = first.to_be_bytes();
    let b = second.to_be_bytes();
    u32::from_be_bytes(std::array::from_fn(|i| {
        let delta = f32::from(b[i]) - f32::from(a[i]);
        a[i].wrapping_add((delta * midpoint + 0.5).floor() as i32 as u8)
    }))
}
pub fn defaults() -> UIDefaults {
    let mut d = UIDefaults::default();
    use crate::defaults::Entry;
    use std::rc::Rc;
    let palette = include_str!("../../resources/nimbus-palette.tsv");
    d.put_defaults(palette.lines().map(|line| {
        let (key, value) = line.split_once('\t').unwrap();
        let entry = if let Some((parent, offsets)) = value.split_once(' ') {
            let mut offsets = offsets.split_ascii_whitespace();
            let color = DerivedColor {
                hue: offsets.next().unwrap().parse().unwrap(),
                saturation: offsets.next().unwrap().parse().unwrap(),
                brightness: offsets.next().unwrap().parse().unwrap(),
                alpha: offsets.next().unwrap().parse().unwrap(),
            };
            Entry::Active(Rc::new(move |d| {
                Some(Value::Color(color.derive(d.get_color(parent))))
            }))
        } else {
            Entry::Ready(Value::Color(u32::from_str_radix(value, 16).unwrap()))
        };
        (key.into(), Some(entry))
    }));
    NimbusDefaults::install(&mut d);
    d
}
#[derive(Clone, Copy, Default)]
struct Axis {
    lengths: [f32; 3],
    scales: [f32; 3],
}
impl Axis {
    fn prepare(canvas: f32, start: f32, end: f32, target: f32, scale: f32, inverted: bool) -> Self {
        let center = canvas - end - start;
        let lengths = if inverted {
            let available = start + end;
            let free = target - center * scale;
            let side = |n| {
                if available > 0. {
                    free * (n / available)
                } else {
                    0.
                }
            };
            [side(start), center * scale, side(canvas - end)]
        } else {
            [
                start * scale,
                target - start * scale - end * scale,
                end * scale,
            ]
        };
        let base = [start, center, end];
        let scales = std::array::from_fn(|i| {
            if base[i] == 0. {
                0.
            } else {
                lengths[i] / base[i]
            }
        });
        Self { lengths, scales }
    }
    fn decode(self, v: f32, delta: f32) -> Option<f32> {
        if !(0.0..=3.0).contains(&v) {
            return None;
        }
        let i = if v <= 1. {
            0
        } else if v < 2. {
            1
        } else {
            2
        };
        Some(
            self.lengths[..i].iter().sum::<f32>()
                + (v - i as f32) * self.lengths[i]
                + delta * self.scales[i],
        )
    }
}
pub struct PaintContext {
    pub canvas: Dimension,
    pub stretching_insets: Insets,
    pub inverted: bool,
}
#[derive(Default)]
pub struct AbstractRegionPainter {
    x: Axis,
    y: Axis,
}
impl AbstractRegionPainter {
    pub fn prepare(ctx: &PaintContext, size: Dimension, scale: f32) -> Self {
        let i = ctx.stretching_insets;
        Self {
            x: Axis::prepare(
                ctx.canvas.width as f32,
                i.left as f32,
                i.right as f32,
                size.width as f32,
                scale,
                ctx.inverted,
            ),
            y: Axis::prepare(
                ctx.canvas.height as f32,
                i.top as f32,
                i.bottom as f32,
                size.height as f32,
                scale,
                ctx.inverted,
            ),
        }
    }
    pub fn decode_x(&self, x: f32) -> Option<f32> {
        self.x.decode(x, 0.)
    }
    pub fn decode_y(&self, y: f32) -> Option<f32> {
        self.y.decode(y, 0.)
    }
    pub fn decode_anchor_x(&self, x: f32, dx: f32) -> Option<f32> {
        self.x.decode(x, dx)
    }
    pub fn decode_anchor_y(&self, y: f32, dy: f32) -> Option<f32> {
        self.y.decode(y, dy)
    }
}

use super::synth::SynthConstants as Synth;
use crate::controls::JComponent;
use std::collections::BTreeMap;
#[derive(Default, Clone, Copy)]
pub struct State<'a> {
    pub synth: u32,
    pub editable: bool,
    pub window_selected: Option<bool>,
    pub window_maximized: bool,
    pub progress: Option<f64>,
    pub indeterminate: bool,
    pub horizontal_split: bool,
    pub in_viewport: bool,
    pub toolbar_constraint: Option<&'a str>,
}
impl State<'_> {
    pub fn standard(name: &str) -> Option<u32> {
        Some(match name {
            "Enabled" => Synth::ENABLED,
            "Disabled" => Synth::DISABLED,
            "MouseOver" => Synth::MOUSE_OVER,
            "Pressed" => Synth::PRESSED,
            "Focused" => Synth::FOCUSED,
            "Selected" => Synth::SELECTED,
            "Default" => Synth::DEFAULT,
            _ => return None,
        })
    }
    pub fn matches(&self, c: &JComponent, name: &str) -> bool {
        match name {
            "Editable" => self.editable,
            "WindowFocused" => self.window_selected == Some(true),
            "WindowNotFocused" => self.window_selected == Some(false),
            "WindowMaximized" => self.window_maximized,
            "Finished" => self.progress == Some(1.),
            "Indeterminate" => self.indeterminate,
            "ArrowShape" => c.client_property::<bool>("Slider.paintThumbArrowShape") == Some(&true),
            "Vertical" => self.horizontal_split,
            "Sorted" => matches!(
                c.client_property::<String>("Table.sortOrder")
                    .map(String::as_str),
                Some("ASCENDING" | "DESCENDING")
            ),
            "NotInScrollPane" => !self.in_viewport,
            "East" | "West" | "North" | "South" => self.toolbar_constraint == Some(name),
            _ => Self::standard(name).is_some_and(|mask| self.synth & mask == mask),
        }
    }
}
#[derive(Default)]
pub struct NimbusStyle {
    pub prefix: String,
    state_names: Vec<String>,
    rules: BTreeMap<u32, BTreeMap<String, Value>>,
    values: BTreeMap<String, Value>,
}
impl NimbusStyle {
    pub fn for_component(prefix: &str, c: &JComponent, defaults: &mut UIDefaults) -> Self {
        let inherit = c.client_property::<bool>("Nimbus.Overrides.InheritDefaults") != Some(&false);
        if let Some(overrides) = c.client_property::<UIDefaults>("Nimbus.Overrides") {
            return Self::new(
                prefix,
                &mut defaults.overlay_for(prefix, overrides, inherit),
            );
        }
        if let Some(overrides) =
            c.client_property::<std::rc::Rc<std::cell::RefCell<UIDefaults>>>("Nimbus.Overrides")
        {
            return Self::new(
                prefix,
                &mut defaults.overlay_for(prefix, &overrides.borrow(), inherit),
            );
        }
        Self::new(prefix, defaults)
    }
    pub fn new(prefix: &str, defaults: &mut UIDefaults) -> Self {
        let mut names: Vec<String> = defaults
            .get_string(&format!("{prefix}.States"))
            .map(|s| s.split(',').map(|n| n.trim().to_owned()).take(32).collect())
            .unwrap_or_default();
        // These built-in state lists omit a state used by their own painters.
        let extra = match prefix {
            r#"ComboBox:"ComboBox.arrowButton""# => Some("Selected"),
            "ToolBar" => Some("Enabled"),
            _ => None,
        };
        if let Some(extra) = extra {
            if !names.is_empty() && names.len() < 32 && !names.iter().any(|n| n == extra) {
                names.push(extra.into());
            }
        }
        let mut style = Self {
            prefix: prefix.into(),
            state_names: names,
            ..Default::default()
        };
        let keys = defaults
            .keys()
            .filter(|k| k.starts_with(prefix))
            .cloned()
            .collect::<Vec<_>>();
        for key in keys {
            let Some(suffix) = key.strip_prefix(prefix) else {
                continue;
            };
            if let Some(property) = suffix.strip_prefix('.') {
                if let Some(v) = defaults.get(&key) {
                    style.values.insert(property.into(), v);
                }
            } else if let Some((states, property)) =
                suffix.strip_prefix('[').and_then(|s| s.split_once("]."))
            {
                if let Some(mask) = style.mask(states) {
                    if let Some(v) = defaults.get(&key) {
                        style
                            .rules
                            .entry(mask)
                            .or_default()
                            .insert(property.into(), v);
                    }
                }
            }
        }
        for key in ["background", "textForeground", "textBackground", "focus"] {
            if !style.values.contains_key(key)
                && let Some(v) = defaults.get(key)
            {
                style.values.insert(key.into(), v);
            }
        }
        style
    }
    fn state_bit(&self, name: &str) -> Option<u32> {
        if self.state_names.is_empty() {
            State::standard(name)
        } else {
            self.state_names
                .iter()
                .position(|s| s == name)
                .map(|i| 1 << i)
        }
    }
    fn mask(&self, names: &str) -> Option<u32> {
        names
            .split('+')
            .try_fold(0, |acc, s| Some(acc | self.state_bit(s)?))
    }
    pub fn extended_state(&self, c: &JComponent, state: &State<'_>) -> u32 {
        if let Some(names) = c.client_property::<String>("Nimbus.State") {
            return names
                .split('+')
                .filter_map(|s| self.state_bit(s))
                .fold(0, |m, v| m | v);
        }
        if self.state_names.is_empty() {
            return state.synth;
        }
        self.state_names
            .iter()
            .enumerate()
            .fold(0, |m, (i, s)| m | (u32::from(state.matches(c, s)) << i))
    }
    pub fn get(&self, state: u32, property: &str) -> Option<&Value> {
        let property = property
            .strip_prefix(&self.prefix)
            .and_then(|s| s.strip_prefix('.'))
            .unwrap_or(property);
        let mut candidates = self
            .rules
            .range(..=state)
            .rev()
            .filter(|(m, _)| **m & state == **m)
            .collect::<Vec<_>>();
        while let Some((i, (_, attrs))) = candidates
            .iter()
            .enumerate()
            .max_by_key(|(i, (mask, _))| (mask.count_ones(), std::cmp::Reverse(*i)))
        {
            if let Some(v) = attrs.get(property) {
                return Some(v);
            }
            candidates.drain(..=i);
        }
        self.values.get(property)
    }
    pub fn insets(&self, c: &JComponent) -> Insets {
        let Some(Value::Insets(m)) = self.values.get("contentMargins") else {
            return Insets::default();
        };
        let factor = match c
            .client_property::<String>("JComponent.sizeVariant")
            .map(String::as_str)
        {
            Some("large") => 1.15,
            Some("small") => 0.857,
            Some("mini") => 0.714,
            _ => 1.,
        };
        let scale = |i: i32| (i as f64 * factor) as i32;
        Insets {
            left: scale(m.left),
            top: scale(m.top),
            bottom: scale(m.bottom),
            right: scale(m.right),
        }
    }
}

pub struct NimbusLookAndFeel;
impl NimbusLookAndFeel {
    pub fn install_keybindings(d: &mut UIDefaults, os_name: &str) {
        let windows = os_name.starts_with("Windows");
        if windows {
            crate::internal::WindowsKeybindings::install(d)
        } else {
            crate::internal::GTKKeybindings::install(d)
        }
        d.put("OptionPane.isYesLast", Some(Value::Boolean(!windows)));
    }
}
impl crate::defaults::LookAndFeel for NimbusLookAndFeel {
    fn theme(&self) -> crate::Theme {
        crate::Theme::Nimbus
    }
    fn defaults(&self) -> UIDefaults {
        let mut d = defaults();
        Self::install_keybindings(
            &mut d,
            if cfg!(target_os = "windows") {
                "Windows"
            } else {
                ""
            },
        );
        super::basic::BasicLookAndFeel::init_class_defaults(&mut d);
        let keys = d
            .keys()
            .filter(|k| k.ends_with("UI"))
            .cloned()
            .collect::<Vec<_>>();
        for key in keys {
            let name = if key == "FileChooserUI" {
                "javax.swing.internal.plaf.synth.SynthFileChooserUI".to_string()
            } else if matches!(key.as_str(), "ToolBarSeparatorUI" | "PopupMenuSeparatorUI") {
                "javax.swing.plaf.synth.SynthSeparatorUI".to_string()
            } else {
                format!("javax.swing.plaf.synth.Synth{key}")
            };
            d.put(&key, Some(Value::Text(name)));
        }
        d
    }
}

impl NimbusStyle {
    /// Resolve the current Nimbus state before passing properties to Synth.
    /// Nimbus-specific masks may use a different bit order from Synth.
    pub fn synth_style(&self, c: &JComponent, state: &State<'_>) -> super::synth::SynthStyle {
        use super::synth::{ColorType, StateInfo, SynthStyle};
        let mask = self.extended_state(c, state);
        let mut info = StateInfo::default();
        for (name, kind) in [
            ("textForeground", ColorType::Foreground),
            ("background", ColorType::Background),
            ("textForeground", ColorType::TextForeground),
            ("textBackground", ColorType::TextBackground),
            ("focus", ColorType::Focus),
        ] {
            if let Some(Value::Color(rgb)) = self.get(mask, name) {
                info.colors.insert(kind, *rgb);
            }
        }
        for key in self
            .values
            .keys()
            .chain(self.rules.values().flat_map(|rule| rule.keys()))
        {
            if let Some(v) = self.get(mask, key) {
                info.values
                    .insert(format!("{}.{key}", self.prefix), v.clone());
            }
        }
        SynthStyle {
            opaque: matches!(self.get(mask, "opaque"), Some(Value::Boolean(true))),
            insets: self.insets(c),
            states: vec![info],
            ..Default::default()
        }
    }
}
