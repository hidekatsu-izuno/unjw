//! Mutable glyph vector state shared by the public queries and renderer.
use super::*;
use unjw_host_wasmtime::MutexExt;
use affine::Matrix;
use clip::path::{Path, Segment};
use std::sync::{Mutex, MutexGuard};

const IDENTITY: Matrix = [1., 0., 0., 1., 0., 0.];
pub(super) struct Run {
    face: Arc<Face>,
    pub(super) size: f32,
    font: Matrix,
    pub(super) shift: f32,
    fractional: bool,
    tracking: f32,
    pub(super) glyphs: Vec<Glyph>,
    pub(super) font_space: Option<Vec<Glyph>>,
    pub(super) end: (f32, f32),
    transforms: std::collections::BTreeMap<usize, Matrix>,
    pub(super) flags: i32,
}

pub(super) fn new(
    face: &Arc<Face>,
    glyphs: Vec<Glyph>,
    end: f32,
    size: f32,
    flags: i32,
) -> Mutex<Run> {
    placed(face, glyphs, (end, 0.), size, flags, IDENTITY)
}

// AffineTransform's quadrant-rotation path multiplies the origin by
// the off-diagonal entries directly, preserving the sign of zero.
fn origin([a, b, c, d, x, y]: Matrix) -> (f32, f32) {
    if a == 0. && d == 0. && x == 0. && y == 0. {
        (0. * c as f32, 0. * b as f32)
    } else {
        (x as f32, y as f32)
    }
}

pub(super) fn with_matrix(
    face: &Arc<Face>,
    mut glyphs: Vec<Glyph>,
    end: f32,
    size: f32,
    flags: i32,
    strike: &Strike,
    fractional: bool,
    tracking: f32,
    shaped: bool,
) -> Mutex<Run> {
    let font = strike.matrix;
    let [a, b, c, d, _, _] = font;
    let mut endpoint = (end, 0.);
    if shaped && b != 0. {
        let (dx, dy) = origin(font);
        let transform = |x: f32, y: f32| {
            (
                dx + (a * x as f64 + c * y as f64) as f32,
                dy + (b * x as f64 + d * y as f64) as f32,
            )
        };
        for g in &mut glyphs {
            (g.x, g.y) = transform(g.x, g.y);
        }
        endpoint = transform(end, 0.);
    } else if shaped && font != IDENTITY {
        // The shaper has already placed its glyphs in user space. Retain
        // the font matrix for outlines and subsequent default layout.
        let (dx, dy) = origin(font);
        for g in &mut glyphs {
            g.x += dx;
            g.y += dy;
        }
        endpoint = (end + dx, dy);
    } else if font != IDENTITY {
        // Accumulate advances at float precision in user space. Keep the
        // shaping offsets relative to each glyph's original pen position.
        let mut pen = 0.;
        endpoint = origin(font);
        for g in &mut glyphs {
            let (u, v) = ((g.x - pen) as f64, g.y as f64);
            (g.x, g.y) = endpoint;
            if u != 0. || v != 0. {
                g.x += (a * u + c * v) as f32;
                g.y += (b * u + d * v) as f32;
            }
            endpoint.0 += strike::project(g.advance, a as f32, fractional);
            endpoint.1 += strike::project(g.advance, b as f32, fractional);
            pen += g.advance;
        }
    }
    let mut run = placed(face, glyphs, endpoint, size, flags, font);
    let state = run.get_mut().unwrap();
    state.shift = strike.shift;
    state.fractional = fractional;
    if font[4] != 0. || font[5] != 0. {
        state.flags |= 2;
    }
    state.tracking = tracking_delta(tracking, size);
    if state.tracking != 0. {
        state.apply_tracking(shaped);
    }
    run
}

