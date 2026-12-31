//! Synth regions, component state and style resolution.
mod support;
pub use support::*;
mod parser;
pub use parser::*;
mod range;
pub use range::*;
mod delegates;
use super::{ButtonUI, ComponentUI, LabelUI};
use crate::{
    Rectangle,
    border::{Graphics, Insets},
    controls::{AbstractButton, JComponent, JLabel},
    defaults::Value,
    panes::Dimension,
    utilities::{FontMetrics, layout_compound_label},
};
pub use delegates::*;
use std::{collections::BTreeMap, rc::Rc};
pub struct SynthConstants;
impl SynthConstants {
    pub const ENABLED: u32 = 1;
    pub const MOUSE_OVER: u32 = 2;
    pub const PRESSED: u32 = 4;
    pub const DISABLED: u32 = 8;
    pub const FOCUSED: u32 = 256;
    pub const SELECTED: u32 = 512;
    pub const DEFAULT: u32 = 1024;
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub name: String,
    pub subregion: bool,
}
impl Region {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            subregion: matches!(
                name,
                "MenuItemAccelerator"
                    | "ScrollBarTrack"
                    | "ScrollBarThumb"
                    | "SliderTrack"
                    | "SliderThumb"
                    | "SplitPaneDivider"
                    | "TabbedPaneTab"
                    | "TabbedPaneTabArea"
                    | "TabbedPaneContent"
                    | "ToolBarContent"
                    | "TreeCell"
            ),
        }
    }
    pub fn for_ui(id: &str) -> Option<Self> {
        Some(Self::new(id.strip_suffix("UI")?))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ColorType {
    Foreground,
    Background,
    TextForeground,
    TextBackground,
    Focus,
    Custom(u32),
}
#[derive(Default, Clone)]
pub struct StateInfo {
    pub mask: u32,
    pub colors: BTreeMap<ColorType, u32>,
    pub values: BTreeMap<String, Value>,
}
#[derive(Default, Clone)]
pub struct SynthStyle {
    pub opaque: bool,
    pub insets: Insets,
    pub states: Vec<StateInfo>,
    pub defaults: BTreeMap<String, Value>,
}
impl SynthStyle {
    pub fn state_info(&self, state: u32) -> Option<&StateInfo> {
        self.states
            .iter()
            .filter(|s| s.mask & state == s.mask)
            .max_by_key(|s| s.mask.count_ones())
    }
    pub fn get(&self, state: u32, key: &str) -> Option<&Value> {
        self.state_info(state)
            .and_then(|s| s.values.get(key))
            .or_else(|| self.state_info(0)?.values.get(key))
            .or_else(|| self.defaults.get(key))
    }
    pub fn get_int(&self, state: u32, key: &str, default: i32) -> i32 {
        match self.get(state, key) {
            Some(Value::Integer(i)) => *i,
            _ => default,
        }
    }
    pub fn get_boolean(&self, state: u32, key: &str, default: bool) -> bool {
        match self.get(state, key) {
            Some(Value::Boolean(b)) => *b,
            _ => default,
        }
    }
    pub fn get_string(&self, state: u32, key: &str) -> Option<&str> {
        match self.get(state, key) {
            Some(Value::Text(s)) => Some(s),
            _ => None,
        }
    }
    pub fn color_for_state(&self, state: u32, key: ColorType) -> Option<u32> {
        self.state_info(state)
            .and_then(|s| s.colors.get(&key))
            .or_else(|| self.state_info(0)?.colors.get(&key))
            .copied()
    }
    pub fn overlay(&mut self, other: &Self) {
        self.opaque = other.opaque;
        self.insets = other.insets;
        self.defaults.extend(other.defaults.clone());
        for state in &other.states {
            let mut s = if let Some(i) = self.states.iter().position(|s| s.mask == state.mask) {
                self.states.remove(i)
            } else {
                StateInfo {
                    mask: state.mask,
                    ..Default::default()
                }
            };
            s.colors.extend(state.colors.clone());
            s.values.extend(state.values.clone());
            self.states.push(s)
        }
    }
}
pub struct SynthContext<'a> {
    pub component: &'a JComponent,
    pub region: Region,
    pub style: &'a SynthStyle,
    pub state: u32,
}
impl SynthContext<'_> {
    pub fn color(&self, key: ColorType) -> Option<u32> {
        use ColorType::*;
        let c = self.component;
        let property = match key {
            Foreground | TextForeground => c.foreground,
            Background => c.background,
            _ => None,
        };
        let disabled_text = self.state & SynthConstants::DISABLED != 0
            && matches!(
                self.region.name.as_str(),
                "Label" | "MenuItem" | "CheckBoxMenuItem" | "RadioButtonMenuItem"
            )
            && matches!(key, Foreground | TextForeground);
        if !self.region.subregion && !disabled_text && property.is_some() {
            return property;
        }
        self.style.color_for_state(self.state, key).or(property)
    }
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.style.get(self.state, key)
    }
}
pub trait SynthStyleFactory {
    fn style(&self, c: &JComponent, region: &Region) -> SynthStyle;
}
pub struct StyleAssociation {
    pub matcher: Rc<dyn Fn(&str) -> bool>,
    pub by_region: bool,
    pub style: Rc<SynthStyle>,
}
#[derive(Default)]
pub struct DefaultSynthStyleFactory {
    pub associations: Vec<StyleAssociation>,
}
impl SynthStyleFactory for DefaultSynthStyleFactory {
    fn style(&self, c: &JComponent, region: &Region) -> SynthStyle {
        let mut style = SynthStyle::default();
        let name = c.name.as_deref().unwrap_or_default();
        let region = region.name.to_lowercase();
        for association in &self.associations {
            if (association.matcher)(if association.by_region { &region } else { name }) {
                style.overlay(&association.style)
            }
        }
        style
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaintPart {
    Background,
    Foreground,
    Border,
}
pub trait SynthPainter {
    fn paint(&self, ctx: &SynthContext<'_>, part: PaintPart, g: &mut dyn Graphics, r: Rectangle);
}
pub trait SynthIcon {
    fn icon_size(&self, ctx: &SynthContext<'_>) -> Dimension;
    fn paint_icon(&self, ctx: &SynthContext<'_>, g: &mut dyn Graphics, r: Rectangle);
}
pub struct SynthGraphicsUtils;
impl SynthGraphicsUtils {
    pub fn paint_text(
        ctx: &SynthContext<'_>,
        g: &mut dyn Graphics,
        metrics: &dyn FontMetrics,
        label: &JLabel,
        shift: i32,
    ) {
        let icon = if ctx.state & SynthConstants::DISABLED != 0 {
            label.disabled_icon.or(label.icon)
        } else {
            label.icon
        };
        Self::paint_with_icon(ctx, g, metrics, label, shift, icon)
    }
    fn paint_with_icon(
        ctx: &SynthContext<'_>,
        g: &mut dyn Graphics,
        metrics: &dyn FontMetrics,
        label: &JLabel,
        shift: i32,
        icon: Option<usize>,
    ) {
        let c = ctx.component;
        let mut bounds =
            ctx.style
                .insets
                .interior(Rectangle::new(0, 0, c.bounds.width, c.bounds.height));
        bounds.x += shift;
        bounds.y += shift;
        let layout = layout_compound_label(label, metrics, bounds, icon);
        if let Some(id) = icon {
            let r = layout.icon_bounds;
            g.tile(id, r, (r.x, r.y))
        }
        let color = ctx
            .color(ColorType::TextForeground)
            .or_else(|| ctx.color(ColorType::Foreground))
            .unwrap_or(0xff000000);
        layout.paint_text(
            g,
            metrics,
            label.displayed_mnemonic_index,
            color,
            layout.text_bounds,
        )
    }
}
pub struct SynthLabelUI<'a> {
    pub style: &'a SynthStyle,
    pub metrics: &'a dyn FontMetrics,
    pub painter: &'a dyn SynthPainter,
    pub region: Region,
}
impl SynthLabelUI<'_> {
    fn draw(
        &self,
        g: &mut dyn Graphics,
        label: &JLabel,
        state: u32,
        fill: bool,
        shift: i32,
        icon: Option<usize>,
    ) {
        let c = &label.component;
        let ctx = SynthContext {
            component: c,
            style: self.style,
            state,
            region: self.region.clone(),
        };
        let r = Rectangle::new(0, 0, c.bounds.width, c.bounds.height);
        if fill {
            if self.style.opaque {
                if let Some(bg) = ctx.color(ColorType::Background) {
                    g.fill(bg, r)
                }
            }
            self.painter.paint(&ctx, PaintPart::Background, g, r)
        }
        SynthGraphicsUtils::paint_with_icon(&ctx, g, self.metrics, label, shift, icon);
    }
}
impl ComponentUI<JLabel> for SynthLabelUI<'_> {
    fn install_ui(&self, c: &mut JLabel) {
        c.component.set_inherits_popup_menu(true);
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JLabel) {
        self.draw(
            g,
            c,
            if c.component.disabled {
                SynthConstants::DISABLED
            } else {
                SynthConstants::ENABLED
            },
            true,
            0,
            if c.component.disabled {
                c.disabled_icon.or(c.icon)
            } else {
                c.icon
            },
        )
    }
    fn minimum_size(&self, c: &JLabel) -> Option<Dimension> {
        Some(crate::plaf::basic::BasicHTML::size_limit(
            c,
            self.metrics,
            self.preferred_size(c)?,
            false,
        ))
    }
    fn maximum_size(&self, c: &JLabel) -> Option<Dimension> {
        Some(crate::plaf::basic::BasicHTML::size_limit(
            c,
            self.metrics,
            self.preferred_size(c)?,
            true,
        ))
    }
    fn baseline(&self, c: &JLabel, size: Dimension) -> Option<i32> {
        let area = self
            .style
            .insets
            .interior(Rectangle::new(0, 0, size.width, size.height));
        layout_compound_label(c, self.metrics, area, c.icon).baseline(self.metrics)
    }
    fn preferred_size(&self, c: &JLabel) -> Option<Dimension> {
        let r = layout_compound_label(c, self.metrics, Rectangle::new(0, 0, 32767, 32767), c.icon)
            .bounds;
        let i = self.style.insets;
        Some(Dimension::new(
            r.width + i.left + i.right,
            r.height + i.top + i.bottom,
        ))
    }
}
impl LabelUI<JLabel> for SynthLabelUI<'_> {}
pub struct SynthButtonUI<'a> {
    pub base: SynthLabelUI<'a>,
    pub focused: bool,
    pub default_button: bool,
}
impl SynthButtonUI<'_> {
    pub fn state(&self, c: &AbstractButton) -> u32 {
        Self::button_state(c, self.focused, self.default_button)
    }
    pub fn button_state(c: &AbstractButton, focused: bool, default_button: bool) -> u32 {
        use SynthConstants as S;
        let m = c.model.borrow().state();
        let mut state = if m.enabled { S::ENABLED } else { S::DISABLED };
        if m.pressed {
            state = if m.armed { S::PRESSED } else { S::MOUSE_OVER }
        }
        if m.rollover {
            state |= S::MOUSE_OVER
        }
        if m.selected {
            state |= S::SELECTED
        }
        if focused && c.focus_painted {
            state |= S::FOCUSED
        }
        if default_button {
            state |= S::DEFAULT
        }
        state
    }
}
impl ComponentUI<AbstractButton> for SynthButtonUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &AbstractButton) {
        let state = self.state(c);
        let shift = if state & SynthConstants::PRESSED != 0 && c.icons.pressed.is_none() {
            self.base.style.get_int(
                state,
                &format!("{}.textShiftOffset", self.base.region.name),
                0,
            )
        } else {
            0
        };
        self.base.draw(
            g,
            &c.label,
            state,
            c.content_area_filled,
            shift,
            c.state_icon(crate::controls::ButtonIconStyle::Synth),
        )
    }
    fn minimum_size(&self, c: &AbstractButton) -> Option<Dimension> {
        self.base.minimum_size(&c.label)
    }
    fn maximum_size(&self, c: &AbstractButton) -> Option<Dimension> {
        self.base.maximum_size(&c.label)
    }
    fn baseline(&self, c: &AbstractButton, size: Dimension) -> Option<i32> {
        self.base.baseline(&c.label, size)
    }
    fn preferred_size(&self, c: &AbstractButton) -> Option<Dimension> {
        self.base.preferred_size(&c.label)
    }
}
impl ButtonUI<AbstractButton> for SynthButtonUI<'_> {}
