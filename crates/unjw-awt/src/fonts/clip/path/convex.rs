//! Clip each contour against successive half-planes. Keeping the Bezier
//! controls until rasterization avoids snapping intermediate sample points.
use super::*;

fn eval(mut v: [f64; 4], degree: usize, t: f64) -> f64 {
    for n in (1..=degree).rev() {
        for i in 0..n {
            v[i] += t * (v[i + 1] - v[i]);
        }
    }
    v[0]
}

// Between consecutive roots of the derivative the signed distance to a
// line is monotone. Tangencies do not change the inside/outside state.
fn crossings(v: [f64; 4], degree: usize) -> Vec<f64> {
    let mut cuts = Vec::new();
    if degree == 1 {
        if (v[0] < 0. && v[1] > 0.) || (v[0] > 0. && v[1] < 0.) {
            cuts.push(v[0] / (v[0] - v[1]));
        }
        return cuts;
    }
    let mut derivative = [0.; 4];
    for i in 0..degree {
        derivative[i] = v[i + 1] - v[i];
    }
    let mut left = 0.;
    for right in crossings(derivative, degree - 1).into_iter().chain([1.]) {
        let x = eval(v, degree, left);
        let y = eval(v, degree, right);
        if (x < 0. && y > 0.) || (x > 0. && y < 0.) {
            let (mut lo, mut hi) = (left, right);
            for _ in 0..54 {
                let mid = (lo + hi) * 0.5;
                if (eval(v, degree, mid) < 0.) == (x < 0.) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            cuts.push((lo + hi) * 0.5);
        } else if y == 0. && right < 1. {
            cuts.push(right);
        }
        left = right;
    }
    cuts
}

fn split(mut p: [Point; 4], n: usize, t: f64) -> ([Point; 4], [Point; 4]) {
    let mut left = p;
    for step in 1..=n {
        for i in 0..=n - step {
            for axis in 0..2 {
                p[i][axis] += t * (p[i + 1][axis] - p[i][axis]);
            }
        }
        left[step] = p[0];
    }
    (left, p)
}

// Area splits at horizontal tangents before intersecting vertical edges.
// This also makes the parameter for a given height unambiguous.
pub(in crate::fonts) fn monotone(input: &[Segment]) -> Vec<Segment> {
    let mut out = Vec::with_capacity(input.len());
    let mut start = [0.; 2];
    let mut prev = start;
    for &seg in input {
        let n = seg.count();
        if n < 2 {
            out.push(seg);
            if seg.kind == 0 {
                start = seg.points[0];
            }
        } else {
            let [a, b, c] = seg.points;
            let mut p = [prev, a, b, c];
            let mut dy = [0.; 4];
            for i in 0..n {
                dy[i] = p[i + 1][1] - p[i][1];
            }
            let mut from = 0.;
            for to in crossings(dy, n - 1).into_iter().chain([1.]) {
                let (piece, rest) = if to == 1. {
                    (p, p)
                } else {
                    split(p, n, (to - from) / (1. - from))
                };
                out.push(Segment {
                    kind: seg.kind,
                    points: [piece[1], piece[2], piece[3]],
                });
                p = rest;
                from = to;
            }
        }
        prev = if n == 0 { start } else { seg.points[n - 1] };
    }
    out
}

// Java2D Area orders edges from top to bottom. For each y-monotone
// Bezier, it locates a crossing on a short chord and averages the two
// heights before extracting the curve at that height (Curve.findIntersect).
fn vertical_cut(p: [Point; 4], n: usize, root: f64, a: Point, b: Point) -> Option<f64> {
    let x = p.map(|q| q[0]);
    let y = p.map(|q| q[1]);
    let height = eval(y, n, root);
    let top = a[1].min(b[1]);
    let bottom = a[1].max(b[1]);
    if !(top < height && height < bottom) {
        return None;
    }
    let (first, last) = if y[0] < y[n] { (0., 1.) } else { (1., 0.) };
    let at_y = |level: f64, mut lo: f64, mut hi: f64| {
        if level <= eval(y, n, lo) {
            return lo;
        }
        if level >= eval(y, n, hi) {
            return hi;
        }
        for _ in 0..54 {
            let mid = (lo + hi) * 0.5;
            let value = eval(y, n, mid);
            if value == level || mid == lo || mid == hi {
                return mid;
            }
            if value < level {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) * 0.5
    };
    let mut lo = at_y(top, first, last);
    let mut hi = at_y(bottom, first, last);
    // TMIN is measured in the parameter space of the monotone curve.
    while (hi - lo).abs() > 0.001 {
        let mid = (lo + hi) * 0.5;
        if mid == lo || mid == hi {
            break;
        }
        if (root < mid) == (first < last) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    let left = eval(x, n, lo);
    let ratio = (a[0] - left) / (eval(x, n, hi) - left);
    if !(0.0..=1.0).contains(&ratio) {
        return None;
    }
    let chord = eval(y, n, lo) + ratio * (eval(y, n, hi) - eval(y, n, lo));
    let level = (chord + eval(y, n, lo + ratio * (hi - lo))) * 0.5;
    // A sweep stopping before the crossing will meet it again on the next
    // row. Preserve the exact cut in that case.
    if level <= height {
        return None;
    }
    Some(at_y(level, lo, hi))
}

#[derive(Default)]
struct Contour {
    first: Option<Point>,
    last: Point,
}
impl Contour {
    fn connect(&mut self, point: Point, out: &mut Vec<Segment>) {
        if self.first.is_none() {
            self.first = Some(point);
            out.push(Segment::point(0, point));
        } else if self.last != point {
            out.push(Segment::point(1, point));
        }
        self.last = point;
    }
    fn add(&mut self, p: [Point; 4], n: usize, out: &mut Vec<Segment>) {
        self.connect(p[0], out);
        out.push(Segment {
            kind: n as i32,
            points: [p[1], p[2], p[3]],
        });
        self.last = p[n];
    }
    fn close(&mut self, out: &mut Vec<Segment>) {
        if self.first.take().is_some() {
            out.push(Segment::point(4, [0.; 2]));
        }
    }
}

fn plane(
    input: &[Segment],
    edge_a: Point,
    edge_b: Point,
    sign: f64,
    rectangle: bool,
) -> Vec<Segment> {
    let side = |p| cross(edge_a, edge_b, p) * sign;
    let mut out = Vec::new();
    let mut contour = Contour::default();
    let mut start = [0.; 2];
    let mut prev = start;
    for seg in input.iter().copied().chain([Segment::point(4, [0.; 2])]) {
        let close = seg.kind == 0 || seg.kind == 4;
        let [a, b, c] = seg.points;
        let mut p = if close {
            [prev, start, start, start]
        } else {
            [prev, a, b, c]
        };
        let n = seg.count().max(1);
        if !close || prev != start {
            let d = p.map(&side);
            if d[..=n].iter().all(|v| *v >= 0.) {
                contour.add(p, n, &mut out);
            } else if d[..=n].iter().any(|v| *v > 0.) {
                let vertical = rectangle && n > 1 && edge_a[0] == edge_b[0];
                let original = p;
                let mut from = 0.;
                let mut previous = 0.;
                let mut cuts = crossings(d, n)
                    .into_iter()
                    .filter(|&t| t > 0. && t < 1.)
                    .chain([1.])
                    .peekable();
                while let Some(to) = cuts.next() {
                    // Keep adjacent cuts ordered even near a tangency. Classify
                    // the interval at its true midpoint, before rounding.
                    let mid = (from + to) * 0.5;
                    let adjusted = if vertical && to < 1. {
                        let limit = (to + cuts.peek().unwrap_or(&1.)) * 0.5;
                        vertical_cut(original, n, to, edge_a, edge_b)
                            .filter(|&t| mid < t && t < limit)
                    } else {
                        None
                    };
                    let end = adjusted.unwrap_or(to);
                    let (mut piece, mut rest) = if to == 1. {
                        (p, p)
                    } else {
                        split(p, n, (end - previous) / (1. - previous))
                    };
                    if to < 1. && adjusted.is_none() {
                        for i in 0..2 {
                            if edge_a[i] == edge_b[i] {
                                piece[n][i] = edge_a[i];
                                rest[0][i] = edge_a[i];
                            }
                        }
                    }
                    if eval(d, n, mid) >= 0. {
                        // Area joins the rounded endpoint to the rectangle
                        // at the same height, keeping the boundary vertical.
                        if vertical && from != previous {
                            contour.connect([edge_a[0], piece[0][1]], &mut out);
                        }
                        contour.add(piece, n, &mut out);
                        if adjusted.is_some() {
                            contour.connect([edge_a[0], piece[n][1]], &mut out);
                        }
                    }
                    p = rest;
                    previous = end;
                    from = to;
                }
            }
        }
        if close {
            contour.close(&mut out);
            if seg.kind == 0 {
                start = a;
            }
            prev = start;
        } else {
            prev = seg.points[n - 1];
        }
    }
    out
}

pub(super) fn intersect(path: &Path, polygon: &[Point]) -> Clip {
    let mut commands = vec![];
    if polygon.len() >= 3 {
        let area = polygon[1..]
            .windows(2)
            .map(|p| cross(polygon[0], p[0], p[1]))
            .sum::<f64>();
        if area.is_finite() && area != 0. {
            let edges = polygon.iter().zip(polygon.iter().cycle().skip(1));
            let rectangle = polygon.len() == 4
                && edges.clone().all(|(a, b)| a[0] == b[0] || a[1] == b[1])
                && path.commands.iter().any(|seg| seg.count() > 1);
            if rectangle {
                commands = monotone(&path.commands);
                // Vertical intersections use the original curve parameter range.
                for axis in [0, 1] {
                    for (&a, &b) in edges.clone().filter(|(a, b)| a[axis] == b[axis]) {
                        commands = plane(&commands, a, b, area.signum(), true);
                    }
                }
            } else {
                commands = path.commands.clone();
                for (&a, &b) in edges {
                    commands = plane(&commands, a, b, area.signum(), false);
                }
            }
        }
    }
    Clip::from_path(Path {
        rule: path.rule,
        commands,
        tight: path.tight,
    })
}
