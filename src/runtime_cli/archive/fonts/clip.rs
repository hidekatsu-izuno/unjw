//! Device-space clips with a fast path for convex polygons. Intersect the geometric paths before
//! normalizing their vertices for the Java2D scan converter.
use super::*;
pub(super) mod path;
use affine::Matrix;
type Point = [f64; 2];
type Bounds = (i32, i32, i32, i32);

pub(super) struct Clip {
    integer: Option<Bounds>,
    rect_legacy: Option<bool>,
    path: Option<path::Path>,
    pub(super) vertices: Vec<Point>,
    edges: Vec<[f64; 4]>,
    precise: std::sync::OnceLock<Vec<[f64; 4]>>,
}

fn transform([a, b, c, d, e, f]: Matrix, [x, y]: Point) -> Point {
    [a * x + c * y + e, b * x + d * y + f]
}

fn cross([x, y]: Point, [u, v]: Point, [a, b]: Point) -> f64 {
    (u - x) * (b - y) - (v - y) * (a - x)
}

fn intersect(mut polygon: Vec<Point>, quad: &[Point]) -> Vec<Point> {
    if quad.len() < 3 {
        return vec![];
    }
    let area = quad[1..]
        .windows(2)
        .map(|p| cross(quad[0], p[0], p[1]))
        .sum::<f64>();
    if area == 0. || !area.is_finite() {
        return vec![];
    }
    let direction = area.signum();
    for i in 0..quad.len() {
        let (a, b) = (quad[i], quad[(i + 1) % quad.len()]);
        let Some(mut prev) = polygon.last().copied() else {
            break;
        };
        let mut output = Vec::with_capacity(polygon.len() + 1);
        let mut d = cross(a, b, prev) * direction;
        for p in polygon {
            let e = cross(a, b, p) * direction;
            if d * e < 0. {
                let t = d / (d - e);
                output.push([
                    prev[0] + (p[0] - prev[0]) * t,
                    prev[1] + (p[1] - prev[1]) * t,
                ]);
            }
            if e >= 0. {
                output.push(p)
            }
            prev = p;
            d = e;
        }
        polygon = output;
    }
    polygon
}

