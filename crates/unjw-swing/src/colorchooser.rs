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
    pub const DISABLED: Self = Self {
        brighter: true,
        percent: 50,
    };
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
        pixels
            .iter()
            .map(|&p| Self::DISABLED.filter_rgb(p))
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChooserPanel {
    Swatches,
    Model(ColorModel),
    Custom(usize),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelLabel {
    pub name: String,
    pub mnemonic: i32,
    pub displayed_mnemonic_index: i32,
}
impl ChooserPanel {
    pub fn label(self, theme: crate::Theme, locale: &str) -> Option<PanelLabel> {
        let prefix = match self {
            Self::Swatches => "ColorChooser.swatches".to_owned(),
            Self::Model(model) => model.key(""),
            Self::Custom(_) => return None,
        };
        let text = |suffix: &str| theme.string(locale, &format!("{prefix}{suffix}"));
        let number = |suffix: &str| text(suffix).and_then(|s| s.parse().ok()).unwrap_or(-1);
        Some(PanelLabel {
            name: text("NameText")?,
            mnemonic: number("Mnemonic"),
            displayed_mnemonic_index: number("DisplayedMnemonicIndex"),
        })
    }
}
pub struct ColorChooserComponentFactory;
impl ColorChooserComponentFactory {
    pub fn preview_panel(theme: crate::Theme, locale: &str) -> DefaultPreviewPanel {
        DefaultPreviewPanel {
            sample_text: theme
                .string(locale, "ColorChooser.sampleText")
                .unwrap_or_default(),
            old_color: None,
        }
    }
    pub fn default_chooser_panels() -> Vec<ChooserPanel> {
        use ChooserPanel::*;
        use ColorModel::*;
        vec![Swatches, Model(Hsv), Model(Hsl), Model(Rgb), Model(Cmyk)]
    }
}
type RebuildPanels<M> = Box<dyn Fn(&JColorChooser<M>)>;
pub struct JColorChooser<M: ColorSelectionModel = DefaultColorSelectionModel> {
    ui_listener: Option<(crate::ListenerId, crate::Callback<u32>)>,
    rebuild_panels: Option<RebuildPanels<M>>,
    pub component: crate::controls::JComponent,
    pub model: M,
    pub preview_panel: Option<usize>,
    panels: Vec<ChooserPanel>,
    pub drag_enabled: bool,
    pub theme: crate::Theme,
    pub locale: String,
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
            ui_listener: None,
            rebuild_panels: None,
            component: Default::default(),
            panels: ColorChooserComponentFactory::default_chooser_panels(),
            drag_enabled: false,
            theme: crate::Theme::Metal,
            locale: "en".into(),
            changes: Default::default(),
        }
    }
    pub fn color(&self) -> u32 {
        self.model.selected_color()
    }
    pub fn set_color(&mut self, color: u32) {
        self.model.set_selected_color(color)
    }
    pub fn set_drag_enabled(
        &mut self,
        enabled: bool,
        headless: bool,
    ) -> Result<(), crate::filechooser::HeadlessException> {
        if enabled && headless {
            return Err(crate::filechooser::HeadlessException);
        }
        self.drag_enabled = enabled;
        Ok(())
    }
    pub fn set_rgb(&mut self, r: u8, g: u8, b: u8) {
        self.set_color(u32::from_be_bytes([255, r, g, b]))
    }
    pub fn set_packed_rgb(&mut self, value: u32) {
        self.set_color(value | 0xff000000)
    }
    pub(crate) fn bind_panels(&mut self, update: crate::Callback<u32>, rebuild: RebuildPanels<M>) {
        self.unbind_panels();
        let notify = update.clone();
        let id = self.model.listeners().add(move |arg| notify(arg));
        self.ui_listener = Some((id, update));
        self.rebuild_panels = Some(rebuild);
    }
    pub(crate) fn unbind_panels(&mut self) {
        if let Some((id, _)) = self.ui_listener.take() {
            self.model.listeners().remove(&id);
        }
        self.rebuild_panels = None;
    }
    pub fn set_selection_model(&mut self, model: M) {
        if let Some((id, update)) = &mut self.ui_listener {
            self.model.listeners().remove(id);
            let notify = update.clone();
            *id = model.listeners().add(move |arg| notify(arg));
            update(&model.selected_color());
        }
        self.model = model;
        self.changes.fire("selectionModel")
    }
    fn panels_changed(&self) {
        if let Some(rebuild) = &self.rebuild_panels {
            rebuild(self);
        }
        self.changes.fire("chooserPanels");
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
        self.panels_changed()
    }
    pub fn add_chooser_panel(&mut self, panel: ChooserPanel) {
        self.panels.push(panel);
        self.panels_changed()
    }
    pub fn remove_chooser_panel(&mut self, panel: ChooserPanel) -> Option<ChooserPanel> {
        let index = self.panels.iter().position(|p| *p == panel)?;
        let removed = self.panels.remove(index);
        self.panels_changed();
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

use crate::{
    Rectangle,
    panes::Dimension,
    text::formatter::{AbstractFormatter, ParseException},
};
pub struct SlidingSpinner {
    pub minimum: i32,
    pub maximum: i32,
    pub visible: bool,
    value: f32,
    integer: i32,
}
impl SlidingSpinner {
    pub fn new(minimum: i32, maximum: i32) -> Self {
        Self {
            minimum,
            maximum: maximum.max(minimum),
            value: 0.,
            integer: minimum,
            visible: true,
        }
    }
    pub fn value(&self) -> f32 {
        self.value
    }
    pub fn integer(&self) -> i32 {
        self.integer
    }
    pub fn set_value(&mut self, value: f32) {
        self.value = value;
        self.integer = (self.minimum
            + ((self.maximum - self.minimum) as f32 * value.clamp(0., 1.)) as i32)
            .clamp(self.minimum, self.maximum)
    }
    pub fn state_changed(&mut self, integer: i32) {
        self.integer = integer.clamp(self.minimum, self.maximum);
        self.value =
            (self.integer - self.minimum) as f32 / (self.maximum - self.minimum).max(1) as f32
    }
}
impl ColorPanel {
    fn axes(&self) -> (usize, usize, usize) {
        match self.axis {
            1 => (0, 2, 1),
            2 => (0, 1, 2),
            _ => (1, 2, 0),
        }
    }
    pub fn values(&self) -> (f32, f32, f32) {
        let (x, y, z) = self.axes();
        (
            self.channels[x],
            1. - self.channels[y],
            1. - self.channels[z],
        )
    }
    pub fn strip_color(&self, y: f32) -> u32 {
        let (a, b, z) = self.axes();
        let mut v = self.channels;
        for i in [a, b] {
            let default = self.model.default_value(i);
            if default >= 0. {
                v[i] = default
            }
        }
        v[z] = 1. - y;
        self.model.color(v)
    }
    pub fn set_diagram_values(&mut self, x: f32, y: f32) {
        let (a, b, _) = self.axes();
        self.channels[a] = x.clamp(0., 1.);
        self.channels[b] = 1. - y.clamp(0., 1.);
    }
    pub fn set_strip_value(&mut self, z: f32) {
        self.channels[self.axes().2] = 1. - z.clamp(0., 1.)
    }
}
pub struct DiagramComponent {
    pub diagram: bool,
    pub bounds: Rectangle,
    pub enabled: bool,
    pixels: Vec<u32>,
}
impl DiagramComponent {
    pub fn new(diagram: bool, bounds: Rectangle) -> Self {
        Self {
            diagram,
            bounds,
            enabled: true,
            pixels: vec![],
        }
    }
    pub fn render(&mut self, panel: &ColorPanel) -> &[u32] {
        let w = self.bounds.width.max(0) as usize;
        let h = self.bounds.height.max(0) as usize;
        self.pixels.clear();
        if w == 0 || h == 0 {
            return &self.pixels;
        }
        let dx = 1. / (w - 1).max(1) as f32;
        let dy = 1. / (h - 1).max(1) as f32;
        let mut y = 0.;
        for _ in 0..h {
            if self.diagram {
                let mut x = 0.;
                for _ in 0..w {
                    self.pixels.push(panel.diagram_color(x, y) | 0xff000000);
                    x += dx
                }
            } else {
                self.pixels
                    .resize(self.pixels.len() + w, panel.strip_color(y) | 0xff000000)
            }
            y += dy;
        }
        &self.pixels
    }
    pub fn marker(&self, panel: &ColorPanel) -> Vec<(i32, i32, i32, i32)> {
        let b = self.bounds;
        if !self.enabled || b.width <= 0 || b.height <= 0 {
            return vec![];
        }
        let (x, y, z) = panel.values();
        let row = |v: f32| b.y + ((b.height - 1) as f32 * v) as i32;
        if self.diagram {
            let x = b.x + ((b.width - 1) as f32 * x) as i32;
            let y = row(y);
            vec![(x - 8, y, x + 8, y), (x, y - 8, x, y + 8)]
        } else {
            vec![(b.x, row(z), b.x + b.width - 1, row(z))]
        }
    }
    /// The cursor is drawn in XOR mode with black ink on a white XOR color.
    /// Both strokes include the center, leaving that pixel unchanged.
    pub fn render_with_cursor(&mut self, panel: &ColorPanel) -> &[u32] {
        self.render(panel);
        let b = self.bounds;
        for (x1, y1, x2, y2) in self.marker(panel) {
            for y in y1.max(b.y)..=y2.min(b.y + b.height - 1) {
                for x in x1.max(b.x)..=x2.min(b.x + b.width - 1) {
                    let offset = (y - b.y) as usize * b.width as usize + (x - b.x) as usize;
                    self.pixels[offset] ^= 0x00ff_ffff;
                }
            }
        }
        &self.pixels
    }
    pub fn mouse_dragged(&self, panel: &mut ColorPanel, x: i32, y: i32) -> bool {
        let b = self.bounds;
        if !self.enabled || b.width <= 0 || b.height <= 0 {
            return false;
        }
        let y = (y - b.y) as f32 / (b.height - 1).max(1) as f32;
        if self.diagram {
            panel.set_diagram_values((x - b.x) as f32 / (b.width - 1).max(1) as f32, y)
        } else {
            panel.set_strip_value(y)
        }
        true
    }
}
pub struct ValueFormatter {
    pub length: usize,
    pub hex: bool,
}
impl ValueFormatter {
    fn digit(&self, unit: u16) -> Option<u16> {
        use crate::text::formatter::decimal_value;
        match unit {
            0x41..=0x46 | 0x61..=0x66 | 0xff21..=0xff26 | 0xff41..=0xff46 if self.hex => {
                Some(10 + (unit & 0xf) - 1)
            }
            _ => decimal_value(unit),
        }
    }

    /// Swing's document offsets and field length count UTF-16 code units.
    pub fn replace(
        &self,
        text: &str,
        r: std::ops::Range<usize>,
        replacement: &str,
    ) -> Option<String> {
        let mut out = text.encode_utf16().collect::<Vec<_>>();
        out.get(r.clone())?;
        if !replacement.encode_utf16().all(|u| self.digit(u).is_some()) {
            return None;
        }
        out.splice(r, replacement.to_uppercase().encode_utf16());
        if out.len() > self.length {
            return None;
        }
        String::from_utf16(&out).ok()
    }
}
impl AbstractFormatter<i32> for ValueFormatter {
    fn string_to_value(&self, t: &[u16]) -> Result<i32, ParseException> {
        let (negative, digits) = match t {
            [45, rest @ ..] => (true, rest),
            [43, rest @ ..] => (false, rest),
            _ => (false, t),
        };
        if digits.is_empty() {
            return Err(ParseException(0));
        }
        // Accumulate negatively so the minimum signed value is representable.
        let mut value = 0i32;
        for &unit in digits {
            let d = self.digit(unit).ok_or(ParseException(0))?;
            value = value
                .checked_mul(if self.hex { 16 } else { 10 })
                .and_then(|n| n.checked_sub(i32::from(d)))
                .ok_or(ParseException(0))?;
        }
        if negative {
            Ok(value)
        } else {
            value.checked_neg().ok_or(ParseException(0))
        }
    }
    fn value_to_string(&self, v: Option<&i32>) -> Result<Vec<u16>, ParseException> {
        let mut v = *v.ok_or(ParseException(0))?;
        if !self.hex {
            return Ok(v.to_string().encode_utf16().collect());
        }
        let mut units = vec![0; self.length];
        for u in units.iter_mut().rev() {
            *u = b"0123456789ABCDEF"[(v & 15) as usize] as u16;
            v >>= 4
        }
        Ok(units)
    }
}
pub trait AbstractColorChooserPanel {
    fn update_chooser(&mut self, model: &dyn ColorSelectionModel);
    fn display_name(&self) -> &str;
    fn set_color_transparency_selection_enabled(
        &mut self,
        enabled: bool,
        model: &mut dyn ColorSelectionModel,
    );
}
pub struct ColorChooserPanel {
    pub panel: ColorPanel,
    pub spinners: Vec<SlidingSpinner>,
    pub hex_value: u32,
    pub name: String,
}
impl ColorChooserPanel {
    pub fn new(model: ColorModel, color: u32, name: String) -> Self {
        let panel = ColorPanel::new(model, color);
        let spinners = (0..model.labels().len())
            .map(|i| {
                let mut s = SlidingSpinner::new(0, model.maximum(i));
                s.set_value(panel.channels[i]);
                s
            })
            .collect();
        Self {
            panel,
            spinners,
            hex_value: color & 0xffffff,
            name,
        }
    }
    pub fn edit_hex(&mut self, model: &mut dyn ColorSelectionModel, rgb: u32) {
        model.set_selected_color(model.selected_color() & 0xff000000 | rgb & 0xffffff);
        self.update_chooser(model)
    }
    pub fn edit_channel(&mut self, model: &mut dyn ColorSelectionModel, index: usize, number: i32) {
        if let Some(s) = self.spinners.get_mut(index) {
            if s.visible {
                s.state_changed(number);
                self.panel.channels[index] = s.value();
                let color = self.panel.color();
                model.set_selected_color(color);
                self.hex_value = color & 0xffffff
            }
        }
    }
}
impl ColorChooserPanel {
    pub(crate) fn update_color(&mut self, color: u32) {
        // Preserve the hue chosen for an achromatic color. Converting it
        // through RGB again would discard the user's slider position.
        if self.panel.color() != color {
            self.panel.set_color(color)
        }
        self.hex_value = color & 0xffffff;
        for (s, v) in self.spinners.iter_mut().zip(self.panel.channels) {
            s.set_value(v)
        }
    }
}
impl AbstractColorChooserPanel for ColorChooserPanel {
    fn update_chooser(&mut self, model: &dyn ColorSelectionModel) {
        self.update_color(model.selected_color());
    }
    fn display_name(&self) -> &str {
        &self.name
    }
    fn set_color_transparency_selection_enabled(
        &mut self,
        enabled: bool,
        model: &mut dyn ColorSelectionModel,
    ) {
        if self.panel.transparency_enabled != enabled {
            self.panel.transparency_enabled = enabled;
            self.spinners.last_mut().unwrap().visible = enabled;
            model.set_selected_color(self.panel.color());
            self.update_chooser(model)
        }
    }
}

use crate::{
    border::{Graphics, Insets},
    utilities::FontMetrics,
};
pub struct CenterLayout;
impl CenterLayout {
    pub fn layout(size: Dimension, i: Insets, child: Dimension) -> Rectangle {
        Rectangle::new(
            i.left + (size.width - i.left - i.right) / 2 - child.width / 2,
            i.top + (size.height - i.top - i.bottom) / 2 - child.height / 2,
            child.width,
            child.height,
        )
    }
    pub fn preferred_size(i: Insets, child: Dimension) -> Dimension {
        Dimension::new(
            child.width + i.left + i.right,
            child.height + i.top + i.bottom,
        )
    }
}
pub struct SmartGridLayout {
    pub columns: usize,
    pub rows: usize,
}
impl SmartGridLayout {
    fn sizes(&self, children: &[Dimension]) -> (Vec<i32>, Vec<i32>) {
        let mut columns = vec![1; self.columns];
        let mut rows = vec![1; self.rows];
        for (i, c) in children.iter().take(self.columns * self.rows).enumerate() {
            let x = i % self.columns;
            let y = i / self.columns;
            columns[x] = columns[x].max(c.width);
            rows[y] = rows[y].max(c.height)
        }
        (columns, rows)
    }
    pub fn preferred_size(&self, children: &[Dimension], i: Insets) -> Dimension {
        let (x, y) = self.sizes(children);
        let sum = |a: Vec<i32>| a.iter().sum::<i32>() + 2 * a.len().saturating_sub(1) as i32;
        CenterLayout::preferred_size(i, Dimension::new(sum(x), sum(y)))
    }
    pub fn layout(
        &self,
        children: &[Dimension],
        i: Insets,
        width: i32,
        ltr: bool,
    ) -> Vec<Rectangle> {
        let (columns, rows) = self.sizes(children);
        let mut result = Vec::new();
        let mut y = i.top;
        for h in rows {
            let mut x = if ltr { i.left } else { width - i.right };
            for &w in &columns {
                if result.len() == children.len() {
                    return result;
                }
                if !ltr {
                    x -= w
                }
                result.push(Rectangle::new(x, y, w, h));
                x += if ltr { w + 2 } else { -2 }
            }
            y += h + 2
        }
        result
    }
}
pub struct DefaultPreviewPanel {
    pub sample_text: String,
    pub old_color: Option<u32>,
}
impl DefaultPreviewPanel {
    pub fn preferred_size(&self, m: &dyn FontMetrics) -> Dimension {
        Self::measured_size(m.width(&self.sample_text), m.height())
    }
    pub fn measured_size(width: i32, height: i32) -> Dimension {
        Dimension::new(
            150i32.wrapping_add(width),
            height.wrapping_add(5).wrapping_mul(3),
        )
    }
    pub fn paint(
        &mut self,
        g: &mut dyn Graphics,
        m: &dyn FontMetrics,
        r: Rectangle,
        color: u32,
        bg: u32,
        ltr: bool,
    ) {
        let old = *self.old_color.get_or_insert(color);
        Self::draw(
            r,
            Dimension::new(m.width(&self.sample_text), m.height()),
            ltr,
            [bg, old, color, 0xffffffff, 0xff000000],
            |text, color, r| {
                if text {
                    g.label(&self.sample_text, color, r)
                } else {
                    g.fill(color, r)
                }
            },
        );
    }

    /// The host may supply either ARGB pixels or references to AWT colors.
    pub fn draw<C: Copy>(
        r: Rectangle,
        text: Dimension,
        ltr: bool,
        [bg, old, color, white, black]: [C; 5],
        mut draw: impl FnMut(bool, C, Rectangle),
    ) {
        draw(false, bg, r);
        let w = text.width;
        let h = text.height;
        let (s, t, b) = if ltr {
            (0, 85, 100 + w)
        } else {
            (65 + w, 50, 0)
        };
        let rect = |x, y, w, h| Rectangle::new(r.x + x, r.y + y, w, h);
        draw(false, old, rect(b, 0, 50, 27));
        draw(false, color, rect(b, 27, 50, 27));
        for row in 0..3 {
            let y = row * (h + 5);
            if row > 0 {
                draw(
                    false,
                    if row == 1 { color } else { white },
                    rect(t + 5, y, w + 5, h + 2),
                )
            }
            draw(
                true,
                if row == 1 { black } else { color },
                rect(t + 7, y + 2, w, h),
            )
        }
        for (col, (outer, inner, bottom)) in [
            (white, white, color),
            (black, white, white),
            (white, black, black),
        ]
        .into_iter()
        .enumerate()
        {
            let x = s + 30 * col as i32;
            draw(false, outer, rect(x, 0, 25, 25));
            draw(false, color, rect(x + 5, 5, 15, 15));
            draw(false, inner, rect(x + 10, 10, 5, 5));
            draw(false, bottom, rect(x, 30, 25, 25));
            if col > 0 {
                draw(false, color, rect(x + 5, 35, 15, 15))
            }
        }
    }
}
pub struct SwatchPanel {
    pub colors: Vec<u32>,
    pub columns: usize,
    pub cell: Dimension,
    pub selected: usize,
    pub mirrored: bool,
}
impl SwatchPanel {
    pub fn main(cell: Dimension) -> Self {
        let data: &[u8; 837] = include_bytes!("../resources/swatches.rgb");
        let colors = data
            .chunks_exact(3)
            .map(|v| u32::from_be_bytes([255, v[0], v[1], v[2]]))
            .collect();
        Self {
            colors,
            columns: 31,
            cell,
            selected: 0,
            mirrored: false,
        }
    }
    pub fn preferred_size(&self) -> Dimension {
        Dimension::new(
            self.columns as i32 * (self.cell.width + 1) - 1,
            self.colors.len().div_ceil(self.columns) as i32 * (self.cell.height + 1) - 1,
        )
    }
    fn index_at(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || self.cell.width < 0 || self.cell.height < 0 {
            return None;
        }
        let col = (x / (self.cell.width + 1)) as usize;
        let row = (y / (self.cell.height + 1)) as usize;
        if col >= self.columns {
            return None;
        }
        let at = row * self.columns
            + if self.mirrored {
                self.columns - col - 1
            } else {
                col
            };
        (at < self.colors.len()).then_some(at)
    }
    pub fn color_at(&self, x: i32, y: i32) -> Option<u32> {
        Some(self.colors[self.index_at(x, y)?])
    }
    pub fn tool_tip_text(&self, x: i32, y: i32) -> Option<String> {
        let [_, r, g, b] = self.color_at(x, y)?.to_be_bytes();
        Some(format!("{r}, {g}, {b}"))
    }
    pub fn select_at(&mut self, x: i32, y: i32) -> Option<u32> {
        let at = self.index_at(x, y)?;
        let color = self.colors[at];
        self.selected = at;
        Some(color)
    }
    pub fn move_selection(&mut self, dx: i32, dy: i32) {
        if self.colors.is_empty() || self.columns == 0 {
            return;
        }
        let n = self.columns as i32;
        let x = (self.selected as i32 % n + if self.mirrored { -dx } else { dx }).clamp(0, n - 1);
        let y = (self.selected as i32 / n + dy).clamp(0, (self.colors.len() as i32 - 1) / n);
        self.selected = ((y * n + x) as usize).min(self.colors.len() - 1)
    }
    pub fn paint(&self, g: &mut dyn Graphics, focus: bool) {
        let size = self.preferred_size();
        self.paint_in(g, focus, Rectangle::new(0, 0, size.width, size.height))
    }
    pub fn paint_in(&self, g: &mut dyn Graphics, focus: bool, bounds: Rectangle) {
        let w = self.cell.width;
        let h = self.cell.height;
        for (i, &color) in self.colors.iter().enumerate() {
            let col = i % self.columns;
            let x = (if self.mirrored {
                self.columns - 1 - col
            } else {
                col
            }) as i32
                * (w + 1);
            let y = (i / self.columns) as i32 * (h + 1);
            let x = x + bounds.x;
            let y = y + bounds.y;
            let r = Rectangle::new(x, y, w, h);
            if !bounds.contains(r) {
                continue;
            }
            g.fill(color, r);
            g.line(0xff000000, x + w - 1, y, x + w - 1, y + h - 1);
            g.line(0xff000000, x, y + h - 1, x + w - 1, y + h - 1);
            if focus && i == self.selected {
                let [_, red, green, blue] = color.to_be_bytes();
                let contrast = |v| if v < 125 { 255 } else { 0 };
                let c = u32::from_be_bytes([255, contrast(red), contrast(green), contrast(blue)]);
                g.line(c, x, y, x + w - 1, y);
                g.line(c, x, y, x, y + h - 1);
                g.line(c, x + w - 1, y, x + w - 1, y + h - 1);
                g.line(c, x, y + h - 1, x + w - 1, y + h - 1);
                g.line(c, x, y, x + w - 1, y + h - 1);
                g.line(c, x, y + h - 1, x + w - 1, y)
            }
        }
    }
}
pub struct DefaultSwatchChooserPanel {
    pub main: SwatchPanel,
    pub recent: SwatchPanel,
}
impl DefaultSwatchChooserPanel {
    pub fn new(main: Dimension, recent: Dimension, initial: u32, ltr: bool) -> Self {
        Self {
            main: SwatchPanel {
                mirrored: !ltr,
                ..SwatchPanel::main(main)
            },
            recent: SwatchPanel {
                colors: vec![initial; 35],
                columns: 5,
                cell: recent,
                selected: 0,
                mirrored: !ltr,
            },
        }
    }
    pub fn selected_color(&mut self, recent: bool) -> Option<u32> {
        let panel = if recent { &self.recent } else { &self.main };
        let color = *panel.colors.get(panel.selected)?;
        if !recent && !self.recent.colors.is_empty() {
            self.recent.colors.rotate_right(1);
            self.recent.colors[0] = color;
        }
        Some(color)
    }
    pub fn choose(&mut self, model: &mut dyn ColorSelectionModel, recent: bool) {
        if let Some(color) = self.selected_color(recent) {
            model.set_selected_color(color)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorDialogAction {
    Ok,
    Cancel,
    Reset,
}
pub struct ColorChooserDialog<C, M: ColorSelectionModel = DefaultColorSelectionModel> {
    pub dialog: crate::windows::JDialog<C>,
    pub chooser: JColorChooser<M>,
    initial: u32,
    pub result: Option<u32>,
    pub actions: EventListenerList<(ColorDialogAction, u32)>,
}
impl<M: ColorSelectionModel> JColorChooser<M> {
    /// The host supplies the AWT component handles for the content, glass
    /// pane and default button, as it does for other root-pane windows.
    pub fn create_dialog<C: 'static>(
        self,
        mut dialog: crate::windows::JDialog<C>,
        ok: std::rc::Rc<C>,
    ) -> ColorChooserDialog<C, M> {
        dialog.window.root.set_default_button(Some(ok));
        if dialog.undecorated {
            dialog.window.root.decoration_style =
                crate::desktop::WindowDecorationStyle::ColorChooserDialog;
        }
        ColorChooserDialog {
            initial: self.color(),
            chooser: self,
            dialog,
            result: None,
            actions: Default::default(),
        }
    }
}
impl<C, M: ColorSelectionModel> ColorChooserDialog<C, M> {
    pub fn show(&mut self) {
        self.initial = self.chooser.color();
        self.result = None;
        self.dialog.window.set_visible(true)
    }
    pub fn perform(&mut self, action: ColorDialogAction) {
        if !self.dialog.window.is_visible() {
            return;
        }
        if action == ColorDialogAction::Reset {
            self.chooser.set_color(self.initial);
            self.chooser.component.repaint();
            return;
        }
        let color = self.chooser.color();
        self.result = (action == ColorDialogAction::Ok).then_some(color);
        self.actions.fire((action, color));
        self.dialog.window.set_visible(false);
    }
    pub fn close(&mut self) {
        self.perform(ColorDialogAction::Cancel)
    }
    pub fn key_pressed(&mut self, code: i32) -> bool {
        if !self.dialog.window.is_visible() {
            return false;
        }
        match code {
            10 => self.perform(ColorDialogAction::Ok),
            27 => self.close(),
            _ => return false,
        }
        true
    }
}
impl JColorChooser {
    pub fn show_dialog<C: 'static>(
        initial: Option<u32>,
        transparency: bool,
        mut dialog: crate::windows::JDialog<C>,
        ok: std::rc::Rc<C>,
        host: impl FnOnce(&mut ColorChooserDialog<C>, &crate::plaf::basic::BasicColorChooserUI),
    ) -> Option<u32> {
        use crate::plaf::{ComponentUI, basic::BasicColorChooserUI};
        let chooser = Self::new(DefaultColorSelectionModel::new(
            initial.unwrap_or(0xffffffff),
        ));
        dialog.modal = true;
        let mut dialog = chooser.create_dialog(dialog, ok);
        let ui = BasicColorChooserUI::default();
        ui.install_ui(&mut dialog.chooser);
        ui.set_transparency_enabled(&mut dialog.chooser, transparency);
        dialog.show();
        host(&mut dialog, &ui);
        dialog.close();
        ui.uninstall_ui(&mut dialog.chooser);
        dialog.dialog.window.dispose();
        dialog.result
    }
}

/// Recompute the selected color when a channel panel shows or hides alpha.
pub fn channel_color(index: i32, argb: i32, enabled: i32) -> i32 {
    let panels = ColorChooserComponentFactory::default_chooser_panels();
    let Some(ChooserPanel::Model(model)) = panels.get(index as usize) else {
        return argb;
    };
    let mut panel = ColorPanel::new(*model, argb as u32);
    panel.transparency_enabled = enabled != 0;
    panel.color() as i32
}
