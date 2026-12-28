//! Canonical non-zero outlines for java.awt.geom.Area.
use super::{Path, Segment};
use crate::runtime_cli::archive::fonts::clip::path::{convex::monotone, flatten};
use i_overlay::{
    core::{fill_rule::FillRule, overlay_rule::OverlayRule},
    float::{simplify::SimplifyShape, single::SingleFloatOverlay},
    i_float::{adapter::FloatPointAdapter, int::point::IntPoint},
};
use std::collections::HashMap;

type Point = [f64; 2];
type Ring = Vec<Point>;
type Grid = FloatPointAdapter<Point, f64>;

fn simple(kind: i32, p: Point) -> Segment {
    Segment {
        kind,
        points: [p, [0.; 2], [0.; 2]],
    }
}

fn rectangular(path: &Path) -> bool {
    if path.commands.is_empty() {
        return true;
    }
    let [a, b, c, d, close] = path.commands.as_slice() else {
        return false;
    };
    if [a.kind, b.kind, c.kind, d.kind, close.kind] != [0, 1, 1, 1, 4] {
        return false;
    }
    let [a, b, c, d] = [a, b, c, d].map(|s| s.points[0]);
    a[0] == b[0] && c[0] == d[0] && b[1] == c[1] && d[1] == a[1]
}

// Keep the original Bezier when every chord making up the interval
// survives the overlay, including when subtraction reverses direction.
struct Curve {
    chords: Ring,
    segment: Segment,
}
#[derive(Default)]
struct Outlines {
    rings: Vec<Ring>,
    curves: Vec<Curve>,
}

impl Outlines {
    fn new(path: &Path) -> Self {
        let mut out = Self::default();
        let mut line = Ring::new();
        let mut start = [0.; 2];
        let finish = |rings: &mut Vec<Ring>, line: &mut Ring| {
            if line.len() >= 3 && line.iter().flatten().all(|v| v.is_finite()) {
                rings.push(std::mem::take(line));
            }
            line.clear();
        };
        for s in monotone(&path.commands) {
            let n = s.count();
            match s.kind {
                0 | 4 => {
                    finish(&mut out.rings, &mut line);
                    if s.kind == 0 {
                        start = s.points[0];
                    }
                    line.push(start);
                }
                1 => line.push(s.points[0]),
                2 | 3 => {
                    let Some(&p) = line.last() else {
                        continue;
                    };
                    if !p
                        .iter()
                        .chain(s.points[..n].iter().flatten())
                        .all(|v| v.is_finite())
                    {
                        line.push([f64::NAN; 2]);
                        continue;
                    }
                    let from = line.len() - 1;
                    // Use a relative tolerance to retain small shapes near the origin.
                    let span = s.points[..n]
                        .iter()
                        .flat_map(|q| [(q[0] - p[0]).abs(), (q[1] - p[1]).abs()])
                        .fold(0., f64::max);
                    let flatness = (span / 4096.).min(1. / 256.);
                    flatten(&mut line, p, &s.points[..n], flatness * flatness, 12);
                    if line.len() > from + 2 {
                        out.curves.push(Curve {
                            chords: line[from..].to_vec(),
                            segment: s,
                        });
                    }
                }
                _ => {}
            }
        }
        finish(&mut out.rings, &mut line);
        out
    }
}

struct Sources {
    grid: Grid,
    originals: HashMap<IntPoint, Point>,
    curves: HashMap<IntPoint, Vec<(Vec<IntPoint>, Segment)>>,
}

impl Sources {
    fn new(left: &Outlines, right: &Outlines) -> Self {
        let points = left.rings.iter().chain(&right.rings).flatten();
        let grid = Grid::with_iter(points.clone());
        let originals: HashMap<_, _> = points.map(|p| (grid.float_to_int(p), *p)).collect();
        let mut curves = HashMap::<_, Vec<_>>::new();
        for curve in left.curves.iter().chain(&right.curves) {
            if !curve
                .chords
                .iter()
                .all(|p| grid.rect.contains_with_radius(p, 0.))
            {
                continue;
            }
            let mut keys: Vec<_> = curve.chords.iter().map(|p| grid.float_to_int(p)).collect();
            curves
                .entry(keys[0])
                .or_default()
                .push((keys.clone(), curve.segment));
            let mut reversed = curve.segment;
            let last = reversed.count() - 1;
            reversed.points[..last].reverse();
            reversed.points[last] = curve.chords[0];
            keys.reverse();
            curves.entry(keys[0]).or_default().push((keys, reversed));
        }
        Self {
            grid,
            originals,
            curves,
        }
    }

