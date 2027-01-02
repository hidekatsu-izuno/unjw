//! Matrix/TRC transforms for the runtime's built-in ICC profiles.
//! Keep alpha outside the color transform and preserve the input precision
//! through intermediate profiles until the destination sample is written.
use crate::icc;
mod photo_ycc;
pub(super) mod plan;
pub(super) mod profile;

pub const SRGB: i32 = 1000;
pub const XYZ: i32 = 1001;
const PHOTO_YCC: i32 = 1002;
pub const GRAY: i32 = 1003;
pub const LINEAR: i32 = 1004;
type Triple = [f64; 3];
type Matrix = [Triple; 3];
// D50-adapted colorants of the built-in sRGB and linear RGB profiles.
const RGB_MATRIX: Matrix = [
    [0.43585205, 0.3853302, 0.14302063],
    [0.22238159, 0.717041, 0.06059265],
    [0.013916016, 0.09713745, 0.71383667],
];
const LINEAR_MATRIX: Matrix = [
    [0.43589783, 0.38529968, 0.14300537],
    [0.22239685, 0.71699524, 0.06059265],
    [0.013900757, 0.09710693, 0.71380615],
];
const XYZ_MAX: f64 = 65535. / 32768.;
const fn inverse(m: Matrix) -> Matrix {
    let [[a, b, c], [d, e, f], [g, h, i]] = m;
    let k = 1. / (a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g));
    [
        [
            (e * i - f * h) * k,
            (c * h - b * i) * k,
            (b * f - c * e) * k,
        ],
        [
            (f * g - d * i) * k,
            (a * i - c * g) * k,
            (c * d - a * f) * k,
        ],
        [
            (d * h - e * g) * k,
            (b * g - a * h) * k,
            (a * e - b * d) * k,
        ],
    ]
}
fn multiply(m: Matrix, v: Triple) -> Triple {
    m.map(|[a, b, c]| a * v[0] + b * v[1] + c * v[2])
}
fn decode(v: f64) -> f64 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}
fn encode(v: f64) -> f64 {
    if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * v.powf(1. / 2.4) - 0.055
    }
}
fn convert(src: i32, dst: i32, v: Triple) -> Triple {
    if src == dst {
        return v;
    }
    encode_xyz(dst, connect(src, dst, to_xyz(src, v)))
}

// Perceptual rendering into the v4 PhotoYCC profile maps device black
// to the ICC reference medium black point and preserves D50 white.
// Explicit XYZ inputs are already in the profile connection space.
fn connect(src: i32, dst: i32, xyz: Triple) -> Triple {
    if dst == PHOTO_YCC && matches!(src, SRGB | LINEAR | GRAY) {
        return perceptual_xyz(xyz);
    }
    xyz
}

fn perceptual_xyz(xyz: Triple) -> Triple {
    const BLACK: Triple = [0.00336, 0.0034731, 0.00287];
    const WHITE: Triple = [0.9642, 1., 0.8249];
    std::array::from_fn(|i| xyz[i] * (1. - BLACK[i] / WHITE[i]) + BLACK[i])
}

fn to_xyz(src: i32, v: Triple) -> Triple {
    match src {
        SRGB => multiply(RGB_MATRIX, v.map(decode)),
        PHOTO_YCC => photo_ycc::to_xyz(v),
        LINEAR => multiply(LINEAR_MATRIX, v),
        GRAY => [0.9642 * v[0], v[0], 0.8249 * v[0]],
        _ => v.map(|x| x * XYZ_MAX),
    }
}
fn encode_xyz(dst: i32, xyz: Triple) -> Triple {
    const TO_RGB: Matrix = inverse(RGB_MATRIX);
    const TO_LINEAR: Matrix = inverse(LINEAR_MATRIX);
    match dst {
        SRGB => multiply(TO_RGB, xyz).map(encode),
        PHOTO_YCC => photo_ycc::encode_xyz(xyz),
        LINEAR => multiply(TO_LINEAR, xyz),
        GRAY => [xyz[1]; 3],
        _ => xyz.map(|x| x / XYZ_MAX),
    }
    .map(|x| x.clamp(0., 1.))
}

