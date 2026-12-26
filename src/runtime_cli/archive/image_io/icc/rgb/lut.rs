//! ICC.1 lut8Type and lut16Type. JPEG borrows the forward transform
//! during decoding. BMP retains both directions with the color model.
use super::super::super::convert;
use super::{Entry, tag};

pub(in crate::runtime_cli::archive::image_io) struct Lut<B = Vec<u8>> {
    matrix: Option<[[f64; 3]; 3]>,
    wide: bool,
    lab: bool,
    side: usize,
    inputs: usize,
    outputs: usize,
    data: B,
}

pub(super) fn sample(data: &[u8], wide: bool, i: usize) -> f64 {
    if wide {
        u16::from_be_bytes([data[2 * i], data[2 * i + 1]]) as f64 / 65535.
    } else {
        data[i] as f64 / 255.
    }
}

fn curve(data: &[u8], wide: bool, n: usize, channel: usize, x: f64) -> f64 {
    let pos = x.clamp(0., 1.) * (n - 1) as f64;
    let lo = (pos as usize).min(n - 2);
    let i = channel * n + lo;
    let a = sample(data, wide, i);
    a + (pos - lo as f64) * (sample(data, wide, i + 1) - a)
}

impl Lut {
    pub(super) fn read(tags: &[Entry<'_>], lab: bool) -> Option<Self> {
        Some(Lut::parse(tag(tags, b"A2B0")?, lab, false)?.owned())
    }
}

impl<'a> Lut<&'a [u8]> {
    pub(in crate::runtime_cli::archive::image_io) fn parse(
        bytes: &'a [u8],
        lab: bool,
        reverse: bool,
    ) -> Option<Self> {
        Self::parse_channels(bytes, lab, reverse, 3, 3)
    }

    fn parse_channels(bytes: &'a [u8], lab: bool, reverse: bool, src: u8, dst: u8) -> Option<Self> {
        let side = usize::from(*bytes.get(10)?);
        if side < 2 || bytes[8..10] != [src, dst] {
            return None;
        }
        let (wide, inputs, outputs, start) = match &bytes[..4] {
            b"mft1" => (false, 256, 256, 48),
            b"mft2" => {
                let count = |i: usize| {
                    let n = u16::from_be_bytes(bytes.get(i..i + 2)?.try_into().ok()?) as usize;
                    (2..=4096).contains(&n).then_some(n)
                };
                (true, count(48)?, count(50)?, 52)
            }
            _ => return None,
        };
        // Validate the complete multidimensional grid before indexing it.
        let cells = side.checked_pow(u32::from(src))?;
        let len = cells.checked_add(outputs)?.checked_mul(usize::from(dst))?
            .checked_add(inputs * usize::from(src))?.checked_mul(1 + usize::from(wide))?;
        let data = bytes.get(start..)?.get(..len)?;
        // The matrix precedes the input curves only for XYZ input.
        let matrix = if reverse && !lab {
            let mut m = [[0.; 3]; 3];
            for (i, v) in m.iter_mut().flatten().enumerate() {
                *v = f64::from(super::fixed(bytes, 12 + 4 * i)?);
            }
            Some(m)
        } else {
            None
        };
        Some(Self {
            matrix,
            wide,
            lab,
            side,
            inputs,
            outputs,
            data,
        })
    }

    pub(in crate::runtime_cli::archive::image_io) fn owned(self) -> Lut {
        Lut {
            matrix: self.matrix,
            wide: self.wide,
            lab: self.lab,
            side: self.side,
            inputs: self.inputs,
            outputs: self.outputs,
            data: self.data.to_vec(),
        }
    }
}

impl<B: AsRef<[u8]>> Lut<B> {
    fn evaluate(&self, values: [f64; 3]) -> [f64; 3] {
        let stride = 3 * (1 + usize::from(self.wide));
        let (input, rest) = self.data.as_ref().split_at(stride * self.inputs);
        let (grid, output) = rest.split_at(stride * self.side.pow(3));
        let v = std::array::from_fn(|i| curve(input, self.wide, self.inputs, i, values[i]));
        self.grid_output(v, grid, output)
    }

    fn grid_output(&self, v: [f64; 3], grid: &[u8], output: &[u8]) -> [f64; 3] {
        let v = convert::interpolate([self.side; 3], v, |i| sample(grid, self.wide, i));
        std::array::from_fn(|i| curve(output, self.wide, self.outputs, i, v[i]))
    }

    pub(in crate::runtime_cli::archive::image_io) fn to_xyz(&self, rgb: [f64; 3]) -> [f64; 3] {
        pcs_xyz(self.evaluate(rgb), self.lab, self.wide)
    }

