//! State-specific Nimbus painting in the local design coordinate space.
mod artwork;
mod raster;
pub use raster::Raster;
mod buttons;
mod frames;
mod icons;
mod inputs;
mod regions;
use super::{AbstractRegionPainter, DerivedColor, derive_argb};
use crate::{Rectangle, border::Graphics, defaults::UIDefaults, panes::Dimension};
use artwork::{Artwork, Ink::*, Shape::*};
pub use buttons::*;
pub use frames::*;
pub use icons::*;
pub use inputs::*;
pub use regions::*;
#[derive(Clone, Copy, Debug)]
pub enum Paint<'a> {
    Solid(u32),
    Linear {
        from: [f32; 2],
        to: [f32; 2],
        stops: &'a [(f32, u32)],
    },
    Radial {
        center: [f32; 2],
        radius: f32,
        stops: &'a [(f32, u32)],
    },
}
#[derive(Clone, Copy, Debug)]
pub enum Segment {
    Move([f32; 2]),
    Line([f32; 2]),
    Curve([[f32; 2]; 3]),
    Close,
}
pub trait Graphics2D {
    fn rectangle(&mut self, r: [f32; 4], radius: f32, paint: Paint<'_>);
    fn ellipse(&mut self, r: [f32; 4], paint: Paint<'_>);
    fn path(&mut self, segments: &[Segment], paint: Paint<'_>);
}
pub struct Canvas<'a> {
    pub geometry: &'a AbstractRegionPainter,
    pub graphics: &'a mut dyn Graphics2D,
    pub defaults: &'a mut UIDefaults,
}
impl Canvas<'_> {
    fn point(&self, x: f32, y: f32) -> [f32; 2] {
        [
            self.geometry.decode_x(x).unwrap(),
            self.geometry.decode_y(y).unwrap(),
        ]
    }
    fn color(&mut self, name: &str) -> u32 {
        self.defaults.get_color(name).unwrap_or(0xff000000)
    }
    fn derive(&mut self, name: &str, hue: f32, saturation: f32, brightness: f32) -> u32 {
        DerivedColor {
            hue,
            saturation,
            brightness,
            alpha: 0,
        }
        .derive(self.defaults.get_color(name))
    }
    fn fill(&mut self, x: f32, y: f32, right: f32, bottom: f32, color: u32) {
        let [a, b] = self.point(x, y);
        let [u, v] = self.point(right, bottom);
        self.graphics
            .rectangle([a, b, u - a, v - b], 0., Paint::Solid(color))
    }
    fn ring(&mut self, inset: f32, color: u32) {
        let limit = 3. - inset;
        self.fill(0., 0., 3., inset, color);
        self.fill(0., limit, 3., 3., color);
        self.fill(0., inset, inset, limit, color);
        self.fill(limit, inset, 3., limit, color)
    }
    fn triangle(&mut self, vertices: [[f32; 2]; 3], paint: Paint<'_>) {
        let [a, b, c] = vertices.map(|[x, y]| self.point(x, y));
        self.graphics.path(
            &[
                Segment::Move(a),
                Segment::Line(b),
                Segment::Line(c),
                Segment::Close,
            ],
            paint,
        )
    }
}
pub struct ArrowButtonPainter;
impl ArrowButtonPainter {
    pub fn paint(c: &mut Canvas<'_>, enabled: bool) {
        let color = if enabled {
            c.derive("nimbusBase", -0.57865167, -0.6357143, -0.37254906)
        } else {
            c.derive("nimbusBase", 0.027408898, -0.57391655, 0.1490196)
        };
        c.triangle([[1.8, 1.2], [1.2, 1.5], [1.8, 1.8]], Paint::Solid(color))
    }
}
pub struct TableHeaderPainter;
impl TableHeaderPainter {
    pub fn sort_icon(c: &mut Canvas<'_>, ascending: bool) {
        let a = c.derive("nimbusBase", 0.0057927966, -0.21904764, 0.15686274);
        let b = c.derive("nimbusBase", 0.0038565993, 0.02012986, 0.054901958);
        let points = if ascending {
            [[1., 2.], [1.7070175, 0.], [3., 2.]]
        } else {
            [[1., 1.], [2., 1.], [1.5025063, 2.]]
        };
        let [left, top] = c.point(1., if ascending { 0. } else { 1. });
        let [right, bottom] = c.point(if ascending { 3. } else { 2. }, 2.);
        let x = (left + right) / 2.;
        c.triangle(
            points,
            Paint::Linear {
                from: [x, top],
                to: [x, bottom],
                stops: &[(0., a), (0.5, derive_argb(a, b, 0.5)), (1., b)],
            },
        )
    }
}
pub struct ToolBarSeparatorPainter;
impl ToolBarSeparatorPainter {
    pub fn paint(g: &mut dyn Graphics, size: Dimension, foreground: u32) {
        for x in (2..=size.width - 2).step_by(3) {
            g.fill(foreground, Rectangle::new(x, size.height / 2, 1, 1))
        }
    }
}
pub struct SeparatorPainter;
impl SeparatorPainter {
    fn stripe(c: &mut Canvas<'_>, top: f32, bottom: f32) {
        let color = c.derive("nimbusBlueGrey", -0.008547008, -0.03830409, -0.039215684);
        c.fill(0., top, 3., bottom, color)
    }
    pub fn paint(c: &mut Canvas<'_>) {
        Self::stripe(c, 1.3333334, 1.6666667)
    }
}
pub struct PopupMenuSeparatorPainter;
impl PopupMenuSeparatorPainter {
    pub fn paint(c: &mut Canvas<'_>) {
        SeparatorPainter::stripe(c, 1., 2.)
    }
}
pub struct ToolTipPainter;
impl ToolTipPainter {
    pub fn paint(c: &mut Canvas<'_>, enabled: bool) {
        let color = if enabled {
            c.color("nimbusBorder")
        } else {
            c.derive("nimbusBorder", -0.013888836, 0.0005823001, -0.12941176)
        };
        c.ring(1., color);
        if enabled {
            let info = c.color("info");
            c.fill(1., 1., 2., 2., info)
        }
    }
}
pub struct MenuBarMenuPainter;
impl MenuBarMenuPainter {
    pub fn selected(c: &mut Canvas<'_>) {
        let color = c.derive("nimbusBase", -0.010750473, -0.04875779, -0.007843137);
        c.fill(1., 1., 2., 2., color)
    }
}
pub struct MenuItemPainter;
impl MenuItemPainter {
    pub fn mouse_over(c: &mut Canvas<'_>) {
        let color = c.color("nimbusSelection");
        c.fill(1., 1., 2., 2., color)
    }
}
pub struct OptionPaneMessageAreaOptionPaneLabelPainter;
impl OptionPaneMessageAreaOptionPaneLabelPainter {
    pub fn paint(c: &mut Canvas<'_>) {
        c.fill(0., 0., 3., 3., 0xff0000ff)
    }
}
pub enum EditorState {
    Enabled,
    Disabled,
    Selected,
}
pub struct EditorPanePainter;
pub type TextPanePainter = EditorPanePainter;
impl EditorPanePainter {
    pub fn paint(c: &mut Canvas<'_>, state: EditorState, background: Option<u32>) {
        let color = match state {
            EditorState::Enabled => background.unwrap_or_else(|| c.color("nimbusLightBackground")),
            EditorState::Disabled => {
                c.derive("nimbusBlueGrey", -0.015872955, -0.07995863, 0.15294117)
            }
            EditorState::Selected => c.color("nimbusLightBackground"),
        };
        c.fill(0., 0., 3., 3., color)
    }
}
pub struct TableEditorPainter;
impl TableEditorPainter {
    pub fn paint(c: &mut Canvas<'_>, focused: bool) {
        if focused {
            let focus = c.color("nimbusFocus");
            c.ring(0.24000001, focus)
        } else {
            let bg = c.color("nimbusLightBackground");
            c.fill(0., 0., 3., 3., bg)
        }
    }
}
pub struct TreeCellEditorPainter;
impl TreeCellEditorPainter {
    pub fn paint(c: &mut Canvas<'_>, focused: bool) {
        if focused {
            TableEditorPainter::paint(c, true)
        } else {
            let color = c.derive("nimbusBlueGrey", 0., -0.017358616, -0.11372548);
            c.ring(0.2, color)
        }
    }
}
pub struct TreeCellPainter;
impl TreeCellPainter {
    pub fn paint(c: &mut Canvas<'_>, selected: bool, focused: bool) {
        if selected {
            let bg = c.color("nimbusSelectionBackground");
            c.fill(0., 0., 3., 3., bg)
        }
        if focused {
            TableEditorPainter::paint(c, true)
        }
    }
}

impl Canvas<'_> {
    fn bounds(&self, [x, y, u, v]: [f32; 4]) -> [f32; 4] {
        let [x, y] = self.point(x, y);
        let [u, v] = self.point(u, v);
        [x, y, u - x, v - y]
    }
    fn grey(&mut self, h: f32, s: f32, b: f32) -> u32 {
        self.derive("nimbusBlueGrey", h, s, b)
    }
    fn gradient_box(
        &mut self,
        bounds: [f32; 4],
        rounding: f32,
        axis: [f32; 3],
        stops: &[(f32, u32)],
    ) {
        let r = self.bounds(bounds);
        let [x, y, w, h] = r;
        let [f, start, end] = axis;
        self.graphics.rectangle(
            r,
            rounding,
            Paint::Linear {
                from: [x + w * f, y + h * start],
                to: [x + w * f, y + h * end],
                stops,
            },
        )
    }
    fn vertical(&mut self, r: [f32; 4], round: f32, a: u32, b: u32) {
        self.gradient_box(
            r,
            round,
            [0.5, 0., 1.],
            &[(0., a), (0.5, derive_argb(a, b, 0.5)), (1., b)],
        )
    }
}
pub struct SliderTrackPainter;
impl SliderTrackPainter {
    pub fn paint(c: &mut Canvas<'_>, enabled: bool) {
        let shadow = DerivedColor {
            hue: 0.,
            saturation: -0.110526316,
            brightness: 0.25490195,
            alpha: if enabled { -111 } else { -245 },
        }
        .derive(c.defaults.get_color("nimbusBlueGrey"));
        let r = c.bounds([0.2, 1.6, 2.8, if enabled { 2.1666667 } else { 2.8333333 }]);
        c.graphics.rectangle(r, 8.705882, Paint::Solid(shadow));
        let (a, b, lo, mid, hi) = if enabled {
            (
                c.grey(0., -0.034093194, -0.12941176),
                c.grey(0.01111114, -0.023821115, -0.06666666),
                c.grey(-0.008547008, -0.03314536, -0.086274505),
                c.grey(0.004273474, -0.040256046, -0.019607842),
                c.grey(0., -0.03626889, 0.04705882),
            )
        } else {
            let b = c.grey(0.01010108, -0.059835073, 0.10588235);
            (
                c.grey(0.0055555105, -0.061265234, 0.05098039),
                b,
                c.grey(-0.01111114, -0.061982628, 0.062745094),
                c.grey(-0.00505054, -0.058639523, 0.086274505),
                b,
            )
        };
        c.gradient_box(
            [0., 1., 3., 2.],
            4.9411764,
            [0.25, 0.07647059, 0.9117647],
            &[(0., a), (0.5, derive_argb(a, b, 0.5)), (1., b)],
        );
        let (r, f, g) = if enabled {
            ([0.28823528, 1.2, 2.7, 2.], 0.4906417, 0.7058824)
        } else {
            ([0.29411763, 1.2, 2.7058823, 2.], 0.63770056, 1.)
        };
        c.gradient_box(
            r,
            4.,
            [0.25, 0., 1.],
            &[
                (0., lo),
                (0.13770053, derive_argb(lo, mid, 0.5)),
                (0.27540106, mid),
                (f, derive_argb(mid, hi, 0.5)),
                (g, hi),
            ],
        )
    }
}
pub struct TextFieldPainter;
pub type PasswordFieldPainter = TextFieldPainter;
pub type FormattedTextFieldPainter = TextFieldPainter;
impl TextFieldPainter {
    pub fn background(c: &mut Canvas<'_>, enabled: bool, selected: bool, background: Option<u32>) {
        let color = if !enabled {
            c.grey(-0.015872955, -0.07995863, 0.15294117)
        } else if selected {
            c.color("nimbusLightBackground")
        } else {
            background.unwrap_or_else(|| c.color("nimbusLightBackground"))
        };
        c.fill(0.4, 0.4, 2.6, 2.6, color)
    }
    pub fn border(c: &mut Canvas<'_>, enabled: bool, focused: bool, background: Option<u32>) {
        if !enabled {
            let a = c.grey(-0.006944418, -0.07187897, 0.06666666);
            let b = c.grey(0.007936537, -0.07826825, 0.10588235);
            let d = c.grey(0.007936537, -0.07856284, 0.11372548);
            let e = c.grey(-0.015872955, -0.07995863, 0.15294117);
            let f = c.grey(0.007936537, -0.07796818, 0.09803921);
            c.vertical([0.6666667, 0.4, 2.3333333, 1.], 0., a, b);
            c.vertical([1., 0.6, 2., 1.], 0., d, e);
            c.fill(0.6666667, 1., 1., 2., f);
            c.fill(2., 1., 2.3333333, 2., b);
            return;
        }
        let a = c.grey(-0.027777791, -0.0965403, -0.18431371);
        let b = c.grey(0.055555582, -0.1048766, -0.05098039);
        let axis = if focused {
            [0.25, 0., 0.1625]
        } else {
            [0.5, 0., 1.]
        };
        let stops = |a, b| [(0.1, a), (0.49999997, derive_argb(a, b, 0.5)), (0.9, b)];
        c.gradient_box([0.4, 0.4, 2.6, 1.], 0., axis, &stops(a, b));
        let bg = background.unwrap_or_else(|| c.color("nimbusLightBackground"));
        let top = DerivedColor {
            hue: if background.is_some() { 0. } else { 0.6666667 },
            saturation: 0.004901961,
            brightness: -0.19999999,
            alpha: 0,
        }
        .derive(Some(bg));
        c.gradient_box([0.6, 0.6, 2.4, 1.], 0., [0.5, 0., 1.], &stops(top, bg));
        let side = c.grey(0.055555582, -0.10512091, -0.019607842);
        let bottom = c.grey(0.055555582, -0.105344966, 0.011764705);
        c.fill(0.4, 1., 0.6, 2.6, side);
        c.fill(2.4, 1., 2.6, 2.6, side);
        c.fill(0.6, 2.4, 2.4, 2.6, bottom);
        if focused {
            focus_ring(c)
        }
    }
}
fn focus_ring(c: &mut Canvas<'_>) {
    use Segment::*;
    let color = c.color("nimbusFocus");
    let p = |x, y| c.point(x, y);
    let handle = [
        c.geometry.decode_anchor_x(2.8800004, 0.1).unwrap(),
        p(0., 0.4)[1],
    ];
    let path = [
        Move(p(0.4, 0.4)),
        Line(p(0.4, 2.6)),
        Line(p(2.6, 2.6)),
        Line(p(2.6, 0.4)),
        Curve([p(2.6, 0.4), handle, p(2.8800004, 0.4)]),
        Curve([handle, p(2.8800004, 2.8799999), p(2.8800004, 2.8799999)]),
        Line(p(0.120000005, 2.8799999)),
        Line(p(0.120000005, 0.120000005)),
        Line(p(2.8800004, 0.120000005)),
        Line(p(2.8800004, 0.4)),
        Line(p(0.4, 0.4)),
        Close,
    ];
    c.graphics.path(&path, Paint::Solid(color))
}
pub struct ScrollPanePainter;
impl ScrollPanePainter {
    pub fn border(c: &mut Canvas<'_>, focused: bool) {
        let color = c.color("nimbusBorder");
        c.fill(0.6, 0.4, 2.4, 0.6, color);
        c.fill(0.4, 0.4, 0.6, 2.6, color);
        c.fill(2.4, 0.4, 2.6, 2.6, color);
        c.fill(0.6, 2.4, 2.4, 2.6, color);
        if focused {
            focus_ring(c)
        }
    }
}
pub struct MenuPainter;
impl MenuPainter {
    pub fn selected(c: &mut Canvas<'_>) {
        let bg = c.color("nimbusSelection");
        c.fill(1., 1., 2., 2., bg)
    }
    pub fn arrow(c: &mut Canvas<'_>, enabled: bool, selected: bool) {
        if enabled && selected {
            c.triangle(
                [[0., 1.], [1.9529617, 1.5625], [0., 3.]],
                Paint::Solid(0xffffffff),
            )
        } else {
            let ink = if enabled {
                c.grey(0.055555582, -0.09663743, -0.4627451)
            } else {
                c.grey(0., -0.08983666, -0.17647058)
            };
            c.triangle(
                [[0., 0.2], [2.7512195, 2.102439], [0., 3.]],
                Paint::Solid(ink),
            )
        }
    }
}
pub struct MenuBarPainter;
impl MenuBarPainter {
    pub fn background(c: &mut Canvas<'_>) {
        let bg = c.grey(0., -0.07016757, 0.12941176);
        c.fill(1., 0., 2., 1.9523809, bg);
        let a = c.grey(-0.027777791, -0.10255819, 0.23921567);
        let b = DerivedColor {
            hue: -0.111111104,
            saturation: -0.10654225,
            brightness: 0.23921567,
            alpha: -29,
        }
        .derive(c.defaults.get_color("nimbusBlueGrey"));
        let d = DerivedColor {
            hue: 0.,
            saturation: -0.110526316,
            brightness: 0.25490195,
            alpha: -255,
        }
        .derive(c.defaults.get_color("nimbusBlueGrey"));
        c.gradient_box(
            [1., 0., 2., 2.],
            0.,
            [1., 0., 1.],
            &[
                (0., a),
                (0.015, derive_argb(a, b, 0.5)),
                (0.03, b),
                (0.23354445, derive_argb(b, d, 0.5)),
                (0.7569444, d),
            ],
        )
    }
    pub fn border(c: &mut Canvas<'_>) {
        let color = c.color("nimbusBorder");
        c.fill(1., 2., 2., 3., color)
    }
}
pub struct PopupMenuPainter;
impl PopupMenuPainter {
    pub fn background(c: &mut Canvas<'_>, enabled: bool) {
        let border = c.grey(-0.6111111, -0.110526316, -0.39607844);
        let a = c.derive("nimbusBase", 0., -0.6357143, 0.45098037);
        let b = c.derive("nimbusBase", 0.021348298, -0.6150531, 0.39999998);
        let r = if enabled {
            c.fill(0., 0., 3., 3., border);
            [0.5, 0.09090909, 2.5, 2.909091]
        } else {
            c.fill(1., 0., 2., 3., border);
            [1.0045455, 0.11111111, 1.9954545, 2.909091]
        };
        c.gradient_box(
            r,
            0.,
            [0.5, 0., 1.],
            &[
                (0., a),
                (0.003, derive_argb(a, b, 0.5)),
                (0.02, b),
                (0.5, b),
                (0.98, b),
                (0.996, derive_argb(b, a, 0.5)),
                (1., a),
            ],
        )
    }
}
pub struct DesktopIconPainter;
impl DesktopIconPainter {
    pub fn paint(c: &mut Canvas<'_>) {
        let outline = c.derive("nimbusBase", 0.02551502, -0.47885156, -0.34901965);
        let outer = c.bounds([0.4, 0., 2.8, 2.6]);
        c.graphics
            .rectangle(outer, 4.8333335, Paint::Solid(outline));
        let a = c.grey(-0.027777791, -0.102261856, 0.20392156);
        let b = c.grey(0., -0.0682728, 0.09019607);
        c.vertical([0.6, 0.2, 2.8, 2.4], 3.1, a, b);
        let a = c.grey(-0.01111114, -0.088974595, 0.16470587);
        let b = c.grey(0., -0.029445238, -0.019607842);
        c.gradient_box(
            [0.8, 0.4, 2.4, 2.2],
            0.,
            [0.5, 0., 1.],
            &[(0., a), (0.24, derive_argb(a, b, 0.5)), (1., b)],
        )
    }
}
pub struct ToolBarPainter;
impl ToolBarPainter {
    pub fn border(c: &mut Canvas<'_>, dock: crate::plaf::basic::Dock) {
        use crate::plaf::basic::Dock::*;
        let color = c.color("nimbusBorder");
        let y = if matches!(dock, North | West) { 2. } else { 0. };
        c.fill(1., y, 2., y + 1., color)
    }
    pub fn handle(c: &mut Canvas<'_>) {
        let a = c.grey(0., -0.110526316, 0.25490195);
        let b = c.grey(-0.006944418, -0.07399663, 0.11372548);
        let r = c.bounds([0., 0., 2.8, 3.]);
        let [x, y, w, h] = r;
        c.graphics.rectangle(
            r,
            0.,
            Paint::Linear {
                from: [x, y + h / 2.],
                to: [x + w, y + h / 2.],
                stops: &[(0., a), (0.5, derive_argb(a, b, 0.5)), (1., b)],
            },
        );
        let border = c.derive("nimbusBorder", 0., -0.029675633, 0.109803915);
        c.fill(2.8, 0., 3., 3., border);
        let color = c.grey(-0.008547008, -0.03494492, -0.07058823);
        c.triangle([[0., 0.], [0., 0.4], [0.4, 0.]], Paint::Solid(color));
        c.triangle([[0., 3.], [0., 2.6], [0.4, 3.]], Paint::Solid(color))
    }
}

