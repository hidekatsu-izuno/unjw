//! Preserve double-precision commands for iteration, transformation and drawing.
//! Flatten only for scan conversion and geometric intersection.
use unjw_host_wasmtime::MutexExt;
use super::*;
pub(in crate::fonts) mod convex;
use i_overlay::{
    core::{fill_rule::FillRule, overlay_rule::OverlayRule},
    float::{simplify::SimplifyShape, single::SingleFloatOverlay},
};
use std::sync::Mutex;

#[derive(Clone, Copy)]
pub(crate) struct Segment {
    pub kind: i32,
    pub points: [Point; 3],
}
impl Segment {
    fn point(kind: i32, p: Point) -> Self {
        Self {
            kind,
            points: [p, [0.; 2], [0.; 2]],
        }
    }
    pub(in crate::fonts) fn count(self) -> usize {
        match self.kind {
            0 | 1 => 1,
            2 => 2,
            3 => 3,
            _ => 0,
        }
    }
}

#[derive(Clone)]
pub(in crate::fonts) struct Path {
    pub rule: i32,
    pub(in crate::fonts) tight: bool,
    pub commands: Vec<Segment>,
}
impl Path {
    pub fn transformed(&self, m: Matrix) -> Self {
        let mut commands = self.commands.clone();
        for seg in &mut commands {
            let count = seg.count();
            for p in &mut seg.points[..count] {
                *p = transform(m, *p);
            }
        }
        Self {
            rule: self.rule,
            tight: self.tight,
            commands,
        }
    }
    pub fn bounds_points(&self) -> Vec<Point> {
        if !self.tight {
            return self
                .commands
                .iter()
                .flat_map(|seg| seg.points[..seg.count()].iter().copied())
                .collect();
        }
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        let mut start = [0.; 2];
        let mut last = start;
        for seg in &self.commands {
            let n = seg.count();
            if n == 0 {
                last = start;
                continue;
            }
            let end = seg.points[n - 1];
            if seg.kind == 0 {
                start = end;
            }
            for i in 0..2 {
                lo[i] = lo[i].min(end[i]);
                hi[i] = hi[i].max(end[i]);
                if seg.points[..n - 1]
                    .iter()
                    .any(|p| p[i] < lo[i] || p[i] > hi[i])
                {
                    let [a, b, c] = seg.points.map(|p| p[i]);
                    let x = last[i];
                    let (u, v, w) = if n == 2 {
                        (2. * (a - x), (b - a) - (a - x), 0.)
                    } else {
                        let u = 3. * (a - x);
                        let d = 3. * (b - a);
                        (u, d - u, (c - x) - d)
                    };
                    // Evaluate the extrema in the power basis, allowing one
                    // ULP of the sum of absolute coefficients for rounding.
                    let norm = x.abs() + u.abs() + v.abs() + w.abs();
                    let pad = norm.next_up() - norm;
                    let mut include = |t: f64| {
                        if t > 0. && t < 1. {
                            let value = x + t * (u + t * (v + t * w));
                            lo[i] = lo[i].min(value - pad);
                            hi[i] = hi[i].max(value + pad);
                        }
                    };
                    if w == 0. {
                        include(-u / (2. * v));
                    } else {
                        let linear = 2. * v;
                        let square = 3. * w;
                        let root = (linear * linear - 4. * square * u).sqrt();
                        let q = -0.5 * (linear + root.copysign(linear));
                        include(q / square);
                        include(u / q);
                    }
                }
            }
            last = end;
        }
        if lo[0].is_finite() {
            vec![lo, hi]
        } else {
            vec![]
        }
    }
    pub fn contours(&self, scan: bool) -> Vec<Vec<Point>> {
        let mut contours = Vec::new();
        let mut line = Vec::new();
        let mut start = [0.; 2];
        let mut offset = [0.; 2];
        let mut initial = offset;
        for seg in &self.commands {
            let n = seg.count();
            let mut points = seg.points;
            if scan && n > 0 {
                let shift = points[n - 1].map(|v| (v + 0.25).floor() + 0.25 - v);
                for i in 0..2 {
                    points[n - 1][i] += shift[i];
                    if n == 2 {
                        points[0][i] += (offset[i] + shift[i]) * 0.5;
                    }
                    if n == 3 {
                        points[0][i] += offset[i];
                        points[1][i] += shift[i];
                    }
                }
                offset = shift;
            }
            match seg.kind {
                0 | 4 => {
                    if line.len() > 1 {
                        contours.push(std::mem::take(&mut line));
                    }
                    line.clear();
                    if seg.kind == 0 {
                        start = points[0];
                        initial = offset;
                    } else {
                        offset = initial;
                    }
                    line.push(start);
                }
                1 => line.push(points[0]),
                2 | 3 => {
                    let p = *line.last().unwrap_or(&start);
                    flatten(
                        &mut line,
                        p,
                        &points[..n],
                        if scan { 1. } else { 1. / 65536. },
                        12,
                    );
                }
                _ => {}
            }
        }
        if line.len() > 1 {
            contours.push(line);
        }
        contours
    }
}
fn half(a: Point, b: Point) -> Point {
    [a[0] * 0.5 + b[0] * 0.5, a[1] * 0.5 + b[1] * 0.5]
}
// Split at t=1/2 until controls lie within the flatness of the chord.
pub(in crate::fonts) fn flatten(line: &mut Vec<Point>, a: Point, points: &[Point], tolerance2: f64, depth: u32) {
    let (d, controls) = points.split_last().unwrap();
    let [x, y] = [d[0] - a[0], d[1] - a[1]];
    let len = x * x + y * y;
    if depth == 0
        || !len.is_finite()
        || controls.iter().all(|p| {
            let [u, v] = [p[0] - a[0], p[1] - a[1]];
            let t = if len == 0. {
                0.
            } else {
                ((x * u + y * v) / len).clamp(0., 1.)
            };
            (u - t * x).powi(2) + (v - t * y).powi(2) < tolerance2
        })
    {
        line.push(*d);
        return;
    }
    let ab = half(a, controls[0]);
    let cd = half(*controls.last().unwrap(), *d);
    if controls.len() == 1 {
        let m = half(ab, cd);
        flatten(line, a, &[ab, m], tolerance2, depth - 1);
        flatten(line, m, &[cd, *d], tolerance2, depth - 1);
    } else {
        let bc = half(controls[0], controls[1]);
        let (abc, bcd) = (half(ab, bc), half(bc, cd));
        let m = half(abc, bcd);
        flatten(line, a, &[ab, abc, m], tolerance2, depth - 1);
        flatten(line, m, &[bcd, cd, *d], tolerance2, depth - 1);
    }
}

