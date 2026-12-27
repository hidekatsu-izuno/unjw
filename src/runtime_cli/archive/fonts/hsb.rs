//! AWT's HSB conversions use single precision and hue in turns.
use super::*;

pub(super) fn link<T: 'static>(l: &mut Linker<T>) -> Result<()> {
    l.func_wrap(
        abi::MODULE,
        Import::ColorFromHsb.name(),
        |h: f32, s: f32, b: f32| {
            let h = (h - h.floor()) * 6.;
            let f = h - h.floor();
            let p = b * (1. - s);
            let q = b * (1. - s * f);
            let t = b * (1. - s * (1. - f));
            let [r, g, b] = if s == 0. {
                [b; 3]
            } else {
                match h as i32 {
                    // A tiny negative hue can round to one full turn.
                    0 | 6 => [b, t, p],
                    1 => [q, b, p],
                    2 => [p, b, t],
                    3 => [p, q, b],
                    4 => [t, p, b],
                    _ => [b, p, q],
                }
            };
            let byte = |v: f32| (v * 255. + 0.5) as i32;
            -0x1000000 | byte(r) << 16 | byte(g) << 8 | byte(b)
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::ColorToHsb.name(),
        |r: i32, g: i32, b: i32| {
            let hi = r.max(g).max(b);
            let lo = r.min(g).min(b);
            let width = hi.wrapping_sub(lo) as f32;
            let value = hi as f32 / 255.;
            let saturation = if hi == 0 { 0. } else { width / hi as f32 };
            let distance = |v| hi.wrapping_sub(v) as f32 / width;
            let mut hue = if saturation == 0. {
                0.
            } else if hi == r {
                distance(b) - distance(g)
            } else if hi == g {
                2. + distance(r) - distance(b)
            } else {
                4. + distance(g) - distance(r)
            };
            hue /= 6.;
            if hue < 0. {
                hue += 1.;
            }
            (hue, saturation, value)
        },
    )?;
    Ok(())
}
