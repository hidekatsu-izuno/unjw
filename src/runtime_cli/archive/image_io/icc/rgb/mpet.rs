//! ICC multiProcessElementsType. Samples in the final stage are already
//! in physical PCS units, unlike the normalized AToB integer encodings.
use super::super::super::convert;
use super::{lut, word};
mod curve;

pub(in crate::runtime_cli::archive::image_io) struct Pipeline {
    lab: bool,
    input: Option<Box<[[f64; 256]; 3]>>,
    stages: Vec<Stage>,
}

enum Stage {
    Curves([curve::Curve; 3]),
    Curves4([curve::Curve; 4]),
    MatrixDevice(usize, usize, Box<[f32]>),
    InkGrid(usize, [usize; 3], Box<[f32]>),
    ReverseGrid([usize; 3], Box<[f32]>),
    Matrix([[f64; 4]; 3]),
    Grid([usize; 3], Box<[f32]>),
}

fn number(bytes: &[u8]) -> Option<f32> {
    let v = f32::from_be_bytes(*bytes.first_chunk()?);
    v.is_finite().then_some(v)
}

impl Pipeline {
    // Unknown operations must not result in a partially applied transform.
    pub(super) fn read(data: &[u8], lab: bool) -> Result<Option<Self>, ()> {
        Self::parse(data, lab, true, 3, 3)
    }

    pub(in crate::runtime_cli::archive::image_io) fn profile(
        data: &[u8],
        lab: bool,
    ) -> Option<Self> {
        Self::parse(data, lab, false, 3, 3).ok().flatten()
    }

    pub(super) fn device(data: &[u8], lab: bool, reverse: bool) -> Option<Self> {
        let (src, dst) = if reverse { (3, 4) } else { (4, 3) };
        Self::parse(data, lab, false, src, dst).ok().flatten()
    }

    fn parse(
        data: &[u8],
        lab: bool,
        jpeg: bool,
        mut src: usize,
        dst: usize,
    ) -> Result<Option<Self>, ()> {
        if !data.starts_with(b"mpet") || word(data, 8) != Some((src << 16) | dst) {
            return Ok(None);
        }
        let count = word(data, 12).ok_or(())?;
        if count == 0 || count > 4096 {
            return Err(());
        }
        let first = 16 + 8 * count;
        let directory = data.get(16..first).ok_or(())?;
        let mut input = None;
        let mut stages = Vec::with_capacity(count);
        // Bound the total size even when offsets refer to shared elements.
        let mut remaining = super::super::MAX_SIZE;
        for entry in directory.chunks_exact(8) {
            let start = word(entry, 0).ok_or(())?;
            if start < first || start % 4 != 0 {
                return Err(());
            }
            let tail = data.get(start..).ok_or(())?;
            // Accept an inflated size only if the actual payload fits in the tag.
            let bytes = &tail[..word(entry, 4).ok_or(())?.min(tail.len())];
            let dims = word(bytes, 8).ok_or(())?;
            let out = dims & 0xffff;
            if dims >> 16 != src || !matches!(out, 3 | 4) {
                return Ok(None);
            }
            let stage = match &bytes[..4] {
                b"cvst" if src == 4 && out == 4 => {
                    Stage::Curves4(curve::read(bytes, &mut remaining).ok_or(())?)
                }
                b"cvst" if src == 3 && out == 3 => {
                    let curves = curve::read(bytes, &mut remaining).ok_or(())?;
                    if jpeg && input.is_none() && stages.is_empty() {
                        // JPEG inputs have only 256 possible values per component.
                        input = Some(Box::new(
                            curves.map(|c| std::array::from_fn(|i| c.eval(i as f64 / 255.))),
                        ));
                        continue;
                    }
                    Stage::Curves(curves)
                }
                b"matf" if src != 3 || out != 3 => {
                    let end = 12 + (src + 1) * out * 4;
                    let values = bytes
                        .get(12..end)
                        .ok_or(())?
                        .chunks_exact(4)
                        .map(number)
                        .collect::<Option<Box<[_]>>>()
                        .ok_or(())?;
                    Stage::MatrixDevice(src, out, values)
                }
                b"matf" => {
                    let values = bytes.get(12..60).ok_or(())?;
                    let mut rows = [[0.; 4]; 3];
                    for (i, row) in rows.iter_mut().enumerate() {
                        for (j, out) in row.iter_mut().enumerate() {
                            let index = if j == 3 { 9 + i } else { 3 * i + j };
                            *out = f64::from(number(&values[4 * index..]).ok_or(())?);
                        }
                    }
                    Stage::Matrix(rows)
                }
                b"clut" => {
                    let side = bytes.get(12..12 + src).ok_or(())?;
                    if side.contains(&0) || side.contains(&1) {
                        return Err(());
                    }
                    let len = side
                        .iter()
                        .try_fold(4 * out, |n, &d| n.checked_mul(usize::from(d)))
                        .ok_or(())?;
                    remaining = remaining.checked_sub(len).ok_or(())?;
                    let samples = bytes.get(28..28 + len).ok_or(())?;
                    let grid = samples
                        .chunks_exact(4)
                        .map(number)
                        .collect::<Option<Box<[_]>>>()
                        .ok_or(())?;
                    let axes = std::array::from_fn(|i| usize::from(side[src - 3 + i]));
                    match (src, out) {
                        (3, 3) => Stage::Grid(axes, grid),
                        (4, 3) => Stage::InkGrid(usize::from(side[0]), axes, grid),
                        (3, 4) => Stage::ReverseGrid(axes, grid),
                        _ => return Ok(None),
                    }
                }
                _ => return Ok(None),
            };
            src = out;
            stages.push(stage);
        }
        if src != dst {
            return Err(());
        }
        Ok(Some(Self { lab, input, stages }))
    }