    fn emit(&self, mut ring: Ring, hole: bool) -> Vec<Segment> {
        // Restore exact input coordinates after conversion through the integer grid.
        for p in &mut ring {
            if let Some(q) = self.originals.get(&self.grid.float_to_int(p)) {
                *p = *q;
            }
        }
        let [ox, oy] = ring[0];
        let area = ring
            .windows(2)
            .map(|pq| {
                let [[a, b], [c, d]] = [pq[0], pq[1]];
                (a - ox) * (d - oy) - (b - oy) * (c - ox)
            })
            .sum::<f64>();
        if (area > 0.) != hole {
            ring.reverse();
        }
        // Area's sweep starts at the upper end of a downward edge.
        // A hole is traversed in the opposite direction to its outer ring.
        let first = (0..ring.len())
            .min_by(|&i, &j| {
                let (a, b) = (ring[i], ring[j]);
                a[1].total_cmp(&b[1]).then_with(|| {
                    if hole {
                        b[0].total_cmp(&a[0])
                    } else {
                        a[0].total_cmp(&b[0])
                    }
                })
            })
            .unwrap();
        ring.rotate_left(first);
        ring.push(ring[0]);
        let keys: Vec<_> = ring.iter().map(|p| self.grid.float_to_int(p)).collect();
        let mut out = vec![simple(0, ring[0])];
        let mut i = 0;
        while i + 1 < ring.len() {
            if let Some((piece, segment)) = self
                .curves
                .get(&keys[i])
                .and_then(|list| list.iter().find(|(piece, _)| keys[i..].starts_with(piece)))
            {
                out.push(*segment);
                i += piece.len() - 1;
            } else {
                // Horizontal closing edges are implicit in SEG_CLOSE.
                if i + 2 < ring.len() || ring[i][1] != ring[i + 1][1] {
                    out.push(simple(1, ring[i + 1]));
                }
                i += 1;
            }
        }
        out.push(simple(4, [0.; 2]));
        out
    }
}

// A shared edge with different lengths (e.g. radii of two pie slices)
// can become a very thin wedge when each endpoint is rounded to the
// overlay grid. Split at the shorter endpoint before quantization so
// both operands use exactly the same segment.
fn split_shared_edges(ring: &mut Ring, other: &Ring) {
    let key = |p: Point| p.map(f64::to_bits);
    let mut adjacent = HashMap::new();
    for (i, &point) in other.iter().enumerate() {
        adjacent.insert(key(point), [
            other[(i + other.len() - 1) % other.len()],
            other[(i + 1) % other.len()],
        ]);
    }
    let mut result = Vec::with_capacity(ring.len());
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        result.push(a);
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = dx.hypot(dy);
        if len == 0. || !len.is_finite() { continue; }
        let tolerance = 32. * f64::EPSILON * len;
        let mut cuts = Vec::new();
        for end in [a, b] {
            let Some(neighbors) = adjacent.get(&key(end)) else { continue };
            for &p in neighbors {
                let x = p[0] - a[0];
                let y = p[1] - a[1];
                let distance = x * (dx / len) + y * (dy / len);
                if distance > tolerance && distance < len - tolerance
                    && (x * (dy / len) - y * (dx / len)).abs() <= tolerance
                {
                    cuts.push((distance, p));
                }
            }
        }
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        cuts.dedup();
        result.extend(cuts.into_iter().map(|(_, p)| p));
    }
    *ring = result;
}

pub(super) fn apply(lhs: &mut Path, rhs: Option<&Path>, op: i32) -> bool {
    match op {
        6 => return lhs.commands.is_empty(),
        7 => return !lhs.commands.iter().any(|s| matches!(s.kind, 2 | 3)),
        8 => return rectangular(lhs),
        9 => return lhs.commands.iter().filter(|s| s.kind == 0).take(2).count() < 2,
        0 => {}
        1..=5 => {
            let Some(other) = rhs else {
                return false;
            };
            if lhs.commands.is_empty() || other.commands.is_empty() {
                match op {
                    5 => return lhs.commands.is_empty() && other.commands.is_empty(),
                    1 | 4 if lhs.commands.is_empty() => lhs.commands.clone_from(&other.commands),
                    3 => lhs.commands.clear(),
                    _ => {}
                }
                return true;
            }
        }
        _ => return false,
    }
    let mut left = Outlines::new(lhs);
    let mut right = rhs.map(Outlines::new).unwrap_or_default();
    if op == 2 && let ([a], [b]) = (left.rings.as_mut_slice(), right.rings.as_mut_slice()) {
        split_shared_edges(a, b);
        split_shared_edges(b, a);
    }
    let fill = if lhs.rule == 0 {
        FillRule::EvenOdd
    } else {
        FillRule::NonZero
    };
    let shapes = if op == 0 {
        left.rings.simplify_shape(fill)
    } else {
        let rule = match op {
            1 => OverlayRule::Union,
            2 => OverlayRule::Difference,
            3 => OverlayRule::Intersect,
            _ => OverlayRule::Xor,
        };
        left.rings.overlay(&right.rings, rule, FillRule::NonZero)
    };
    if op == 5 {
        return shapes.is_empty();
    }
    lhs.rule = 1;
    lhs.tight = true;
    lhs.commands.clear();
    if shapes.is_empty() {
        return true;
    }
    let sources = Sources::new(&left, &right);
    let mut contours = Vec::new();
    for shape in shapes {
        for (i, ring) in shape.into_iter().enumerate() {
            if ring.len() < 3 {
                continue;
            }
            let bottom = ring.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);
            contours.push((bottom, sources.emit(ring, i > 0)));
        }
    }
    // Contours are completed in scanline order, including holes.
    contours.sort_by(|(a, p), (b, q)| {
        a.total_cmp(b)
            .then_with(|| p[0].points[0][0].total_cmp(&q[0].points[0][0]))
    });
    for (_, commands) in contours {
        lhs.commands.extend(commands);
    }
    true
}
