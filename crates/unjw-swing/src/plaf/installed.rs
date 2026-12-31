//! Resolve UIManager defaults once per look and feel installation. Button
//! state and client properties are read again on each call to the delegate.
use super::{metal::*, nimbus::*, synth::*, *};
use crate::{
    Theme,
    controls::{AbstractButton, JLabel},
    defaults::UIManager,
    utilities::FontMetrics,
};

#[derive(Clone, Copy, Default)]
pub enum ButtonKind {
    #[default]
    Push,
    Toggle,
    Radio,
    Check,
}
#[derive(Clone, Copy, Default)]
pub struct ButtonContext {
    pub kind: ButtonKind,
    pub focused: bool,
    pub default_button: bool,
    pub toolbar: bool,
}

pub enum InstalledUI {
    Metal(MetalTheme),
    Nimbus(SynthPainterImpl<'static>),
}
impl UIManager {
    pub fn installed_ui(&self) -> InstalledUI {
        match self.look_and_feel() {
            Theme::Nimbus => InstalledUI::Nimbus(SynthPainterImpl {
                defaults: self.defaults.snapshot().into(),
                state: Default::default(),
                prefix: None,
                scale: 1.,
            }),
            _ => InstalledUI::Metal(self.metal_theme),
        }
    }
}
struct ChoiceIcon<'a> {
    icon: NimbusIcon,
    painter: &'a SynthPainterImpl<'static>,
}
impl SynthIcon for ChoiceIcon<'_> {
    fn icon_size(&self, ctx: &SynthContext<'_>) -> Dimension {
        self.icon.icon_size(ctx)
    }
    fn paint_icon(&self, ctx: &SynthContext<'_>, g: &mut dyn Graphics, r: Rectangle) {
        self.icon.paint_with(self.painter, ctx, g, r)
    }
}

impl InstalledUI {
    pub fn with_button<T>(
        &self,
        c: &AbstractButton,
        metrics: &dyn FontMetrics,
        options: ButtonContext,
        use_ui: impl FnOnce(&dyn ButtonUI<AbstractButton>) -> T,
    ) -> T {
        let ButtonContext {
            kind,
            focused,
            default_button,
            toolbar,
        } = options;
        match self {
            Self::Metal(theme) => {
                let label = MetalLabelUI {
                    theme: *theme,
                    metrics,
                };
                match kind {
                    ButtonKind::Check => use_ui(&MetalCheckBoxUI { label, focused }),
                    ButtonKind::Radio => use_ui(&MetalRadioButtonUI { label, focused }),
                    _ => use_ui(&MetalButtonUI {
                        label,
                        focused,
                        toolbar,
                        toggle: matches!(kind, ButtonKind::Toggle),
                    }),
                }
            }
            Self::Nimbus(painter) => {
                let prefix = match kind {
                    ButtonKind::Push => "Button",
                    ButtonKind::Toggle => "ToggleButton",
                    ButtonKind::Radio => "RadioButton",
                    ButtonKind::Check => "CheckBox",
                };
                let state = State {
                    synth: SynthButtonUI::button_state(c, focused, default_button),
                    ..painter.state
                };
                let style = NimbusStyle::for_component(
                    prefix,
                    &c.label.component,
                    &mut painter.defaults.borrow_mut(),
                )
                .synth_style(&c.label.component, &state);
                let button = SynthButtonUI {
                    base: SynthLabelUI {
                        style: &style,
                        metrics,
                        painter,
                        region: Region::new(prefix),
                    },
                    focused,
                    default_button,
                };
                if matches!(kind, ButtonKind::Radio | ButtonKind::Check) {
                    let icon = NimbusDefaults::icon(
                        &mut painter.defaults.borrow_mut(),
                        &format!("{prefix}.icon"),
                    );
                    if let Some(icon) = icon {
                        let icon = &ChoiceIcon { icon, painter };
                        return match kind {
                            ButtonKind::Check => use_ui(&SynthCheckBoxUI { button, icon }),
                            _ => use_ui(&SynthRadioButtonUI { button, icon }),
                        };
                    }
                }
                use_ui(&button)
            }
        }
    }
    pub fn paint_button(
        &self,
        c: &AbstractButton,
        metrics: &dyn FontMetrics,
        options: ButtonContext,
        g: &mut dyn Graphics,
    ) {
        self.with_button(c, metrics, options, |ui| ui.update(g, c));
        if !c.border_painted {
            return;
        }
        let s = c.size();
        let r = Rectangle::new(0, 0, s.width, s.height);
        if let Some(b) = &c.label.component.border {
            b.paint(g, r)
        } else if let Self::Metal(theme) = self {
            MetalBorders::button(
                *theme,
                c,
                matches!(options.kind, ButtonKind::Toggle),
                options.default_button,
                options.toolbar,
            )
            .paint(g, r)
        }
    }
    pub fn with_label<T>(
        &self,
        c: &JLabel,
        metrics: &dyn FontMetrics,
        use_ui: impl FnOnce(&dyn LabelUI<JLabel>) -> T,
    ) -> T {
        match self {
            Self::Metal(theme) => use_ui(&MetalLabelUI {
                theme: *theme,
                metrics,
            }),
            Self::Nimbus(painter) => {
                let state = State {
                    synth: if c.component.disabled {
                        SynthConstants::DISABLED
                    } else {
                        SynthConstants::ENABLED
                    },
                    ..painter.state
                };
                let style = NimbusStyle::for_component(
                    "Label",
                    &c.component,
                    &mut painter.defaults.borrow_mut(),
                )
                .synth_style(&c.component, &state);
                use_ui(&SynthLabelUI {
                    style: &style,
                    metrics,
                    painter,
                    region: Region::new("Label"),
                })
            }
        }
    }
}

