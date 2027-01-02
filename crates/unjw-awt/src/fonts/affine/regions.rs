//! Area enclosed by a Bézier segment and its closing chord.
use super::roots::solve;

#[derive(Clone, Copy)]
struct Axis([f64; 4]);

impl Axis {
    fn value(self, t: f64) -> f64 {
        let [a, b, c, d] = self.0;
        ((d * t + c) * t + b) * t + a
    }

    fn edge(self, edge: f64, cuts: &mut [f64], n: &mut usize) {
        let [a, b, c, d] = self.0;
        let (s, t, u, count) = solve(a - edge, b, c, d);
        for root in [s, t, u].into_iter().take(count.max(0) as usize) {
            if root > 0. && root < 1. {
                cuts[*n] = root;
                *n += 1;
            }
        }
    }
}

struct Segment(Axis, Axis);
impl Segment {
    // Split at the y extrema. Each monotone interval can cross a
    // horizontal ray at most once, with the upper endpoint excluded.
    fn parity(&self, x: f64, y: f64) -> bool {
        let [_, b, c, d] = self.1.0;
        let mut cuts = [0., 1., 0., 0.];
        let mut n = 2;
        Axis([b, 2. * c, 3. * d, 0.]).edge(0., &mut cuts, &mut n);
        cuts[..n].sort_by(f64::total_cmp);
        let mut odd = false;
        for pair in cuts[..n].windows(2) {
            let (mut low, mut high) = (pair[0], pair[1]);
            let below = self.1.value(low) <= y;
            if below == (self.1.value(high) <= y) {
                continue;
            }
            for _ in 0..55 {
                let mid = (low + high) * 0.5;
                if (self.1.value(mid) <= y) == below {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            odd ^= self.0.value((low + high) * 0.5) > x;
        }
        odd
    }

    fn enters(&self, x: f64, y: f64, right: f64, bottom: f64) -> bool {
        // Each of the four edges contributes at most three roots.
        // Membership is constant between consecutive edge crossings.
        let mut cuts = [0.; 14];
        cuts[1] = 1.;
        let mut n = 2;
        self.0.edge(x, &mut cuts, &mut n);
        self.0.edge(right, &mut cuts, &mut n);
        self.1.edge(y, &mut cuts, &mut n);
        self.1.edge(bottom, &mut cuts, &mut n);
        cuts[..n].sort_by(f64::total_cmp);
        cuts[..n].windows(2).any(|pair| {
            let t = (pair[0] + pair[1]) * 0.5;
            let (a, b) = (self.0.value(t), self.1.value(t));
            a > x && a < right && b > y && b < bottom
        })
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn test(
    mode: i32,
    x0: f64,
    y0: f64,
    cx: f64,
    cy: f64,
    sx: f64,
    sy: f64,
    x1: f64,
    y1: f64,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> i32 {
    let cubic = mode & 1 != 0;
    let axis = |a: f64, b: f64, c: f64, d: f64| {
        if cubic {
            Axis([a, 3. * (b - a), 3. * (a - 2. * b + c), d - a + 3. * (b - c)])
        } else {
            Axis([a, 2. * (b - a), a - 2. * b + d, 0.])
        }
    };
    let curve = Segment(axis(x0, cx, sx, x1), axis(y0, cy, sy, y1));
    let (dx, dy) = (x1 - x0, y1 - y0);
    let chord = Segment(Axis([x0, dx, 0., 0.]), Axis([y0, dy, 0., 0.]));
    let contains = |px: f64, py: f64| {
        if cubic {
            return curve.parity(px, py) != chord.parity(px, py);
        }
        // Intersect both boundaries with a line parallel to the second derivative.
        let (kx, ky) = (curve.0.0[2], curve.1.0[2]);
        let t = ((px - x0) * ky - (py - y0) * kx) / (dx * ky - dy * kx);
        if !(0.0..=1.0).contains(&t) {
            return false;
        }
        let between = |p: f64, a: f64, b: f64| p >= a.min(b) && p < a.max(b);
        between(px, curve.0.value(t), chord.0.value(t))
            || between(py, curve.1.value(t), chord.1.value(t))
    };
    if mode & 2 == 0 {
        return contains(x, y) as i32;
    }
    if !(w > 0. && h > 0.) {
        return 0;
    }
    let (right, bottom) = (x + w, y + h);
    let intersects = mode & 4 != 0;
    if !cubic && !intersects {
        return (contains(x, y)
            && contains(x, bottom)
            && contains(right, y)
            && contains(right, bottom)) as i32;
    }
    if curve.enters(x, y, right, bottom) || chord.enters(x, y, right, bottom) {
        return intersects as i32;
    }
    contains(x + w * 0.5, y + h * 0.5) as i32
}

// JDK 21+ bounds include interior extrema and an outward error margin
// of one ulp of the sum of the absolute polynomial coefficients.
#[allow(clippy::too_many_arguments)]
pub(super) fn bounds(
    cubic: i32,
    x0: f64,
    y0: f64,
    cx: f64,
    cy: f64,
    sx: f64,
    sy: f64,
    x1: f64,
    y1: f64,
) -> (f64, f64, f64, f64) {
    let range = |a: f64, b: f64, c: f64, d: f64| {
        let (mut low, mut high) = (a.min(d), a.max(d));
        if (low..=high).contains(&b) && (cubic == 0 || (low..=high).contains(&c)) {
            return (low, high - low);
        }
        let [p, q, r] = if cubic != 0 {
            let p = 3.0 * (b - a);
            let next = 3.0 * (c - b);
            [p, next - p, (d - a) - next]
        } else {
            [2.0 * (b - a), (d - b) - (b - a), 0.]
        };
        let norm = a.abs() + p.abs() + q.abs() + r.abs();
        let margin = norm.next_up() - norm;
        let (first, second, _, n) = solve(p, 2. * q, 3. * r, 0.);
        for t in [first, second].into_iter().take(n.max(0) as usize) {
            if t > 0. && t < 1. {
                let v = a + t * (p + t * (q + t * r));
                low = low.min(v - margin);
                high = high.max(v + margin);
            }
        }
        (low, high - low)
    };
    let (x, w) = range(x0, cx, sx, x1);
    let (y, h) = range(y0, cy, sy, y1);
    (x, y, w, h)
}
