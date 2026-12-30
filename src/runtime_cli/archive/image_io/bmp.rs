//! Borrow uncompressed Windows BMP rows or stream RLE commands. Keep palette indices and packed RGB
//! samples intact, even for regions that cover only a fraction of the file.
mod rle;
use super::*;
use unjw::wasm::archive_runtime::image_storage::GRAY4;

pub(super) use unjw::wasm::archive_runtime::image_storage::PROFILE_EOF;

pub(super) struct Raster<'a> {
    pixels: &'a [u8],
    decoder: Option<rle::Decoder<'a>>,
    stride: usize,
    bottom_up: bool,
    pub width: i32,
    pub height: i32,
    pub kind: i32,
    pub profile_flags: i32,
    profile: Option<&'a [u8]>,
    pub colors: Vec<i32>,
}

// OpenJDK checks numeric profile types 3 and 4 after consuming the
// palette. Its skip is relative to this position, including any padding.
// Check the range without allocating the declared size or opening a path.
pub(super) fn profile_eof(bytes: &[u8]) -> bool {
    if bytes.len() < 138 || !bytes.starts_with(b"BM") {
        return false;
    }
    let word = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
    if word(14) != 124 || !matches!(word(70), 3 | 4) {
        return false;
    }
    let after_palette = 138 + (word(10).saturating_sub(138) & !3);
    let skip = (word(126) as i32).saturating_sub(124).max(0);
    let size = word(130) as i32;
    size > 0 && u64::from(after_palette) + skip as u64 + size as u64 > bytes.len() as u64
}

// BI_JPEG and BI_PNG contain a complete, independently oriented image.
// Accept a single matching payload. Never dispatch back into the BMP decoder.
pub(super) fn embedded(bytes: &[u8]) -> Option<(ImageFormat, std::ops::Range<usize>)> {
    let header = bytes.get(..54)?;
    let word = |i: usize| u32::from_le_bytes(header[i..i + 4].try_into().unwrap());
    let format = match word(30) {
        4 => ImageFormat::Jpeg,
        5 => ImageFormat::Png,
        _ => return None,
    };
    let dib = word(14) as usize;
    let start = word(10) as usize;
    if !matches!(dib, 40 | 52 | 56 | 108 | 124) || start < 14 + dib || header[26..28] != [1, 0] {
        return None;
    }
    let range = start..start.checked_add(word(34) as usize)?;
    let payload = bytes.get(range.clone())?;
    let width = word(18) as i32;
    let height = (word(22) as i32).checked_abs()?;
    if !valid_size(width, height)
        || ImageFormat::from_magic(payload) != format
        || get_image_dimensions(payload).ok()? != (width, height)
    {
        return None;
    }
    Some((format, range))
}