use crate::{
    controls::{JProgressBar, JScrollBar, JSlider},
    defaults::Value,
};
use basic::{BasicProgressBarUI, BasicScrollBarUI, BasicSliderUI};
#[derive(Default, Clone, Copy)]
pub struct ThumbContext {
    pub focused: bool,
    pub rollover: bool,
    pub pressed: bool,
}
impl ThumbContext {
    fn apply<B>(&self, ui: &mut RangeUI<'_, B>) {
        ui.focused = self.focused;
        ui.over_thumb = self.rollover;
        ui.pressed = self.pressed;
    }
}

struct ComponentPainter<'a> {
    painter: &'a SynthPainterImpl<'static>,
    state: State<'a>,
}
impl SynthPainter for ComponentPainter<'_> {
    fn paint(&self, ctx: &SynthContext<'_>, part: PaintPart, g: &mut dyn Graphics, r: Rectangle) {
        self.painter.paint_with_state(ctx, part, g, r, self.state)
    }
}
impl InstalledUI {
    pub fn with_progress_bar<T>(
        &self,
        c: &JProgressBar,
        frame: usize,
        use_ui: impl FnOnce(&dyn ProgressBarUI<JProgressBar>) -> T,
    ) -> T {
        let base = BasicProgressBarUI {
            frame,
            ..Default::default()
        };
        match self {
            Self::Metal(theme) => use_ui(&MetalProgressBarUI {
                theme: *theme,
                base,
            }),
            Self::Nimbus(painter) => {
                let state = State {
                    synth: c.synth_state(),
                    progress: Some(c.percent_complete()),
                    indeterminate: c.indeterminate,
                    ..painter.state
                };
                let style = NimbusStyle::for_component(
                    "ProgressBar",
                    &c.component,
                    &mut painter.defaults.borrow_mut(),
                )
                .synth_style(&c.component, &state);
                let painter = ComponentPainter { painter, state };
                use_ui(&SynthProgressBarUI::new(base, &style, &painter))
            }
        }
    }
    pub fn with_slider<T>(
        &self,
        c: &JSlider,
        track: Rectangle,
        thumb: ThumbContext,
        use_ui: impl FnOnce(&dyn SliderUI<JSlider>) -> T,
    ) -> T {
        match self {
            Self::Metal(theme) => {
                let mut ui = MetalSliderUI::new(*theme, track);
                ui.focused = thumb.focused;
                use_ui(&ui)
            }
            Self::Nimbus(painter) => {
                let state = State {
                    synth: c.synth_state(),
                    ..painter.state
                };
                let style = NimbusStyle::for_component(
                    "Slider",
                    &c.component,
                    &mut painter.defaults.borrow_mut(),
                )
                .synth_style(&c.component, &state);
                let thumb_size = Dimension::new(
                    style.get_int(state.synth, "Slider.thumbWidth", 17),
                    style.get_int(state.synth, "Slider.thumbHeight", 17),
                );
                let mut ui = SynthSliderUI::new(
                    BasicSliderUI {
                        track,
                        thumb_size,
                        ..Default::default()
                    },
                    &style,
                    painter,
                );
                thumb.apply(&mut ui);
                use_ui(&ui)
            }
        }
    }
    pub fn with_scroll_bar<T>(
        &self,
        c: &JScrollBar,
        thumb: ThumbContext,
        use_ui: impl FnOnce(&dyn ScrollBarUI<JScrollBar>) -> T,
    ) -> T {
        match self {
            Self::Metal(theme) => use_ui(&MetalScrollBarUI::new(
                *theme,
                c.component
                    .client_property::<bool>("JScrollBar.isFreeStanding")
                    .copied()
                    .unwrap_or(true),
            )),
            Self::Nimbus(painter) => {
                let state = State {
                    synth: c.synth_state(),
                    ..painter.state
                };
                let style = NimbusStyle::for_component(
                    "ScrollBar",
                    &c.component,
                    &mut painter.defaults.borrow_mut(),
                )
                .synth_style(&c.component, &state);
                let mut base = BasicScrollBarUI::default();
                for (key, slot) in [
                    ("ScrollBar.minimumThumbSize", &mut base.minimum_thumb),
                    ("ScrollBar.maximumThumbSize", &mut base.maximum_thumb),
                ] {
                    if let Some(Value::Dimension(d)) = style.get(state.synth, key) {
                        *slot = if c.orientation == crate::controls::Orientation::Horizontal {
                            d.width
                        } else {
                            d.height
                        }
                    }
                }
                let mut ui = SynthScrollBarUI::new(base, &style, painter);
                thumb.apply(&mut ui);
                use_ui(&ui)
            }
        }
    }
}