    pub(in crate::runtime_cli::archive::image_io) fn encode_xyz(&self, xyz: [f64; 3]) -> [f64; 3] {
        let v = xyz_pcs(xyz, self.lab, self.wide);
        let pcs = self.matrix.map_or(v, |m| {
            m.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2])
        });
        self.evaluate(pcs)
    }

    pub(super) fn apply(&self, pixels: &mut [u8]) {
        let stride = 3 * (1 + usize::from(self.wide));
        let (input, rest) = self.data.as_ref().split_at(stride * self.inputs);
        let (grid, out_curves) = rest.split_at(stride * self.side.pow(3));
        for pixel in pixels.chunks_exact_mut(3) {
            let v = if self.wide {
                std::array::from_fn(|i| curve(input, true, self.inputs, i, pixel[i] as f64 / 255.))
            } else {
                // lut8Type has exactly one input entry for each JPEG sample.
                std::array::from_fn(|i| input[i * 256 + usize::from(pixel[i])] as f64 / 255.)
            };
            let pcs = self.grid_output(v, grid, out_curves);
            pixel.copy_from_slice(&output(pcs, self.lab, self.wide));
        }
    }
}

// Interpolate the two neighboring M/Y/K tetrahedra along cyan.
pub(super) fn interpolate_cmyk(
    planes: usize, side: [usize; 3], values: [f64; 4], grid: &[u8], wide: bool,
) -> [f64; 3] {
    interpolate_planes(planes, side, values, |i| sample(grid, wide, i))
}

pub(super) fn interpolate_planes(
    planes: usize, side: [usize; 3], [c, m, y, k]: [f64; 4], sample_at: impl Fn(usize) -> f64,
) -> [f64; 3] {
    let pos = c.clamp(0., 1.) * (planes - 1) as f64;
    let lo = (pos as usize).min(planes - 2);
    let plane = |index: usize| {
        let base = index * 3 * side.iter().product::<usize>();
        convert::interpolate(side, [m, y, k], |i| sample_at(base + i))
    };
    let (a, b) = (plane(lo), plane(lo + 1));
    std::array::from_fn(|i| a[i] + (pos - lo as f64) * (b[i] - a[i]))
}

// The two directions may use different tag types and grid sizes.
pub(in crate::runtime_cli::archive::image_io) enum DeviceTable<B> {
    Classic(Lut<B>),
    Float(Box<super::mpet::Pipeline>),
    Multi(Box<super::mab::Pipeline<B, 4>>),
}

impl<'a> DeviceTable<&'a [u8]> {
    fn read(data: &'a [u8], floating: bool, lab: bool, reverse: bool) -> Option<Self> {
        if floating {
            let pipeline = super::mpet::Pipeline::device(data, lab, reverse)?;
            return Some(Self::Float(Box::new(pipeline)));
        }
        Self::parse(data, lab, reverse)
    }

    fn parse(data: &'a [u8], lab: bool, reverse: bool) -> Option<Self> {
        let (src, dst, signature) = if reverse { (3, 4, b"mBA ") } else { (4, 3, b"mAB ") };
        if data.starts_with(signature) {
            return Some(Self::Multi(Box::new(super::mab::Pipeline::read_channels(data, lab, reverse)?)));
        }
        Some(Self::Classic(Lut::parse_channels(data, lab, reverse, src, dst)?))
    }

    fn owned(self) -> DeviceTable<Vec<u8>> {
        match self {
            Self::Classic(lut) => DeviceTable::Classic(lut.owned()),
            Self::Float(p) => DeviceTable::Float(p),
            Self::Multi(m) => DeviceTable::Multi(Box::new(m.owned())),
        }
    }
}

pub(in crate::runtime_cli::archive::image_io) struct Cmyk<B> {
    pub(in crate::runtime_cli::archive::image_io) perceptual: bool,
    forward: DeviceTable<B>,
    reverse: DeviceTable<B>,
}

impl<'a> Cmyk<&'a [u8]> {
    pub(in crate::runtime_cli::archive::image_io) fn parse(data: &'a [u8]) -> Option<Self> {
        let (lab, tags) = Self::directory(data)?;
        let table = |reverse| {
            let (bytes, floating) = super::super::device_table(&tags, reverse, false)?;
            DeviceTable::read(bytes, floating, lab, reverse)
        };
        Some(Self {
            perceptual: data[8] == 4,
            forward: table(false)?,
            reverse: table(true)?,
        })
    }

    fn directory(data: &'a [u8]) -> Option<(bool, Vec<super::super::Entry<'a>>)> {
        if data.get(16..20)? != b"CMYK" || data.len() % 4 != 0
            || super::super::word(data, 0)? != data.len() {
            return None;
        }
        let lab = match data.get(20..24)? {
            b"Lab " => true,
            b"XYZ " => false,
            _ => return None,
        };
        Some((lab, super::super::directory(data)?))
    }

    // ICC_ColorSpace creates each transform separately. A missing transform
    // is distinct from a malformed tag and does not disable the other direction.
    pub(in crate::runtime_cli::archive::image_io) fn direction(
        data: &'a [u8], relative: bool, reverse: bool,
    ) -> Result<Option<DeviceTable<&'a [u8]>>, ()> {
        let (lab, tags) = Self::directory(data).ok_or(())?;
        let Some((bytes, floating)) = super::super::device_table(&tags, reverse, relative) else {
            return Ok(None);
        };
        DeviceTable::read(bytes, floating, lab, reverse).map(Some).ok_or(())
    }

    pub(in crate::runtime_cli::archive::image_io) fn owned(self) -> Cmyk<Vec<u8>> {
        Cmyk {
            perceptual: self.perceptual,
            forward: self.forward.owned(),
            reverse: self.reverse.owned(),
        }
    }
}

