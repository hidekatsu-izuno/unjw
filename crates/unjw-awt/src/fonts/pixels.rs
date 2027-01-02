//! Glyph images have integer bearings. Snap their origins independently
//! after the device transform, then union only nonempty images.
use super::*;
use affine::Matrix;
use clip::path::Path;

pub(super) type Rect = (i32, i32, i32, i32);
pub(super) const IDENTITY: Matrix = [1., 0., 0., 1., 0., 0.];

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Mono,
    Gray,
    HorizontalLcd,
    VerticalLcd,
}

pub(super) struct Pixels {
    device: Matrix,
    mode: Mode,
    hinted: bool,
    scaler: Option<(usize, f32, skrifa::ScalerFont)>,
    bounds: Option<Rect>,
    empty: Rect,
}

impl Pixels {
    pub fn new(device: Matrix, aa: i32, fm: i32) -> Self {
        Self {
            device,
            mode: match aa {
                0 => Mode::Mono,
                2 => Mode::HorizontalLcd,
                3 => Mode::VerticalLcd,
                _ => Mode::Gray,
            },
            // Integer metrics fit both axes to the grid, including when
            // grayscale coverage is requested for the resulting outline.
            // LCD strikes also grid-fit the outline with fractional advances.
            hinted: aa != 1 || fm == 0,
            scaler: None,
            bounds: None,
            empty: (0, 0, 0, 0),
        }
    }

    pub fn glyph(&mut self, face: &Face, size: f32, id: i32, mut matrix: Matrix, x: f32, y: f32) {
        matrix[4] += x as f64;
        matrix[5] += y as f64;
        let [a, b, c, d, u, v] = affine::multiply(self.device, matrix);
        let round = |n: f64| (n as f32 + 0.5).floor() as i32;
        let (x, y) = (round(u), round(v));
        self.empty = (x, y, 0, 0);
        let scale = c.hypot(d);
        let ppem = ((size as f64 * scale * 64.).trunc() / 64.) as f32;
        if id < 0 || id >= face.count() || !ppem.is_finite() || ppem <= 0. {
            return;
        }
        // Reuse the hint interpreter across consecutive glyphs in one strike.
        let key = std::ptr::from_ref(face) as usize;
        if self
            .scaler
            .as_ref()
            .is_none_or(|(k, s, _)| (*k, *s) != (key, ppem))
        {
            self.scaler = Some((
                key,
                ppem,
                face.pixel_scaler(ppem, self.hinted.then_some(skrifa::RasterTarget::Mono)),
            ));
        }
        let scaler = &self.scaler.as_ref().unwrap().2;
        let outline = Face::scaled_outline(scaler, id as u32).unwrap_or_default();
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        let mut point = |u: f32, v: f32| {
            let (u, v) = (f64::from(u), f64::from(v));
            let grid = |n: f64| (n / scale * 64.).round() / 64.;
            let p = [grid(a * u + c * v), grid(b * u + d * v)];
            for i in 0..2 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        };
        // The bitmap allocation uses the control box, including off-curve
        // points. Tight geometric extrema can drop a row or column.
        for element in outline {
            use engine::PathElement::*;
            match element {
                Move(u, v) | Line(u, v) => point(u, v),
                Quad(u, v, s, t) => {
                    point(u, v);
                    point(s, t);
                }
                Cubic(u, v, s, t, p, q) => {
                    point(u, v);
                    point(s, t);
                    point(p, q);
                }
                Close => {}
            }
        }
        let mono = self.mode == Mode::Mono;
        if !lo[0].is_finite() {
            // FreeType's monochrome bitmap has a minimum cell even for
            // an empty outline. Invisible continuation IDs returned above.
            if mono {
                self.include((x, y.saturating_sub(1), x.saturating_add(1), y));
            } else {
                // Empty LCD bitmaps retain the filter margins in a glyph
                // vector. TextLayout drops zero-area images from its union.
                self.empty = match self.mode {
                    Mode::HorizontalLcd => (x.saturating_sub(2), y, 3, 0),
                    Mode::VerticalLcd => (x, y.saturating_sub(1), 0, 2),
                    _ => self.empty,
                };
            }
            return;
        }
        // LCD filtering extends two subpixels on the sampling axis. The
        // rasterizer expresses that support in 26.6 fixed-point units.
        const FILTER: f64 = 43. / 64.;
        match self.mode {
            Mode::HorizontalLcd => {
                lo[0] -= FILTER;
                hi[0] += FILTER;
                // The horizontal strike reserves a leading pixel. Java
                // trims a blank first column for negative left bearings.
                if lo[0] >= 0. {
                    lo[0] -= 1.;
                }
            }
            Mode::VerticalLcd => {
                lo[1] -= FILTER;
                hi[1] += FILTER;
            }
            _ => {}
        }
        let low = |n: f64| if mono { round(n) } else { n.floor() as i32 };
        let high = |n: f64| if mono { round(n) } else { n.ceil() as i32 };
        self.include((
            x.saturating_add(low(lo[0])),
            y.saturating_add(low(lo[1])),
            x.saturating_add(high(hi[0])),
            y.saturating_add(high(hi[1])),
        ));
    }

    fn include(&mut self, (x, y, r, b): Rect) {
        if x >= r || y >= b {
            return;
        }
        self.bounds = Some(match self.bounds {
            Some((l, t, right, bottom)) => (x.min(l), y.min(t), r.max(right), b.max(bottom)),
            None => (x, y, r, b),
        });
    }

    pub fn extras(&mut self, path: &Path) {
        if let &[lo, hi] = path.bounds_points().as_slice() {
            self.include((
                lo[0].floor() as i32,
                lo[1].floor() as i32,
                hi[0].ceil() as i32,
                hi[1].ceil() as i32,
            ));
        }
    }

    pub fn finish(self, layout: bool) -> Rect {
        match self.bounds {
            Some((x, y, r, b)) => (x, y, r.saturating_sub(x), b.saturating_sub(y)),
            None if layout => (0, 0, 0, 0),
            None => self.empty,
        }
    }
}