// The palette contains only the constant color values from the local painters.
// State selection, geometry and drawing are implemented in Rust.
enum ColorSpec {
    Rgba(u32),
    Derived(&'static str, DerivedColor),
}
fn palettes() -> &'static std::collections::BTreeMap<&'static str, Vec<ColorSpec>> {
    use std::{collections::BTreeMap, sync::OnceLock};
    static COLORS: OnceLock<BTreeMap<&str, Vec<ColorSpec>>> = OnceLock::new();
    COLORS.get_or_init(|| {
        let mut result = BTreeMap::new();
        let mut name = "";
        for line in include_str!("../../../resources/nimbus-colors.txt").lines() {
            if let Some(key) = line.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
                name = key;
                continue;
            }
            let mut fields = line.split_ascii_whitespace();
            let key = fields.next().unwrap();
            let mut value = || fields.next().unwrap();
            let spec = if key == "rgba" {
                let [r, g, b, a] = std::array::from_fn(|_| value().parse::<u8>().unwrap());
                ColorSpec::Rgba(u32::from_be_bytes([a, r, g, b]))
            } else {
                ColorSpec::Derived(
                    key,
                    DerivedColor {
                        hue: value().parse().unwrap(),
                        saturation: value().parse().unwrap(),
                        brightness: value().parse().unwrap(),
                        alpha: value().parse().unwrap(),
                    },
                )
            };
            result.entry(name).or_insert_with(Vec::new).push(spec)
        }
        result
    })
}
struct Palette<'a> {
    colors: &'static [ColorSpec],
    defaults: &'a mut UIDefaults,
}
impl<'a> Palette<'a> {
    fn new(name: &str, defaults: &'a mut UIDefaults) -> Self {
        Self {
            colors: &palettes()[name],
            defaults,
        }
    }
    fn color(&mut self, index: usize) -> u32 {
        self.component(index, None)
    }
    fn component(&mut self, index: usize, custom: Option<u32>) -> u32 {
        match &self.colors[index - 1] {
            ColorSpec::Rgba(v) => *v,
            ColorSpec::Derived(key, spec) => {
                if let Some(color) = custom {
                    DerivedColor {
                        hue: 0.,
                        saturation: spec.saturation,
                        brightness: spec.brightness,
                        alpha: spec.alpha,
                    }
                    .derive(Some(color))
                } else {
                    spec.derive(self.defaults.get_color(key))
                }
            }
        }
    }
}
fn gradient_stops(colors: &[u32], fractions: &[f32]) -> Vec<(f32, u32)> {
    assert_eq!(colors.len() * 2 - 1, fractions.len());
    fractions
        .iter()
        .enumerate()
        .map(|(i, &fraction)| {
            let c = colors[i / 2];
            (
                fraction,
                if i % 2 == 0 {
                    c
                } else {
                    derive_argb(c, colors[i / 2 + 1], 0.5)
                },
            )
        })
        .collect()
}
