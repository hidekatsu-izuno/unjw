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
            r.x + self.left,
            r.y + self.top,
            r.width - self.left - self.right,
            r.height - self.top - self.bottom,
        )
    }
}
impl std::ops::Add for Insets {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self {
            top: self.top + b.top,
            left: self.left + b.left,
            bottom: self.bottom + b.bottom,
            right: self.right + b.right,
        }
    }
}
pub trait Graphics {
    fn line(&mut self, argb: u32, x: i32, y: i32, x2: i32, y2: i32);
    fn fill(&mut self, argb: u32, area: Rect);
    fn stroke(&mut self, argb: u32, area: Rect, width: f32, radius: i32);
    fn tile(&mut self, icon: usize, area: Rect, origin: (i32, i32));
    fn exclude(&mut self, area: Rect);
    fn restore_clip(&mut self);
    fn label(&mut self, text: &str, color: u32, bounds: Rect);
}
pub trait Border {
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
        let Insets {
            top,
            left,
            bottom,
            right,
        } = self.insets();
        let Rect {
            x,
            y,
            width: w,
            height: h,
        } = r;
        for rect in [
            Rect::new(x, y, w - right, top),
            Rect::new(x, y + top, left, h - top),
            Rect::new(x + left, y + h - bottom, w - left, bottom),
            Rect::new(x + w - right, y, right, h - bottom),
        ] {
            if rect.width <= 0 || rect.height <= 0 {
                continue;
            }
            match self.matte {
                Matte::Color(c) => g.fill(c, rect),
                Matte::Tile { width: -1, .. } => g.fill(0xff808080, rect),
                Matte::Tile { icon, .. } => g.tile(icon, rect, (x, y)),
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
impl BevelBorder {
    fn colors(&self) -> [u32; 4] {
        if self.raised {
            [
                self.highlight_outer,
                self.highlight_inner,
                self.shadow_outer,
                self.shadow_inner,
            ]
        } else {
            [
                self.shadow_inner,
                self.shadow_outer,
                self.highlight_outer,
                self.highlight_inner,
            ]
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
        let [a, b, c, d] = self.colors();
        let k = i32::from(!self.raised);
        let Rect {
            x,
            y,
            width: w,
            height: h,
        } = r;
        for (color, x1, y1, x2, y2) in [
            (a, 0, 0, 0, h - 2 + k),
            (a, 1, 0, w - 2 + k, 0),
            (b, 1, 1, 1, h - 3 + k),
            (b, 2, 1, w - 3 + k, 1),
            (c, k, h - 1, w - 1, h - 1),
            (c, w - 1, k, w - 1, h - 2),
            (d, 1 + k, h - 2, w - 2, h - 2),
            (d, w - 2, 1 + k, w - 2, h - 3),
        ] {
            g.line(color, x + x1, y + y1, x + x2, y + y2);
        }
    }
}
pub struct SoftBevelBorder(pub BevelBorder);
impl Border for SoftBevelBorder {
    fn insets(&self) -> Insets {
        Insets::uniform(3)
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        let [a, b, c, d] = self.0.colors();
        let Rect {
            x,
            y,
            width: w,
            height: h,
        } = r;
        for (color, x1, y1, x2, y2) in [
            (a, 0, 0, w - 2, 0),
            (a, 0, 0, 0, h - 2),
            (a, 1, 1, 1, 1),
            (b, 2, 1, w - 2, 1),
            (b, 1, 2, 1, h - 2),
            (b, 2, 2, 2, 2),
            (b, 0, h - 1, 0, h - 2),
            (b, w - 1, 0, w - 1, 0),
            (c, 2, h - 1, w - 1, h - 1),
            (c, w - 1, 2, w - 1, h - 1),
            (d, w - 2, h - 2, w - 2, h - 2),
        ] {
            g.line(color, x + x1, y + y1, x + x2, y + y2);
        }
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
        let (a, b) = if self.raised {
            (self.highlight, self.shadow)
        } else {
            (self.shadow, self.highlight)
        };
        let Rect {
            x,
            y,
            width: w,
            height: h,
        } = r;
        g.stroke(a, Rect::new(x, y, w - 1, h - 1), 1., 0);
        g.line(b, x + 1, y + h - 1, x + 1, y + 1);
        g.line(b, x + 1, y + 1, x + w - 1, y + 1);
        g.line(b, x, y + h - 1, x + w - 1, y + h - 1);
        g.line(b, x + w - 1, y + h - 1, x + w - 1, y);
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TitlePosition {
    AboveTop,
    Top,
    BelowTop,
    AboveBottom,
    Bottom,
    BelowBottom,
}
#[derive(Clone, Copy, PartialEq, Eq)]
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
    fn edge(&self) -> i32 {
        if self.border.is_titled() { 0 } else { 2 }
    }
    pub fn layout(&self, r: Rect) -> (Rect, Rect) {
        use TitlePosition::*;
        let edge = self.edge();
        let mut inset = self.border.insets();
        let mut b = Insets::uniform(edge).interior(r);
        let (tw, h) = self.text_size;
        let mut y = r.y;
        match self.position {
            AboveTop => {
                inset.left = 0;
                inset.right = 0;
                b.y += h - edge;
                b.height -= h - edge;
            }
            Top => {
                let top = edge + inset.top / 2 - h / 2;
                if top < edge {
                    b.y -= top;
                    b.height += top;
                } else {
                    y += top;
                }
            }
            BelowTop => y += inset.top + edge,
            AboveBottom => y += r.height - h - inset.bottom - edge,
            Bottom => {
                y += r.height - h;
                let bottom = edge + (inset.bottom - h) / 2;
                if bottom < edge {
                    b.height += bottom;
                } else {
                    y -= bottom;
                }
            }
            BelowBottom => {
                inset.left = 0;
                inset.right = 0;
                y += r.height - h;
                b.height -= h - edge;
            }
        }
        inset.left += edge + 5;
        inset.right += edge + 5;
        let width = tw.min(r.width - inset.left - inset.right);
        use Justification::*;
        let x = r.x
            + match self.justification {
                Center => (r.width - width) / 2,
                Right => r.width - inset.right - width,
                Leading | Trailing if (self.justification == Leading) != self.left_to_right => {
                    r.width - inset.right - width
                }
                _ => inset.left,
            };
        (b, Rect::new(x, y, width, h))
    }
}
impl Border for TitledBorder {
    fn is_titled(&self) -> bool {
        true
    }
    fn insets(&self) -> Insets {
        let mut i = self.border.insets();
        if self.title.is_empty() {
            return i;
        }
        let edge = self.edge();
        let h = self.text_size.1;
        use TitlePosition::*;
        match self.position {
            AboveTop => i.top += h - edge,
            Top if i.top < h => i.top = h - edge,
            BelowTop => i.top += h,
            AboveBottom => i.bottom += h,
            Bottom if i.bottom < h => i.bottom = h - edge,
            BelowBottom => i.bottom += h - edge,
            _ => {}
        }
        i + Insets::uniform(edge + 2)
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect) {
        if self.title.is_empty() {
            self.border.paint(g, r);
            return;
        }
        let (b, t) = self.layout(r);
        let clip = matches!(self.position, TitlePosition::Top | TitlePosition::Bottom);
        if clip {
            g.exclude(Rect::new(t.x - 2, t.y, t.width + 4, t.height));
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
        if !(thickness >= 1. && length >= 1. && spacing >= 0.) {
            return None;
        }
        Some(DashedBorder {
            color,
            thickness,
            dash: [thickness * (length - 1.), thickness * (spacing + 1.)],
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
