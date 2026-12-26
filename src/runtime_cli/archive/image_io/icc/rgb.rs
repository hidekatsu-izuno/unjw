//! ICC.1:2022 RGB matrix/TRC and AToB input profiles. LUT profiles
//! may use Lab or XYZ. Matrix profiles use XYZ connection space.
mod lut;
pub(in crate::runtime_cli::archive::image_io) use lut::{Cmyk, Lut};
mod mab;
pub(super) use mab::normalize_curves;
pub(in crate::runtime_cli::archive::image_io) use mab::Pipeline as Mab;
mod mpet;
pub(in crate::runtime_cli::archive::image_io) use mpet::Pipeline as Mpet;
use super::{Entry, PROFILES, directory, word};

type Matrix = [[f32; 3]; 3];
type Curves = [[f32; 256]; 3];

pub(in crate::runtime_cli::archive::image_io) enum Transform {
    Linear,
    Lut(Box<lut::Lut>),
    Mab(Box<mab::Pipeline>),
    Mpet(Box<mpet::Pipeline>),
    Independent(Box<[[u8; 256]; 3]>),
    Matrix(Matrix, Box<Curves>),
}

fn fixed(data: &[u8], offset: usize) -> Option<f32> {
    Some(i32::from_be_bytes(data.get(offset..offset + 4)?.try_into().ok()?) as f32 / 65536.)
}

const PARAMETERS: [usize; 5] = [1, 3, 4, 5, 7];

// ICC parametricCurveType. Decode fixed-point coefficients once per
// profile. JPEG samples only the forward direction; BMP also needs setRGB.
pub(in crate::runtime_cli::archive::image_io) struct Parametric {
    kind: usize,
    params: [f32; 7],
}

impl Parametric {
    pub(in crate::runtime_cli::archive::image_io) fn parse(data: &[u8]) -> Option<Self> {
        if !data.starts_with(b"para") { return None; }
        let kind = u16::from_be_bytes(data.get(8..10)?.try_into().ok()?) as usize;
        let count = *PARAMETERS.get(kind)?;
        let mut params = [0., 1., 0., 0., 0., 0., 0.];
        for (i, slot) in params[..count].iter_mut().enumerate() {
            *slot = fixed(data, 12 + 4 * i)?;
        }
        if params[0] <= 0. || (kind < 3 && params[1] == 0.) { return None; }
        Some(Self { kind, params })
    }

    pub(in crate::runtime_cli::archive::image_io) fn apply(&self, x: f32, reverse: bool) -> Option<f32> {
        let [g, a, b, c, d, e, f] = self.params;
        let y = if reverse {
            if a <= 0. { return None; }
            if self.kind < 3 {
                ((x - c).max(0.).powf(1. / g) - b) / a
            } else if x < c * d + f {
                if c > 0. { (x - f) / c } else { 0. }
            } else {
                ((x - e).max(0.).powf(1. / g) - b) / a
            }
        } else if self.kind < 3 {
            (a * x + b).max(0.).powf(g) + c
        } else if x >= d {
            (a * x + b).powf(g) + e
        } else {
            c * x + f
        };
        y.is_finite().then_some(y)
    }
}

fn curve<const N: usize>(data: &[u8]) -> Option<[f32; N]> {
    let mut table = [0.; N];
    match data.get(..4)? {
        b"curv" => {
            let n = word(data, 8)?;
            let values = data.get(12..)?.get(..n.checked_mul(2)?)?;
            let value = |i: usize| u16::from_be_bytes([values[i * 2], values[i * 2 + 1]]) as f32;
            for (i, sample) in table.iter_mut().enumerate() {
                let x = i as f32 / (N - 1) as f32;
                *sample = match n {
                    0 => x,
                    1 => x.powf(value(0) / 256.),
                    _ => {
                        let pos = i as u64 * (n - 1) as u64;
                        let steps = (N - 1) as u64;
                        let lo = (pos / steps) as usize;
                        let a = value(lo);
                        let b = value((lo + 1).min(n - 1));
                        (a + (b - a) * ((pos % steps) as f32 / steps as f32)) / 65535.
                    }
                };
            }
        }
        b"para" => {
            let formula = Parametric::parse(data)?;
            for (i, sample) in table.iter_mut().enumerate() {
                *sample = formula.apply(i as f32 / (N - 1) as f32, false)?;
            }
        }
        _ => return None,
    }
    Some(table)
}

fn tag<'a>(tags: &[Entry<'a>], name: &[u8; 4]) -> Option<&'a [u8]> {
    tags.iter().find(|(sig, _)| sig == name).map(|v| v.1)
}

