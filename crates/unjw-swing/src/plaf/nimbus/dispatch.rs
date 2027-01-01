mod raster_output;
use super::*;
use crate::{
    Rectangle,
    border::Graphics,
    plaf::{
        basic::Dock,
        synth::{PaintPart, SynthContext, SynthIcon, SynthPainter},
    },
};
use std::{cell::RefCell, sync::OnceLock};
struct Spec {
    name: &'static str,
    states: &'static str,
    property: &'static str,
    ctx: PaintContext,
}
#[derive(Clone, Copy)]
pub struct NimbusIcon {
    prefix: &'static str,
    property: &'static str,
    size: Dimension,
}
#[derive(Default)]
pub struct NimbusDefaults {
    values: Vec<(&'static str, Value)>,
    painters: Vec<Spec>,
    icons: Vec<NimbusIcon>,
}
impl NimbusDefaults {
    fn standard() -> &'static Self {
        static DATA: OnceLock<NimbusDefaults> = OnceLock::new();
        DATA.get_or_init(|| {
            let mut data = Self::default();
            for line in include_str!("../../../resources/nimbus-defaults.txt").lines() {
                let (key, body) = line.split_once('\t').unwrap();
                let (kind, v) = body.split_once(' ').unwrap();
                let mut fields = v.split_ascii_whitespace();
                let number = |s: &str| s.parse::<i32>().unwrap();
                let insets = |f: &mut std::str::SplitAsciiWhitespace<'_>| Insets {
                    top: number(f.next().unwrap()),
                    left: number(f.next().unwrap()),
                    bottom: number(f.next().unwrap()),
                    right: number(f.next().unwrap()),
                };
                let size = |f: &mut std::str::SplitAsciiWhitespace<'_>| {
                    Dimension::new(number(f.next().unwrap()), number(f.next().unwrap()))
                };
                let value = match kind {
                    "integer" => Value::Integer(number(v)),
                    "boolean" => Value::Boolean(v.parse().unwrap()),
                    "text" => Value::Text(v.into()),
                    "size" => Value::Dimension(size(&mut fields)),
                    "insets" => Value::Insets(insets(&mut fields)),
                    "icon" => {
                        let id = data.icons.len();
                        data.icons.push(NimbusIcon {
                            prefix: fields.next().unwrap(),
                            property: fields.next().unwrap(),
                            size: size(&mut fields),
                        });
                        Value::Icon(id)
                    }
                    "paint" => {
                        let id = data.painters.len();
                        let (_, rest) = key.split_once('[').unwrap();
                        let (states, property) = rest.split_once("].").unwrap();
                        let name = fields.next().unwrap();
                        let ctx = PaintContext {
                            stretching_insets: insets(&mut fields),
                            canvas: size(&mut fields),
                            inverted: fields.next() == Some("true"),
                        };
                        data.painters.push(Spec {
                            name,
                            states,
                            property,
                            ctx,
                        });
                        Value::Painter(id)
                    }
                    _ => unreachable!(),
                };
                data.values.push((key, value))
            }
            data
        })
    }
    pub fn install(d: &mut UIDefaults) {
        for (key, v) in &Self::standard().values {
            d.put(key, Some(v.clone()));
        }
    }
    pub fn icon(d: &mut UIDefaults, key: &str) -> Option<NimbusIcon> {
        let Value::Icon(id) = d.get(key)? else {
            return None;
        };
        Self::standard().icons.get(id).copied()
    }
}
pub struct SynthPainterImpl<'a> {
    pub defaults: RefCell<UIDefaults>,
    pub state: State<'a>,
    pub prefix: Option<&'a str>,
    pub scale: f32,
}
impl Default for SynthPainterImpl<'_> {
    fn default() -> Self {
        Self {
            defaults: RefCell::new(defaults()),
            state: State::default(),
            prefix: None,
            scale: 1.,
        }
    }
}
impl SynthPainterImpl<'_> {
    pub fn paint_region(
        &self,
        c: &JComponent,
        prefix: &str,
        property: &str,
        state: &State<'_>,
        g: &mut dyn Graphics,
        r: Rectangle,
    ) -> bool {
        if r.width <= 0 || r.height <= 0 {
            return false;
        }
        let mut d = self.defaults.borrow_mut();
        if prefix == "ToolBarSeparator" && property == "backgroundPainter" {
            let color = c
                .foreground
                .unwrap_or_else(|| d.get_color("nimbusBlueGrey").unwrap_or(0xff000000));
            for x in (2..=r.width - 2).step_by(3) {
                g.fill(color, Rectangle::new(r.x + x, r.y + r.height / 2, 1, 1))
            }
            return true;
        }
        let style = NimbusStyle::for_component(prefix, c, &mut d);
        let mask = style.extended_state(c, state);
        let Some(&Value::Painter(id)) = style.get(mask, property) else {
            return false;
        };
        let Some(spec) = NimbusDefaults::standard().painters.get(id) else {
            return false;
        };
        let mut raster = Raster::new(g, r);
        raster.mirror = c.right_to_left
            && matches!(
                prefix,
                "Menu"
                    | "ToolBar"
                    | r#"Spinner:"Spinner.nextButton""#
                    | r#"Spinner:"Spinner.previousButton""#
                    | r#"Spinner:Panel:"Spinner.formattedTextField""#
                    | "ComboBox"
                    | "ComboBox:\"ComboBox.arrowButton\""
                    | "ComboBox:\"ComboBox.textField\""
            );
        raster.rotate = prefix == "ToolBar"
            && property == "handleIconPainter"
            && matches!(state.toolbar_constraint, Some("East" | "West"));
        let geometry = AbstractRegionPainter::prepare(&spec.ctx, raster.size(), self.scale);
        spec.draw(
            &mut Canvas {
                geometry: &geometry,
                graphics: &mut raster,
                defaults: &mut d,
            },
            c.background,
        )
    }
}
pub(crate) fn prefix_for<'a>(region: &'a str, c: &'a JComponent) -> &'a str {
    match c.name.as_deref() {
        Some("ComboBox.arrowButton") => return r#"ComboBox:"ComboBox.arrowButton""#,
        Some("ComboBox.textField") => return r#"ComboBox:"ComboBox.textField""#,
        Some("Spinner.nextButton") => return r#"Spinner:"Spinner.nextButton""#,
        Some("Spinner.previousButton") => return r#"Spinner:"Spinner.previousButton""#,
        Some("Spinner.formattedTextField") => {
            return r#"Spinner:Panel:"Spinner.formattedTextField""#;
        }
        Some("ScrollBar.button") => return r#"ScrollBar:"ScrollBar.button""#,
        Some("TableHeader.renderer") => return r#"TableHeader:"TableHeader.renderer""#,
        Some("Table.editor") => return r#""Table.editor""#,
        Some("Tree.cellEditor") => return r#""Tree.cellEditor""#,
        Some("OptionPane.label") => {
            return r#"OptionPane:"OptionPane.messageArea":"OptionPane.label""#;
        }
        Some("InternalFrameTitlePane.closeButton") => {
            return r#"InternalFrame:InternalFrameTitlePane:"InternalFrameTitlePane.closeButton""#;
        }
        Some("InternalFrameTitlePane.iconifyButton") => {
            return r#"InternalFrame:InternalFrameTitlePane:"InternalFrameTitlePane.iconifyButton""#;
        }
        Some("InternalFrameTitlePane.maximizeButton") => {
            return r#"InternalFrame:InternalFrameTitlePane:"InternalFrameTitlePane.maximizeButton""#;
        }
        _ => {}
    }
    match region {
        "SliderThumb" => "Slider:SliderThumb",
        "SliderTrack" => "Slider:SliderTrack",
        "ScrollBarThumb" => "ScrollBar:ScrollBarThumb",
        "ScrollBarTrack" => "ScrollBar:ScrollBarTrack",
        "SplitPaneDivider" => "SplitPane:SplitPaneDivider",
        "TabbedPaneTab" => "TabbedPane:TabbedPaneTab",
        "TabbedPaneTabArea" => "TabbedPane:TabbedPaneTabArea",
        "TreeCell" => "Tree:TreeCell",
        _ => region,
    }
}
impl SynthPainter for SynthPainterImpl<'_> {
    fn paint(&self, ctx: &SynthContext<'_>, part: PaintPart, g: &mut dyn Graphics, r: Rectangle) {
        self.paint_with_state(ctx, part, g, r, self.state);
    }
}
impl SynthPainterImpl<'_> {
    pub(crate) fn paint_with_state(
        &self,
        ctx: &SynthContext<'_>,
        part: PaintPart,
        g: &mut dyn Graphics,
        r: Rectangle,
        base: State<'_>,
    ) {
        let property = match part {
            PaintPart::Background => "backgroundPainter",
            PaintPart::Border => "borderPainter",
            PaintPart::Foreground => "foregroundPainter",
        };
        let prefix = self
            .prefix
            .unwrap_or_else(|| prefix_for(&ctx.region.name, ctx.component));
        let mut state = State {
            synth: ctx.state,
            ..base
        };
        if prefix == "ToolBar" && state.toolbar_constraint.is_none() {
            state.toolbar_constraint = Some("North")
        }
        self.paint_region(ctx.component, prefix, property, &state, g, r);
    }
}
impl NimbusIcon {
    pub fn paint_with(
        &self,
        painter: &SynthPainterImpl<'_>,
        ctx: &SynthContext<'_>,
        g: &mut dyn Graphics,
        r: Rectangle,
    ) {
        let state = State {
            synth: ctx.state,
            ..painter.state
        };
        if !painter.paint_region(ctx.component, self.prefix, self.property, &state, g, r)
            && ctx.state != Synth::ENABLED
        {
            painter.paint_region(
                ctx.component,
                self.prefix,
                self.property,
                &State {
                    synth: Synth::ENABLED,
                    ..state
                },
                g,
                r,
            );
        }
    }
}
impl SynthIcon for NimbusIcon {
    fn icon_size(&self, ctx: &SynthContext<'_>) -> Dimension {
        let c = ctx.component;
        let factor = match c
            .client_property::<String>("JComponent.sizeVariant")
            .map(String::as_str)
        {
            Some("large") => 1.15,
            Some("small") => 0.857,
            Some("mini") => 0.784,
            _ => 1.,
        };
        let width = (f64::from(self.size.width) * factor) as i32;
        if self.prefix == "ToolBar" {
            let adjust =
                i32::from(c.client_property::<bool>("ToolBar.borderUIResource") == Some(&true));
            if c.client_property::<bool>("ToolBar.vertical") == Some(&true) {
                return Dimension::new(c.bounds.width - adjust, width);
            }
            return Dimension::new(width, c.bounds.height - adjust);
        }
        Dimension::new(width, (f64::from(self.size.height) * factor) as i32)
    }
    fn paint_icon(&self, ctx: &SynthContext<'_>, g: &mut dyn Graphics, r: Rectangle) {
        let mut painter = SynthPainterImpl::default();
        if self.prefix == "ToolBar"
            && ctx.component.client_property::<bool>("ToolBar.vertical") == Some(&true)
        {
            painter.state.toolbar_constraint = Some("West")
        }
        self.paint_with(&painter, ctx, g, r)
    }
}
impl Spec {
    fn draw(&self, c: &mut Canvas<'_>, bg: Option<u32>) -> bool {
        let has = |name| self.states.split('+').any(|s| s == name);
        let s = self
            .states
            .split('+')
            .filter_map(State::standard)
            .fold(0, |a, b| a | b);
        let enabled = !has("Disabled");
        let selected = has("Selected");
        let focus = has("Focused");
        let active = !has("WindowNotFocused");
        let fg = self.property == "foregroundPainter";
        let border = self.property == "borderPainter";
        let icon = self.property.ends_with("IconPainter");
        match self.name {
            "Button" => ButtonPainter::paint(c, s, bg),
            "ToggleButton" => ToggleButtonPainter::paint(c, s, bg),
            "ArrowButton" => ArrowButtonPainter::paint(c, enabled),
            "CheckBox" => CheckBoxPainter::paint(c, s),
            "RadioButton" => RadioButtonPainter::paint(c, s),
            "ComboBox" => ComboBoxPainter::paint(c, s, has("Editable"), bg),
            "ComboBoxTextField" => ComboBoxTextFieldPainter::paint(c, s),
            "ComboBoxArrowButton" if fg => ComboBoxArrowButtonPainter::foreground(c, s),
            "ComboBoxArrowButton" => ComboBoxArrowButtonPainter::background(c, s, has("Editable")),
            "DesktopPane" => DesktopPanePainter::paint(c),
            "DesktopIcon" => DesktopIconPainter::paint(c),
            "InternalFrame" => InternalFramePainter::paint(c, has("WindowFocused")),
            "InternalFrameTitlePaneCloseButton" => {
                InternalFrameTitlePaneCloseButtonPainter::paint(c, s, active)
            }
            "InternalFrameTitlePaneMaximizeButton" => {
                InternalFrameTitlePaneMaximizeButtonPainter::paint(
                    c,
                    s,
                    active,
                    has("WindowMaximized"),
                )
            }
            "InternalFrameTitlePaneIconifyButton" => {
                InternalFrameTitlePaneIconifyButtonPainter::paint(c, s, active)
            }
            "InternalFrameTitlePaneMenuButton" => {
                InternalFrameTitlePaneMenuButtonPainter::paint(c, s, active)
            }
            "MenuBar" if border => MenuBarPainter::border(c),
            "MenuBar" => MenuBarPainter::background(c),
            "MenuBarMenu" => MenuBarMenuPainter::selected(c),
            "MenuItem" => MenuItemPainter::mouse_over(c),
            "RadioButtonMenuItem" if icon => RadioButtonMenuItemPainter::check_icon(c, s),
            "RadioButtonMenuItem" => RadioButtonMenuItemPainter::background(c, s),
            "CheckBoxMenuItem" if icon => CheckBoxMenuItemPainter::check_icon(c, s),
            "CheckBoxMenuItem" => CheckBoxMenuItemPainter::background(c, s),
            "Menu" if icon => MenuPainter::arrow(c, enabled, selected),
            "Menu" => MenuPainter::selected(c),
            "PopupMenu" => PopupMenuPainter::background(c, enabled),
            "PopupMenuSeparator" => PopupMenuSeparatorPainter::paint(c),
            "OptionPaneMessageAreaOptionPaneLabel" => {
                OptionPaneMessageAreaOptionPaneLabelPainter::paint(c)
            }
            "OptionPane" => OptionPanePainter::icon(
                c,
                match self.property {
                    "errorIconPainter" => MessageIcon::Error,
                    "informationIconPainter" => MessageIcon::Information,
                    "questionIconPainter" => MessageIcon::Question,
                    "warningIconPainter" => MessageIcon::Warning,
                    _ => return false,
                },
            ),
            "FileChooser" if icon => FileChooserPainter::icon(
                c,
                match self.property {
                    "directoryIconPainter" => FileChooserIcon::Directory,
                    "fileIconPainter" => FileChooserIcon::File,
                    "upFolderIconPainter" => FileChooserIcon::UpFolder,
                    "newFolderIconPainter" => FileChooserIcon::NewFolder,
                    "homeFolderIconPainter" => FileChooserIcon::HomeFolder,
                    "hardDriveIconPainter" => FileChooserIcon::HardDrive,
                    "floppyDriveIconPainter" => FileChooserIcon::FloppyDrive,
                    "detailsViewIconPainter" => FileChooserIcon::DetailsView,
                    "listViewIconPainter" => FileChooserIcon::ListView,
                    _ => return false,
                },
            ),
            "FileChooser" => FileChooserPainter::background(c),
            "ProgressBar" if fg => {
                ProgressBarPainter::foreground(c, enabled, has("Finished"), has("Indeterminate"))
            }
            "ProgressBar" => ProgressBarPainter::background(c, enabled),
            "Separator" => SeparatorPainter::paint(c),
            "ScrollBarButton" => ScrollBarButtonPainter::foreground(c, s),
            "ScrollBarThumb" => ScrollBarThumbPainter::paint(c, s),
            "ScrollBarTrack" => ScrollBarTrackPainter::paint(c, enabled),
            "ScrollPane" => ScrollPanePainter::border(c, focus),
            "SliderThumb" => SliderThumbPainter::paint(c, s, has("ArrowShape")),
            "SliderTrack" => SliderTrackPainter::paint(c, enabled),
            "SpinnerNextButton" if fg => SpinnerNextButtonPainter::foreground(c, s),
            "SpinnerNextButton" => SpinnerNextButtonPainter::background(c, s),
            "SpinnerPreviousButton" if fg => SpinnerPreviousButtonPainter::foreground(c, s),
            "SpinnerPreviousButton" => SpinnerPreviousButtonPainter::background(c, s),
            "SpinnerPanelSpinnerFormattedTextField" => {
                SpinnerPanelSpinnerFormattedTextFieldPainter::paint(c, s)
            }
            "SplitPaneDivider" if fg => SplitPaneDividerPainter::foreground(c, has("Vertical")),
            "SplitPaneDivider" => SplitPaneDividerPainter::background(c, focus),
            "TabbedPaneTab" => TabbedPaneTabPainter::paint(c, s),
            "TabbedPaneTabArea" => TabbedPaneTabAreaPainter::paint(c, s),
            "TableHeader" => {
                TableHeaderPainter::sort_icon(c, self.property == "ascendingSortIconPainter")
            }
            "TableHeaderRenderer" => TableHeaderRendererPainter::paint(c, s, has("Sorted")),
            "TableEditor" => TableEditorPainter::paint(c, focus),
            "TreeCellEditor" => TreeCellEditorPainter::paint(c, focus),
            "TreeCell" => TreeCellPainter::paint(c, selected, focus),
            "Tree" => match self.property {
                "leafIconPainter" => TreePainter::leaf(c),
                "openIconPainter" | "closedIconPainter" => {
                    TreePainter::folder(c, self.property == "openIconPainter")
                }
                "expandedIconPainter" | "collapsedIconPainter" => {
                    TreePainter::handle(c, self.property == "expandedIconPainter", selected)
                }
                _ => return false,
            },
            "TextField" | "FormattedTextField" | "PasswordField" if border => {
                TextFieldPainter::border(c, enabled, focus, bg)
            }
            "TextField" | "FormattedTextField" | "PasswordField" => {
                TextFieldPainter::background(c, enabled, selected, bg)
            }
            "TextArea" if border => TextAreaPainter::border(c, s, !has("NotInScrollPane"), bg),
            "TextArea" => TextAreaPainter::background(c, s, !has("NotInScrollPane"), bg),
            "TextPane" | "EditorPane" => EditorPanePainter::paint(
                c,
                if !enabled {
                    EditorState::Disabled
                } else if selected {
                    EditorState::Selected
                } else {
                    EditorState::Enabled
                },
                bg,
            ),
            "ToolBar" if icon => ToolBarPainter::handle(c),
            "ToolBar" => ToolBarPainter::border(
                c,
                if has("East") {
                    Dock::East
                } else if has("West") {
                    Dock::West
                } else if has("South") {
                    Dock::South
                } else {
                    Dock::North
                },
            ),
            "ToolBarButton" => ToolBarButtonPainter::paint(c, s),
            "ToolBarToggleButton" => ToolBarToggleButtonPainter::paint(c, s),
            "ToolTip" => ToolTipPainter::paint(c, enabled),
            _ => return false,
        }
        true
    }
}

