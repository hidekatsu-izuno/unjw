//! A derived font shares its face. Resolve point size and the remaining
//! linear transform once, before rounding individual glyph advances.
use super::*;
use affine::Matrix;
const IDENTITY: Matrix = [1., 0., 0., 1., 0., 0.];

#[derive(Clone)]
pub(super) struct Strike {
    pub face: Arc<Face>,
    pub matrix: Matrix,
    pub shift: f32,
    decoration_scale: f64,
}
pub(super) fn link<T: 'static>(l: &mut Linker<T>) -> Result<()> {
    l.func_wrap(
        abi::MODULE,
        Import::FontItalicAngle.name(),
        |caller: Caller<'_, T>, h: Handle, size: f32| -> Result<f32> {
            let (strike, _) = Strike::load(&caller, &h, size)?;
            Ok(slope(strike.matrix))
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::FontStrike.name(),
        |mut caller: Caller<'_, T>,
         h: Handle,
         a: f64,
         b: f64,
         c: f64,
         d: f64,
         x: f64,
         y: f64,
         script: i32|
         -> Result<_> {
            let face = get::<Arc<Face>, _>(&caller, &h)?.clone();
            let matrix = [a, b, c, d, x, y];
            if matrix == IDENTITY && script == 0 {
                return Ok(h);
            }
            ExternRef::new(&mut caller, Strike::new(face, matrix, script))
        },
    )?;
    Ok(())
}

impl Strike {
    pub fn new(face: Arc<Face>, matrix: Matrix, script: i32) -> Self {
        // Project the unrounded vertical axis onto the normal to the baseline.
        // Font.getTransform also includes the script scale, whereas Java2D
        // applies only the explicit character transform to style metrics.
        let [a, b, c, d, _, y] = matrix;
        let length = a.hypot(b);
        let vertical = if length > 0. && length.is_finite() {
            (a / length) * d - (b / length) * c
        } else {
            d
        };
        let level = script.unsigned_abs().min(7);
        let script_scale = (2.0_f64 / 3.0).powf(level as f64);
        Self {
            face,
            matrix,
            shift: if script != 0 { y as f32 } else { 0. },
            decoration_scale: vertical / script_scale,
        }
    }

    pub fn load<T>(c: &Caller<'_, T>, h: &Handle, size: f32) -> Result<(Self, f32)> {
        Ok(Self::unscaled(c, h)?.scaled(size))
    }
    pub fn unscaled<T>(c: &Caller<'_, T>, h: &Handle) -> Result<Self> {
        let Some(strike) = unjw_host_wasmtime::host_ref_opt::<Self, _>(c, h)? else {
            return Ok(Self {
                face: get::<Arc<Face>, _>(c, h)?.clone(),
                matrix: IDENTITY,
                shift: 0.,
                decoration_scale: 1.,
            });
        };
        Ok(strike.clone())
    }
    pub fn scaled(self, size: f32) -> (Self, f32) {
        let mut strike = self;
        if strike.matrix == IDENTITY {
            return (strike, size);
        }

        let [a, b, x, y, _, _] = strike.matrix;
        // Hint horizontal advances at their original size when only the
        // height changes. Rounding at the scaled height moves glyphs in x.
        if a == 1. && b == 0. && x == 0. && y > 0. && y.is_finite() {
            return (strike, size);
        }
        let scale = x.hypot(y);
        if scale == 0. || !scale.is_finite() {
            return (strike, size);
        }
        // The native strike stores its point size on a 26.6 grid and
        // its normalized transform as signed 16.16 coefficients.
        for v in &mut strike.matrix[..4] {
            *v = (*v / scale * 65536.).trunc() / 65536.;
        }
        (strike, ((size as f64 * scale * 64.).trunc() / 64.) as f32)
    }
    pub fn axes(&self) -> (f32, f32) {
        let [a, b, c, d, _, _] = self.matrix;
        let x = a.hypot(b);
        (
            x as f32,
            if x == 0. {
                c.hypot(d)
            } else {
                (a * d - b * c).abs() / x
            } as f32,
        )
    }
    pub fn lines(&self, size: f32) -> [f32; 3] {
        let [a, d, l] = self.face.line_metrics(size);
        let y = self.matrix[3] as f32;
        [
            if y == 0. { -0. } else { a * y } - self.shift,
            d * y + self.shift,
            l * y,
        ]
    }
    pub fn decorations(&self, point_size: f32) -> [f32; 4] {
        let [s, t, u, v] = self.face.decorations(point_size)
            .map(|metric| (metric as f64 * self.decoration_scale) as f32);
        [s + self.shift, t, u + self.shift, v]
    }
}

// Integer metrics snap each transformed advance to the 26.6 outline grid.
pub(super) fn project(advance: f32, scale: f32, fractional: bool) -> f32 {
    let value = advance * scale;
    if fractional {
        value
    } else {
        (value * 64.).round() / 64.
    }
}

// The caret follows the transformed vertical axis, independent of whether
// the selected face draws upright or italic glyphs.
pub(super) fn slope(matrix: Matrix) -> f32 {
    let [_, _, x, y, _, _] = matrix;
    if x == 0. || y == 0. {
        0.
    } else {
        (-x / y) as f32
    }
}