pub(super) fn placed(
    face: &Arc<Face>,
    glyphs: Vec<Glyph>,
    end: (f32, f32),
    size: f32,
    flags: i32,
    font: Matrix,
) -> Mutex<Run> {
    Mutex::new(Run {
        font,
        shift: 0.,
        fractional: true,
        tracking: 0.,
        face: face.clone(),
        size,
        glyphs,
        end,
        flags,
        transforms: Default::default(),
        font_space: None,
    })
}
pub(super) fn read<'a, T>(c: &'a Caller<'_, T>, h: &Handle) -> Result<MutexGuard<'a, Run>> {
    Ok(get::<Mutex<Run>, _>(c, h)?.lock_unpoisoned())
}

pub(super) fn append_outline(
    path: &mut Path,
    outline: &[engine::PathElement],
    p: impl Fn(f32, f32) -> [f64; 2],
) {
    use engine::PathElement::*;
    let z = [0.; 2];
    for &elem in outline {
        let (kind, points) = match elem {
            Move(a, b) => (0, [p(a, b), z, z]),
            Line(a, b) => (1, [p(a, b), z, z]),
            Quad(a, b, d, e) => (2, [p(a, b), p(d, e), z]),
            Cubic(a, b, d, e, f, h) => (3, [p(a, b), p(d, e), p(f, h)]),
            Close => (4, [z; 3]),
        };
        path.commands.push(Segment { kind, points });
    }
}

// Compute the strike rectangle on the 26.6 grid before adding the
// glyph position. TextLayout and GlyphVector place this ink independently.
pub(super) fn glyph_ink(
    face: &Face,
    size: f32,
    id: u32,
    [a, b, c, d]: [f64; 4],
) -> Option<[f32; 4]> {
    let (x, y, width, height) = if [a, b, c, d] == [1., 0., 0., 1.] {
        let (_, _, x, y, w, h) = face.strike_metrics(id, size, true);
        (x, y, w, h)
    } else if let Some(bounds) = face.quadratic_ink(id, size, [a, b, c, d]) {
        bounds
    } else {
        let outline = face.outline(id, size)?;
        let mut path = Path {
            rule: 1,
            tight: true,
            commands: Vec::with_capacity(outline.len()),
        };
        append_outline(&mut path, &outline, |u, v| {
            let product = |s: f64, t: f32| (s * f64::from(t) * 64.).round();
            [product(a, u) + product(c, v), product(b, u) + product(d, v)]
        });
        let bounds = path.bounds_points();
        let [lo, hi] = bounds.as_slice() else {
            return None;
        };
        let grid = |n: f64| n.round() as f32 / 64.;
        let (x, y) = (grid(lo[0]), grid(lo[1]));
        (x, y, grid(hi[0]) - x, grid(hi[1]) - y)
    };
    (width > 0. && height > 0.).then_some([x, y, width, height])
}

impl Run {
    pub(super) fn rotated(&self, x: f32, y: f32) -> Option<(Matrix, &[Glyph])> {
        if self.transformed() { return None; }
        let mut matrix = self.font;
        matrix[4] += f64::from(x);
        matrix[5] += f64::from(y);
        Some((matrix, self.font_space.as_deref()?))
    }

    pub(super) fn transformed(&self) -> bool {
        !self.transforms.is_empty()
    }
    pub(super) fn matrix(&self, index: usize) -> Matrix {
        self.transforms.get(&index).copied().unwrap_or(IDENTITY)
    }
    pub(super) fn has_font_matrix(&self) -> bool {
        self.font != IDENTITY
    }
    pub(super) fn combined(&self, index: usize) -> Matrix {
        let mut linear = self.font;
        linear[4] = 0.;
        linear[5] = 0.;
        affine::multiply(self.matrix(index), linear)
    }
    // Direct mapping advances each glyph. In a shaped vector consecutive
    // positions sharing a coordinate also share its tracking adjustment.
    fn apply_tracking(&mut self, shaped: bool) {
        for axis in 0..2 {
            let step = self.tracking * self.font[axis] as f32;
            if step == 0. {
                continue;
            }
            let mut previous = None;
            let mut offset = 0.;
            let positions = self
                .glyphs
                .iter_mut()
                .map(|g| if axis == 0 { &mut g.x } else { &mut g.y });
            let end = if axis == 0 {
                &mut self.end.0
            } else {
                &mut self.end.1
            };
            for pos in positions.chain(std::iter::once(end)) {
                if !shaped || previous != Some(*pos) {
                    if previous.is_some() {
                        offset += step;
                    }
                    previous = Some(*pos);
                }
                *pos += offset;
            }
        }
    }