impl<'a> Raster<'a> {
    pub fn open(bytes: &'a [u8]) -> Option<Self> {
        let header = bytes.get(..26)?;
        if &header[..2] != b"BM" {
            return None;
        }
        let dib = u32::from_le_bytes(header[14..18].try_into().unwrap()) as usize;
        if !matches!(dib, 12 | 40 | 52 | 56 | 108 | 124) {
            return None;
        }
        let offset = u32::from_le_bytes(header[10..14].try_into().unwrap()) as usize;
        let info = bytes.get(14 + dib..offset)?;
        let header = bytes.get(..offset)?;
        let word = |i: usize| u32::from_le_bytes(header[i..i + 4].try_into().unwrap());
        let short = |i: usize| u16::from_le_bytes(header[i..i + 2].try_into().unwrap());
        let core = dib == 12;
        if short(if core { 22 } else { 26 }) != 1 {
            return None;
        }
        // OpenJDK treats the Windows LINK and MBED signatures as sRGB.
        // Numeric 3 uses the same default when linked profiles are disabled.
        // A V5 numeric profile is relative to the end of the palette,
        // as in profile_eof. Never interpret linked names as host paths.
        let embedded = dib == 124 && word(70) == 4 && short(28) > 8;
        if dib >= 108 && !embedded
            && !matches!(
                word(70),
                0..=3 | 0x73524742 | 0x57696e20 | 0x4c494e4b | 0x4d424544
            )
        {
            return None;
        }
        let (width, rows, depth, compression) = if core {
            (
                i32::from(short(18)),
                i32::from(short(20)),
                short(24) as usize,
                0,
            )
        } else {
            (
                word(18) as i32,
                word(22) as i32,
                short(28) as usize,
                word(30),
            )
        };
        if core && !matches!(depth, 1 | 4 | 8 | 24) {
            return None;
        }
        let mut profile = None;
        use unjw::wasm::archive_runtime::image_storage::{BMP_LINEAR, BMP_LUT};
        let mut profile_flags = 0;
        if embedded {
            profile_flags = BMP_LINEAR;
            let start = 138 + (offset.saturating_sub(138) & !3);
            let skip = (word(126) as i32).saturating_sub(124).max(0) as usize;
            let data = bytes.get(start.checked_add(skip)?..)?.get(..word(130) as usize)?;
            if !icc::linear_rgb(data) {
                if matches!(convert::profile::bmp_transform(data)?, convert::profile::Profile::Tables(_)) {
                    profile_flags |= BMP_LUT;
                }
                profile = Some(data);
            }
        }
        let alpha = if dib >= 56 { word(66) } else { 0 };
        let height = rows.checked_abs()?;
        if !valid_size(width, height) {
            return None;
        }
        let mut table = Vec::new();
        let kind = match (depth, compression) {
            (1 | 4 | 8, 0) | (4, 2) | (8, 1) => {
                let entry = if core { 3 } else { 4 };
                let capacity = 1usize << depth;
                let colors = if core || word(46) == 0 {
                    (info.len() / entry).min(capacity)
                } else {
                    word(46) as usize
                };
                if colors == 0 || colors > capacity {
                    return None;
                }
                let palette = info.get(..entry * colors)?.chunks_exact(entry);
                let standard_gray = colors == capacity
                    && palette
                        .clone()
                        .enumerate()
                        .all(|(i, rgb)| rgb[..3] == [(255 * i / (colors - 1)) as u8; 3]);
                let standard_cube = colors == 256
                    && palette
                        .clone()
                        .zip(gray_png::DEFAULT_PALETTE.chunks_exact(3))
                        .all(|(bgr, rgb)| bgr[..3] == [rgb[2], rgb[1], rgb[0]]);
                if !standard_gray && !standard_cube {
                    // RGBQUAD's reserved byte is not an alpha channel.
                    table.extend(palette.map(|v| i32::from_be_bytes([255, v[2], v[1], v[0]])));
                }
                match depth {
                    1 => 12,
                    4 => GRAY4,
                    8 if standard_gray => 10,
                    _ => 13,
                }
            }
            (16, 0) => 9,
            (24, 0) => 5,
            (32, 0) if alpha == 0 => 1,
            (32, 0) if alpha == 0xff000000 => 2,
            (16 | 32, 3) => {
                header.get(..66)?;
                match (depth, word(54), word(58), word(62), alpha) {
                    (16, 0x7c00, 0x03e0, 31, 0) => 9,
                    (16, 0xf800, 0x07e0, 31, 0) => 8,
                    (32, 0xff0000, 0xff00, 255, 0) => 1,
                    (32, 0xff0000, 0xff00, 255, 0xff000000) => 2,
                    (32, 255, 0xff00, 0xff0000, 0) => 4,
                    _ => return None,
                }
            }
            _ => return None,
        };
        let stride = (width as usize).checked_mul(depth)?.div_ceil(32) * 4;
        let data = bytes.get(offset..)?;
        let (pixels, decoder) = if matches!(compression, 1 | 2) {
            let size = word(34) as usize;
            let data = if size == 0 { data } else { data.get(..size)? };
            (
                &[][..],
                Some(rle::Decoder::new(data, width as usize, depth == 4)),
            )
        } else {
            (data.get(..stride.checked_mul(height as usize)?)?, None)
        };
        Some(Self {
            pixels,
            colors: table,
            profile_flags,
            profile,
            decoder,
            stride,
            bottom_up: rows > 0,
            width,
            height,
            kind,
        })
    }

