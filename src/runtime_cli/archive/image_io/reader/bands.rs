//! Select image samples before conversion, preserving unselected destination bits.
use super::*;
use png::ColorType;

pub(super) struct Mapping {
    depth: png::BitDepth,
    truncate: bool,
    input: usize,
    count: usize,
    source: [usize; 4],
    output: [(u32, u32); 4],
    key: Option<[u32; 3]>,
}

fn indices(list: &[i32], limit: usize) -> Result<([usize; 4], usize), i32> {
    let mut order = [0, 1, 2, 3];
    if list[0] == -1 {
        return Ok((order, limit));
    }
    let n = list[0] as usize;
    if n > limit {
        return Err(-2);
    }
    for i in 0..n {
        let index = list[i + 1] as usize;
        if index >= limit {
            return Err(-2);
        }
        order[i] = index;
    }
    Ok((order, n))
}

pub(super) fn destination(
    options: &[i32; 14],
    extra: &[i32; 12],
    len: u32,
) -> Option<(usize, usize)> {
    let [.., stride, base] = *extra;
    if stride < options[10]
        || base < 0
        || i64::from(base) + i64::from(options[11] - 1) * i64::from(stride) + i64::from(options[10])
            > i64::from(len)
    {
        return None;
    }
    Some((base as usize, stride as usize))
}

impl Mapping {
    pub fn jpeg(channels: usize, kind: i32, extra: &[i32; 12]) -> Result<Self, i32> {
        if !matches!(channels, 1 | 3 | 4) {
            return Err(-1);
        }
        let layout = png_bands::channels(kind);
        let (source, count) = indices(&extra[..5], channels)?;
        let (_, n) = indices(&extra[5..10], layout.len())?;
        if count != n {
            return Err(-2);
        }
        if n == 0 {
            return Err(-4);
        }
        // ImageReader validates destination indices but copies its decoded
        // row in source order. The temporary raster must fit both sides.
        let row_channels = if extra[0] < 0 { layout.len() } else { count };
        if row_channels != channels || kind == 11 {
            return Err(-1);
        }
        if layout.len() != row_channels {
            return Err(-4);
        }
        let mut output = [(0, 0); 4];
        output[..count].copy_from_slice(layout);
        Ok(Self {
            depth: png::BitDepth::Eight,
            // JPEG copies bytes with Raster.setRect, keeping the low bits.
            truncate: true,
            input: 4,
            count,
            source,
            output,
            key: None,
        })
    }
    pub fn bmp(extra: &[i32; 12], existing: bool, full: bool) -> Result<Option<Self>, i32> {
        // The BMP reader enables selection only when both lists are present.
        // Full reads into a supplied raster copy the original bytes directly.
        if extra[0] < 0 || extra[5] < 0 || (existing && full) {
            return Ok(None);
        }
        let mut source = [0usize; 4];
        let mut output = [(0, 0); 4];
        let rgb = png_bands::channels(5);
        let count = if !existing {
            // A newly created raster takes its band offsets from the source
            // list. Its color model still requires all three components.
            let (indices, n) = indices(&extra[..5], 3).map_err(|_| -4)?;
            if n != 3 {
                return Err(-2);
            }
            source = indices;
            output[..3].copy_from_slice(rgb);
            n
        } else {
            // Partial copies address bytes in the on-disk BGR order.
            // Validate both lists before touching the destination. A bad
            // offset must not silently turn a partial copy into a full one.
            let (src, available) = indices(&extra[..5], 3)?;
            let (dst, n) = indices(&extra[5..10], 3)?;
            if n > available {
                return Err(-4);
            }
            for i in 0..n {
                source[i] = 2 - src[i];
                output[i] = rgb[2 - dst[i]];
            }
            n
        };
        Ok(Some(Self {
            depth: png::BitDepth::Eight,
            truncate: false,
            input: 4,
            count,
            source,
            output,
            key: None,
        }))
    }

    // A 24-bit BMP sample is already in the same 0x00RRGGBB representation
    // as the destination. Mapping::bmp has validated the three byte indices.
    pub fn transfer_bmp(&self, sample: i32, old: i32) -> i32 {
        let mut result = old as u32;
        for i in 0..self.count {
            let (shift, mask) = self.output[i];
            let byte = (sample as u32 >> (16 - 8 * self.source[i])) & mask;
            result = (result & !(mask << shift)) | (byte << shift);
        }
        result as i32
    }

    pub fn gray_input(&mut self, kind: i32) {
        let layout = png_bands::wide_channels(kind).unwrap_or_else(|| png_bands::channels(kind));
        self.input = layout.len().max(1);
        self.depth = if layout.first().is_some_and(|&(_, max)| max == 65535) {
            png::BitDepth::Sixteen
        } else {
            png::BitDepth::Eight
        };
    }