    fn reset(&mut self) {
        let (mut x, mut y) = origin(self.font);
        let mut linear = self.font;
        linear[4] = 0.;
        linear[5] = 0.;
        let mut advances = self.face.advances(self.size, self.fractional);
        for (i, g) in self.glyphs.iter_mut().enumerate() {
            // Discard pair kerning and other positioning from the shaper.
            g.advance = advances.adjust(g.id, self.face.advance(g.id as u32, self.size));
            g.x = x;
            g.y = y;
            let [a, b, _, _, e, f] =
                affine::multiply(self.transforms.get(&i).copied().unwrap_or(IDENTITY), linear);
            x += strike::project(g.advance, a as f32, self.fractional) + e as f32;
            y += strike::project(g.advance, b as f32, self.fractional) + f as f32;
            x += self.tracking * self.font[0] as f32;
            y += self.tracking * self.font[1] as f32;
        }
        self.end = (x, y);
        if self.tracking == 0. {
            self.flags &= !2;
        }
    }
    pub(super) fn ink_bounds(&self, index: usize) -> Option<[f32; 4]> {
        let g = &self.glyphs[index];
        let [a, b, c, d, dx, dy] = self.combined(index);
        let [x, y, width, height] = glyph_ink(&self.face, self.size, g.id as u32, [a, b, c, d])?;
        Some([
            (x as f64 + g.x as f64 + dx) as f32,
            (y as f64 + g.y as f64 + dy) as f32,
            width,
            height,
        ])
    }

    fn visual_bounds(&self, index: i32) -> [f32; 4] {
        if index >= 0 {
            return self.ink_bounds(index as usize).unwrap_or_default();
        }
        let mut bounds = (0..self.glyphs.len()).filter_map(|i| self.ink_bounds(i));
        let Some(first) = bounds.next() else {
            return [0.; 4];
        };
        bounds.fold(first, |[x, y, w, h], [u, v, a, b]| {
            let left = x.min(u);
            let top = y.min(v);
            [
                left,
                top,
                (x + w).max(u + a) - left,
                (y + h).max(v + b) - top,
            ]
        })
    }