    // Direct color never has an index palette. Reuse that result slot to
    // transport the profile once, independently of the number of pixels.
    pub fn metadata<T>(&self, c: &mut Caller<'_, T>, template: GuestArray, out: &mut indexed::Output) -> Result<()> {
        let Some(data) = self.profile else { return out.set(c, template, &self.colors) };
        out.profile(c, template, data)
    }

    // A new raster is built with a subset sample model only when both
    // lists are present. Its masks must still fit the original color model.
    pub fn check_bands(&self, extra: &[i32; 12]) -> std::result::Result<(), i32> {
        if extra[0] < 0 || extra[5] < 0 || self.kind == 5 {
            // The byte-interleaved 24-bit case has its own BGR mapping.
            return Ok(());
        }
        let n = extra[0] as usize;
        if self.packed() {
            // MultiPixelPackedSampleModel checks the length only.
            return if n == 1 { Ok(()) } else { Err(-5) };
        }
        if matches!(self.kind, 10 | 13) {
            return match n {
                0 => Err(-2),
                1 if extra[1] == 0 => Ok(()),
                _ => Err(-4),
            };
        }
        let bands = if self.kind == 2 { 4 } else { 3 };
        if n > bands {
            return Err(-5);
        }
        let selected = &extra[1..1 + n];
        if selected.iter().any(|&i| i as usize >= bands) {
            return Err(-4);
        }
        if n != bands || !selected.iter().copied().eq(0..bands as i32) {
            return Err(-2);
        }
        Ok(())
    }

    pub fn packed(&self) -> bool {
        matches!(self.kind, 12 | GRAY4)
    }

    pub fn reverse(&self) -> bool {
        self.bottom_up && self.decoder.is_some()
    }

    pub fn prepare(&mut self, y: usize) -> Option<bool> {
        let Some(decoder) = &mut self.decoder else {
            return Some(true);
        };
        decoder.row(if self.bottom_up {
            self.height as usize - 1 - y
        } else {
            y
        })
    }

    pub fn sample(&self, x: usize, y: usize) -> i32 {
        if let Some(decoder) = &self.decoder {
            return i32::from(decoder.line[x]);
        }
        let y = if self.bottom_up {
            self.height as usize - 1 - y
        } else {
            y
        };
        let row = &self.pixels[y * self.stride..];
        match self.kind {
            1 | 2 | 4 => i32::from_le_bytes(row[4 * x..4 * x + 4].try_into().unwrap()),
            5 => i32::from_le_bytes([row[3 * x], row[3 * x + 1], row[3 * x + 2], 0]),
            8 | 9 => i32::from(u16::from_le_bytes([row[2 * x], row[2 * x + 1]])),
            _ => gray_png::Samples::row_sample(self.kind, row, x),
        }
    }

    pub fn into_guest<T>(
        mut self,
        c: &mut Caller<'_, T>,
        template: GuestArray,
    ) -> Result<(GuestArray, i32, i32, i32)> {
        let ty = template.ty(&*c)?;
        let pre = ArrayRefPre::new(&mut *c, ty);
        let result = ArrayRef::new(
            &mut *c,
            &pre,
            &Val::I32(0),
            (self.width * self.height) as u32,
        )?;
        let mut chunk = [0; 4096];
        let width = self.width as usize;
        for i in 0..self.height as usize {
            let y = if self.reverse() {
                self.height as usize - 1 - i
            } else {
                i
            };
            match self.prepare(y) {
                None => return Ok((template, 0, 0, -1)),
                Some(false) => continue,
                Some(true) => {}
            }
            for x in (0..width).step_by(chunk.len()) {
                let n = chunk.len().min(width - x);
                for (i, value) in chunk[..n].iter_mut().enumerate() {
                    *value = self.sample(x + i, y);
                }
                result.copy_i32_range_from_slice(&mut *c, (y * width + x) as u32, &chunk[..n])?;
            }
        }
        Ok((result, self.width, self.height, self.kind | self.profile_flags))
    }
}

pub(super) struct Output {
    pub kind: i32,
    pub width: i32,
    pub height: i32,
    pub top_down: bool,
    pub base: i32,
    pub stride: i32,
    pub dx: i32,
    pub dy: i32,
}

