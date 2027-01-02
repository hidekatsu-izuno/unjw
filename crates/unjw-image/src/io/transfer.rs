//! Read a Java transfer array into the encoder's existing scratch buffer.
//! Custom sample models expose logical components, not packed ARGB words.
use super::*;
use unjw::wasm::archive_runtime::image_storage::PNG_COMPONENTS;

#[derive(Clone, Copy)]
pub(super) enum Transfer {
    Packed,
    Gray8,
    Gray16,
    Rgb,
    Rgba,
}

impl Transfer {
    pub(super) fn decode(kind: i32) -> (i32, Self) {
        let transfer = match kind ^ PNG_COMPONENTS {
            5 => Self::Rgb,
            6 | 7 => Self::Rgba,
            10 => Self::Gray8,
            11 => Self::Gray16,
            _ => return (kind, Self::Packed),
        };
        (kind ^ PNG_COMPONENTS, transfer)
    }

    pub(super) fn packed(self) -> bool {
        matches!(self, Self::Packed)
    }

    pub(super) fn channels(self) -> u32 {
        match self {
            Self::Rgb => 3,
            Self::Rgba => 4,
            _ => 1,
        }
    }

    pub(super) fn read<T>(
        self,
        c: &mut Caller<'_, T>,
        pixels: GuestArray,
        offset: u32,
        out: &mut [i32],
    ) -> Result<()> {
        let count = out.len();
        match self {
            Self::Packed => return pixels.copy_i32_range_to_slice(c, offset, out),
            Self::Gray16 => {
                pixels.copy_i16_range_to_slice(
                    c,
                    offset,
                    &mut bytemuck::cast_slice_mut(out)[..count],
                )?;
                for i in (0..count).rev() {
                    out[i] = i32::from(bytemuck::cast_slice::<i32, u16>(out)[i]);
                }
            }
            _ => {
                let n = self.channels();
                pixels.copy_i8_range_to_slice(
                    c,
                    offset * n,
                    &mut bytemuck::cast_slice_mut(out)[..count * n as usize],
                )?;
                // Backward expansion preserves the source bytes of earlier pixels.
                for i in (0..count).rev() {
                    let p = &bytemuck::cast_slice::<i32, u8>(out)[i * n as usize..];
                    out[i] = match n {
                        1 => i32::from(p[0]),
                        3 => i32::from_be_bytes([255, p[0], p[1], p[2]]),
                        _ => i32::from_be_bytes([p[3], p[0], p[1], p[2]]),
                    };
                }
            }
        }
        Ok(())
    }
}
