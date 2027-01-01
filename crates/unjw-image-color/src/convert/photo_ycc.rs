//! PhotoYCC uses different pipelines for its two ICC directions. The
//! built-in mAB and lut16 tags both have identity outer curves. The
//! remaining curves, matrices and grids are read directly from the tags.
use super::{Matrix, Triple, XYZ_MAX, icc, multiply};
use std::sync::LazyLock;

struct Pipeline {
    matrix: Matrix,
    curves: [&'static [u8]; 3],
    grid: &'static [u8],
    side: usize,
}

fn matrix(bytes: &[u8]) -> Matrix {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let pos = (i * 3 + j) * 4;
            i32::from_be_bytes(bytes[pos..pos + 4].try_into().unwrap()) as f64 / 65536.
        })
    })
}

fn sample(data: &[u8], i: usize) -> f64 {
    u16::from_be_bytes([data[i * 2], data[i * 2 + 1]]) as f64 / 65535.
}

fn block(data: &[u8], offset: usize) -> &[u8] {
    let pos = u32::from_be_bytes(data[offset..offset + 4].try_into().unwrap()) as usize;
    &data[pos..]
}

// Only the checked-in profile is decoded here. The profile loader requires
// identical A2B0/B2A0 tables for bundled PhotoYCC copies.
static FORWARD: LazyLock<Pipeline> = LazyLock::new(|| {
    let data = icc::photo_tag(*b"A2B0");
    assert_eq!(&data[..4], b"mAB ");
    let grid = block(data, 24);
    let side = grid[0] as usize;
    let mut curves = block(data, 20);
    let curves = std::array::from_fn(|_| {
        let n = u32::from_be_bytes(curves[8..12].try_into().unwrap()) as usize;
        let table = &curves[12..12 + n * 2];
        curves = &curves[(12 + n * 2).next_multiple_of(4)..];
        table
    });
    Pipeline {
        matrix: matrix(block(data, 16)),
        curves,
        grid: &grid[20..20 + 6 * side.pow(3)],
        side,
    }
});
static REVERSE: LazyLock<Pipeline> = LazyLock::new(|| {
    let data = icc::photo_tag(*b"B2A0");
    assert_eq!(&data[..4], b"mft2");
    let side = data[10] as usize;
    let stride = u16::from_be_bytes([data[48], data[49]]) as usize * 2;
    let start = 52 + stride * 3;
    Pipeline {
        matrix: matrix(&data[12..]),
        curves: std::array::from_fn(|i| &data[52 + i * stride..52 + (i + 1) * stride]),
        grid: &data[start..start + 6 * side.pow(3)],
        side,
    }
});
impl Pipeline {
    fn apply_curves(&self, v: Triple) -> Triple {
        std::array::from_fn(|i| {
            let table = self.curves[i];
            let last = table.len() / 2 - 1;
            let pos = v[i].clamp(0., 1.) * last as f64;
            let k = (pos as usize).min(last - 1);
            let a = sample(table, k);
            a + (pos - k as f64) * (sample(table, k + 1) - a)
        })
    }

    fn interpolate(&self, v: Triple) -> Triple {
        super::interpolate([self.side; 3], v, |i| sample(self.grid, i))
    }
}

pub(super) fn to_xyz(v: Triple) -> Triple {
    let p = &*FORWARD;
    multiply(p.matrix, p.apply_curves(p.interpolate(v))).map(|x| x * XYZ_MAX)
}

pub(super) fn encode_xyz(xyz: Triple) -> Triple {
    let p = &*REVERSE;
    p.interpolate(p.apply_curves(multiply(p.matrix, xyz.map(|x| x / XYZ_MAX))))
}
