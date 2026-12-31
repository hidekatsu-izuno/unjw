//! javax.swing.border. Painting uses operations available through public AWT
//! Graphics and Graphics2D. Geometry is independent of the graphics backend.
use crate::Rectangle as Rect;
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Insets {
    pub top: i32,
    pub left: i32,
    pub bottom: i32,
    pub right: i32,
}
impl Insets {
    pub fn uniform(n: i32) -> Self {
        Self {
            top: n,
            left: n,
            bottom: n,
            right: n,
        }
    }
    pub fn interior(self, r: Rect) -> Rect {
        Rect::new(
            r.x.wrapping_add(self.left),
            r.y.wrapping_add(self.top),
            r.width.wrapping_sub(self.left).wrapping_sub(self.right),
            r.height.wrapping_sub(self.top).wrapping_sub(self.bottom),
        )
    }
}
impl std::ops::Add for Insets {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self {
            top: self.top.wrapping_add(b.top),
            left: self.left.wrapping_add(b.left),
            bottom: self.bottom.wrapping_add(b.bottom),
            right: self.right.wrapping_add(b.right),
        }
    }
}
pub trait Graphics {
    fn line(&mut self, argb: u32, x: i32, y: i32, x2: i32, y2: i32);
    fn fill(&mut self, argb: u32, area: Rect);
    fn stroke(&mut self, argb: u32, area: Rect, width: f32, radius: i32);
    fn tile(&mut self, icon: usize, area: Rect, origin: (i32, i32));
    fn image(&mut self, image: usize, area: Rect, _observer: Option<usize>) {
        self.tile(image, area, (area.x, area.y))
    }
    fn exclude(&mut self, area: Rect);
    fn restore_clip(&mut self);
    fn label(&mut self, text: &str, color: u32, bounds: Rect);
    fn styled_label(
        &mut self,
        text: &str,
        color: u32,
        bounds: Rect,
        _style: crate::utilities::LabelStyle,
    ) {
        self.label(text, color, bounds)
    }
}
pub trait Border {
    fn title(&self) -> Option<&str> {
        None
    }
    fn insets(&self) -> Insets;
    fn is_opaque(&self) -> bool {
        false
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect);
    fn is_titled(&self) -> bool {
        false
    }
    fn interior(&self, r: Rect) -> Rect {
        self.insets().interior(r)
    }
}
#[derive(Default)]
pub struct EmptyBorder(pub Insets);
impl Border for EmptyBorder {
    fn insets(&self) -> Insets {
        self.0
    }
    fn paint(&self, _: &mut dyn Graphics, _: Rect) {}
}
pub type AbstractBorder = EmptyBorder;
pub struct LineBorder {
    pub color: u32,
    pub thickness: i32,
    pub rounded: bool,
}
impl LineBorder {
    /// Outer and inner contours of the even-odd fill, in component coordinates.
    pub fn contours(&self, area: Rect) -> [[f32; 6]; 2] {
        let Rect {
            x,
            y,
            width,
            height,
        } = area;
        let t = self.thickness;
        let pad = t.wrapping_mul(2);
        let radius = if self.rounded { t as f32 } else { 0.0 };
        [
            [
                x as f32,
                y as f32,
                width as f32,
                height as f32,
                radius,
                radius,
            ],
            [
                x.wrapping_add(t) as f32,
                y.wrapping_add(t) as f32,
                width.wrapping_sub(pad) as f32,
                height.wrapping_sub(pad) as f32,
                0.2 * radius,
                0.2 * radius,
            ],
        ]
    }
}
impl Border for LineBorder {
    fn insets(&self) -> Insets {
        Insets::uniform(self.thickness)
    }
    fn is_opaque(&self) -> bool {
        !self.rounded
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        if self.thickness > 0 {
            g.stroke(
                self.color,
                r,
                self.thickness as f32,
                if self.rounded { self.thickness } else { 0 },
            );
        }
    }
}
pub struct StrokeBorder {
    pub color: u32,
    pub width: f32,
}
impl Border for StrokeBorder {
    fn insets(&self) -> Insets {
        Insets::uniform(self.width.ceil() as i32)
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        if self.width > 0. {
            g.stroke(self.color, r, self.width, 0);
        }
    }
}
pub struct CompoundBorder {
    pub outside: Option<Box<dyn Border>>,
    pub inside: Option<Box<dyn Border>>,
}
impl Border for CompoundBorder {
    fn title(&self) -> Option<&str> {
        self.inside
            .as_ref()
            .and_then(|b| b.title())
            .or_else(|| self.outside.as_ref()?.title())
    }
    fn insets(&self) -> Insets {
        self.outside
            .as_ref()
            .map_or_else(Insets::default, |b| b.insets())
            + self
                .inside
                .as_ref()
                .map_or_else(Insets::default, |b| b.insets())
    }
    fn is_opaque(&self) -> bool {
        self.outside.as_ref().is_none_or(|b| b.is_opaque())
            && self.inside.as_ref().is_none_or(|b| b.is_opaque())
    }
    fn paint(&self, g: &mut dyn Graphics, mut r: Rect) {
        if let Some(b) = &self.outside {
            b.paint(g, r);
            r = b.interior(r);
        }
        if let Some(b) = &self.inside {
            b.paint(g, r);
        }
    }
}
pub enum Matte {
    Color(u32),
    Tile {
        icon: usize,
        width: i32,
        height: i32,
    },
}
pub struct MatteBorder {
    pub edges: Insets,
    pub matte: Matte,
}
impl Border for MatteBorder {
    fn insets(&self) -> Insets {
        if self.edges == Insets::uniform(-1)
            && let Matte::Tile { width, height, .. } = self.matte
        {
            Insets {
                top: height,
                left: width,
                bottom: height,
                right: width,
            }
        } else {
            self.edges
        }
    }
    fn is_opaque(&self) -> bool {
        matches!(self.matte, Matte::Color(_))
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        for rect in matte_edges(r, self.insets()) {
            if rect.width <= 0 || rect.height <= 0 {
                continue;
            }
            match self.matte {
                Matte::Color(c) => g.fill(c, rect),
                Matte::Tile { width: -1, .. } => g.fill(0xff808080, rect),
                Matte::Tile { icon, .. } => g.tile(icon, rect, (r.x, r.y)),
            }
        }
    }
}
#[derive(Clone, Copy)]
pub struct BevelBorder {
    pub raised: bool,
    pub highlight_outer: u32,
    pub highlight_inner: u32,
    pub shadow_outer: u32,
    pub shadow_inner: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relief {
    Bevel,
    Soft,
    Etched,
}

/// Indices select the outer and inner highlight followed by the outer and
/// inner shadow. Etched borders use a single highlight and shadow.
pub fn relief_lines(kind: Relief, raised: bool, r: Rect) -> Vec<(usize, i32, i32, i32, i32)> {
    let Rect {
        x,
        y,
        width: w,
        height: h,
    } = r;
    let (w1, w2, w3) = (w.wrapping_sub(1), w.wrapping_sub(2), w.wrapping_sub(3));
    let (h1, h2, h3) = (h.wrapping_sub(1), h.wrapping_sub(2), h.wrapping_sub(3));
    let mut lines = match kind {
        Relief::Bevel => {
            let [a, b, c, d] = if raised { [0, 1, 2, 3] } else { [3, 2, 0, 1] };
            let k = i32::from(!raised);
            vec![
                (a, 0, 0, 0, h2.wrapping_add(k)),
                (a, 1, 0, w2.wrapping_add(k), 0),
                (b, 1, 1, 1, h3.wrapping_add(k)),
                (b, 2, 1, w3.wrapping_add(k), 1),
                (c, k, h1, w1, h1),
                (c, w1, k, w1, h2),
                (d, 1 + k, h2, w2, h2),
                (d, w2, 1 + k, w2, h3),
            ]
        }
        Relief::Soft => {
            let [a, b, c, d] = if raised { [0, 1, 2, 3] } else { [2, 3, 0, 1] };
            vec![
                (a, 0, 0, w2, 0),
                (a, 0, 0, 0, h2),
                (a, 1, 1, 1, 1),
                (b, 2, 1, w2, 1),
                (b, 1, 2, 1, h2),
                (b, 2, 2, 2, 2),
                (b, 0, h1, 0, h2),
                (b, w1, 0, w1, 0),
                (c, 2, h1, w1, h1),
                (c, w1, 2, w1, h1),
                (d, w2, h2, w2, h2),
            ]
        }
        Relief::Etched => {
            let [a, b] = if raised { [0, 1] } else { [1, 0] };
            let mut lines = vec![
                (b, 1, h1, 1, 1),
                (b, 1, 1, w1, 1),
                (b, 0, h1, w1, h1),
                (b, w1, h1, w1, 0),
            ];
            if w2 >= 0 && h2 >= 0 {
                lines.extend([
                    (a, 0, 0, w2, 0),
                    (a, w2, 0, w2, h2),
                    (a, w2, h2, 0, h2),
                    (a, 0, h2, 0, 0),
                ]);
            }
            lines
        }
    };
    for (_, x1, y1, x2, y2) in &mut lines {
        *x1 = x.wrapping_add(*x1);
        *y1 = y.wrapping_add(*y1);
        *x2 = x.wrapping_add(*x2);
        *y2 = y.wrapping_add(*y2);
    }
    lines
}
impl BevelBorder {
    fn paint_relief(&self, g: &mut dyn Graphics, r: Rect, kind: Relief) {
        let colors = [
            self.highlight_outer,
            self.highlight_inner,
            self.shadow_outer,
            self.shadow_inner,
        ];
        for (i, x, y, u, v) in relief_lines(kind, self.raised, r) {
            g.line(colors[i], x, y, u, v);
        }
    }
}
impl Border for BevelBorder {
    fn insets(&self) -> Insets {
        Insets::uniform(2)
    }
    fn is_opaque(&self) -> bool {
        true
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        self.paint_relief(g, r, Relief::Bevel)
    }
}
pub struct SoftBevelBorder(pub BevelBorder);
impl Border for SoftBevelBorder {
    fn insets(&self) -> Insets {
        Insets::uniform(3)
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        self.0.paint_relief(g, r, Relief::Soft)
    }
}
pub struct EtchedBorder {
    pub raised: bool,
    pub highlight: u32,
    pub shadow: u32,
}
impl Border for EtchedBorder {
    fn insets(&self) -> Insets {
        Insets::uniform(2)
    }
    fn is_opaque(&self) -> bool {
        true
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        for (i, x, y, u, v) in relief_lines(Relief::Etched, self.raised, r) {
            g.line([self.highlight, self.shadow][i], x, y, u, v);
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TitlePosition {
    AboveTop,
    Top,
    BelowTop,
    AboveBottom,
    Bottom,
    BelowBottom,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Justification {
    Left,
    Center,
    Right,
    Leading,
    Trailing,
}
pub struct TitledBorder {
    pub border: Box<dyn Border>,
    pub title: String,
    pub position: TitlePosition,
    pub justification: Justification,
    pub left_to_right: bool,
    pub color: u32,
    pub text_size: (i32, i32),
}
impl TitledBorder {
    pub fn metrics(&self) -> TitleMetrics {
        TitleMetrics {
            inner: self.border.insets(),
            nested: self.border.is_titled(),
            has_title: !self.title.is_empty(),
            position: self.position,
            justification: self.justification,
            left_to_right: self.left_to_right,
            text_size: self.text_size,
        }
    }
    pub fn layout(&self, r: Rect) -> (Rect, Rect) {
        self.metrics().layout(r)
    }
    pub fn minimum_size(&self) -> crate::panes::Dimension {
        self.metrics().minimum_size()
    }
    pub fn baseline(&self, height: i32, label_baseline: i32) -> i32 {
        self.metrics().baseline(height, label_baseline)
    }
}
impl Border for TitledBorder {
    fn title(&self) -> Option<&str> {
        Some(&self.title)
    }
    fn is_titled(&self) -> bool {
        true
    }
    fn insets(&self) -> Insets {
        self.metrics().insets()
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        if self.title.is_empty() {
            self.border.paint(g, r);
            return;
        }
        let (b, t) = self.layout(r);
        let clip = matches!(self.position, TitlePosition::Top | TitlePosition::Bottom);
        if clip {
            g.exclude(Rect::new(
                t.x.wrapping_sub(2),
                t.y,
                t.width.wrapping_add(4),
                t.height,
            ));
        }
        self.border.paint(g, b);
        if clip {
            g.restore_clip();
        }
        g.label(&self.title, self.color, t);
    }
}

pub struct BorderFactory;
impl BorderFactory {
    pub fn line(color: u32, thickness: i32, rounded: bool) -> LineBorder {
        LineBorder {
            color,
            thickness,
            rounded,
        }
    }
    pub fn empty(edges: Insets) -> EmptyBorder {
        EmptyBorder(edges)
    }
    pub fn compound(
        outside: Option<Box<dyn Border>>,
        inside: Option<Box<dyn Border>>,
    ) -> CompoundBorder {
        CompoundBorder { outside, inside }
    }
    pub fn bevel(raised: bool, highlights: [u32; 2], shadows: [u32; 2]) -> BevelBorder {
        BevelBorder {
            raised,
            highlight_outer: highlights[0],
            highlight_inner: highlights[1],
            shadow_outer: shadows[0],
            shadow_inner: shadows[1],
        }
    }
    pub fn soft_bevel(raised: bool, highlights: [u32; 2], shadows: [u32; 2]) -> SoftBevelBorder {
        SoftBevelBorder(Self::bevel(raised, highlights, shadows))
    }
    pub fn etched(raised: bool, highlight: u32, shadow: u32) -> EtchedBorder {
        EtchedBorder {
            raised,
            highlight,
            shadow,
        }
    }
    pub fn matte(edges: Insets, matte: Matte) -> MatteBorder {
        MatteBorder { edges, matte }
    }
    pub fn stroke(color: u32, width: f32) -> Option<StrokeBorder> {
        (width >= 0.).then_some(StrokeBorder { color, width })
    }
    pub fn titled(
        border: Box<dyn Border>,
        title: String,
        color: u32,
        text_size: (i32, i32),
    ) -> TitledBorder {
        TitledBorder {
            border,
            title,
            color,
            text_size,
            position: TitlePosition::Top,
            justification: Justification::Leading,
            left_to_right: true,
        }
    }
    pub fn dashed(
        color: u32,
        thickness: f32,
        length: f32,
        spacing: f32,
        rounded: bool,
    ) -> Option<DashedBorder> {
        let (error, on, off, _, _, _) =
            dash_pattern(thickness, length, spacing, i32::from(rounded));
        if error != 0 {
            return None;
        }
        Some(DashedBorder {
            color,
            thickness,
            dash: [on, off],
            rounded,
        })
    }
}
pub struct DashedBorder {
    pub color: u32,
    pub thickness: f32,
    pub dash: [f32; 2],
    pub rounded: bool,
}
impl Border for DashedBorder {
    fn insets(&self) -> Insets {
        Insets::uniform(self.thickness.ceil() as i32)
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        let w = self.thickness.ceil() as i32;
        if w <= 0 || r.width < w || r.height < w {
            return;
        }
        let mut phase = 0.;
        let period = self.dash[0] + self.dash[1];
        if !period.is_finite() || period <= 0. {
            return;
        }
        for (i, span) in [r.width - w, r.height - w, r.width - w, r.height - w]
            .into_iter()
            .enumerate()
        {
            let mut start = phase;
            while start <= span as f32 {
                let p = start.max(0.).round() as i32;
                let q = (start + self.dash[0]).min(span as f32).round() as i32;
                if q >= p {
                    let region = match i {
                        0 => Rect::new(r.x + p, r.y, q - p + w, w),
                        1 => Rect::new(r.x + r.width - w, r.y + p, w, q - p + w),
                        2 => Rect::new(r.x + r.width - w - q, r.y + r.height - w, q - p + w, w),
                        _ => Rect::new(r.x, r.y + r.height - w - q, w, q - p + w),
                    };
                    if self.rounded {
                        g.stroke(self.color, region, self.thickness, w)
                    } else {
                        g.fill(self.color, region)
                    }
                }
                let next = start + period;
                if next <= start {
                    break;
                }
                start = next;
            }
            phase = start - span as f32 - period;
        }
    }
}
/// Each corner belongs to one edge only. The icon grid is anchored at the
/// border origin and clipped independently for each of the four edges.
pub fn matte_edges(r: Rect, padding: Insets) -> [Rect; 4] {
    let Insets {
        top,
        left,
        bottom,
        right,
    } = padding;
    let Rect {
        x,
        y,
        width: w,
        height: h,
    } = r;
    let right_x = w.wrapping_sub(right);
    let bottom_y = h.wrapping_sub(bottom);
    [
        Rect::new(x, y, right_x, top),
        Rect::new(x, y.wrapping_add(top), left, h.wrapping_sub(top)),
        Rect::new(
            x.wrapping_add(left),
            y.wrapping_add(bottom_y),
            w.wrapping_sub(left),
            bottom,
        ),
        Rect::new(x.wrapping_add(right_x), y, right, bottom_y),
    ]
}
pub fn tile_origins(edge: Rect, width: i32, height: i32) -> impl Iterator<Item = (i32, i32)> {
    let enabled = width > 0 && height > 0;
    let dx = width.max(1);
    let dy = height.max(1);
    let start_x = -(edge.x % dx);
    let start_y = -(edge.y % dy);
    (start_x..if enabled { edge.width } else { start_x })
        .step_by(dx as usize)
        .flat_map(move |x| {
            (start_y..edge.height)
                .step_by(dy as usize)
                .map(move |y| (x, y))
        })
}
/// AWT BasicStroke counts the two end caps as part of each visible dash.
pub fn dash_pattern(
    thickness: f32,
    length: f32,
    spacing: f32,
    round: i32,
) -> (i32, f32, f32, f32, i32, i32) {
    let error = if thickness < 1.0 {
        1
    } else if length < 1.0 {
        2
    } else if spacing < 0.0 {
        3
    } else {
        0
    };
    let (cap, join) = if round != 0 { (1, 1) } else { (2, 0) };
    (
        error,
        thickness * (length - 1.0),
        thickness * (spacing + 1.0),
        thickness * 2.0,
        cap,
        join,
    )
}
pub fn stroke_bounds(x: i32, y: i32, w: i32, h: i32, size: f32) -> (f32, f32, f32, f32) {
    (
        x as f32 + size / 2.0,
        y as f32 + size / 2.0,
        w as f32 - size,
        h as f32 - size,
    )
}
impl TitlePosition {
    pub fn from_swing(value: i32) -> Option<Self> {
        Some(match value {
            0 | 2 => Self::Top,
            1 => Self::AboveTop,
            3 => Self::BelowTop,
            4 => Self::AboveBottom,
            5 => Self::Bottom,
            6 => Self::BelowBottom,
            _ => return None,
        })
    }
    pub fn from_default(value: &str) -> Self {
        match value.to_ascii_uppercase().as_str() {
            "ABOVE_TOP" => Self::AboveTop,
            "BELOW_TOP" => Self::BelowTop,
            "ABOVE_BOTTOM" => Self::AboveBottom,
            "BOTTOM" => Self::Bottom,
            "BELOW_BOTTOM" => Self::BelowBottom,
            _ => Self::Top,
        }
    }
    pub fn constant_ascent(self) -> bool {
        matches!(self, Self::AboveTop | Self::Top | Self::BelowTop)
    }
}
impl Justification {
    pub fn from_swing(value: i32) -> Option<Self> {
        Some(match value {
            0 | 4 => Self::Leading,
            1 => Self::Left,
            2 => Self::Center,
            3 => Self::Right,
            5 => Self::Trailing,
            _ => return None,
        })
    }
}

/// Measurements from the wrapped border and the title label, independent of
/// the graphics backend and the representation of the title text.
#[derive(Clone, Copy, Debug)]
pub struct TitleMetrics {
    pub inner: Insets,
    pub nested: bool,
    pub has_title: bool,
    pub position: TitlePosition,
    pub justification: Justification,
    pub left_to_right: bool,
    pub text_size: (i32, i32),
}
impl TitleMetrics {
    fn edge(&self) -> i32 {
        if self.nested { 0 } else { 2 }
    }
    pub fn layout(&self, r: Rect) -> (Rect, Rect) {
        use TitlePosition::*;
        let edge = self.edge();
        let mut inset = self.inner;
        let mut b = Insets::uniform(edge).interior(r);
        let (tw, h) = self.text_size;
        let mut y = r.y;
        let shift = h.wrapping_sub(edge);
        let below = r.height.wrapping_sub(h);
        match self.position {
            AboveTop => {
                inset.left = 0;
                inset.right = 0;
                b.y = b.y.wrapping_add(shift);
                b.height = b.height.wrapping_sub(shift);
            }
            Top => {
                let top = (edge + inset.top / 2).wrapping_sub(h / 2);
                if top < edge {
                    b.y = b.y.wrapping_sub(top);
                    b.height = b.height.wrapping_add(top);
                } else {
                    y = y.wrapping_add(top);
                }
            }
            BelowTop => y = y.wrapping_add(inset.top).wrapping_add(edge),
            AboveBottom => {
                y = y
                    .wrapping_add(below)
                    .wrapping_sub(inset.bottom)
                    .wrapping_sub(edge)
            }
            Bottom => {
                y = y.wrapping_add(below);
                let bottom = edge + inset.bottom.wrapping_sub(h) / 2;
                if bottom < edge {
                    b.height = b.height.wrapping_add(bottom);
                } else {
                    y = y.wrapping_sub(bottom);
                }
            }
            BelowBottom => {
                inset.left = 0;
                inset.right = 0;
                y = y.wrapping_add(below);
                b.height = b.height.wrapping_sub(shift);
            }
        }
        inset.left = inset.left.wrapping_add(edge + 5);
        inset.right = inset.right.wrapping_add(edge + 5);
        let width = tw.min(r.width.wrapping_sub(inset.left).wrapping_sub(inset.right));
        let remaining = r.width.wrapping_sub(width);
        use Justification::*;
        let offset = match self.justification {
            Center => remaining / 2,
            Right => remaining.wrapping_sub(inset.right),
            Leading | Trailing if (self.justification == Leading) != self.left_to_right => {
                remaining.wrapping_sub(inset.right)
            }
            _ => inset.left,
        };
        (b, Rect::new(r.x.wrapping_add(offset), y, width, h))
    }
    pub fn insets(&self) -> Insets {
        let mut i = self.inner;
        if !self.has_title {
            return i;
        }
        let edge = self.edge();
        let h = self.text_size.1;
        use TitlePosition::*;
        match self.position {
            AboveTop => i.top = i.top.wrapping_add(h.wrapping_sub(edge)),
            Top if i.top < h => i.top = h.wrapping_sub(edge),
            BelowTop => i.top = i.top.wrapping_add(h),
            AboveBottom => i.bottom = i.bottom.wrapping_add(h),
            Bottom if i.bottom < h => i.bottom = h.wrapping_sub(edge),
            BelowBottom => i.bottom = i.bottom.wrapping_add(h.wrapping_sub(edge)),
            _ => {}
        }
        i + Insets::uniform(edge + 2)
    }

    pub fn minimum_size(&self) -> crate::panes::Dimension {
        let i = self.insets();
        let mut width = i.left.wrapping_add(i.right);
        if self.has_title
            && (!matches!(
                self.position,
                TitlePosition::AboveTop | TitlePosition::BelowBottom
            ) || width < self.text_size.0)
        {
            width = width.wrapping_add(self.text_size.0)
        }
        crate::panes::Dimension::new(width, i.top.wrapping_add(i.bottom))
    }
    /// The baseline uses the label's own font metrics. It differs from the
    /// painting offset for thick top and bottom borders.
    pub fn baseline(&self, height: i32, label_baseline: i32) -> i32 {
        use TitlePosition::*;
        if !self.has_title {
            return -1;
        }
        let i = self.inner;
        let edge = self.edge();
        let h = self.text_size.1;
        let offset = |inset: i32| {
            let v = edge.wrapping_add(inset.wrapping_sub(h) / 2);
            if v < edge { 0 } else { v }
        };
        let bottom = height.wrapping_sub(h);
        label_baseline.wrapping_add(match self.position {
            AboveTop => 0,
            Top => offset(i.top),
            BelowTop => i.top.wrapping_add(edge),
            AboveBottom => bottom.wrapping_sub(i.bottom).wrapping_sub(edge),
            Bottom => bottom.wrapping_add(offset(i.bottom)),
            BelowBottom => bottom,
        })
    }
}
