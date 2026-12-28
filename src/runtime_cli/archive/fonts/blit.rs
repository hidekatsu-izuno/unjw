//! Snapshot scaled images and disjoint copies for Java2D image sampling.
use super::*;
use skia_rs::{
    core::{AlphaType, ColorType, ImageInfo},
    paint::shader::{ImageShader, SamplingOptions, Shader, TileMode},
};

struct Blit {
    shader: ImageShader,
    cubic: bool,
    nearest: bool,
    inverse: Option<affine::Matrix>,
    source: [i32; 2],
    origin: [f64; 2],
    left: i32,
    top: i32,
    width: i32,
    rows: i32,
    x: i32,
    y: i32,
    scale_x: f64,
    scale_y: f64,
}

impl Blit {
    fn pixel(&self, x: i32, y: i32) -> Option<i32> {
        let (x, y) = (x as f64 + 0.5, y as f64 + 0.5);
        let (u, v) = if let Some([a, b, c, d, e, f]) = self.inverse {
            (a * x + c * y + e, b * x + d * y + f)
        } else {
            (x, y)
        };
        let sx = self.origin[0] + (u - self.x as f64) * self.scale_x;
        let sy = self.origin[1] + (v - self.y as f64) * self.scale_y;
        if !(sx >= 0. && sx < self.source[0] as f64 && sy >= 0. && sy < self.source[1] as f64) {
            return None;
        }
        // Src copies unassociated RGB even when alpha is zero. Sampling
        // through a premultiplied shader would lose these channel values.
        if self.nearest {
            let i = 4 * (sy as usize * self.source[0] as usize + sx as usize);
            let rgba = self.shader.pixels()?;
            return Some(i32::from_be_bytes([
                rgba[i + 3],
                rgba[i],
                rgba[i + 1],
                rgba[i + 2],
            ]));
        }
        let pixel = if self.cubic {
            self.bicubic(sx, sy)
        } else {
            self.shader.sample(sx as f32, sy as f32)
        };
        Some(pixel.unpremul().to_color().as_u32() as i32)
    }
    // Catmull-Rom filtering on premultiplied texels. Use the shader's
    // clamp mode at the boundary and normalize negative lobes before
    // returning to the Java straight-alpha representation.
    fn bicubic(&self, x: f64, y: f64) -> skia_rs::core::Color4f {
        use skia_rs::core::Color4f;
        fn weights(x: f64) -> [f32; 4] {
            let t = x - x.floor();
            let u = 1. - t;
            let w0 = (-128. * t * u * u).round();
            let w3 = (-128. * u * t * t).round();
            let right = (256. * t * (0.5 + 1.5 * t - t * t)).round_ties_even();
            [w0, 256. - right - w0, right - w3, w3].map(|v| v as f32 / 256.)
        }
        let (x, y) = (x - 0.5, y - 0.5);
        let wx = weights(x);
        let wy = weights(y);
        let mut sum = [0f32; 4];
        for (j, b) in wy.into_iter().enumerate() {
            for (i, a) in wx.into_iter().enumerate() {
                let c = self.shader.sample(
                    x.floor() as f32 + i as f32 - 0.5,
                    y.floor() as f32 + j as f32 - 0.5,
                );
                for (out, sample) in sum.iter_mut().zip([c.r, c.g, c.b, c.a]) {
                    *out += sample * a * b
                }
            }
        }
        let alpha = sum[3].clamp(0., 1.);
        let [r, g, b, _] = sum.map(|v| v.clamp(0., alpha));
        Color4f::new(r, g, b, alpha)
    }

    fn span(&self, mut start: i32) -> (i32, i32, i32, i32, i32) {
        while self.width > 0 && start / self.width < self.rows {
            let x = self.left + start % self.width;
            let y = self.top + start / self.width;
            let p = self.pixel(x, y);
            let mut end = x + 1;
            while end < self.left + self.width && self.pixel(end, y) == p {
                end += 1;
            }
            start += end - x;
            // Transparent texels still affect Src, Clear and destination masks.
            if let Some(p) = p {
                return (x, y, end - x, p, start);
            }
        }
        (0, 0, 0, 0, 0)
    }
}

// Apply the background before interpolation and before the graphics composite.
fn over_background(pixel: u32, bg: u32) -> u32 {
    let sa = pixel >> 24;
    if sa == 255 {
        return pixel;
    }
    if sa == 0 {
        return bg;
    }
    let da = ((bg >> 24) * (255 - sa) + 127) / 255;
    if da == 0 {
        return pixel;
    }
    let alpha = sa + da;
    let mut out = alpha << 24;
    for shift in [16, 8, 0] {
        let src = ((pixel >> shift) & 255) * sa;
        let dst = ((bg >> shift) & 255) * da;
        let premul = (src + 127) / 255 + (dst + 127) / 255;
        out |= ((premul * 255 + alpha / 2) / alpha).min(255) << shift;
    }
    out
}