    fn evaluate(&self, mut v: [f64; 4]) -> [f64; 4] {
        for stage in &self.stages {
            let [x, y, z, _] = v;
            let triple = match stage {
                Stage::Curves(curves) => std::array::from_fn(|i| curves[i].eval(v[i])),
                Stage::Curves4(curves) => {
                    v = std::array::from_fn(|i| curves[i].eval(v[i]));
                    continue;
                }
                Stage::Matrix(rows) => rows.map(|[a, b, c, d]| a * x + b * y + c * z + d),
                Stage::MatrixDevice(src, out, m) => {
                    let input = v;
                    for (i, value) in v[..*out].iter_mut().enumerate() {
                        *value = f64::from(m[src * out + i]);
                        for j in 0..*src {
                            *value += input[j] * f64::from(m[i * src + j]);
                        }
                    }
                    continue;
                }
                Stage::Grid(side, grid) => {
                    convert::interpolate(*side, [x, y, z], |i| f64::from(grid[i]))
                }
                Stage::InkGrid(n, side, grid) => {
                    lut::interpolate_planes(*n, *side, v, |i| f64::from(grid[i]))
                }
                Stage::ReverseGrid(side, grid) => {
                    v = convert::interpolate_channels(*side, [x, y, z], |i| f64::from(grid[i]));
                    continue;
                }
            };
            v[..3].copy_from_slice(&triple);
        }
        v
    }

    pub(super) fn cmyk_to_xyz(&self, values: [f64; 4]) -> [f64; 3] {
        let [a, b, c, _] = self.evaluate(values);
        if self.lab {
            lut::lab_xyz([a, b, c])
        } else {
            [a, b, c]
        }
    }

    pub(super) fn cmyk_from_xyz(&self, xyz: [f64; 3]) -> [f64; 4] {
        let [a, b, c] = if self.lab { lut::xyz_lab(xyz) } else { xyz };
        self.evaluate([a, b, c, 0.]).map(|v| v.clamp(0., 1.))
    }

    pub(in crate::runtime_cli::archive::image_io) fn to_xyz(&self, rgb: [f64; 3]) -> [f64; 3] {
        let [a, b, c] = rgb;
        self.cmyk_to_xyz([a, b, c, 0.])
    }

    pub(in crate::runtime_cli::archive::image_io) fn encode_xyz(&self, xyz: [f64; 3]) -> [f64; 3] {
        let [x, y, z] = if self.lab { lut::xyz_lab(xyz) } else { xyz };
        let [a, b, c, _] = self.evaluate([x, y, z, 0.]);
        [a, b, c]
    }

    pub(super) fn apply(&self, pixels: &mut [u8]) {
        for pixel in pixels.chunks_exact_mut(3) {
            let v = std::array::from_fn(|i| match &self.input {
                Some(tables) => tables[i][usize::from(pixel[i])],
                None => f64::from(pixel[i]) / 255.,
            });
            pixel.copy_from_slice(&convert::srgb_bytes(self.to_xyz(v)));
        }
    }
}