impl InstalledUI {
    /// Select the content delegate and apply the component's Nimbus rules.
    /// The caller supplies any widget-specific content (e.g. a cell renderer).
    pub fn with_component<C, B, M, T>(
        &self,
        c: &C,
        metal: impl FnOnce(MetalTheme) -> M,
        basic: impl FnOnce() -> B,
        state: State<'_>,
        use_ui: impl FnOnce(&dyn ComponentUI<C>) -> T,
    ) -> T
    where
        C: SynthComponent,
        B: ComponentUI<C>,
        M: ComponentUI<C>,
    {
        match self {
            Self::Metal(theme) => use_ui(&metal(*theme)),
            Self::Nimbus(painter) => {
                let state = State {
                    synth: c.synth_state() | state.synth,
                    ..state
                };
                let region = c.region();
                let prefix = prefix_for(&region.name, c.component());
                let style = NimbusStyle::for_component(
                    prefix,
                    c.component(),
                    &mut painter.defaults.borrow_mut(),
                )
                .synth_style(c.component(), &state);
                let painter = ComponentPainter { painter, state };
                let mut ui = SynthDelegate::new(basic(), &style, &painter);
                ui.focused = state.synth & SynthConstants::FOCUSED != 0;
                ui.rollover = state.synth & SynthConstants::MOUSE_OVER != 0;
                use_ui(&ui)
            }
        }
    }
}

