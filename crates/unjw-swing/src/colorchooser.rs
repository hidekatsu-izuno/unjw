//! Color chooser component models. Colors are packed ARGB values.
use crate::EventListenerList;
pub trait ColorSelectionModel {
    fn selected_color(&self) -> u32;
    fn set_selected_color(&mut self, color: u32);
    fn listeners(&self) -> &EventListenerList<u32>;
}
pub struct DefaultColorSelectionModel {
    color: u32,
    changes: EventListenerList<u32>,
}
impl Default for DefaultColorSelectionModel {
    fn default() -> Self {
        Self::new(0xffffffff)
    }
}
impl DefaultColorSelectionModel {
    pub fn new(color: u32) -> Self {
        Self {
            color,
            changes: Default::default(),
        }
    }
}
impl ColorSelectionModel for DefaultColorSelectionModel {
    fn selected_color(&self) -> u32 {
        self.color
    }
    fn set_selected_color(&mut self, color: u32) {
        if color != self.color {
            self.color = color;
            self.changes.fire(color);
        }
    }
    fn listeners(&self) -> &EventListenerList<u32> {
        &self.changes
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorModel {
    #[default]
    Rgb,
    Hsv,
    Hsl,
    Cmyk,
}
impl ColorModel {
    pub fn labels(self) -> &'static [&'static str] {
        match self {
            Self::Rgb => &["Red", "Green", "Blue", "Alpha"],
            Self::Hsv => &["Hue", "Saturation", "Value", "Transparency"],
            Self::Hsl => &["Hue", "Saturation", "Lightness", "Transparency"],
            Self::Cmyk => &["Cyan", "Magenta", "Yellow", "Black", "Alpha"],
        }
    }
    pub fn key(self, suffix: &str) -> String {
        let name = match self {
            Self::Rgb => "rgb",
            Self::Hsv => "hsv",
            Self::Hsl => "hsl",
            Self::Cmyk => "cmyk",
        };
        format!("ColorChooser.{name}{suffix}")
    }
    pub fn label_key(self, index: usize) -> String {
        self.key(&format!("{}Text", self.labels()[index]))
    }
    pub fn maximum(self, index: usize) -> i32 {
        match self {
            Self::Rgb | Self::Cmyk => 255,
            _ if index == 0 => 360,
            _ => 100,
        }
    }
    pub fn default_value(self, index: usize) -> f32 {
        match self {
            Self::Rgb | Self::Cmyk => 0.,
            _ if index == 0 => -1.,
            Self::Hsl if index == 2 => 0.5,
            _ => 1.,
        }
    }
    pub fn components(self, argb: u32) -> [f32; 5] {
        let [a, r, g, b] = argb.to_be_bytes().map(|v| f32::from(v) / 255.);
        let hi = r.max(g).max(b);
        let lo = r.min(g).min(b);
        let delta = hi - lo;
        let h = if delta == 0. {
            0.
        } else if hi == r {
            let t = (g - b) / delta;
            if t < 0. { t + 6. } else { t }
        } else if hi == g {
            2. + (b - r) / delta
        } else {
            4. + (r - g) / delta
        } / 6.;
        match self {
            Self::Rgb => [r, g, b, a, 0.],
            Self::Cmyk => {
                let ink = |v| if hi > 0. { 1. - v / hi } else { 0. };
                [ink(r), ink(g), ink(b), 1. - hi, a]
            }
            Self::Hsv => [h, if delta > 0. { delta / hi } else { 0. }, hi, 1. - a, 0.],
            Self::Hsl => {
                let sum = hi + lo;
                let s = if delta == 0. {
                    0.
                } else if sum > 1. {
                    delta / (2. - sum)
                } else {
                    delta / sum
                };
                [h, s, sum / 2., 1. - a, 0.]
            }
        }
    }
    pub fn color(self, [h, s, v, t, a]: [f32; 5]) -> u32 {
        let hue = if h < 1. { h * 6. } else { 0. };
        let [a, r, g, b] = match self {
            Self::Rgb => [t, h, s, v],
            Self::Cmyk => {
                let c = |x| 1. + x * t - t - x;
                [a, c(h), c(s), c(v)]
            }
            Self::Hsv => {
                let f = hue - hue.trunc();
                let p = v * (1. - s);
                let q = v * (1. - s * f);
                let u = v * (1. - s * (1. - f));
                let [r, g, b] = match hue as i32 {
                    0 => [v, u, p],
                    1 => [q, v, p],
                    2 => [p, v, u],
                    3 => [p, q, v],
                    4 => [u, p, v],
                    5 => [v, p, q],
                    _ => [v, v, v],
                };
                [1. - t, r, g, b]
            }
            Self::Hsl => {
                let q = v + s * if v > 0.5 { 1. - v } else { v };
                let p = 2. * v - q;
                let channel = |x: f32| {
                    if x < 1. {
                        p + (q - p) * x
                    } else if x < 3. {
                        q
                    } else if x < 4. {
                        p + (q - p) * (4. - x)
                    } else {
                        p
                    }
                };
                [
                    1. - t,
                    channel(if hue < 4. { hue + 2. } else { hue - 4. }),
                    channel(hue),
                    channel(if hue < 2. { hue + 4. } else { hue - 2. }),
                ]
            }
        };
        u32::from_be_bytes([a, r, g, b].map(|x| (x * 255.) as u8))
    }
}
pub struct GrayFilter {
    pub brighter: bool,
    pub percent: i32,
}
impl GrayFilter {
    pub fn filter_rgb(&self, rgb: u32) -> u32 {
        let [a, r, g, b] = rgb.to_be_bytes();
        let gray = ((0.30 * f64::from(r) + 0.59 * f64::from(g) + 0.11 * f64::from(b)) / 3.) as i32;
        let scale = 100i32.wrapping_sub(self.percent);
        let gray = if self.brighter {
            255 - (255 - gray).wrapping_mul(scale) / 100
        } else {
            gray.wrapping_mul(scale) / 100
        };
        let x = gray.clamp(0, 255) as u8;
        u32::from_be_bytes([a, x, x, x])
    }
    pub fn create_disabled_image(pixels: &[u32]) -> Vec<u32> {
        let filter = Self {
            brighter: true,
            percent: 50,
        };
        pixels.iter().map(|&p| filter.filter_rgb(p)).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChooserPanel {
    Swatches,
    Model(ColorModel),
    Custom(usize),
}
pub struct ColorChooserComponentFactory;
impl ColorChooserComponentFactory {
    pub fn default_chooser_panels() -> Vec<ChooserPanel> {
        use ChooserPanel::*;
        use ColorModel::*;
        vec![Swatches, Model(Hsv), Model(Hsl), Model(Rgb), Model(Cmyk)]
    }
}
pub struct JColorChooser<M: ColorSelectionModel = DefaultColorSelectionModel> {
    pub model: M,
    pub preview_panel: Option<usize>,
    panels: Vec<ChooserPanel>,
    pub drag_enabled: bool,
    pub changes: EventListenerList<&'static str>,
}
impl Default for JColorChooser {
    fn default() -> Self {
        Self::new(Default::default())
    }
}
impl<M: ColorSelectionModel> JColorChooser<M> {
    pub fn new(model: M) -> Self {
        Self {
            model,
            preview_panel: None,
            panels: ColorChooserComponentFactory::default_chooser_panels(),
            drag_enabled: false,
            changes: Default::default(),
        }
    }
    pub fn color(&self) -> u32 {
        self.model.selected_color()
    }
    pub fn set_color(&mut self, color: u32) {
        self.model.set_selected_color(color)
    }
    pub fn set_rgb(&mut self, r: u8, g: u8, b: u8) {
        self.set_color(u32::from_be_bytes([255, r, g, b]))
    }
    pub fn set_packed_rgb(&mut self, value: u32) {
        self.set_color(value | 0xff000000)
    }
    pub fn set_selection_model(&mut self, model: M) {
        self.model = model;
        self.changes.fire("selectionModel")
    }
    pub fn set_preview_panel(&mut self, preview: Option<usize>) {
        if self.preview_panel != preview {
            self.preview_panel = preview;
            self.changes.fire("previewPanel")
        }
    }
    pub fn panels(&self) -> &[ChooserPanel] {
        &self.panels
    }
    pub fn set_chooser_panels(&mut self, panels: Vec<ChooserPanel>) {
        self.panels = panels;
        self.changes.fire("chooserPanels")
    }
    pub fn add_chooser_panel(&mut self, panel: ChooserPanel) {
        self.panels.push(panel);
        self.changes.fire("chooserPanels")
    }
    pub fn remove_chooser_panel(&mut self, panel: ChooserPanel) -> Option<ChooserPanel> {
        let index = self.panels.iter().position(|p| *p == panel)?;
        let removed = self.panels.remove(index);
        self.changes.fire("chooserPanels");
        Some(removed)
    }
}
pub struct ColorPanel {
    pub model: ColorModel,
    pub channels: [f32; 5],
    pub axis: usize,
    pub transparency_enabled: bool,
}
impl ColorPanel {
    pub fn new(model: ColorModel, color: u32) -> Self {
        Self {
            model,
            channels: model.components(color),
            axis: 0,
            transparency_enabled: true,
        }
    }
    pub fn set_color(&mut self, color: u32) {
        self.channels = self.model.components(color)
    }
    pub fn color(&self) -> u32 {
        let color = self.model.color(self.channels);
        if self.transparency_enabled {
            color
        } else {
            color | 0xff000000
        }
    }
    pub fn set_channel(&mut self, index: usize, value: i32) -> bool {
        if index >= self.model.labels().len() {
            return false;
        }
        let maximum = self.model.maximum(index);
        self.channels[index] = value.clamp(0, maximum) as f32 / maximum as f32;
        true
    }
    pub fn diagram_color(&self, x: f32, y: f32) -> u32 {
        let mut values = self.channels;
        let mut axes = (0..3).filter(|i| *i != self.axis);
        values[axes.next().unwrap()] = x.clamp(0., 1.);
        values[axes.next().unwrap()] = 1. - y.clamp(0., 1.);
        self.model.color(values)
    }
}
pub struct RecentSwatchPanel {
    pub colors: Vec<u32>,
    pub columns: usize,
}
impl RecentSwatchPanel {
    pub fn new(initial: u32) -> Self {
        Self {
            colors: vec![initial; 35],
            columns: 5,
        }
    }
    pub fn set_most_recent_color(&mut self, color: u32) {
        if !self.colors.is_empty() {
            self.colors.rotate_right(1);
            self.colors[0] = color
        }
    }
    pub fn color_at(&self, row: usize, column: usize, ltr: bool) -> Option<u32> {
        if column >= self.columns {
            return None;
        }
        let x = if ltr {
            column
        } else {
            self.columns - 1 - column
        };
        self.colors
            .get(row.checked_mul(self.columns)?.checked_add(x)?)
            .copied()
    }
}