fn primaries(tags: &[Entry<'_>]) -> Option<Matrix> {
    let xyz = |name| {
        let v = tag(tags, name)?;
        if !v.starts_with(b"XYZ ") {
            return None;
        }
        Some([fixed(v, 8)?, fixed(v, 12)?, fixed(v, 16)?])
    };
    Some([xyz(b"rXYZ")?, xyz(b"gXYZ")?, xyz(b"bXYZ")?])
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn inverse_rows([r, g, b]: Matrix) -> Option<Matrix> {
    let cross =
        |[x, y, z]: [f32; 3], [u, v, w]: [f32; 3]| [y * w - z * v, z * u - x * w, x * v - y * u];
    let det = dot(r, cross(g, b));
    if det.abs() < 1e-8 {
        return None;
    }
    Some([cross(g, b), cross(b, r), cross(r, g)].map(|row| row.map(|v| v / det)))
}

fn encode(x: f32) -> u8 {
    (skia_rs::core::linear_to_srgb(x.clamp(0., 1.)) * 255.).round() as u8
}

impl Transform {
    pub(in crate::runtime_cli::archive::image_io) fn from_profile(
        data: &[u8],
    ) -> Result<Option<Self>, ()> {
        // Common profiles need neither curve resampling nor a heap table.
        if data == PROFILES[0] {
            return Ok(None);
        }
        if data == PROFILES[4] {
            return Ok(Some(Self::Linear));
        }
        if data.get(16..20) != Some(b"RGB ") {
            return Ok(None);
        }
        let lab = match data.get(20..24) {
            Some(b"Lab ") => true,
            Some(b"XYZ ") => false,
            _ => return Ok(None),
        };
        let Some(tags) = directory(data) else {
            return Ok(None);
        };
        let floating = tag(&tags, b"D2B0");
        if let Some(bytes) = floating.or_else(|| tag(&tags, b"A2B0")) {
            // JPEGImageReader tests the reverse path when accepting an ICC profile.
            if tag(&tags, b"B2A0").is_none()
                && tag(&tags, b"B2D0").is_none()
                && (lab
                    || primaries(&tags).is_none()
                    || [b"rTRC", b"gTRC", b"bTRC"]
                        .iter()
                        .any(|sig| tag(&tags, sig).is_none()))
            {
                return Ok(None);
            }
            if floating.is_some() {
                return Ok(mpet::Pipeline::read(bytes, lab)?.map(|v| Self::Mpet(Box::new(v))));
            }
            if bytes.starts_with(b"mAB ") {
                return mab::Pipeline::read(bytes, lab)
                    .map(|v| Some(Self::Mab(Box::new(v.owned()))))
                    .ok_or(());
            }
            return lut::Lut::read(&tags, lab)
                .map(|v| Some(Self::Lut(Box::new(v))))
                .ok_or(());
        }
        // LUT-based profiles can carry fallback matrix tags. Their A-to-B
        // table has priority and cannot be replaced by the fallback matrix.
        if lab
            || tags
                .iter()
                .any(|(sig, _)| matches!(&sig[..3], b"A2B" | b"D2B"))
        {
            return Ok(None);
        }
        Ok(Self::matrix(&tags))
    }

    fn matrix(tags: &[Entry<'_>]) -> Option<Self> {
        let source = primaries(tags)?;
        static DEST: std::sync::LazyLock<Matrix> = std::sync::LazyLock::new(|| {
            primaries(&directory(PROFILES[0]).expect("sRGB directory")).expect("sRGB primaries")
        });
        let channels: Curves = [
            curve(tag(tags, b"rTRC")?)?,
            curve(tag(tags, b"gTRC")?)?,
            curve(tag(tags, b"bTRC")?)?,
        ];
        // The JDK's linear RGB and sRGB colorants differ by a few fixed-point
        // units. Use the byte lookup path for these equivalent primaries.
        if source
            .iter()
            .flatten()
            .zip(DEST.iter().flatten())
            .all(|(a, b)| (a - b).abs() <= 4. / 65536.)
        {
            let tables = channels.map(|c| c.map(encode));
            if tables
                .iter()
                .all(|c| c.iter().enumerate().all(|(i, &v)| i == usize::from(v)))
            {
                return None;
            }
            Some(Self::Independent(Box::new(tables)))
        } else {
            let rows = inverse_rows(*DEST)?.map(|row| source.map(|column| dot(row, column)));
            Some(Self::Matrix(rows, Box::new(channels)))
        }
    }

    pub(in crate::runtime_cli::archive::image_io) fn apply(&self, bytes: &mut [u8]) {
        match self {
            Self::Lut(table) => table.apply(bytes),
            Self::Mab(table) => table.apply(bytes),
            Self::Mpet(table) => table.apply(bytes),
            Self::Linear => {
                static TABLE: std::sync::LazyLock<[u8; 256]> =
                    std::sync::LazyLock::new(|| std::array::from_fn(|i| encode(i as f32 / 255.)));
                let table = &*TABLE;
                for sample in bytes {
                    *sample = table[usize::from(*sample)];
                }
            }
            Self::Independent(tables) => {
                for p in bytes.chunks_exact_mut(3) {
                    for i in 0..3 {
                        p[i] = tables[i][usize::from(p[i])];
                    }
                }
            }
            Self::Matrix(rows, tables) => {
                for p in bytes.chunks_exact_mut(3) {
                    let linear = std::array::from_fn(|i| tables[i][usize::from(p[i])]);
                    p.copy_from_slice(&rows.map(|row| encode(dot(row, linear))));
                }
            }
        }
    }
}
