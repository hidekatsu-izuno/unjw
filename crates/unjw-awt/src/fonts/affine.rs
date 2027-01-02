//! Double precision Java2D transforms. Arrays use Java's column order.
use super::*;
use abi::affine::*;
mod roots;
mod arc;
mod regions;
pub(super) type Matrix = [f64; 6];

pub(super) fn multiply([a, b, c, d, e, f]: Matrix, [g, h, i, j, k, l]: Matrix) -> Matrix {
    [
        a * g + c * h,
        b * g + d * h,
        a * i + c * j,
        b * i + d * j,
        a * k + c * l + e,
        b * k + d * l + f,
    ]
}
pub(super) fn inverse([a, b, c, d, e, f]: Matrix) -> Option<Matrix> {
    if b == 0. && c == 0. {
        return (a != 0. && d != 0.).then(|| [1. / a, 0., 0., 1. / d, -e / a, -f / d]);
    }
    if a == 0. && d == 0. {
        return (b != 0. && c != 0.).then(|| [0., 1. / c, 1. / b, 0., -f / b, -e / c]);
    }
    let det = a * d - b * c;
    if det.abs() <= f64::from_bits(1) {
        return None;
    }
    Some([
        d / det,
        -b / det,
        -c / det,
        a / det,
        (c * f - d * e) / det,
        (b * e - a * f) / det,
    ])
}
fn rotation(c: f64, s: f64, x: f64, y: f64) -> Matrix {
    [c, s, -s, c, x * (1. - c) + y * s, y * (1. - c) - x * s]
}
fn apply(op: i32, m: Matrix, n: Matrix) -> Option<Matrix> {
    let [x, y, z, w, ..] = n;
    let rhs = match op {
        COPY => return Some(n),
        TRANSLATE => [1., 0., 0., 1., x, y],
        SCALE => [x, 0., 0., y, 0., 0.],
        SHEAR => [1., y, x, 1., 0., 0.],
        ROTATE => {
            let (mut s, mut c) = x.sin_cos();
            if s.abs() == 1. {
                c = 0.
            } else if c.abs() == 1. {
                s = 0.
            }
            rotation(c, s, y, z)
        }
        VECTOR => {
            let (c, s) = if y == 0. {
                (if x < 0. { -1. } else { 1. }, 0.)
            } else if x == 0. {
                (0., y.signum())
            } else {
                let len = (x * x + y * y).sqrt();
                (x / len, y / len)
            };
            rotation(c, s, z, w)
        }
        QUADRANT => {
            let (c, s) = [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)][(x as i32 & 3) as usize];
            rotation(c, s, y, z)
        }
        CONCAT => n,
        PRE => return Some(multiply(n, m)),
        INVERSE => return inverse(m),
        _ => return None,
    };
    Some(multiply(m, rhs))
}
fn kind([a, b, c, d, e, f]: Matrix) -> i32 {
    let translation = i32::from(e != 0. || f != 0.);
    let scale = |x: f64, y: f64| {
        if x.abs() != y.abs() {
            4
        } else if x.abs() != 1. {
            2
        } else {
            0
        }
    };
    let flip = |x: f64, y: f64| (x >= 0.) != (y >= 0.);
    if b == 0. && c == 0. {
        return translation
            | scale(a, d)
            | if flip(a, d) {
                64
            } else if a < 0. {
                8
            } else {
                0
            };
    }
    if a == 0. && d == 0. {
        return translation
            | 8
            | if flip(b, c) {
                scale(b, c)
            } else {
                64 | if b == c { 2 } else { 4 }
            };
    }
    if a * c + b * d != 0. {
        return 32;
    }
    let reflected = flip(a, d);
    let uniform = if reflected {
        a == -d && b == c
    } else {
        a == d && b == -c
    };
    translation
        | 16
        | (if reflected { 64 } else { 0 })
        | if !uniform {
            4
        } else if a * d - b * c != 1. {
            2
        } else {
            0
        }
}

pub(super) fn bounds(
    [a, b, c, d, e, f]: Matrix,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> (i32, i32, i32, i32) {
    let axis = |a: f64, c: f64, e: f64| {
        let origin = a * x as f64 + c * y as f64 + e;
        let u = a * w.max(0) as f64;
        let v = c * h.max(0) as f64;
        let start = (origin + u.min(0.) + v.min(0.)).floor() as i32;
        let end = (origin + u.max(0.) + v.max(0.)).ceil() as i32;
        (start, end.saturating_sub(start))
    };
    let (left, width) = axis(a, c, e);
    let (top, height) = axis(b, d, f);
    (left, top, width, height)
}

pub(super) fn load<T>(caller: &Caller<'_, T>, handle: Option<Handle>) -> Result<Option<Matrix>> {
    handle
        .map(|h| get::<Matrix, _>(caller, &h).copied())
        .transpose()
}

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsTransform.name(),
        |mut caller: Caller<'_, T>, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64| -> Result<_> {
            let (x, y) = (e as i32, f as i32);
            if [a, b, c, d, e, f] == [1., 0., 0., 1., x as f64, y as f64] {
                return Ok((None, x, y));
            }
            Ok((Some(ExternRef::new(&mut caller, [a, b, c, d, e, f])?), 0, 0))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsBounds.name(),
        |caller: Caller<'_, T>,
         handle: Handle,
         reverse: i32,
         x: i32,
         y: i32,
         w: i32,
         h: i32|
         -> Result<_> {
            let m = *get::<Matrix, _>(&caller, &handle)?;
            let matrix = if reverse != 0 {
                inverse(m).unwrap_or_default()
            } else {
                m
            };
            Ok(bounds(matrix, x, y, w, h))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::Affine.name(),
        |op: i32,
         a: f64,
         b: f64,
         c: f64,
         d: f64,
         e: f64,
         f: f64,
         g: f64,
         h: f64,
         i: f64,
         j: f64,
         k: f64,
         l: f64| {
            let result = apply(op, [a, b, c, d, e, f], [g, h, i, j, k, l]);
            let [a, b, c, d, e, f] = result.unwrap_or_default();
            (a, b, c, d, e, f, i32::from(result.is_none()))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CurveBounds.name(),
        regions::bounds,
    )?;
    linker.func_wrap(abi::MODULE, Import::ArcSegment.name(), arc::segment)?;
    linker.func_wrap(abi::MODULE, Import::ArcGeometry.name(), arc::evaluate)?;
    linker.func_wrap(
        abi::MODULE,
        Import::CurveRegion.name(),
        regions::test,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CurveRoots.name(),
        roots::solve,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::AffineInfo.name(),
        |op: i32, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64| {
            if op == TYPE {
                return kind([a, b, c, d, e, f]);
            }
            let bits = [a, c, e, b, d, f].into_iter().fold(0u64, |acc, x| {
                let bits = if op == HASH && x == 0. {
                    0
                } else if x.is_nan() {
                    f64::NAN.to_bits()
                } else {
                    x.to_bits()
                };
                acc.wrapping_mul(31).wrapping_add(bits)
            });
            (bits ^ (bits >> 32)) as i32
        },
    )?;
    Ok(())
}