use crate::{choice::JList, table_view::JTable, tree_view::JTree};
use basic::{BasicListUI, BasicTableUI, BasicTreeUI, DefaultTableCellRenderer};

impl InstalledUI {
    fn data_renderer(
        &self,
        c: &crate::controls::JComponent,
        region: &str,
    ) -> (DefaultTableCellRenderer, Option<NimbusStyle>) {
        use SynthConstants as S;
        match self {
            Self::Metal(t) => (
                DefaultTableCellRenderer {
                    foreground: c.foreground.unwrap_or(t.black),
                    background: c.background.unwrap_or(t.white),
                    selection_foreground: t.black,
                    selection_background: t.primary[2],
                    alternate: None,
                    focus: Some(t.primary[0]),
                },
                None,
            ),
            Self::Nimbus(painter) => {
                let style =
                    NimbusStyle::for_component(region, c, &mut painter.defaults.borrow_mut());
                let synth = if c.disabled { S::DISABLED } else { S::ENABLED };
                let mask = |bits| {
                    style.extended_state(
                        c,
                        &State {
                            synth: synth | bits,
                            ..Default::default()
                        },
                    )
                };
                let normal = mask(0);
                let selected = mask(S::SELECTED);
                let color = |state, key| match style.get(state, key) {
                    Some(Value::Color(rgb)) => Some(*rgb),
                    _ => None,
                };
                let mut defaults = painter.defaults.borrow_mut();
                let renderer = DefaultTableCellRenderer {
                    foreground: c
                        .foreground
                        .or_else(|| color(normal, "textForeground"))
                        .or_else(|| defaults.get_color("text"))
                        .unwrap_or(0xff000000),
                    background: c
                        .background
                        .or_else(|| color(normal, "background"))
                        .or_else(|| defaults.get_color("nimbusLightBackground"))
                        .unwrap_or(0xffffffff),
                    selection_foreground: color(
                        selected,
                        if region == "Tree" {
                            "selectionForeground"
                        } else {
                            "textForeground"
                        },
                    )
                    .or_else(|| defaults.get_color("nimbusSelectedText"))
                    .unwrap_or(0xffffffff),
                    selection_background: color(
                        selected,
                        if region == "Tree" {
                            "selectionBackground"
                        } else {
                            "textBackground"
                        },
                    )
                    .or_else(|| defaults.get_color("nimbusSelectionBackground"))
                    .unwrap_or(0xff39698a),
                    alternate: color(normal, "alternateRowColor"),
                    focus: defaults.get_color("nimbusFocus"),
                };
                (renderer, Some(style))
            }
        }
    }
    pub fn table_ui<T>(&self, table: &JTable<T>, focused: bool) -> BasicTableUI {
        let (renderer, style) = self.data_renderer(&table.component, "Table");
        let grid = !matches!(
            style.as_ref().and_then(|s| s.get(0, "showGrid")),
            Some(Value::Boolean(false))
        );
        let grid_color = match self {
            Self::Metal(t) => t.secondary[0],
            Self::Nimbus(p) => p
                .defaults
                .borrow_mut()
                .get_color("Table.gridColor")
                .unwrap_or(0xff808080),
        };
        BasicTableUI {
            renderer,
            horizontal_lines: grid,
            vertical_lines: grid,
            grid_color,
            focused,
            clip: None,
        }
    }
    pub fn list_ui<'a, T>(&self, list: &JList<T>, metrics: &'a dyn FontMetrics) -> BasicListUI<'a> {
        let (renderer, _) = self.data_renderer(&list.component, "List");
        BasicListUI {
            metrics,
            selection_foreground: renderer.selection_foreground,
            selection_background: renderer.selection_background,
        }
    }
    pub fn tree_ui<'a, T>(&self, tree: &JTree<T>, metrics: &'a dyn FontMetrics) -> BasicTreeUI<'a> {
        let (renderer, style) = self.data_renderer(&tree.component, "Tree");
        let mut ui = BasicTreeUI::new(metrics);
        ui.renderer.foreground = renderer.foreground;
        ui.renderer.selected_foreground = renderer.selection_foreground;
        ui.renderer.selection_background = renderer.selection_background;
        ui.renderer.selection_border = renderer.focus;
        if let Some(style) = style {
            if let Some(Value::Integer(n)) = style.get(0, "leftChildIndent") {
                ui.left_child_indent = *n
            }
            if let Some(Value::Integer(n)) = style.get(0, "rightChildIndent") {
                ui.right_child_indent = *n
            }
            ui.paint_lines = ["drawHorizontalLines", "drawVerticalLines"]
                .iter()
                .any(|key| matches!(style.get(0, key), Some(Value::Boolean(true))));
        }
        ui
    }
    pub fn with_tree<T: ToString, R>(
        &self,
        tree: &JTree<T>,
        metrics: &dyn FontMetrics,
        state: State<'_>,
        use_ui: impl FnOnce(&dyn ComponentUI<JTree<T>>) -> R,
    ) -> R {
        self.with_component(
            tree,
            |theme| MetalTreeUI {
                theme,
                base: self.tree_ui(tree, metrics),
            },
            || self.tree_ui(tree, metrics),
            state,
            use_ui,
        )
    }
}