/// ICC_ColorSpace uses unsigned 16-bit samples at both transform boundaries.
/// XYZ is encoded as unsigned 1.15. Java narrows the input through int to
/// short, so values outside the declared range wrap before conversion.
fn input_samples(src: i32, v: [f32; 3]) -> Triple {
    let scale = if src == XYZ { 32768.0 } else { 65535.0 };
    v.map(|x| ((x * scale + 0.5) as i32 as u16) as f64 / 65535.0)
}

fn output_samples(dst: i32, v: Triple) -> [f32; 3] {
    let maximum = if dst == XYZ { XYZ_MAX as f32 } else { 1.0 };
    v.map(|x| (x.clamp(0., 1.) * 65535.0).round() as f32 / 65535.0 * maximum)
}

pub fn color(src: i32, dst: i32, a: f32, b: f32, c: f32) -> (f32, f32, f32) {
    let [x, y, z] = output_samples(dst, convert(src, dst, input_samples(src, [a, b, c])));
    (x, y, z)
}

pub fn rgb8(src: i32, dst: i32, samples: [u8; 3]) -> [u8; 3] {
    convert(src, dst, samples.map(|v| v as f64 / 255.)).map(|x| (x * 255.).round() as u8)
}

// Work in the source sample precision. Rounding a 5-bit channel to
// eight bits before converting it to sRGB changes dark colors.
pub fn linear_bmp(value: i32, kind: i32, store: bool) -> i32 {
    bmp_samples(value, kind, store, |v| {
        if store { v.map(decode) } else { v.map(encode) }
    })
}

fn bmp_samples(
    value: i32,
    kind: i32,
    store: bool,
    transform: impl FnOnce(Triple) -> Triple,
) -> i32 {
    let shifts = match kind {
        4 => [0, 8, 16],
        8 => [11, 5, 0],
        9 => [10, 5, 0],
        _ => [16, 8, 0],
    };
    let mut result = if kind == 2 {
        value & !0xffffff
    } else if store {
        0
    } else {
        !0xffffff
    };
    let rgb = [16, 8, 0];
    let max = match kind {
        8 => [31, 63, 31],
        9 => [31; 3],
        _ => [255; 3],
    };
    let samples = transform(std::array::from_fn(|i| {
        let (shift, mask) = if store {
            (rgb[i], 255)
        } else {
            (shifts[i], max[i])
        };
        ((value >> shift) & mask) as f64 / mask as f64
    }));
    for i in 0..3 {
        let (shift, mask) = if store {
            (shifts[i], max[i])
        } else {
            (rgb[i], 255)
        };
        result |= ((samples[i].clamp(0., 1.) * mask as f64).round() as i32) << shift;
    }
    result
}

// Order the fractional coordinates to select one of the six tetrahedra
// in a cell. The four vertices follow the ordered axis steps.
pub(super) fn interpolate(side: [usize; 3], v: Triple, sample: impl Fn(usize) -> f64) -> Triple {
    interpolate_channels(side, v, sample)
}

pub(super) fn interpolate_channels<const N: usize>(
    side: [usize; 3],
    v: Triple,
    sample: impl Fn(usize) -> f64,
) -> [f64; N] {
    let mut steps = [(0., side[1] * side[2]), (0., side[2]), (0., 1)];
    let mut origin = 0;
    for i in 0..3 {
        let pos = v[i].clamp(0., 1.) * (side[i] - 1) as f64;
        let base = (pos as usize).min(side[i] - 2);
        origin += base * steps[i].1;
        steps[i].0 = pos - base as f64;
    }
    steps.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    std::array::from_fn(|channel| {
        let mut index = origin * N + channel;
        let mut prev = sample(index);
        let mut result = prev;
        for (weight, stride) in steps {
            index += stride * N;
            let next = sample(index);
            result += weight * (next - prev);
            prev = next;
        }
        result
    })
}

pub(super) fn srgb_bytes(xyz: Triple) -> [u8; 3] {
    encode_xyz(SRGB, xyz).map(|x| (x * 255.).round() as u8)
}
