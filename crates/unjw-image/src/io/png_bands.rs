//! PNG source-band selection operates on raster samples before color conversion.
use super::*;
use unjw::wasm::archive_runtime::image_storage::{
    BITMASK, GRAY_ALPHA8, GRAY_ALPHA16, GRAY_AUX8, GRAY_ALPHA_PRE8, GRAY_AUX16, GRAY_ALPHA_PRE16, GRAY_INDEXED, GRAY2, GRAY4,
};

pub(super) struct Selection {
    kind: i32,
    count: usize,
    // Shift and mask in the shared BufferedImage pixel representation.
    channels: [(u32, u32); 4],
}

pub(super) fn wide_channels(kind: i32) -> Option<&'static [(u32, u32)]> {
    use unjw::wasm::archive_runtime::image_storage::{RGB16, RGBA16};
    const PAIRS: [(u32, u32); 4] = [(0, 65535), (16, 65535), (32, 65535), (48, 65535)];
    match kind {
        RGB16 => Some(&PAIRS[..3]),
        RGBA16 => Some(&PAIRS),
        _ => None,
    }
}

pub(super) fn channels(kind: i32) -> &'static [(u32, u32)] {
    match kind {
        1 | 5 => &[(16, 255), (8, 255), (0, 255)],
        2 | 3 | 6 | 7 | CMYK8 => &[(16, 255), (8, 255), (0, 255), (24, 255)],
        4 => &[(0, 255), (8, 255), (16, 255)],
        8 => &[(11, 31), (5, 63), (0, 31)],
        9 => &[(10, 31), (5, 31), (0, 31)],
        GRAY_ALPHA8 | GRAY_AUX8 | GRAY_ALPHA_PRE8 => &[(0, 255), (16, 255)],
        GRAY_ALPHA16 | GRAY_AUX16 | GRAY_ALPHA_PRE16 => &[(0, 65535), (16, 65535)],
        10 | 13 | GRAY_INDEXED => &[(0, 255)],
        11 => &[(0, 65535)],
        12 => &[(0, 1)],
        GRAY2 => &[(0, 3)],
        GRAY4 => &[(0, 15)],
        _ => &[],
    }
}

impl Selection {
    pub fn new(kind: i32, indices: &[i32]) -> Result<Option<Self>, i32> {
        match kind {
            // MultiPixelPackedSampleModel ignores the index of a single selected band.
            12 | GRAY2 | GRAY4 if indices.len() == 1 => return Ok(None),
            10..=13 | GRAY_INDEXED if indices == [0] => return Ok(None),
            10..=11 if indices.is_empty() => return Err(-3),
            10..=15 | GRAY_INDEXED => return Err(-2),
            _ => {}
        }
        let layout = if kind == BITMASK {
            &[(16, 255), (8, 255), (0, 255), (24, 1)][..]
        } else {
            wide_channels(kind).unwrap_or_else(|| channels(kind))
        };
        let count = indices.len();
        if count == 0 {
            return Err(-3);
        }
        if count > layout.len() || (kind == 3 && count < 4) {
            return Err(-2);
        }
        let mut channels = [(0, 0); 4];
        for (slot, &index) in indices.iter().enumerate() {
            channels[slot] = *layout.get(index as usize).ok_or(-2)?;
        }
        Ok(Some(Self {
            kind,
            count,
            channels,
        }))
    }

    pub fn color(&self) -> png::ColorType {
        match self.count {
            1 => png::ColorType::Grayscale,
            2 => png::ColorType::GrayscaleAlpha,
            3 => png::ColorType::Rgb,
            _ => png::ColorType::Rgba,
        }
    }

    pub fn write_wide(&self, pair: &[i32], col: usize, row: &mut [u8]) {
        let dst = &mut row[col * self.count * 2..];
        for (out, &(shift, _)) in dst.chunks_exact_mut(2).zip(&self.channels[..self.count]) {
            let sample = pair[(shift / 32) as usize] >> (shift % 32);
            out.copy_from_slice(&(sample as u16).to_be_bytes());
        }
    }

    pub fn write(&self, pixel: i32, col: usize, row: &mut [u8]) -> bool {
        let mut values = [0u32; 4];
        for (v, &(shift, mask)) in values.iter_mut().zip(&self.channels[..self.count]) {
            *v = (pixel as u32 >> shift) & mask;
        }
        // The selected child raster treats its last component as alpha.
        // A single selected band is already the raw output. Java narrows
        // float to signed int before storing the low 8 or 16 bits.
        if matches!(self.kind, 3 | 7 | GRAY_ALPHA_PRE8 | GRAY_ALPHA_PRE16) && self.count > 1 {
            let alpha = values[self.count - 1];
            if alpha != 0 {
                let max = if self.kind == GRAY_ALPHA_PRE16 { 65535 } else { 255 };
                let inv = 1.0f32 / (alpha as f32 * (1.0 / max as f32));
                for v in &mut values[..self.count - 1] {
                    *v = (*v as f32 * inv + 0.5) as i32 as u32 & max;
                }
            }
        }
        if matches!(self.kind, GRAY_ALPHA16 | GRAY_ALPHA_PRE16) {
            let start = col * self.count * 2;
            for (pair, v) in row[start..].chunks_exact_mut(2).zip(&values[..self.count]) {
                pair.copy_from_slice(&(*v as u16).to_be_bytes());
            }
            return true;
        }
        for (i, &value) in values[..self.count].iter().enumerate() {
            // The scale table is indexed by output position, even for a reordered 565 raster.
            let max = match self.kind {
                BITMASK if i == 3 => 1,
                8 if i == 1 => 63,
                8 | 9 => 31,
                _ => 255,
            };
            if value > max {
                return false;
            }
            row[col * self.count + i] = ((value * 255 + max / 2) / max) as u8;
        }
        true
    }
}