use crate::choice::{JTabbedPane, Placement};
use basic::BasicTabbedPaneUI;
#[derive(Clone, Copy, Default)]
pub struct TabContext {
    pub focused: bool,
    pub rollover: Option<usize>,
    pub pressed: Option<usize>,
    pub scroll_offset: i32,
}

struct NimbusTabs<'a> {
    base: BasicTabbedPaneUI<'a>,
    painter: &'a SynthPainterImpl<'static>,
    options: TabContext,
}
impl<T> ComponentUI<JTabbedPane<T>> for NimbusTabs<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JTabbedPane<T>) {
        use SynthConstants as S;
        let component = &c.component;
        let Some(mut area) = self.base.layout(c).0.into_iter().reduce(Rectangle::union) else {
            return;
        };
        let interior = crate::utilities::compute_interior_area(component);
        let insets = self.base.area_insets;
        if matches!(c.placement, Placement::Top | Placement::Bottom) {
            area.x = interior.x;
            area.width = interior.width;
            area.y -= insets.top;
            area.height += insets.top + insets.bottom;
        } else {
            area.y = interior.y;
            area.height = interior.height;
            area.x -= insets.left;
            area.width += insets.left + insets.right;
        }
        let paint = |g: &mut dyn Graphics, prefix, synth, r| {
            self.painter.paint_region(
                component,
                prefix,
                "backgroundPainter",
                &State {
                    synth,
                    ..Default::default()
                },
                g,
                r,
            )
        };
        let state = if component.disabled {
            S::DISABLED
        } else {
            S::ENABLED
        };
        paint(
            g,
            "TabbedPane:TabbedPaneTabArea",
            state,
            area.intersection(interior),
        );
        self.base.paint_tabs(g, c, |g, b, i, selected| {
            let mut state = if component.disabled || !c.tabs()[i].enabled {
                S::DISABLED
            } else {
                S::ENABLED
            };
            if state == S::ENABLED {
                if self.options.pressed == Some(i) {
                    state |= S::PRESSED
                } else if self.options.rollover == Some(i) {
                    state |= S::MOUSE_OVER
                }
                if selected && self.options.focused {
                    state |= S::FOCUSED
                }
            }
            if selected {
                state |= S::SELECTED
            }
            paint(g, "TabbedPane:TabbedPaneTab", state, b);
        });
    }
}
impl<T> TabbedPaneUI<JTabbedPane<T>> for NimbusTabs<'_> {
    fn tab_bounds(&self, c: &JTabbedPane<T>, i: usize) -> Rectangle {
        self.base.tab_bounds(c, i)
    }
    fn tab_for_coordinate(&self, c: &JTabbedPane<T>, p: Point) -> Option<usize> {
        self.base.tab_for_coordinate(c, p)
    }
    fn tab_run_count(&self, c: &JTabbedPane<T>) -> usize {
        self.base.tab_run_count(c)
    }
}
impl InstalledUI {
    pub fn with_tabs<T, R>(
        &self,
        c: &JTabbedPane<T>,
        metrics: &dyn FontMetrics,
        options: TabContext,
        use_ui: impl FnOnce(&dyn TabbedPaneUI<JTabbedPane<T>>) -> R,
    ) -> R {
        let mut base = BasicTabbedPaneUI {
            metrics,
            tab_insets: Insets {
                top: 0,
                left: 9,
                bottom: 1,
                right: 9,
            },
            area_insets: Insets {
                top: 4,
                left: 2,
                bottom: 0,
                right: 6,
            },
            text_icon_gap: 4,
            selected_color: 0,
            scroll_offset: options.scroll_offset,
        };
        match self {
            Self::Metal(theme) => {
                base.selected_color = if *theme == OCEAN_THEME {
                    theme.primary[2]
                } else {
                    theme.secondary[2]
                };
                use_ui(&MetalTabbedPaneUI {
                    base,
                    theme: *theme,
                    focused: options.focused,
                })
            }
            Self::Nimbus(painter) => {
                for (region, insets) in [
                    ("TabbedPane:TabbedPaneTab", &mut base.tab_insets),
                    ("TabbedPane:TabbedPaneTabArea", &mut base.area_insets),
                ] {
                    let style = NimbusStyle::for_component(
                        region,
                        &c.component,
                        &mut painter.defaults.borrow_mut(),
                    );
                    if let Some(Value::Insets(value)) = style.get(0, "contentMargins") {
                        *insets = *value
                    }
                }
                use_ui(&NimbusTabs {
                    base,
                    painter,
                    options,
                })
            }
        }
    }
}
mod choice;
mod menu;
pub use choice::ComboContext;

