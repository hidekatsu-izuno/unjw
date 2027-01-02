//! Baseline coordinates are advance along the line and signed offset normal
//! to it. Keep these separate from the font's scaling and slant.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Basis {
    cos: f64,
    sin: f64,
    origin: [f64; 2],
}

impl Basis {
    pub const FLAT: Self = Self {
        cos: 1.,
        sin: 0.,
        origin: [0.; 2],
    };

    pub fn extract(strike: &mut Strike) -> Self {
        let [a, b, c, d, x, y] = strike.matrix;
        let len = a.hypot(b);
        let (cos, sin) = if len > 0. && len.is_finite() {
            (a / len, b / len)
        } else {
            (1., 0.)
        };
        // Superscript displacement is relative to the baseline.
        let origin = [x, y - strike.shift as f64];
        if cos != 1. || sin != 0. {
            strike.matrix = [
                len,
                0.,
                cos * c + sin * d,
                cos * d - sin * c,
                0.,
                strike.shift as f64,
            ];
        } else {
            strike.matrix[4] = 0.;
            strike.matrix[5] = strike.shift as f64;
        }
        Self { cos, sin, origin }
    }

    pub fn is_rotation(self) -> bool {
        self.origin == [0., 0.] && self != Self::FLAT
    }

    pub fn rotate(self, mut matrix: affine::Matrix) -> affine::Matrix {
        for col in matrix[..4].chunks_exact_mut(2) {
            let (x, y) = (col[0], col[1]);
            col[0] = self.cos * x - self.sin * y;
            col[1] = self.sin * x + self.cos * y;
        }
        matrix
    }
}

#[derive(Clone, Copy)]
pub(super) struct Segment {
    start: f64,
    end: f64,
    origin: [f64; 2],
    tip: [f64; 2],
    tangent: [f64; 2],
}

impl Segment {
    fn point(self, advance: f64, offset: f64) -> [f64; 2] {
        let [cos, sin] = self.tangent;
        let t = advance - self.start;
        [
            self.origin[0] + cos * t - sin * offset,
            self.origin[1] + sin * t + cos * offset,
        ]
    }
    fn project(self, x: f64, y: f64) -> [f64; 2] {
        let (u, v) = (x - self.origin[0], y - self.origin[1]);
        let length = self.end - self.start;
        if length == 0. {
            let [cos, sin] = self.tangent;
            return [cos * u + sin * v, cos * v - sin * u];
        }
        let dx = self.tip[0] - self.origin[0];
        let dy = self.tip[1] - self.origin[1];
        let along = ((u * dx + v * dy) / length).clamp(0., length);
        [self.start + along, (v * dx - u * dy) / length]
    }
}

impl Layout {
    pub(super) fn rebuild_path(&mut self) {
        self.path.clear();
        if self.basis == Basis::FLAT && self.styles.iter().all(|s| s.basis == Basis::FLAT) {
            return;
        }
        let mut origin = [0., 0.];
        let mut start = 0.;
        let mut previous_edge = 0f32;
        let mut first_basis = None;
        let mut append = |basis: Basis, edge: f32| {
            first_basis.get_or_insert(basis);
            origin[0] += basis.origin[0];
            origin[1] += basis.origin[1];
            // Component advances are float differences. Accumulate the
            // actual lengths of their transformed segments in double precision.
            let width = f64::from(edge - previous_edge);
            previous_edge = edge;
            let tip = [origin[0] + width * basis.cos, origin[1] + width * basis.sin];
            if tip == origin {
                return;
            }
            let dx = tip[0] - origin[0];
            let dy = tip[1] - origin[1];
            let end = start + (dx * dx + dy * dy).sqrt();
            if end > start {
                self.path.push(Segment {
                    start,
                    end,
                    origin,
                    tip,
                    tangent: [dx / (end - start), dy / (end - start)],
                });
            }
            origin = tip;
            start = end;
        };
        let width = self.metrics[0];
        // Each directional component contributes its own translation,
        // including when the whole paragraph uses the same font.
        let basis = |k: usize| self.styles.get(k).map_or(self.basis, |s| s.basis);
        let mut previous: Option<(usize, u8)> = None;
        for v in 0..self.edges.len() {
            let i = self.order.as_ref().map_or(v, |o| o.logical[v]);
            let k = self.styles.partition_point(|s| s.end <= i);
            let run = (k, self.levels[i]);
            if let Some((prev, level)) = previous
                && (prev, level) != run
            {
                let [a, b] = self.edges[i];
                append(basis(prev), a.min(b));
            }
            previous = Some(run);
        }
        if let Some((prev, _)) = previous {
            append(basis(prev), width);
        }
        // With no line segments Java maps through the first component's
        // baseline transform directly (LayoutPathImpl.EmptyPath).
        if self.path.is_empty()
            && let Some(basis) = first_basis
            && basis != Basis::FLAT
        {
            self.path.push(Segment {
                start: 0.,
                end: 0.,
                origin: basis.origin,
                tip: basis.origin,
                tangent: [basis.cos, basis.sin],
            });
        }
    }

    pub(super) fn to_point(&self, x: f64, y: f64, preceding: bool) -> [f64; 2] {
        if self.path.is_empty() {
            return [x, y];
        }
        let index = self
            .path
            .partition_point(|s| s.end < x || (!preceding && s.end == x));
        self.path[index.min(self.path.len() - 1)].point(x, y)
    }

