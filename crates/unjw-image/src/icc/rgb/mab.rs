//! ICC lutAToBType and lutBToAType for RGB and CMYK profiles. Each offset is relative
//! to the tag start. Curves may alias, so never advance a shared cursor.
use super::super::super::convert;
use super::lut::{pcs_xyz, sample, xyz_pcs};
use super::{fixed, word};

type Triple = [f64; 3];
type Curves<const N: usize = 3> = [Option<Box<[f32]>>; N];

struct Grid<B> {
    planes: usize,
    side: [usize; 3],
    wide: bool,
    data: B,
}

pub(crate) struct Pipeline<B = Vec<u8>, const N: usize = 3> {
    lab: bool,
    a_curves: Curves<N>,
    grid: Option<Grid<B>>,
    middle: Curves,
    matrix: Option<[[f64; 4]; 3]>,
    b_curves: Curves,
}

// Both directions serialize in A, CLUT, M, matrix, B order. Bound
// copies of aliased data before expanding the tag.
pub(in crate::icc) fn normalize_curves(data: &[u8]) -> Option<Vec<u8>> {
    if !matches!(data.get(..4)?, b"mAB " | b"mBA ") || data.get(8..10)? != [3, 3] {
        return None;
    }
    let mut out = data.get(..32)?.to_vec();
    for field in [28, 24, 20, 16, 12] {
        let mut start = word(data, field)?;
        if start == 0 {
            continue;
        }
        let offset = out.len() as u32;
        out[field..field + 4].copy_from_slice(&offset.to_be_bytes());
        for _ in 0..if matches!(field, 16 | 24) { 1 } else { 3 } {
            let stage = data.get(start..)?;
            let size = match field {
                16 => 48,
                24 => {
                    let count = stage
                        .first_chunk::<3>()?
                        .map(usize::from)
                        .iter()
                        .product::<usize>();
                    let width = usize::from(*stage.get(16)?);
                    if !matches!(width, 1 | 2) {
                        return None;
                    }
                    20 + count * 3 * width
                }
                _ => curve_size(stage)?,
            };
            let bytes = stage.get(..size)?;
            if out.len().checked_add(size.max(16))? > super::super::MAX_SIZE {
                return None;
            }
            if size == 12 && bytes.starts_with(b"curv") {
                // v4 represents an identity curve with parametric gamma 1.
                out.extend_from_slice(b"para\0\0\0\0\0\0\0\0\0\x01\0\0");
            } else {
                out.extend_from_slice(bytes);
                out.resize(out.len().next_multiple_of(4), 0);
            }
            start += size.next_multiple_of(4);
        }
    }
    (out != data).then_some(out)
}

fn curve_size(data: &[u8]) -> Option<usize> {
    match data.get(..4)? {
        b"curv" => 12usize.checked_add(word(data, 8)?.checked_mul(2)?),
        b"para" => {
            let kind = u16::from_be_bytes(data.get(8..10)?.try_into().ok()?) as usize;
            Some(12 + 4 * super::PARAMETERS.get(kind)?)
        }
        _ => None,
    }
}

fn curves<const N: usize>(data: &[u8], pos: usize) -> Option<Curves<N>> {
    let mut result: Curves<N> = std::array::from_fn(|_| None);
    if pos == 0 {
        return Some(result);
    }
    let mut start = pos;
    for slot in &mut result {
        let d = data.get(start..)?;
        let size = curve_size(d)?;
        let curve = d.get(..size)?;
        if !curve.starts_with(b"curv") || size != 12 {
            *slot = Some(Box::new(super::curve::<4097>(curve)?));
        }
        start += size.next_multiple_of(4);
    }
    Some(result)
}

fn evaluate<const N: usize>(curves: &Curves<N>, v: [f64; N]) -> [f64; N] {
    std::array::from_fn(|i| {
        let x = v[i].clamp(0., 1.);
        let Some(table) = &curves[i] else {
            return x;
        };
        let pos = x * (table.len() - 1) as f64;
        let k = (pos as usize).min(table.len() - 2);
        let a = f64::from(table[k]);
        a + (pos - k as f64) * (f64::from(table[k + 1]) - a)
    })
}

impl<'a> Pipeline<&'a [u8]> {
    pub(crate) fn read(data: &'a [u8], lab: bool) -> Option<Self> {
        Self::read_channels(data, lab, false)
    }
}

