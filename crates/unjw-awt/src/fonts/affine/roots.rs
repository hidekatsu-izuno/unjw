//! Polynomial roots for java.awt.geom, in ascending coefficient order.
type Roots = (f64, f64, f64, i32);

fn quadratic(c: f64, b: f64, a: f64) -> Roots {
    if a == 0.0 {
        return if b == 0.0 {
            (0., 0., 0., -1)
        } else {
            (-c / b, 0., 0., 1)
        };
    }
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0.0 {
        return (0., 0., 0., 0);
    }
    // Choose the sign that avoids cancellation. Java returns both
    // occurrences of a repeated nonzero quadratic root.
    let delta = discriminant.sqrt();
    let q = -0.5 * (b + if b < 0.0 { -delta } else { delta });
    if q == 0.0 {
        (q / a, 0., 0., 1)
    } else {
        (q / a, c / q, 0., 2)
    }
}

// For coefficients representable as small integers times a shared
// power of two, test the discriminant exactly. Its degree is four, so
// 29-bit magnitudes leave room for all terms and their sum in i128.
fn repeated_root(coefficients: [f64; 4]) -> Option<Roots> {
    let max = coefficients
        .iter()
        .copied()
        .map(f64::abs)
        .fold(0., f64::max);
    let exponent = (max.to_bits() >> 52) as i32 - 1023;
    let scale = 2f64.powi((28 - exponent).min(1023));
    let scaled = coefficients.map(|x| x * scale);
    if !scaled
        .iter()
        .all(|x| x.fract() == 0. && x.abs() < 536870912.)
    {
        return None;
    }
    let [c, b, a, d] = scaled.map(|x| x as i128);
    if d == 0
        || a * a * b * b - 4 * d * b * b * b - 4 * a * a * a * c - 27 * d * d * c * c
            + 18 * d * a * b * c
            != 0
    {
        return None;
    }
    let delta = a * a - 3 * d * b;
    if delta == 0 {
        return Some((-a as f64 / (3 * d) as f64, 0., 0., 1));
    }
    let numerator = 9 * d * c - a * b;
    let repeated = numerator as f64 / (2 * delta) as f64;
    let simple = (-a * delta - d * numerator) as f64 / (d * delta) as f64;
    Some((simple, repeated, 0., 2))
}

pub(super) fn solve(c: f64, b: f64, a: f64, d: f64) -> Roots {
    if d == 0.0 {
        return quadratic(c, b, a);
    }
    if let Some(roots) = repeated_root([c, b, a, d]) {
        return roots;
    }
    // Shift to y^3 + 3py + 2q = 0. Use the original coefficients
    // for Newton corrections to limit cancellation after shifting back.
    let shift = a / d / 3.0;
    let p = b / d / 3.0 - shift * shift;
    let q = shift * shift * shift + 0.5 * (c / d - shift * (b / d));
    let disc = q * q + p * p * p;
    let eval = |x: f64| ((d * x + a) * x + b) * x + c;
    let polish = |mut x: f64| {
        for _ in 0..4 {
            let slope = (3.0 * d * x + 2.0 * a) * x + b;
            if slope == 0.0 {
                break;
            }
            let next = x - eval(x) / slope;
            if !next.is_finite() || eval(next).abs() >= eval(x).abs() {
                break;
            }
            x = next;
        }
        x
    };
    if disc < 0.0 {
        let radius = 2.0 * (-p).sqrt();
        let angle = (-q / (-(p * p * p)).sqrt()).clamp(-1., 1.).acos() / 3.0;
        let third = std::f64::consts::FRAC_PI_3;
        let mut roots = [
            polish(radius * angle.cos() - shift),
            polish(-radius * (angle + third).cos() - shift),
            polish(-radius * (angle - third).cos() - shift),
        ];
        roots.sort_by(f64::total_cmp);
        let [x, y, z] = roots;
        if x == y || y == z {
            return (x, z, 0., if x == z { 1 } else { 2 });
        }
        return (x, y, z, 3);
    }
    let u = (disc.sqrt() - q).cbrt();
    let v = -(disc.sqrt() + q).cbrt();
    let root = polish(u + v - shift);
    // A second, repeated root must be a turning point of the cubic.
    let (lo, hi, _, n) = quadratic(b, 2.0 * a, 3.0 * d);
    if n == 2 && lo != hi {
        let x = if (lo - root).abs() > (hi - root).abs() {
            lo
        } else {
            hi
        };
        let scale = ((d.abs() * x.abs() + a.abs()) * x.abs() + b.abs()) * x.abs() + c.abs();
        if eval(x).abs() <= 8.0 * f64::EPSILON * scale {
            return (root, x, 0., 2);
        }
    }
    (root, 0., 0., 1)
}