impl<B: AsRef<[u8]>> Cmyk<B> {
    pub(in crate::runtime_cli::archive::image_io) fn to_xyz(&self, values: [f64; 4]) -> [f64; 3] {
        self.forward.to_xyz(values)
    }

    pub(in crate::runtime_cli::archive::image_io) fn encode_xyz(&self, xyz: [f64; 3]) -> [f64; 4] {
        self.reverse.encode_xyz(xyz)
    }
}

impl<B: AsRef<[u8]>> DeviceTable<B> {
    pub(in crate::runtime_cli::archive::image_io) fn to_xyz(&self, values: [f64; 4]) -> [f64; 3] {
        let t = match self {
            DeviceTable::Classic(t) => t,
            DeviceTable::Float(p) => return p.cmyk_to_xyz(values),
            DeviceTable::Multi(m) => return m.cmyk_to_xyz(values),
        };
        let size = 1 + usize::from(t.wide);
        let (input, rest) = t.data.as_ref().split_at(4 * size * t.inputs);
        let (grid, output) = rest.split_at(3 * size * t.side.pow(4));
        let v = std::array::from_fn(|i| curve(input, t.wide, t.inputs, i, values[i]));
        let out = interpolate_cmyk(t.side, [t.side; 3], v, grid, t.wide);
        let pcs = std::array::from_fn(|i| curve(output, t.wide, t.outputs, i, out[i]));
        pcs_xyz(pcs, t.lab, t.wide)
    }

    pub(in crate::runtime_cli::archive::image_io) fn encode_xyz(&self, xyz: [f64; 3]) -> [f64; 4] {
        let t = match self {
            DeviceTable::Classic(t) => t,
            DeviceTable::Float(p) => return p.cmyk_from_xyz(xyz),
            DeviceTable::Multi(m) => return m.cmyk_from_xyz(xyz),
        };
        let size = 1 + usize::from(t.wide);
        let (input, rest) = t.data.as_ref().split_at(3 * size * t.inputs);
        let (grid, output) = rest.split_at(4 * size * t.side.pow(3));
        let v = xyz_pcs(xyz, t.lab, t.wide);
        let pcs = t.matrix.map_or(v, |m| {
            m.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2])
        });
        let v = std::array::from_fn(|i| curve(input, t.wide, t.inputs, i, pcs[i]));
        let inks = convert::interpolate_channels::<4>([t.side; 3], v, |i| sample(grid, t.wide, i));
        std::array::from_fn(|i| curve(output, t.wide, t.outputs, i, inks[i]))
    }
}

pub(super) fn output(pcs: [f64; 3], lab: bool, legacy: bool) -> [u8; 3] {
    convert::srgb_bytes(pcs_xyz(pcs, lab, legacy))
}

pub(super) fn xyz_pcs(xyz: [f64; 3], lab: bool, legacy: bool) -> [f64; 3] {
    if lab {
        let [l, a, b] = xyz_lab(xyz);
        let scale = if legacy { 65280. / 65535. } else { 1. };
        [l / 100., (a + 128.) / 255., (b + 128.) / 255.].map(|x| x * scale)
    } else {
        xyz.map(|x| x * 32768. / 65535.)
    }
}

pub(super) fn xyz_lab([x, y, z]: [f64; 3]) -> [f64; 3] {
    let f = |t: f64| {
        if t > 216. / 24389. {
            t.cbrt()
        } else {
            (24389. / 27. * t + 16.) / 116.
        }
    };
    let l = f(y);
    [
        116. * l - 16.,
        500. * (f(x / 0.9642) - l),
        200. * (l - f(z / 0.8249)),
    ]
}

pub(super) fn pcs_xyz(pcs: [f64; 3], lab: bool, legacy: bool) -> [f64; 3] {
    if lab {
        // Legacy lut16 encodes L*=100 at 0xff00 rather than 0xffff.
        let scale = if legacy { 65535. / 65280. } else { 1. };
        let [l, a, b] = pcs.map(|x| x * scale);
        lab_xyz([100. * l, 255. * a - 128., 255. * b - 128.])
    } else {
        pcs.map(|x| x * 65535. / 32768.)
    }
}

pub(super) fn lab_xyz([l, a, b]: [f64; 3]) -> [f64; 3] {
    let y = (l + 16.) / 116.;
    let inv = |t: f64| {
        if t > 6. / 29. {
            t * t * t
        } else {
            (116. * t - 16.) * 27. / 24389.
        }
    };
    [
        0.9642 * inv(y + a / 500.),
        inv(y),
        0.8249 * inv(y - b / 200.),
    ]
}