    pub(super) fn geometry(&self, index: i32, logical: bool, x: f32, y: f32, tight: bool) -> Path {
        let mut path = Path {
            tight,
            rule: 1,
            commands: vec![],
        };
        let [up, down, lead] = self.face.line_metrics(self.size);
        let range = if index < 0 {
            0..self.glyphs.len()
        } else {
            index as usize..index as usize + 1
        };
        for i in range {
            let Some(g) = self.glyphs.get(i) else { break };
            let [a, b, c, d, e, f] = self.combined(i);
            let p = |u: f32, v: f32| {
                let (u, v) = (u as f64, v as f64);
                [
                    a * u + c * v + e + (g.x + x) as f64,
                    b * u + d * v + f + (g.y + y) as f64,
                ]
            };
            if logical {
                for (kind, pt) in [
                    (0, p(0., -up)),
                    (1, p(g.advance, -up)),
                    (1, p(g.advance, down + lead)),
                    (1, p(0., down + lead)),
                    (4, [0.; 2]),
                ] {
                    path.commands.push(Segment {
                        kind,
                        points: [pt, [0.; 2], [0.; 2]],
                    });
                }
            } else if let Some(outline) = self.face.outline(g.id as u32, self.size) {
                append_outline(&mut path, &outline, p);
            }
        }
        path
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::GlyphPixels.name(),
        |c: Caller<'_, T>,
         h: Handle,
         index: i32,
         x: f32,
         y: f32,
         aa: i32,
         fm: i32,
         a: f64,
         b: f64,
         m: f64,
         d: f64,
         e: f64,
         f: f64|
         -> Result<pixels::Rect> {
            let run = read(&c, &h)?;
            let mut ink = pixels::Pixels::new([a, b, m, d, e, f], aa, fm);
            let range = if index < 0 {
                0..run.glyphs.len()
            } else {
                index as usize..index as usize + 1
            };
            for i in range {
                let Some(g) = run.glyphs.get(i) else { break };
                ink.glyph(&run.face, run.size, g.id, run.combined(i), g.x + x, g.y + y);
            }
            Ok(ink.finish(false))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GlyphEdit.name(),
        |c: Caller<'_, T>, h: Handle, i: i32, x: f32, y: f32| -> Result<()> {
            let mut r = read(&c, &h)?;
            r.font_space = None;
            if i < 0 {
                r.reset();
            } else {
                if let Some(g) = r.glyphs.get_mut(i as usize) {
                    g.x = x;
                    g.y = y;
                } else {
                    r.end = (x, y);
                }
                r.flags |= 2;
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GlyphSetMatrix.name(),
        |c: Caller<'_, T>,
         h: Handle,
         i: i32,
         a: f64,
         b: f64,
         d: f64,
         e: f64,
         x: f64,
         y: f64|
         -> Result<()> {
            let m = [a, b, d, e, x, y];
            let mut r = read(&c, &h)?;
            if m == IDENTITY {
                r.transforms.remove(&(i as usize));
            } else if (i as usize) < r.glyphs.len() {
                r.transforms.insert(i as usize, m);
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GlyphMatrix.name(),
        |c: Caller<'_, T>, h: Handle, i: i32| -> Result<_> {
            let [a, b, d, e, x, y] = read(&c, &h)?.matrix(i as usize);
            Ok((a, b, d, e, x, y))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GlyphEquals.name(),
        |c: Caller<'_, T>, h: Handle, k: Handle| -> Result<i32> {
            let first = get::<Mutex<Run>, _>(&c, &h)?;
            let second = get::<Mutex<Run>, _>(&c, &k)?;
            if std::ptr::eq(first, second) {
                return Ok(1);
            }
            let (first, second) = if std::ptr::from_ref(first) < std::ptr::from_ref(second) {
                (first, second)
            } else {
                (second, first)
            };
            let a = first.lock_unpoisoned();
            let b = second.lock_unpoisoned();
            Ok(i32::from(
                a.end == b.end
                    && a.transforms == b.transforms
                    && a.glyphs.len() == b.glyphs.len()
                    && a.glyphs
                        .iter()
                        .zip(&b.glyphs)
                        .all(|(p, q)| (p.id, p.x, p.y) == (q.id, q.x, q.y)),
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GlyphGeometry.name(),
        |mut c: Caller<'_, T>,
         h: Handle,
         i: i32,
         logical: i32,
         x: f32,
         y: f32,
         tight: i32|
         -> Result<_> {
            let path = read(&c, &h)?.geometry(i, logical != 0, x, y, tight != 0);
            ExternRef::new(&mut c, Mutex::new(path))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GlyphVisual.name(),
        |c: Caller<'_, T>, h: Handle, index: i32| -> Result<_> {
            let run = read(&c, &h)?;
            wasmtime::ensure!(
                index == -1 || (index as usize) < run.glyphs.len(),
                "glyph index"
            );
            let [x, y, w, h] = run.visual_bounds(index);
            Ok((x, y, w, h))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GlyphLogical.name(),
        |c: Caller<'_, T>, h: Handle| -> Result<_> {
            let r = read(&c, &h)?;
            let [up, down, lead] = r.face.line_metrics(r.size);
            Ok((
                0f32,
                r.shift - up * r.font[3] as f32,
                if r.glyphs.is_empty() { 0. } else { r.end.0 },
                (up + down + lead) * r.font[3] as f32,
            ))
        },
    )?;
    Ok(())
}
