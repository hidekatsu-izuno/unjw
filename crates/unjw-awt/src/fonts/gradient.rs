//! Sample a gradient tile in inverse-transformed user space.
use super::*;

fn convert(channel: u8, linear: bool) -> u8 {
    let v = f64::from(channel) / 255.;
    let out = if linear {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    } else if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1. / 2.4) - 0.055
    };
    (out * 255.).round() as u8
}

fn mix(a: i32, b: i32, t: f32, linear: bool) -> i32 {
    let mut channels = a.to_be_bytes();
    for (i, (left, mut right)) in channels.iter_mut().zip(b.to_be_bytes()).enumerate() {
        if i != 0 && linear {
            *left = convert(*left, true);
            right = convert(right, true);
        }
        let x = f32::from(*left);
        *left = (x + (f32::from(right) - x) * t).round() as u8;
        if i != 0 && linear {
            *left = convert(*left, false);
        }
    }
    i32::from_be_bytes(channels)
}

// Small gradients share a lookup table with 255 samples in the shortest
// interval. For widely spaced stops, quantize only the selected interval.
fn ramp(stops: &[f32], colors: &[i32], linear: bool) -> Vec<i32> {
    let min = stops.windows(2).map(|p| p[1] - p[0]).fold(1.0, f32::min);
    if min <= 0. || 256. / min > 5000. {
        return vec![];
    }
    let mut table = Vec::new();
    for (p, pair) in stops.windows(2).zip(colors.windows(2)) {
        let count = ((p[1] - p[0]) / min * 255.) as usize;
        for i in 0..count {
            table.push(mix(pair[0], pair[1], i as f32 / count as f32, linear));
        }
    }
    table.push(*colors.last().unwrap());
    table
}

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::GradientRaster.name(),
        |mut caller: Caller<'_, T>,
         geometry: GuestArray,
         fractions: GuestArray,
         palette: GuestArray,
         cycle: i32,
         space: i32,
         x: i32,
         y: i32,
         width: i32,
         out: GuestArray|
         -> Result<()> {
            let mut geom = [0.; 11];
            geometry.copy_f64_range_to_slice(&mut caller, 0, &mut geom)?;
            let n = fractions.len(&mut caller)? as usize;
            wasmtime::ensure!(
                n >= 2 && n == palette.len(&mut caller)? as usize && width > 0,
                "invalid gradient"
            );
            let mut stops = vec![0.; n];
            let mut colors = vec![0; n];
            fractions.copy_f32_range_to_slice(&mut caller, 0, &mut stops)?;
            palette.copy_i32_range_to_slice(&mut caller, 0, &mut colors)?;
            wasmtime::ensure!(
                stops[0] == 0. && stops[n - 1] == 1. && stops.windows(2).all(|w| w[0] < w[1]),
                "invalid gradient stops"
            );
            let linear = space == 1;
            let table = ramp(&stops, &colors, linear);
            let [a, b, c, d, e, f] =
                affine::inverse(geom[..6].try_into().unwrap()).unwrap_or([1., 0., 0., 1., 0., 0.]);
            let [cx, cy, ex, ey, radius]: [f64; 5] = geom[6..].try_into().unwrap();
            let (mut u, mut v) = (ex - cx, ey - cy);
            let length = u * u + v * v;
            // Keep the focus just inside the circle, even for an external focus.
            if radius > 0. && length > 0.99 * radius * radius {
                let scale = (0.99 * radius * radius / length).sqrt();
                u *= scale;
                v *= scale;
            }
            let gap = radius * radius - u * u - v * v;
            let size = out.len(&mut caller)? as usize;
            wasmtime::ensure!(
                size >= width as usize && size.is_multiple_of(width as usize),
                "invalid gradient output"
            );
            let mut line = vec![0; width as usize];
            for row in 0..size / width as usize {
                let py = y as f64 + row as f64;
                for (col, pixel) in line.iter_mut().enumerate() {
                    let px = x as f64 + col as f64;
                    let (dx, dy) = (px * a + py * c + e - cx, px * b + py * d + f - cy);
                    let position = if radius == 0. {
                        (dx * u + dy * v) / length
                    } else {
                        // Positive root of the ray from the focus through the sample.
                        let (sx, sy) = (dx - u, dy - v);
                        let dot = sx * u + sy * v;
                        (dot + (dot * dot + gap * (sx * sx + sy * sy)).sqrt()) / gap
                    } as f32;
                    let t = match cycle {
                        1 => 1. - (position.rem_euclid(2.) - 1.).abs(),
                        2 => position.rem_euclid(1.),
                        _ => position.clamp(0., 1.),
                    };
                    *pixel = if table.is_empty() {
                        let i = stops.partition_point(|&s| s <= t).clamp(1, n - 1);
                        let k = ((t - stops[i - 1]) / (stops[i] - stops[i - 1]) * 255.).floor();
                        mix(colors[i - 1], colors[i], k / 256., linear)
                    } else {
                        table[(t * (table.len() - 1) as f32) as usize]
                    };
                }
                out.copy_i32_range_from_slice(&mut caller, (row * width as usize) as u32, &line)?;
            }
            Ok(())
        },
    )?;
    Ok(())
}