use crate::text::view::Metrics;
use basic::{BasicTextUI, TextControl};
impl InstalledUI {
    pub fn text_ui<'a, C: TextControl + SynthComponent>(
        &self,
        c: &C,
        metrics: &'a dyn Metrics,
        kit: usize,
        root: usize,
    ) -> BasicTextUI<'a> {
        let mut ui = BasicTextUI::new(metrics, kit, root);
        let component = c.component();
        let region = c.region();
        let prefix = prefix_for(&region.name, component);
        let (colors, style) = self.data_renderer(component, prefix);
        ui.selection_color = colors.selection_background;
        ui.selected_text_color = colors.selection_foreground;
        ui.text_color = colors.foreground;
        ui.caret_color = colors.foreground;
        match self {
            Self::Metal(t) => ui.disabled_color = t.secondary[1],
            Self::Nimbus(painter) => {
                let style = style.unwrap();
                let mask = style.extended_state(
                    component,
                    &State {
                        synth: SynthConstants::DISABLED,
                        ..painter.state
                    },
                );
                ui.disabled_color = match style.get(mask, "textForeground") {
                    Some(Value::Color(rgb)) => *rgb,
                    _ => painter
                        .defaults
                        .borrow_mut()
                        .get_color("nimbusDisabledText")
                        .unwrap_or(ui.disabled_color),
                };
                if let Some(Value::Color(rgb)) = style.get(0, "caretForeground") {
                    ui.caret_color = *rgb
                }
            }
        }
        ui
    }
    pub fn paint_text<C: TextControl + SynthComponent>(
        &self,
        c: &C,
        metrics: &dyn Metrics,
        in_viewport: bool,
        g: &mut dyn Graphics,
    ) {
        let state = State {
            synth: if c.control().is_focus_owner() {
                SynthConstants::FOCUSED
            } else {
                0
            },
            in_viewport,
            ..Default::default()
        };
        self.with_component(
            c,
            |_| self.text_ui(c, metrics, 0, 0),
            || self.text_ui(c, metrics, 0, 0),
            state,
            |ui| ui.update(g, c),
        )
    }
}