    pub fn tiff(layout_info: &tiff::Layout, kind: i32, extra: &[i32; 12]) -> Result<Self, i32> {
        let channels = layout_info.channels;
        // TIFFImageReader validates both lists against the advertised
        // image type before constructing a child of the actual raster.
        if !matches!(channels, 1..=4) {
            return Err(-1);
        }
        let (source, count) = indices(&extra[..5], channels)?;
        let (dest, n) = indices(&extra[5..10], channels)?;
        if n != count || count == 0 {
            return Err(-2);
        }
        let layout = png_bands::wide_channels(kind).unwrap_or_else(|| png_bands::channels(kind));
        let mut output = [(0, 0); 4];
        for i in 0..count {
            output[i] = *layout.get(dest[i]).ok_or(-4)?;
        }
        // The decoder returns interleaved RGBA including for RGB and gray.
        Ok(Self {
            depth: png::BitDepth::Eight,
            // TIFFJPEGDecompressor skips the TIFF sample depth conversion.
            truncate: layout_info.jpeg,
            input: 4,
            count,
            source,
            output,
            key: None,
        })
    }

    pub fn new(
        info: &png::Info<'_>,
        kind: i32,
        extra: &[i32; 12],
        legacy: bool,
    ) -> Result<Self, i32> {
        let input = info.color_type.samples();
        let layout = png_bands::wide_channels(kind).unwrap_or_else(|| png_bands::channels(kind));
        let depth = info.bit_depth;
        let mut key = None;
        if !legacy
            && matches!(info.color_type, ColorType::Grayscale | ColorType::Rgb)
            && layout.len() == input + 1
            && let Some(bytes) = info.trns.as_deref()
        {
            let mut values = [0; 3];
            for (i, value) in values.iter_mut().take(input).enumerate() {
                *value = if depth == png::BitDepth::Sixteen {
                    u16::from_be_bytes([
                        *bytes.get(2 * i).ok_or(-1)?,
                        *bytes.get(2 * i + 1).ok_or(-1)?,
                    ]) as u32
                } else {
                    *bytes.get(i).ok_or(-1)? as u32
                };
            }
            key = Some(values);
        }
        let (source, count) = indices(&extra[..5], input + usize::from(key.is_some()))?;
        let (dest, n) = indices(&extra[5..10], layout.len())?;
        if count != n {
            // An incompatible destination image is a read failure. Invalid
            // band lists supplied by the caller remain argument errors.
            return Err(if extra[0] == -1 && extra[5] == -1 { -1 } else { -2 });
        }
        // Packed pass rows reject an empty subset while creating a child raster.
        if count == 0 {
            return Err(if (depth as u8) < 8 { -1 } else { -2 });
        }
        // JDK 11+ indexes output sample sizes for every input component,
        // even if the requested child raster has fewer components.
        if !legacy && count < input {
            return Err(-1);
        }
        if extra[0] >= 0 && source[..count].iter().any(|&v| v >= input) {
            return Err(-1);
        }
        let mut output = [(0, 0); 4];
        for i in 0..count {
            output[i] = layout[dest[i]]
        }
        Ok(Self {
            depth,
            truncate: false,
            input,
            count,
            source,
            output,
            key,
        })
    }

    pub fn transfer(&self, row: &[u8], x: usize, old: i32) -> i32 {
        self.transfer_bits(row, x, old as u32 as u64) as i32
    }

    pub fn transfer_bits(&self, row: &[u8], x: usize, old: u64) -> u64 {
        let max = (1u32 << (self.depth as u8)) - 1;
        let mut result = old;
        let mut transparent = self.key.is_some();
        for i in 0..self.count {
            let (shift, mask) = self.output[i];
            let value = if i == self.input {
                if transparent { 0 } else { max.max(255) }
            } else {
                let index = x * self.input + self.source[i];
                let sample = match self.depth {
                    png::BitDepth::Eight => row[index] as u32,
                    png::BitDepth::Sixteen => {
                        u16::from_be_bytes([row[2 * index], row[2 * index + 1]]) as u32
                    }
                    depth => {
                        gray_png::Samples::row_sample(gray_png::Samples::kind(depth), row, index)
                            as u32
                    }
                };
                let value = if self.truncate || max == mask {
                    sample
                } else {
                    (sample * mask + max / 2) / max
                };
                if let Some(key) = self.key {
                    transparent &= key[i] == value;
                }
                value
            };
            result = (result & !(u64::from(mask) << shift)) | (u64::from(value & mask) << shift);
        }
        result
    }
}