    pub(super) fn to_path(&self, x: f64, y: f64) -> ([f64; 2], bool) {
        if let [seg] = self.path.as_slice()
            && seg.start == seg.end
        {
            let point = seg.project(x, y);
            return (point, point[0] > 0.);
        }
        let mut best = ([x, y], false);
        let mut distance = f64::INFINITY;
        for (i, &seg) in self.path.iter().enumerate() {
            let [sx, sy] = seg.origin;
            let dx = seg.tip[0] - sx;
            let dy = seg.tip[1] - sy;
            let length = seg.end - seg.start;
            let dot = dx * (x - sx) + dy * (y - sy);
            let squared = length * length;
            // The first and last segments extend beyond the line. At an
            // internal corner the following segment owns the shared vertex.
            let (u, v, advance, pinned) = if dot < 0. && i > 0 {
                (sx, sy, seg.start, false)
            } else if dot >= squared && i + 1 < self.path.len() {
                if self.path[i + 1].origin == seg.tip {
                    continue;
                }
                (seg.tip[0], seg.tip[1], seg.end, true)
            } else {
                // Project using the original endpoints. Normalizing before
                // the dot product can change the winner on overlapping runs.
                let t = dot / squared;
                (sx + t * dx, sy + t * dy, seg.start + t * length, false)
            };
            let d = (x - u).powi(2) + (y - v).powi(2);
            if d > distance {
                continue;
            }
            distance = d;
            if pinned {
                best = (seg.project(x, y), true);
            } else if [u, v] == seg.origin {
                let point = seg.project(x, y);
                best = (point, false);
                if i > 0 {
                    let prev = self.path[i - 1];
                    let before = prev.project(x, y);
                    if prev.tip == seg.origin && before[1].abs() > point[1].abs() {
                        best = (before, true);
                    }
                }
            } else {
                let sign = if (x - u) * dy > (y - v) * dx { -1. } else { 1. };
                best = ([advance, sign * d.sqrt()], false);
            }
        }
        best
    }

    pub(super) fn placed(&self, mut g: Glyph) -> Glyph {
        if !self.path.is_empty() {
            let [x, y] = self.to_point(g.x as f64, g.y as f64, false);
            g.x = x as f32;
            g.y = y as f32;
        }
        g
    }
}

pub(super) fn link<T: 'static>(l: &mut Linker<T>) -> Result<()> {
    l.func_wrap(
        abi::MODULE,
        Import::TextHasPath.name(),
        |c: Caller<'_, T>, h: Handle| -> Result<i32> {
            Ok(i32::from(!get::<Layout, _>(&c, &h)?.path.is_empty()))
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::TextMapPoint.name(),
        |c: Caller<'_, T>,
         h: Handle,
         x: f64,
         y: f64,
         inverse: i32,
         preceding: i32|
         -> Result<(f64, f64, i32)> {
            let layout = get::<Layout, _>(&c, &h)?;
            let ([u, v], before) = if inverse != 0 {
                layout.to_path(x, y)
            } else {
                (layout.to_point(x, y, preceding != 0), false)
            };
            Ok((u, v, i32::from(before)))
        },
    )?;
    Ok(())
}

// Selection strips and decoration rectangles are polygons in baseline
// coordinates. Split them at bends so their edges follow each run.
impl Layout {
    pub(super) fn map_polygons(&self, path: &mut clip::path::Path, start: usize, origin: [f32; 2]) {
        use clip::path::Segment as Command;
        if self.path.is_empty() || path.commands.len() == start {
            return;
        }
        let [dx, dy] = origin.map(f64::from);
        let source = path.commands.split_off(start);
        for commands in source.split(|cmd| cmd.kind == 4).filter(|s| !s.is_empty()) {
            let points: Vec<_> = commands
                .iter()
                .map(|cmd| {
                    let [x, y] = cmd.points[0];
                    [x - dx, y - dy]
                })
                .collect();
            let left = points.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
            let right = points
                .iter()
                .map(|p| p[0])
                .fold(f64::NEG_INFINITY, f64::max);
            let first = self
                .path
                .partition_point(|s| s.end <= left)
                .min(self.path.len() - 1);
            for (i, seg) in self.path.iter().enumerate().skip(first) {
                if i > first && seg.start >= right {
                    break;
                }
                let mut piece = points.clone();
                if i > 0 && left < seg.start {
                    piece = clip_at(&piece, seg.start, true);
                }
                if i + 1 < self.path.len() && right > seg.end {
                    piece = clip_at(&piece, seg.end, false);
                }
                if piece.is_empty() {
                    continue;
                }
                for (j, [a, b]) in piece.into_iter().enumerate() {
                    let [x, y] = seg.point(a, b);
                    path.commands.push(Command {
                        kind: if j == 0 { 0 } else { 1 },
                        points: [[x + dx, y + dy], [0.; 2], [0.; 2]],
                    });
                }
                path.commands.push(Command {
                    kind: 4,
                    points: [[0.; 2]; 3],
                });
            }
        }
    }
}

fn clip_at(points: &[[f64; 2]], edge: f64, keep_right: bool) -> Vec<[f64; 2]> {
    let mut result = Vec::new();
    let Some(mut prev) = points.last().copied() else {
        return result;
    };

    let inside = |x| if keep_right { x >= edge } else { x <= edge };
    for &p in points {
        if inside(prev[0]) != inside(p[0]) {
            let t = (edge - prev[0]) / (p[0] - prev[0]);
            result.push([edge, prev[1] + (p[1] - prev[1]) * t]);
        }
        if inside(p[0]) {
            result.push(p);
        }
        prev = p;
    }
    result
}