impl<'a, const N: usize> Pipeline<&'a [u8], N> {
    pub(super) fn read_channels(data: &'a [u8], lab: bool, reverse: bool) -> Option<Self> {
        let (src, dst) = if reverse { (3, N) } else { (N, 3) };
        if data.get(8..10)? != [src as u8, dst as u8] {
            return None;
        }
        let offset = |i| {
            let off = word(data, i)?;
            (off == 0 || (off >= 32 && off % 4 == 0 && off < data.len())).then_some(off)
        };
        let (b, matrix, m, grid, a) = (
            offset(12)?,
            offset(16)?,
            offset(20)?,
            offset(24)?,
            offset(28)?,
        );
        if b == 0 || (N == 4 && grid == 0) || (a == 0) != (grid == 0) || (matrix == 0) != (m == 0) {
            return None;
        }
        let grid = if grid == 0 {
            None
        } else {
            let g = data.get(grid..)?;
            let planes = if src == 4 {
                usize::from(*g.first()?)
            } else {
                1
            };
            let side = g.get(src - 3..)?.first_chunk::<3>()?.map(usize::from);
            if (src == 4 && planes < 2) || side.iter().any(|&s| s < 2) {
                return None;
            }
            let width = usize::from(*g.get(16)?);
            if !matches!(width, 1 | 2) {
                return None;
            }
            let bytes = (dst * width * planes).checked_mul(side.iter().product::<usize>())?;
            Some(Grid {
                planes,
                side,
                wide: width == 2,
                data: g.get(20..)?.get(..bytes)?,
            })
        };
        let matrix = if matrix == 0 {
            None
        } else {
            let mut rows = [[0.; 4]; 3];
            for (i, row) in rows.iter_mut().enumerate() {
                for (j, slot) in row.iter_mut().enumerate() {
                    let index = if j == 3 { 9 + i } else { i * 3 + j };
                    *slot = f64::from(fixed(data, matrix + 4 * index)?);
                }
            }
            Some(rows)
        };
        Some(Self {
            lab,
            a_curves: curves(data, a)?,
            grid,
            middle: curves(data, m)?,
            matrix,
            b_curves: curves(data, b)?,
        })
    }

    pub(crate) fn owned(self) -> Pipeline<Vec<u8>, N> {
        Pipeline {
            lab: self.lab,
            a_curves: self.a_curves,
            grid: self.grid.map(|g| Grid {
                planes: g.planes,
                side: g.side,
                wide: g.wide,
                data: g.data.to_vec(),
            }),
            middle: self.middle,
            matrix: self.matrix,
            b_curves: self.b_curves,
        }
    }
}

impl<B: AsRef<[u8]>> Pipeline<B> {
    fn grid(&self, grid: &Grid<B>, v: Triple) -> Triple {
        convert::interpolate(grid.side, v, |i| sample(grid.data.as_ref(), grid.wide, i))
    }

    // ICC.1 sections 10.12 and 10.13 order the same stages in opposite
    // directions. Each tag supplies its own curves, matrix and CLUT.
    pub(crate) fn to_xyz(&self, mut v: Triple) -> Triple {
        if let Some(grid) = &self.grid {
            v = self.grid(grid, evaluate(&self.a_curves, v));
        }
        self.finish(v)
    }

    pub(crate) fn encode_xyz(&self, xyz: Triple) -> Triple {
        let mut v = self.to_grid(xyz);
        if let Some(grid) = &self.grid {
            v = evaluate(&self.a_curves, self.grid(grid, v));
        }
        v
    }

    pub(super) fn apply(&self, pixels: &mut [u8]) {
        for pixel in pixels.chunks_exact_mut(3) {
            let rgb = std::array::from_fn(|i| f64::from(pixel[i]) / 255.);
            pixel.copy_from_slice(&convert::srgb_bytes(self.to_xyz(rgb)));
        }
    }
}

impl<B: AsRef<[u8]>, const N: usize> Pipeline<B, N> {
    fn finish(&self, mut v: Triple) -> Triple {
        if let Some(matrix) = self.matrix {
            let [x, y, z] = evaluate(&self.middle, v);
            v = matrix.map(|[a, b, c, d]| a * x + b * y + c * z + d);
        }
        pcs_xyz(evaluate(&self.b_curves, v), self.lab, false)
    }

    fn to_grid(&self, xyz: Triple) -> Triple {
        let mut v = evaluate(&self.b_curves, xyz_pcs(xyz, self.lab, false));
        if let Some(matrix) = self.matrix {
            let [x, y, z] = v;
            v = evaluate(
                &self.middle,
                matrix.map(|[a, b, c, d]| a * x + b * y + c * z + d),
            );
        }
        v
    }
}

impl<B: AsRef<[u8]>> Pipeline<B, 4> {
    pub(super) fn cmyk_to_xyz(&self, ink: [f64; 4]) -> Triple {
        let grid = self.grid.as_ref().expect("CMYK requires a CLUT");
        let v = evaluate(&self.a_curves, ink);
        self.finish(super::lut::interpolate_cmyk(
            grid.planes,
            grid.side,
            v,
            grid.data.as_ref(),
            grid.wide,
        ))
    }

    pub(super) fn cmyk_from_xyz(&self, xyz: Triple) -> [f64; 4] {
        let grid = self.grid.as_ref().expect("CMYK requires a CLUT");
        let values = convert::interpolate_channels(grid.side, self.to_grid(xyz), |i| {
            sample(grid.data.as_ref(), grid.wide, i)
        });
        evaluate(&self.a_curves, values)
    }
}