pub struct TableScrollPaneCorner;
impl TableScrollPaneCorner {
    pub fn paint(painter: &SynthPainterImpl<'_>, g: &mut dyn Graphics, r: Rectangle) {
        if r.width <= 0 || r.height <= 0 {
            return;
        }
        let mut defaults = painter.defaults.borrow_mut();
        let Some(Value::Painter(id)) =
            defaults.get(r#"TableHeader:"TableHeader.renderer"[Enabled].backgroundPainter"#)
        else {
            return;
        };
        let Some(spec) = NimbusDefaults::standard().painters.get(id) else {
            return;
        };
        let geometry = AbstractRegionPainter::prepare(
            &spec.ctx,
            Dimension::new(r.width.saturating_add(1), r.height),
            painter.scale,
        );
        let mut graphics = Raster::new(g, r);
        spec.draw(
            &mut Canvas {
                geometry: &geometry,
                graphics: &mut graphics,
                defaults: &mut defaults,
            },
            None,
        );
    }
}
pub struct LoweredBorder {
    pub background: u32,
}
impl crate::border::Border for LoweredBorder {
    fn insets(&self) -> Insets {
        Insets::uniform(Self::INSET)
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rectangle) {
        if r.width <= 0 || r.height <= 0 {
            return;
        }
        let pixels = self.shadow_pixels();
        Self::sections(r, |src, dst| {
            for y in 0..dst.height {
                let row =
                    src.y + (i64::from(y) * i64::from(src.height) / i64::from(dst.height)) as i32;
                for x in 0..dst.width {
                    let col =
                        src.x + (i64::from(x) * i64::from(src.width) / i64::from(dst.width)) as i32;
                    let pixel = pixels[(row * 30 + col) as usize];
                    if pixel >> 24 != 0 {
                        g.fill(pixel, Rectangle::new(dst.x + x, dst.y + y, 1, 1))
                    }
                }
            }
        })
    }
}

impl LoweredBorder {
    pub const SIDE: i32 = 30;
    pub const INSET: i32 = 10;
    pub fn shadow_pixels(&self) -> Vec<u32> {
        // The rounded mask is rendered at its design size before scaling the shadow.
        static MASK: OnceLock<[u32; 900]> = OnceLock::new();
        let mask = MASK.get_or_init(|| {
            std::array::from_fn(|i| {
                let mut inside = 0;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let x = (i % 30) as f32 + (sx as f32 + 0.5) * 0.25;
                        let y = (i / 30) as f32 + (sy as f32 + 0.5) * 0.25;
                        let dx = x - x.clamp(8.5, 21.5);
                        let dy = y - y.clamp(6.5, 19.5);
                        if dx * dx + dy * dy <= 6.5 * 6.5 {
                            inside += 1
                        }
                    }
                }
                ((inside * 255 + 8) / 16) << 24
            })
        });
        let mut color = self.background.to_be_bytes();
        for v in &mut color[1..] {
            *v = (*v as f32 / 2.1) as u8
        }
        let effect: InnerShadowEffect = Shadow(ShadowEffect {
            color: u32::from_be_bytes(color),
            distance: 1,
            size: 3,
            angle: 90,
            ..Default::default()
        });
        effect.apply_effect(mask, 30, 30).unwrap()
    }
    pub fn sections(area: Rectangle, draw: impl FnMut(Rectangle, Rectangle)) {
        if area.width <= 0 || area.height <= 0 {
            return;
        }
        ImageScalingHelper::paint(
            Dimension::new(Self::SIDE, Self::SIDE),
            area,
            Insets::uniform(Self::INSET),
            Insets::uniform(Self::INSET),
            PaintType::Paint9Stretch,
            ImageScalingHelper::PAINT_ALL,
            draw,
        )
    }
}