fn normalized(clip: &Clip) -> Vec<Vec<Point>> {
    let Some(path) = &clip.path else {
        return vec![clip.vertices.clone()];
    };
    let mut contours = path.contours(false);
    contours.retain(|line| line.len() >= 3 && line.iter().flatten().all(|v| v.is_finite()));
    if contours.is_empty() {
        return vec![];
    }
    if path.rule == 0 {
        contours
            .simplify_shape(FillRule::EvenOdd)
            .into_iter()
            .flatten()
            .collect()
    } else {
        contours
    }
}

pub(super) fn intersection(a: &Clip, b: &Clip) -> Clip {
    match (&a.path, &b.path) {
        (Some(path), None) => return convex::intersect(path, &b.vertices),
        (None, Some(path)) => return convex::intersect(path, &a.vertices),
        _ => {}
    }
    let mut commands = Vec::new();
    if !a.vertices.is_empty() && !b.vertices.is_empty() {
        let left = normalized(a);
        let right = normalized(b);
        if !left.is_empty() && !right.is_empty() {
            for ring in left
                .overlay(&right, OverlayRule::Intersect, FillRule::NonZero)
                .into_iter()
                .flatten()
            {
                for (i, p) in ring.into_iter().enumerate() {
                    commands.push(Segment {
                        kind: i32::from(i != 0),
                        points: [p, [0.; 2], [0.; 2]],
                    });
                }
                commands.push(Segment {
                    kind: 4,
                    points: [[0.; 2]; 3],
                });
            }
        }
    }
    Clip::from_path(Path {
        rule: 1,
        tight: true,
        commands,
    })
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsPathIterator.name(),
        |mut c: Caller<'_, T>,
         h: Handle,
         a: f64,
         b: f64,
         u: f64,
         v: f64,
         x: f64,
         y: f64,
         flatness: f64|
         -> Result<_> {
            let clip = get::<Clip, _>(&c, &h)?;
            let matrix = [a, b, u, v, x, y];
            let mut path = if let Some(p) = &clip.path {
                p.transformed(matrix)
            } else {
                let mut commands: Vec<_> = clip
                    .vertices
                    .iter()
                    .enumerate()
                    .map(|(i, &p)| Segment::point(i32::from(i != 0), transform(matrix, p)))
                    .collect();
                if let Some(first) = commands.first().copied() {
                    commands.push(Segment::point(1, first.points[0]));
                    commands.push(Segment::point(4, [0.; 2]));
                }
                Path {
                    commands,
                    rule: 1,
                    tight: true,
                }
            };
            if flatness >= 0. {
                let mut start = [0.; 2];
                let mut last = start;
                let mut out = Vec::new();
                let mut line = Vec::new();
                for seg in path.commands {
                    let n = seg.count();
                    if n >= 2 {
                        flatten(&mut line, last, &seg.points[..n], flatness * flatness, 10);
                        out.extend(line.drain(..).map(|p| Segment::point(1, p)));
                    } else {
                        out.push(seg);
                    }
                    if seg.kind == 0 {
                        start = seg.points[0];
                    }
                    last = if n == 0 { start } else { seg.points[n - 1] };
                }
                path.commands = out;
            }
            let len = path.commands.len() as i32;
            Ok((ExternRef::new(&mut c, path.commands)?, path.rule, len))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsReadSegment.name(),
        |c: Caller<'_, T>, h: Handle, index: i32| -> Result<_> {
            let seg = get::<Vec<Segment>, _>(&c, &h)?
                .get(index as usize)
                .context("invalid path cursor")?;
            let [[x, y], [u, v], [a, b]] = seg.points;
            Ok((seg.kind, (2 * seg.count()) as i32, x, y, u, v, a, b))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsBeginPath.name(),
        |mut c: Caller<'_, T>, rule: i32, tight: i32| -> Result<_> {
            Ok(ExternRef::new(
                &mut c,
                Mutex::new(Path {
                    rule,
                    tight: tight != 0,
                    commands: vec![],
                }),
            )?)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsAddSegment.name(),
        |c: Caller<'_, T>,
         h: Handle,
         kind: i32,
         x: f64,
         y: f64,
         u: f64,
         v: f64,
         a: f64,
         b: f64|
         -> Result<()> {
            get::<Mutex<Path>, _>(&c, &h)?
                .lock_unpoisoned()
                .commands
                .push(Segment {
                    kind,
                    points: [[x, y], [u, v], [a, b]],
                });
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsFinishPath.name(),
        |mut c: Caller<'_, T>, h: Handle| -> Result<_> {
            let path = {
                let mut builder = get::<Mutex<Path>, _>(&c, &h)?.lock_unpoisoned();
                Path {
                    rule: builder.rule,
                    tight: builder.tight,
                    commands: std::mem::take(&mut builder.commands),
                }
            };
            store(&mut c, Clip::from_path(path))
        },
    )?;
    Ok(())
}
