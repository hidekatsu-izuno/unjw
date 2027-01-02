use super::*;
use profile::Profile;
#[derive(Clone, Copy)]
pub struct Layout {
    n: usize,
    colors: usize,
    max: [f64; 4],
    premultiplied: bool,
}

impl Layout {
    pub fn new(bits: &[i32], colors: usize, premultiplied: bool) -> Option<Self> {
        let n = bits.len();
        if !matches!(colors, 1 | 3) || !(colors..=colors + 1).contains(&n) {
            return None;
        }
        let mut max = [1.; 4];
        for (i, &bits) in bits.iter().enumerate() {
            if !(1..=31).contains(&bits) {
                return None;
            }
            max[i] = ((1u32 << bits) - 1) as f64;
        }
        Some(Self {
            n,
            colors,
            max,
            premultiplied,
        })
    }
}
struct Space {
    id: i32,
    profile: Option<Profile<Vec<u8>>>,
}

/// An owned snapshot of the profiles used by a ColorConvertOp.
pub struct ColorPlan {
    source: Layout,
    target: Layout,
    packed_curve: bool,
    path: Vec<Space>,
    relative: bool,
}
impl ColorPlan {
    pub fn new(source: Layout, target: Layout) -> Self {
        Self {
            source,
            target,
            path: Vec::new(),
            relative: false,
            packed_curve: false,
        }
    }
    pub fn channels(&self) -> (u32, u32) {
        (self.source.n as u32, self.target.n as u32)
    }
    pub fn accepts(id: i32) -> bool {
        matches!(id, SRGB | GRAY | LINEAR | XYZ | PHOTO_YCC)
    }
    pub fn uses_profile_data(id: i32) -> bool {
        !matches!(id, XYZ | PHOTO_YCC)
    }
    pub fn last_id(&self) -> Option<i32> {
        self.path.last().map(|s| s.id)
    }
    pub fn push(&mut self, id: i32, data: Option<&[u8]>) -> Option<()> {
        if !Self::accepts(id) {
            return None;
        }
        let profile = if let Some(raw) = data
            && Self::uses_profile_data(id)
        {
            // The first profile determines the intent for the whole chain.
            let relative = if self.path.is_empty() {
                raw.get(12..16) == Some(b"prtr")
            } else {
                self.relative
            };
            let profile = Profile::parse(raw, id, relative)?.owned();
            self.relative = relative;
            Some(profile)
        } else {
            None
        };
        self.path.push(Space { id, profile });
        let rgba8 = |layout: Layout| layout.colors == 3 && layout.n == 4 && layout.max == [255.; 4];
        self.packed_curve = self.path.len() == 2
            && rgba8(self.source)
            && rgba8(self.target)
            && self.path.iter().all(|s| matches!(s.id, SRGB | LINEAR));

        Some(())
    }

    pub fn pixel(&self, values: [i32; 4]) -> Option<[i32; 4]> {
        let (source, target) = (&self.source, &self.target);
        let mut samples = [1.; 4];
        for i in 0..source.n {
            samples[i] = values[i] as f64 / source.max[i];
        }
        let mut result = [0; 4];
        let alpha = if source.n > source.colors {
            samples[source.colors]
        } else {
            1.
        };
        let mut rgb = [samples[0], samples[1], samples[2]];
        if source.premultiplied && alpha > 0. {
            rgb = if self.packed_curve {
                // The OpenJDK 21/25 optimized 8-bit RGB matrix path uses
                // the low byte of the expanded 16-bit sample as its LUT
                // index after fixed-point alpha division.
                let a = (alpha * 255.).round() as u32;
                let fixed = a * 257 + u32::from(a >= 128);
                rgb.map(|v| {
                    let expanded = (v * 255.).round().clamp(0., 255.) as u32 * 257;
                    let straight = ((expanded << 16) / fixed).min(65535);
                    (straight & 255) as f64 / 255.
                })
            } else {
                rgb.map(|v| (v / alpha).min(1.))
            };
        }
        let mut rgb = self.convert(rgb)?;
        if target.premultiplied {
            // The optimized RGB transform writes an 8-bit curve result
            // before multiplying by the destination alpha.
            if self.packed_curve {
                rgb = rgb.map(|v| (v * 255.).round() / 255.);
            }
            rgb = rgb.map(|v| v * alpha);
        }
        for i in 0..target.n {
            let v = if i == target.colors { alpha } else { rgb[i] };

            result[i] = (v * target.max[i]).round() as i32;
        }
        Some(result)
    }
    fn convert(&self, mut v: Triple) -> Option<Triple> {
        for pair in self.path.windows(2) {
            let (src, dst) = (&pair[0], &pair[1]);
            let xyz = match &src.profile {
                Some(p) => p.to_xyz(v)?,
                None => to_xyz(src.id, v),
            };
            let xyz = connect(src.id, dst.id, xyz);
            v = match &dst.profile {
                Some(p) => p.encode_xyz(xyz)?,
                None => encode_xyz(dst.id, xyz),
            };
        }
        Some(v)
    }
}