impl Output {
    // The caller has clipped and validated the input view. Transfer samples
    // directly into their final rows, including the padding between scanlines.
    pub fn encode<T>(
        &self,
        c: &mut Caller<'_, T>,
        pixels: GuestArray,
        transfer: Transfer,
        palette: &[i32],
    ) -> Result<Vec<u8>> {
        use unjw::wasm::archive_runtime::image_storage::{GRAY_INDEXED, GRAY2};
        let kind = self.kind;
        let (depth, entries): (usize, usize) = match kind {
            12 => (1, 2),
            GRAY2 => (4, 4),
            GRAY4 => (4, 16),
            10 | 13 | GRAY_INDEXED => (8, 256),
            8 => (16, 3),
            9 => (16, 0),
            _ => (24, 0),
        };
        let entries = if palette.is_empty() {
            entries
        } else {
            palette.len()
        };
        // biClrUsed = 0 means a full palette for indexed BMPs. A short
        // palette needs an explicit count so pixels are not read as colors.
        let used = if depth <= 8 && entries < (1 << depth) {
            entries as i32
        } else {
            0
        };
        let offset = 54 + entries * 4;
        let width = self.width as usize;
        let stride = (width * depth).div_ceil(32) * 4;
        let size = stride * self.height as usize;
        let mut out = vec![0; offset + size];
        out[..2].copy_from_slice(b"BM");
        let rows = if self.top_down {
            -self.height
        } else {
            self.height
        };
        for (pos, value) in [
            (2, (offset + size) as i32),
            (10, offset as i32),
            (14, 40),
            (18, self.width),
            (22, rows),
            (26, 1 | ((depth as i32) << 16)),
            (30, if kind == 8 { 3 } else { 0 }),
            (34, size as i32),
            (46, used),
            (50, entries as i32),
        ] {
            out[pos..pos + 4].copy_from_slice(&value.to_le_bytes());
        }
        if kind == 8 {
            for (dst, mask) in out[54..offset]
                .chunks_exact_mut(4)
                .zip([0xf800u32, 0x07e0, 31])
            {
                dst.copy_from_slice(&mask.to_le_bytes());
            }
        } else {
            for (i, dst) in out[54..offset].chunks_exact_mut(4).enumerate() {
                let [r, g, b] = if let Some(&color) = palette.get(i) {
                    let [_, r, g, b] = color.to_be_bytes();
                    [r, g, b]
                } else if kind == 13 {
                    gray_png::DEFAULT_PALETTE[3 * i..3 * i + 3]
                        .try_into()
                        .unwrap()
                } else {
                    [(255 * i / (entries - 1)) as u8; 3]
                };
                dst.copy_from_slice(&[b, g, r, 255]);
            }
        }
        let mut samples = [0i32; 4096];
        let step = self.dx as usize;
        let count = 1 + (samples.len() - 1) / step;
        for (y, row) in out[offset..].chunks_exact_mut(stride).enumerate() {
            let y = if self.top_down {
                y as i32
            } else {
                self.height - 1 - y as i32
            };
            let base = self.base + y * self.dy * self.stride;
            for first in (0..width).step_by(count) {
                let span = 1 + ((width - first).min(count) - 1) * step;
                transfer.read(
                    &mut *c,
                    pixels,
                    (base as usize + first * step) as u32,
                    &mut samples[..span],
                )?;
                for (i, &sample) in samples[..span].iter().step_by(step).enumerate() {
                    let x = first + i;
                    match depth {
                        1 => row[x / 8] |= (sample as u8 & 1) << (7 - x % 8),
                        4 => row[x / 2] |= (sample as u8 & 15) << (4 - 4 * (x % 2)),
                        8 => row[x] = sample as u8,
                        16 => row[2 * x..2 * x + 2].copy_from_slice(&(sample as u16).to_le_bytes()),
                        _ => {
                            let [b, g, r, _] = sample.to_le_bytes();
                            row[3 * x..3 * x + 3].copy_from_slice(&if kind == 4 {
                                [r, g, b]
                            } else {
                                [b, g, r]
                            });
                        }
                    }
                }
            }
        }
        Ok(out)
    }
}
