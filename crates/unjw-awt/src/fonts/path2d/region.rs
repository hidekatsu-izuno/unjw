//! Path2D winding tests. A point uses one rightward ray. A rectangle
//! uses rays from both right corners and an independent interior hit test.
//! The latter matters even when different contours cancel their winding.
use crate::fonts::clip::path::Segment;

type Point = [f64; 2];

struct Crossings {
    point: bool,
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    winding: i64,
}

impl Crossings {
    // If the entire segment is to the right, the changes in vertical
    // position relative to the rays suffice, regardless of its curvature.
    fn shadow(&mut self, from: f64, to: f64) {
        if self.point {
            self.winding += i64::from(to > self.top) - i64::from(from > self.top);
        } else {
            let side = |y| i64::from(y > self.top) + i64::from(y >= self.bottom);
            self.winding += side(to) - side(from);
        }
    }

    fn inside(&self, [x, y]: Point) -> bool {
        x > self.left && x < self.right && y > self.top && y < self.bottom
    }

    fn clipped_x(&self, [x, y]: Point, [u, v]: Point) -> f64 {
        let edge = if y < self.top {
            self.top
        } else if y > self.bottom {
            self.bottom
        } else {
            return x;
        };
        x + (edge - y) * (u - x) / (v - y)
    }

    // Returns true only for a segment entering the rectangle's interior.
    // A point query always visits the whole path to sum all windings.
    fn visit(&mut self, points: &[Point], depth: u32) -> bool {
        let a = points[0];
        let b = points[points.len() - 1];
        if points.iter().all(|p| p[0] <= self.left)
            || points.iter().all(|p| p[1] <= self.top)
            || points.iter().all(|p| {
                if self.point {
                    p[1] > self.bottom
                } else {
                    p[1] >= self.bottom
                }
            })
        {
            return false;
        }
        if points.iter().all(|p| {
            if self.point {
                p[0] > self.right
            } else {
                p[0] >= self.right
            }
        }) {
            self.shadow(a[1], b[1]);
            return false;
        }
        if !self.point && (self.inside(a) || self.inside(b)) {
            return true;
        }
        if points.len() == 2 {
            if self.point {
                let x = a[0] + (self.top - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
                if x > self.left {
                    self.shadow(a[1], b[1]);
                }
                return false;
            }
            let x0 = self.clipped_x(a, b);
            let x1 = self.clipped_x(b, a);
            if x0 <= self.left && x1 <= self.left {
                return false;
            }
            if x0 >= self.right && x1 >= self.right {
                self.shadow(a[1], b[1]);
                return false;
            }
            return true;
        }
        // Match the precision limit in OpenJDK's sun.awt.geom.Curve.
        if depth > 52 {
            return self.visit(&[a, b], depth);
        }

        // de Casteljau subdivision at t=1/2. Store both halves in a
        // single array, sharing the midpoint at the degree index.
        let degree = points.len() - 1;
        let mut halves = [[0.0; 2]; 7];
        halves[..=degree].copy_from_slice(points);
        for level in 1..=degree {
            let end = degree * 2 - level + 1;
            halves[end] = halves[degree];
            for i in (level..=degree).rev() {
                for axis in 0..2 {
                    halves[i][axis] = (halves[i - 1][axis] + halves[i][axis]) * 0.5;
                }
            }
        }
        if halves[degree].iter().any(|v| v.is_nan()) {
            if !self.point {
                self.winding = 0;
            }
            return false;
        }
        self.visit(&halves[..=degree], depth + 1)
            || self.visit(&halves[degree..=2 * degree], depth + 1)
    }
}

pub(super) fn query(segments: &[Segment], rule: i32, op: i32, rect: [f64; 4]) -> bool {
    let [x, y, w, h] = rect;
    let point = op == 0;
    if segments.len() < 2
        || if point {
            !x.is_finite() || !y.is_finite()
        } else {
            w <= 0.0 || h <= 0.0 || (x + w).is_nan() || (y + h).is_nan()
        }
    {
        return false;
    }
    let mut crossings = Crossings {
        point,
        left: x,
        top: y,
        right: if point { x } else { x + w },
        bottom: if point { y } else { y + h },
        winding: 0,
    };
    let mut start = [0.0; 2];
    let mut current = start;
    for segment in segments {
        let kind = segment.kind;
        let [p, q, r] = segment.points;
        let (hit, end) = match kind {
            0 | 4 => {
                // A move implicitly closes the preceding subpath.
                let hit = current != start && crossings.visit(&[current, start], 0);
                if kind == 0 {
                    start = p;
                }
                (hit, start)
            }
            1 => (crossings.visit(&[current, p], 0), p),
            2 => (crossings.visit(&[current, p, q], 0), q),
            3 => (crossings.visit(&[current, p, q, r], 0), r),
            _ => return false,
        };
        if hit {
            return op == 2;
        }
        current = end;
    }
    if current != start && crossings.visit(&[current, start], 0) {
        return op == 2;
    }
    let mask = if rule != 0 {
        -1
    } else if point {
        1
    } else {
        2
    };
    crossings.winding & mask != 0
}