fn extrema(points: impl Iterator<Item = Point>) -> (Point, Point) {
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    for p in points {
        for i in 0..2 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    if !lo[0].is_finite() {
        return ([0.; 2], [0.; 2]);
    }
    (lo, hi)
}

fn bounds(points: impl Iterator<Item = Point>) -> Bounds {
    let (lo, hi) = extrema(points);
    let [x, y] = lo.map(|v| v.floor() as i32);
    let [r, b] = hi.map(|v| v.ceil() as i32);
    (x, y, r.saturating_sub(x), b.saturating_sub(y))
}

impl Clip {
    fn new(previous: Option<&Clip>, matrix: Matrix, [x, y, w, h]: [i32; 4]) -> Self {
        // Java integer Rectangle.intersection retains signed empty extents.
        let integer = if matrix[..4] == [1., 0., 0., 1.]
            && matrix[4].fract() == 0.
            && matrix[5].fract() == 0.
        {
            let x = x.wrapping_add(matrix[4] as i32);
            let y = y.wrapping_add(matrix[5] as i32);
            match previous {
                None => Some((x, y, w, h)),
                Some(old) => old.integer.map(|(a, b, c, d)| {
                    let size = |x: i32, w: i32, a: i32, c: i32| {
                        ((i64::from(x) + i64::from(w)).min(i64::from(a) + i64::from(c))
                            - i64::from(x.max(a)))
                        .max(i32::MIN as i64) as i32
                    };
                    (x.max(a), y.max(b), size(x, w, a, c), size(y, h, b, d))
                }),
            }
        } else {
            None
        };
        let [x, y, w, h] = [x, y, w, h].map(f64::from);
        let quad = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]].map(|p| transform(matrix, p));
        let vertices = if !quad.iter().flatten().all(|v| v.is_finite())
            || w <= 0.
            || h <= 0.
            || cross(quad[0], quad[1], quad[2]) == 0.
        {
            vec![]
        } else if let Some(old) = previous {
            if old.path.is_some() {
                return path::intersection(old, &Self::polygon(quad.to_vec(), None));
            }
            intersect(old.vertices.clone(), &quad)
        } else {
            quad.to_vec()
        };
        Self::polygon(vertices, integer).rectangle_scan(previous.and_then(|old| old.rect_legacy))
    }
    fn polygon(vertices: Vec<Point>, integer: Option<Bounds>) -> Self {
        let mut edges = Vec::new();
        let snap = |v: f64| (v + 0.25).floor() + 0.25;
        for i in 0..vertices.len() {
            let [x, y] = vertices[i].map(snap);
            let [u, v] = vertices[(i + 1) % vertices.len()].map(snap);
            if y != v {
                edges.push([x, y, u, v])
            }
        }
        Self {
            integer,
            path: None,
            vertices,
            edges,
            rect_legacy: None,
            precise: Default::default(),
        }
    }

    // Axis-aligned Rectangle2D uses its own scan conversion. Java 8
    // encloses the entire rectangle, later JDKs test pixel centers.
    fn rectangle_scan(mut self, legacy: Option<bool>) -> Self {
        let Some(enclose) = legacy else {
            return self;
        };
        if self.vertices.len() != 4
            || !self
                .vertices
                .iter()
                .zip(self.vertices.iter().cycle().skip(1))
                .all(|(a, b)| a[0] == b[0] || a[1] == b[1])
        {
            return self;
        }
        self.rect_legacy = legacy;
        let ([x, y], [r, b]) = extrema(self.vertices.iter().copied());
        self.edges.clear();
        if x < r && y < b {
            let left = if enclose { x.floor() } else { x };
            let right = if enclose { r.ceil() } else { r };
            let top = if enclose { y.floor() } else { y };
            let bottom = if enclose { b.ceil() } else { b };
            self.edges
                .extend([[left, top, left, bottom], [right, top, right, bottom]]);
        }
        self
    }

    fn from_path(path: path::Path) -> Self {
        let vertices = path.bounds_points();
        let edges = Self::path_edges(&path, true);
        Self {
            vertices,
            integer: None,
            edges,
            rect_legacy: None,
            precise: Default::default(),
            path: Some(path),
        }
    }
    fn path_edges(path: &path::Path, scan: bool) -> Vec<[f64; 4]> {
        let mut edges = vec![];
        for contour in path.contours(scan) {
            for (p, q) in contour.iter().zip(contour.iter().cycle().skip(1)) {
                if p[1] != q[1] {
                    edges.push([p[0], p[1], q[0], q[1]]);
                }
            }
        }
        edges
    }

    // EllipseIterator emits four tangent cubics. Area can rotate the starting
    // point and reverse their direction. Check the complete control polygon,
    // not just the bounding box or the endpoints of a closed path.
    pub(super) fn ellipse_axes(&self) -> Option<(Point, Point)> {
        let [start, a, b, c, d, close] = self.path.as_ref()?.commands.as_slice() else {
            return None;
        };
        if [start.kind, a.kind, b.kind, c.kind, d.kind, close.kind] != [0, 3, 3, 3, 3, 4]
            || start.points[0] != d.points[2]
        {
            return None;
        }
        let mut center = [0.; 2];
        let mut radius = [0.; 2];
        let k = 4. * (std::f64::consts::SQRT_2 - 1.) / 3.;
        for axis in 0..2 {
            let endpoints = [d, a, b, c].map(|s| s.points[2][axis]);
            let [p, q, r, s] = endpoints;
            // One pair is on the center line, the other at the extrema.
            let (mid, offset) = if p == r && q != s {
                (p, [0., q - p, 0., s - p])
            } else if q == s && p != r {
                (q, [p - q, 0., r - q, 0.])
            } else {
                return None;
            };
            if mid.fract() != 0. || !endpoints.into_iter().all(f64::is_finite) {
                return None;
            }
            let extent = offset[0] + offset[1];
            let tolerance = 8. * f64::EPSILON * mid.abs().max(extent.abs());
            if extent.abs() <= tolerance || (extent + offset[2] + offset[3]).abs() > tolerance {
                return None;
            }
            for (i, seg) in [a, b, c, d].into_iter().enumerate() {
                let j = (i + 1) % 4;
                let controls = [endpoints[i] + k * offset[j], endpoints[j] + k * offset[i]];
                for (point, expected) in seg.points.iter().zip(controls) {
                    if !point[axis].is_finite() || (point[axis] - expected).abs() > tolerance {
                        return None;
                    }
                }
            }
            center[axis] = mid;
            radius[axis] = extent.abs();
        }
        // Adjacent endpoints must lie on different axes.
        let [x, y] = start.points[0];
        ((x == center[0]) != (y == center[1])).then_some((center, radius))
    }

    pub(super) fn draw_path(&self, dx: i32, dy: i32) -> skia_rs::prelude::Path {
        use skia_rs::prelude::PathBuilder;
        if let Some(path) = &self.path {
            return path.draw_path(dx, dy);
        }
        let mut b = PathBuilder::new();
        for (i, [x, y]) in self.vertices.iter().copied().enumerate() {
            let (x, y) = ((x + dx as f64) as f32, (y + dy as f64) as f32);
            if i == 0 {
                b.move_to(x, y);
            } else {
                b.line_to(x, y);
            }
        }
        b.close();
        b.build()
    }

    pub(super) fn device_path(&self, mut matrix: Matrix, dx: i32, dy: i32) -> skia_rs::prelude::Path {
        matrix[4] += matrix[0] * dx as f64 + matrix[2] * dy as f64;
        matrix[5] += matrix[1] * dx as f64 + matrix[3] * dy as f64;
        if let Some(path) = &self.path {
            return path.transformed(matrix).draw_path(0, 0);
        }
        let mut b = skia_rs::prelude::PathBuilder::new();
        for (i, &p) in self.vertices.iter().enumerate() {
            let [x, y] = transform(matrix, p);
            if i == 0 {
                b.move_to(x as f32, y as f32);
            } else {
                b.line_to(x as f32, y as f32);
            }
        }
        b.close();
        b.build()
    }

    fn winding(&self, x: f64, y: f64) -> bool {
        let mut winding = 0;
        let edges = self
            .precise
            .get_or_init(|| Self::path_edges(self.path.as_ref().unwrap(), false));
        for &[x0, y0, x1, y1] in edges {
            if (y0 > y) != (y1 > y) && x < x0 + (x1 - x0) * (y - y0) / (y1 - y0) {
                winding += if y1 > y0 { 1 } else { -1 };
            }
        }
        self.inside(winding)
    }

    fn inside(&self, winding: i32) -> bool {
        if self.path.as_ref().is_some_and(|p| p.rule == 0) {
            winding & 1 != 0
        } else {
            winding != 0
        }
    }

    fn path_span(&self, y: f64, left: i32, right: i32) -> (i32, i32) {
        let mut hits = Vec::new();
        for &[x0, y0, x1, y1] in &self.edges {
            if (y0 > y) != (y1 > y) {
                let x = (x0 + (x1 - x0) * (y - y0) / (y1 - y0) - 0.5).ceil() as i32;
                hits.push((x, if y1 > y0 { 1 } else { -1 }));
            }
        }
        hits.sort_unstable();
        let mut winding = 0;
        let mut start = left;
        let mut iter = hits.into_iter().peekable();
        while let Some((x, mut delta)) = iter.next() {
            while iter.peek().is_some_and(|p| p.0 == x) {
                delta += iter.next().unwrap().1;
            }
            let was = self.inside(winding);
            winding += delta;
            if !was && self.inside(winding) {
                start = x.max(left);
            }
            if was && !self.inside(winding) && start < x.min(right) {
                return (start, x.min(right));
            }
        }
        (left, left)
    }

    fn span(&self, row: i32, left: i32, right: i32) -> (i32, i32) {
        let y = row as f64 + 0.5;
        if self.path.is_some() {
            return self.path_span(y, left, right);
        }
        let mut lo = i32::MAX;
        let mut hi = i32::MIN;
        for &[x0, y0, x1, y1] in &self.edges {
            if y >= y0.min(y1) && y < y0.max(y1) {
                let x = (x0 + (x1 - x0) * (y - y0) / (y1 - y0) - 0.5).ceil() as i32;
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
        let start = left.max(lo);
        let end = right.min(hi);
        if end <= start {
            (left, left)
        } else {
            (start, end)
        }
    }
}

fn matrix<T>(c: &Caller<'_, T>, tx: Option<Handle>, dx: i32, dy: i32) -> Result<Matrix> {
    Ok(affine::load(c, tx)?.unwrap_or([1., 0., 0., 1., dx as f64, dy as f64]))
}
fn store<T>(c: &mut Caller<'_, T>, clip: Clip) -> Result<(i32, i32, i32, i32, Handle, i32)> {
    let (x, y, w, h) = clip
        .integer
        .unwrap_or_else(|| bounds(clip.vertices.iter().copied()));
    let complex = clip.edges.iter().any(|[a, _, b, _]| a != b)
        || clip.vertices.iter().flatten().any(|v| v.fract() != 0.);
    let mode = if clip.path.is_some() {
        2
    } else {
        i32::from(complex)
    };
    Ok((x, y, w, h, ExternRef::new(c, clip)?, mode))
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    path::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsPreciseBounds.name(),
        |c: Caller<'_, T>, handle: Handle| -> Result<_> {
            let clip = get::<Clip, _>(&c, &handle)?;
            let ([x, y], [r, b]) = extrema(clip.vertices.iter().copied());
            Ok((x, y, r - x, b - y))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsRectanglePath.name(),
        |mut c: Caller<'_, T>, x: f64, y: f64, w: f64, h: f64, legacy: i32| -> Result<_> {
            // Rectangle2D's iterator includes zero extents and skips negative ones.
            let points = if w < 0. || h < 0. {
                vec![]
            } else {
                vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
            };
            Ok(ExternRef::new(
                &mut c,
                Clip::polygon(points, None).rectangle_scan(Some(legacy != 0)),
            )?)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsClipPath.name(),
        |mut c: Caller<'_, T>,
         previous: Option<Handle>,
         src: Handle,
         tx: Option<Handle>,
         dx: i32,
         dy: i32,
         reverse: i32|
         -> Result<_> {
            let mut m = matrix(&c, tx, dx, dy)?;
            if reverse != 0 {
                m = affine::inverse(m).unwrap_or_default()
            }
            let src = get::<Clip, _>(&c, &src)?;
            let mut shape = if let Some(path) = &src.path {
                let mut copy = path.transformed(m);
                // With no transform SunGraphics2D clones a nonrectangular
                // clip into GeneralPath (float). getClipBounds still uses
                // the original Area's double-precision coordinates.
                if reverse != 0 && m == [1., 0., 0., 1., 0., 0.] {
                    for seg in &mut copy.commands {
                        for point in &mut seg.points {
                            *point = point.map(|v| f64::from(v as f32));
                        }
                    }
                }
                Clip::from_path(copy)
            } else {
                Clip::polygon(
                    src.vertices.iter().map(|&p| transform(m, p)).collect(),
                    None,
                )
                .rectangle_scan(src.rect_legacy)
            };
            if let Some(old) = previous {
                let old = get::<Clip, _>(&c, &old)?;
                shape = if old.path.is_some() || shape.path.is_some() {
                    path::intersection(&shape, old)
                } else {
                    Clip::polygon(intersect(shape.vertices, &old.vertices), None)
                        .rectangle_scan(shape.rect_legacy.or(old.rect_legacy))
                };
            }
            store(&mut c, shape)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsContains.name(),
        |c: Caller<'_, T>, handle: Handle, x: f64, y: f64| -> Result<i32> {
            let clip = get::<Clip, _>(&c, &handle)?;
            if clip.path.is_some() {
                return Ok(i32::from(clip.winding(x, y)));
            }
            let path = &clip.vertices;
            let mut inside = false;
            for i in 0..path.len() {
                let [a, b] = path[i];
                let [u, v] = path[(i + 1) % path.len()];
                if (b > y) != (v > y) && x < a + (u - a) * (y - b) / (v - b) {
                    inside = !inside
                }
            }
            Ok(i32::from(inside))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsClip.name(),
        |mut c: Caller<'_, T>,
         old: Option<Handle>,
         tx: Option<Handle>,
         dx: i32,
         dy: i32,
         x: i32,
         y: i32,
         w: i32,
         h: i32|
         -> Result<_> {
            let m = matrix(&c, tx, dx, dy)?;
            let previous = old
                .as_ref()
                .map(|ref_| get::<Clip, _>(&c, ref_))
                .transpose()?;
            let clip = Clip::new(previous, m, [x, y, w, h]);
            store(&mut c, clip)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsClipBounds.name(),
        |c: Caller<'_, T>, handle: Handle, tx: Option<Handle>, dx: i32, dy: i32| -> Result<_> {
            let clip = get::<Clip, _>(&c, &handle)?;
            if let (Some((x, y, w, h)), None) = (clip.integer, tx.as_ref()) {
                return Ok((x.wrapping_sub(dx), y.wrapping_sub(dy), w, h));
            }
            let inv = affine::inverse(matrix(&c, tx, dx, dy)?).unwrap_or_default();
            if let Some(path) = &clip.path {
                return Ok(bounds(path.transformed(inv).bounds_points().into_iter()));
            }
            Ok(bounds(clip.vertices.iter().map(|&p| transform(inv, p))))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsClipSpan.name(),
        |c: Caller<'_, T>, handle: Handle, y: i32, left: i32, right: i32| -> Result<_> {
            Ok(get::<Clip, _>(&c, &handle)?.span(y, left, right))
        },
    )?;
    Ok(())
}

impl path::Path {
    pub(super) fn draw_path(&self, dx: i32, dy: i32) -> skia_rs::prelude::Path {
        use skia_rs::prelude::{FillType, PathBuilder};
        let mut b = PathBuilder::new();
        let point = |[x, y]: Point| ((x + dx as f64) as f32, (y + dy as f64) as f32);
        if self.rule == 0 {
            b.fill_type(FillType::EvenOdd);
        }
        for seg in &self.commands {
            let [(x, y), (u, v), (a, z)] = seg.points.map(point);
            match seg.kind {
                0 => b.move_to(x, y),
                1 => b.line_to(x, y),
                2 => b.quad_to(x, y, u, v),
                3 => b.cubic_to(x, y, u, v, a, z),
                _ => b.close(),
            };
        }
        b.build()
    }
}