fn prepare<T: 'static>(
    mut c: Caller<'_, T>,
    [tw, th]: [i32; 2],
    transform: Option<Handle>,
    flags: i32,
    pixels: GuestArray,
    [sw, sh]: [i32; 2],
    [x, y, w, h]: [i32; 4],
    [sx1, sy1, sx2, sy2]: [i32; 4],
    background: Option<u32>,
) -> Result<Option<Handle>> {
    let Some(n) = sw
        .checked_mul(sh)
        .filter(|&n| sw > 0 && sh > 0 && n <= 64 * 1024 * 1024)
    else {
        return Ok(None);
    };
    if pixels.len(&c)? != n as u32 || tw.checked_mul(th).is_none() {
        return Ok(None);
    }
    let left_src = sx1.min(sx2).clamp(0, sw);
    let top_src = sy1.min(sy2).clamp(0, sh);
    let cw = sx1.max(sx2).clamp(0, sw) - left_src;
    let ch = sy1.max(sy2).clamp(0, sh) - top_src;
    // Empty spans are successful no-ops. Null handles signal allocation failure.
    if cw == 0 || ch == 0 || w == 0 || h == 0 {
        return ExternRef::new(&mut c, None::<Blit>).map(Some);
    }
    let Ok(info) = ImageInfo::new(cw, ch, ColorType::Rgba8888, AlphaType::Unpremul) else {
        return Ok(None);
    };
    // Restrict the shader's clamp boundary to the selected source rectangle.
    let mut rgba = Vec::with_capacity((cw * ch) as usize * 4);
    let mut packed = [0; 4096];
    let (rows, stride) = if cw == sw { (1, cw * ch) } else { (ch, cw) };
    for row in 0..rows {
        let mut offset = (top_src + row) * sw + left_src;
        let end = offset + stride;
        while offset < end {
            let count = (end - offset).min(packed.len() as i32) as usize;
            pixels.copy_i32_range_to_slice(&mut c, offset as u32, &mut packed[..count])?;
            for &pixel in &packed[..count] {
                let argb = pixel as u32;
                let [a, r, g, b] = background
                    .map_or(argb, |bg| over_background(argb, bg))
                    .to_be_bytes();
                rgba.extend_from_slice(&[r, g, b, a]);
            }
            offset += count as i32;
        }
    }
    let shader = ImageShader::with_pixels(
        Arc::new(rgba),
        info,
        TileMode::Clamp,
        TileMode::Clamp,
        if flags & 8 != 0 {
            SamplingOptions::LINEAR
        } else {
            SamplingOptions::NEAREST
        },
    );
    use abi::image_storage::{WIDE_BLIT_X, WIDE_BLIT_Y};
    let extent = |value: i32, flag| {
        if flags & flag == 0 {
            i64::from(value)
        } else if value < 0 {
            i64::from(value) + (1i64 << 32)
        } else {
            i64::from(value) - (1i64 << 32)
        }
    };
    let wide = flags & (WIDE_BLIT_X | WIDE_BLIT_Y) != 0;
    let x2 = x.saturating_add(w);
    let y2 = y.saturating_add(h);
    let matrix = affine::load(&c, transform)?;
    let inverse = matrix.and_then(affine::inverse);
    let (px, py, pw, ph) = match matrix {
        Some(_) if inverse.is_none() => (0, 0, 0, 0),
        // Such a span cannot fit in the i32 bounds. Scan only the target,
        // letting the inverse source mapping reject pixels beyond the image.
        _ if wide => (0, 0, tw, th),
        Some(m) => affine::bounds(
            m,
            x.min(x2),
            y.min(y2),
            w.saturating_abs(),
            h.saturating_abs(),
        ),
        None => (x.min(x2), y.min(y2), w.saturating_abs(), h.saturating_abs()),
    };
    let left = px.clamp(0, tw);
    let top = py.clamp(0, th);
    let blit = Blit {
        shader,
        cubic: flags & 16 != 0,
        nearest: flags & (8 | 16) == 0,
        inverse,
        source: [cw, ch],
        origin: [sx1 as f64 - left_src as f64, sy1 as f64 - top_src as f64],
        left,
        top,
        width: px.saturating_add(pw).clamp(0, tw) - left,
        rows: py.saturating_add(ph).clamp(0, th) - top,
        x,
        y,
        scale_x: (sx2 as f64 - sx1 as f64) / extent(w, WIDE_BLIT_X) as f64,
        scale_y: (sy2 as f64 - sy1 as f64) / extent(h, WIDE_BLIT_Y) as f64,
    };
    ExternRef::new(&mut c, Some(blit)).map(Some)
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsImage.name(),
        |c: Caller<'_, T>,
         tw: i32,
         th: i32,
         transform: Option<Handle>,
         flags: i32,
         pixels: GuestArray,
         sw: i32,
         sh: i32,
         x: i32,
         y: i32,
         w: i32,
         h: i32|
         -> Result<Option<Handle>> {
            prepare(
                c,
                [tw, th],
                transform,
                flags,
                pixels,
                [sw, sh],
                [x, y, w, h],
                [0, 0, sw, sh],
                None,
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsImageRegion.name(),
        |c: Caller<'_, T>,
         tw: i32,
         th: i32,
         transform: Option<Handle>,
         flags: i32,
         pixels: GuestArray,
         sw: i32,
         sh: i32,
         x: i32,
         y: i32,
         w: i32,
         h: i32,
         sx1: i32,
         sy1: i32,
         sx2: i32,
         sy2: i32,
         bg: i64|
         -> Result<Option<Handle>> {
            prepare(
                c,
                [tw, th],
                transform,
                flags,
                pixels,
                [sw, sh],
                [x, y, w, h],
                [sx1, sy1, sx2, sy2],
                u32::try_from(bg).ok(),
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GraphicsImageSpan.name(),
        |c: Caller<'_, T>, h: Handle, start: i32| -> Result<_> {
            Ok(get::<Option<Blit>, _>(&c, &h)?
                .as_ref()
                .map_or((0, 0, 0, 0, 0), |b| b.span(start)))
        },
    )?;
    Ok(())
}
