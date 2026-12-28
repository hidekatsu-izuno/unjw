//! Preserve grayscale precision and palette indices in PNG rasters.
use super::*;
use unjw::wasm::archive_runtime::image_storage::{
    GRAY_ALPHA8, GRAY_ALPHA16, GRAY_AUX8, GRAY_ALPHA_PRE8, GRAY_AUX16, GRAY_ALPHA_PRE16, RGB16, RGBA16, GRAY_INDEXED, GRAY2, GRAY4,
};

pub(super) static GRAYS: std::sync::LazyLock<[u8; 768]> =
    std::sync::LazyLock::new(|| std::array::from_fn(|i| (i / 3) as u8));

// BufferedImage.TYPE_BYTE_INDEXED uses a 6x6x6 cube followed by 40 grays.
// Generate the PLTE once on the host. No palette is embedded in application Wasm.
pub(super) static DEFAULT_PALETTE: std::sync::LazyLock<[u8; 768]> =
    std::sync::LazyLock::new(|| {
        let mut palette = [0; 768];
        for (i, rgb) in palette.chunks_exact_mut(3).enumerate() {
            if i < 216 {
                rgb.copy_from_slice(&[
                    (i / 36 * 51) as u8,
                    (i / 6 % 6 * 51) as u8,
                    (i % 6 * 51) as u8,
                ]);
            } else {
                rgb.fill(((i - 216 + 3) * 6) as u8);
            }
        }
        palette
    });

// PNG tRNS stores the transparent sample at the source bit depth.
// Keep the source depth for packed 1/2/4-bit rows.
#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub kind: i32,
    key: Option<(i32, i32)>,
}

impl Layout {
    pub fn use_key(legacy: bool, target: i32) -> bool {
        !legacy && matches!(target, 0 | GRAY_ALPHA8 | GRAY_ALPHA16)
    }

    pub fn accepts(self, target: i32) -> bool {
        match self.kind {
            GRAY_ALPHA8 | GRAY_ALPHA16 => matches!(target, GRAY_ALPHA8 | GRAY_ALPHA16),
            _ => matches!(target, 10..=15 | GRAY_INDEXED),
        }
    }

    pub fn sample(self, row: &[u8], x: usize, target: i32) -> i32 {
        if let Some((source, key)) = self.key {
            let sample = Samples::row_sample(source, row, x);
            let gray = Samples::scale(source, sample, target);
            let alpha = if sample == key {
                0
            } else if self.kind == GRAY_ALPHA16 {
                65535
            } else {
                255
            };
            return gray | (alpha << 16);
        }
        let value = match self.kind {
            GRAY_ALPHA8 | GRAY_AUX8 | GRAY_ALPHA_PRE8 => i32::from(row[2 * x]) | (i32::from(row[2 * x + 1]) << 16),
            GRAY_ALPHA16 | GRAY_AUX16 | GRAY_ALPHA_PRE16 => {
                let [a, b, c, d] = row[4 * x..][..4] else {
                    unreachable!()
                };
                i32::from_be_bytes([c, d, a, b])
            }
            _ => return Samples::scale(self.kind, Samples::row_sample(self.kind, row, x), target),
        };
        if self.kind == target {
            return value;
        }
        let gray = Samples::scale(self.kind, value & 65535, target);
        let alpha = Samples::scale(self.kind, (value as u32 >> 16) as i32, target);
        gray | (alpha << 16)
    }
}

pub(super) struct Samples {
    pub width: i32,
    pub height: i32,
    pub layout: Layout,
    pub(super) data: Vec<u8>,
    stride: usize,
    pub colors: Vec<i32>,
}

impl Samples {
    // Unsigned, tightly packed TIFF samples use the same big-endian layout.
    pub fn single(width: i32, height: i32, kind: i32, data: Vec<u8>) -> Self {
        Self {
            width,
            height,
            layout: Layout { kind, key: None },
            colors: Vec::new(),
            data,
            stride: match kind {
                GRAY_ALPHA16 | GRAY_AUX16 | GRAY_ALPHA_PRE16 => width as usize * 4,
                RGB16 => width as usize * 6,
                RGBA16 => width as usize * 8,
                11 | GRAY_ALPHA8 | GRAY_AUX8 | GRAY_ALPHA_PRE8 => width as usize * 2,
                12 => (width as usize).div_ceil(8),
                GRAY2 => (width as usize).div_ceil(4),
                GRAY4 => (width as usize).div_ceil(2),
                _ => width as usize,
            },
        }
    }

    // A caller-provided raster already owns its color model. When creating
    // a new image, only send a separate palette for nonstandard colors.
    pub fn reader(
        bytes: &[u8],
        existing: bool,
        use_key: bool,
        custom: bool,
    ) -> Option<(png::Reader<std::io::Cursor<&[u8]>>, Layout, Vec<i32>)> {
        if !matches!(
            bytes.get(24..26),
            Some([1 | 2 | 4 | 8 | 16, 0] | [1 | 2 | 4 | 8, 3] | [8 | 16, 4])
        ) {
            return None;
        }
        let reader = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .ok()?;
        let info = reader.info();
        if !valid_size(info.width as i32, info.height as i32) || info.animation_control.is_some() {
            return None;
        }
        let mut kind = Self::kind(info.bit_depth);
        let mut key = None;
        let mut colors = Vec::new();
        if info.color_type == png::ColorType::Indexed {
            let palette = info.palette.as_deref()?;
            if info.bit_depth == png::BitDepth::Eight {
                kind = 13;
            }
            if !existing {
                let count = 1usize << (info.bit_depth as usize);
                let gray = palette.len() == 3 * count
                    && palette
                        .chunks_exact(3)
                        .enumerate()
                        .all(|(i, rgb)| rgb == [(255 * i / (count - 1)) as u8; 3]);
                if info.trns.is_none() && gray {
                    if kind == 13 {
                        kind = GRAY_INDEXED;
                    }
                } else if info.trns.is_some() || kind != 13 || palette != &DEFAULT_PALETTE[..] {
                    if !custom || palette.len() < 3 {
                        return None;
                    }
                    // PNGImageReader rounds the PLTE to a supported table size
                    // with zeroes, then repeats its final RGB up to bit depth.
                    let n = (palette.len() / 3).min(count);
                    let round = palette_entries(n);
                    let alpha = info.trns.as_deref().unwrap_or(&[]);
                    colors.reserve_exact(count);
                    for i in 0..count {
                        let p = i.min(round - 1);
                        let rgb = if p < n {
                            &palette[p * 3..p * 3 + 3]
                        } else {
                            &[0; 3]
                        };
                        colors.push(i32::from_be_bytes([
                            alpha.get(i).copied().unwrap_or(255),
                            rgb[0],
                            rgb[1],
                            rgb[2],
                        ]));
                    }
                }
            }
        } else if info.color_type == png::ColorType::GrayscaleAlpha
            || (use_key && info.trns.is_some())
        {
            if info.color_type == png::ColorType::Grayscale {
                let value = match info.trns.as_deref()? {
                    [v] => i32::from(*v),
                    [hi, lo] => i32::from(u16::from_be_bytes([*hi, *lo])),
                    _ => return None,
                };
                key = Some((kind, value));
            }
            kind = if kind == 11 {
                GRAY_ALPHA16
            } else {
                GRAY_ALPHA8
            };
        }
        Some((reader, Layout { kind, key }, colors))
    }
    pub fn decode(bytes: &[u8], existing: bool, use_key: bool, custom: bool) -> Option<Self> {
        let (mut reader, layout, colors) = Self::reader(bytes, existing, use_key, custom)?;
        let (width, height) = (reader.info().width as i32, reader.info().height as i32);
        let mut data = vec![0; reader.output_buffer_size()?];
        let frame = reader.next_frame(&mut data).ok()?;
        Some(Self {
            width,
            height,
            layout,
            data,
            stride: frame.line_size,
            colors,
        })
    }
    pub fn kind(depth: png::BitDepth) -> i32 {
        match depth {
            png::BitDepth::One => 12,
            png::BitDepth::Two => GRAY2,
            png::BitDepth::Four => GRAY4,
            png::BitDepth::Eight => 10,
            png::BitDepth::Sixteen => 11,
        }
    }
    pub fn sample(&self, x: usize, y: usize) -> i32 {
        self.scaled_sample(x, y, self.layout.kind)
    }
    pub fn row_sample(kind: i32, row: &[u8], x: usize) -> i32 {
        match kind {
            12 => i32::from((row[x / 8] >> (7 - x % 8)) & 1),
            GRAY2 => i32::from((row[x / 4] >> (6 - 2 * (x % 4))) & 3),
            GRAY4 => i32::from((row[x / 2] >> (4 - 4 * (x % 2))) & 15),
            10 | 13 | GRAY_INDEXED => i32::from(row[x]),
            _ => i32::from(u16::from_be_bytes([row[2 * x], row[2 * x + 1]])),
        }
    }
    pub fn scaled_sample(&self, x: usize, y: usize, target: i32) -> i32 {
        self.layout.sample(&self.data[y * self.stride..], x, target)
    }
    pub fn scale(kind: i32, value: i32, target: i32) -> i32 {
        if kind == target {
            return value;
        }
        let max = |kind| match kind {
            11 | GRAY_ALPHA16 | GRAY_AUX16 | GRAY_ALPHA_PRE16 => 65535u32,
            12 => 1,
            GRAY2 => 3,
            GRAY4 => 15,
            _ => 255,
        };
        let from = max(kind);
        ((value as u32 * max(target) + from / 2) / from) as i32
    }
    pub fn wide_sample(&self, index: usize) -> u64 {
        let bytes = if self.layout.kind == RGB16 { 6 } else { 8 };
        self.data[index * bytes..][..bytes].chunks_exact(2).enumerate().fold(0, |pixel, (i, b)| {
            pixel | (u64::from(u16::from_be_bytes([b[0], b[1]])) << (16 * i))
        })
    }

    pub fn into_guest<T>(
        self,
        c: &mut Caller<'_, T>,
        template: GuestArray,
    ) -> Result<(GuestArray, i32, i32, i32)> {
        let ty = template.ty(&*c)?;
        let pre = ArrayRefPre::new(&mut *c, ty);
        let count = (self.width * self.height) as usize;
        let wide = matches!(self.layout.kind, RGB16 | RGBA16);
        let result = ArrayRef::new(&mut *c, &pre, &Val::I32(0), (count << usize::from(wide)) as u32)?;
        let mut packed = [0i32; 4096];
        if wide {
            for start in (0..count).step_by(packed.len() / 2) {
                let n = (packed.len() / 2).min(count - start);
                for (i, pair) in packed[..2 * n].chunks_exact_mut(2).enumerate() {
                    let pixel = self.wide_sample(start + i);
                    pair.copy_from_slice(&[pixel as i32, (pixel >> 32) as i32]);
                }
                result.copy_i32_range_from_slice(&mut *c, (2 * start) as u32, &packed[..2 * n])?;
            }
            return Ok((result, self.width, self.height, self.layout.kind));
        }
        for start in (0..count).step_by(packed.len()) {
            let n = packed.len().min(count - start);
            for (index, px) in packed[..n].iter_mut().enumerate() {
                let i = start + index;
                *px = self.sample(i % self.width as usize, i / self.width as usize);
            }
            result.copy_i32_range_from_slice(&mut *c, start as u32, &packed[..n])?;
        }
        Ok((result, self.width, self.height, self.layout.kind))
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ImagePngSamples.name(),
        |c: Caller<'_, T>,
         pixels: GuestArray,
         width: i32,
         height: i32,
         kind: i32,
         stride: i32,
         base: i32,
         options: Option<GuestArray>,
         template: GuestArray,
         palette: Option<GuestArray>| {
            encode(
                c, pixels, width, height, kind, stride, base, options, template, palette, None,
            )
        },
    )?;
    linker.func_wrap(MODULE, Import::ImagePngSamplesText.name(), encode::<T>)?;
    Ok(())
}
fn encode<T>(
    mut c: Caller<'_, T>,
    pixels: GuestArray,
    width: i32,
    height: i32,
    kind: i32,
    stride: i32,
    base: i32,
    options: Option<GuestArray>,
    template: GuestArray,
    palette: Option<GuestArray>,
    text: Option<Rooted<ExternRef>>,
) -> Result<(GuestArray, i32)> {
    use unjw::wasm::archive_runtime::image_storage::{BITMASK, PNG_COMPONENTS, RGB8, XYZ_ALPHA8};
    let components = match kind ^ PNG_COMPONENTS {
        5 => 3,
        6 | 7 => 4,
        _ => 0,
    };
    // Use the equivalent packed sample layout for PNG only. The source
    // raster and TIFF ExtraSamples metadata remain unchanged.
    let (kind, implicit_bands) = match kind {
        // The auxiliary sample becomes unassociated alpha.
        GRAY_AUX8 => (GRAY_ALPHA8, 0),
        GRAY_AUX16 => (GRAY_ALPHA16, 0),
        // These need unpremultiplication even without setSourceBands.
        GRAY_ALPHA_PRE8 | GRAY_ALPHA_PRE16 => (kind, 2),
        // OpenJDK copies the raw components without an sRGB conversion.
        // The fourth CMYK sample therefore occupies the PNG alpha channel.
        CMYK8 => (6, 4),
        BITMASK => (kind, 4),
        _ if components != 0 => (kind ^ PNG_COMPONENTS, components),
        RGB8..=XYZ_ALPHA8 if (kind - RGB8) & 1 == 0 => (5, 3),
        RGB8..=XYZ_ALPHA8 => (6, 4),
        _ => (kind, 0),
    };
    let mut selection = None;
    if let Some(opts) = options
        && opts.len(&c)? >= 18
    {
        let mut bands = [0; 5];
        let len = (opts.len(&c)? as usize - 17).min(bands.len());
        opts.copy_i32_range_to_slice(&mut c, 17, &mut bands[..len])?;
        if bands[0] != (len - 1) as i32 {
            return Ok((template, -2));
        }
        selection = match png_bands::Selection::new(kind, &bands[1..len]) {
            Ok(value) => value,
            Err(status) => return Ok((template, status)),
        };
    }
    let wide = png_bands::wide_channels(kind);
    if selection.is_none() {
        let count = wide.map_or(implicit_bands, |layout| layout.len());
        if count != 0 {
            selection = png_bands::Selection::new(kind, &[0, 1, 2, 3][..count])
                .expect("identity selection");
        }
    }
    let words = if wide.is_some() { 2 } else { 1 };
    let depth = match kind {
        _ if wide.is_some() => png::BitDepth::Sixteen,
        1..=9 | BITMASK if selection.is_some() => png::BitDepth::Eight,
        12 => png::BitDepth::One,
        GRAY2 => png::BitDepth::Two,
        GRAY4 => png::BitDepth::Four,
        10 | 13 | GRAY_INDEXED | GRAY_ALPHA8 | GRAY_ALPHA_PRE8 => png::BitDepth::Eight,
        11 | GRAY_ALPHA16 | GRAY_ALPHA_PRE16 => png::BitDepth::Sixteen,
        _ => return Ok((template, -1)),
    };
    let available = if components == 0 {
        i64::from(pixels.len(&c)?) / words as i64
    } else {
        i64::from(pixels.len(&c)?) / components as i64
    };
    if !valid_size(width, height)
        || stride < width
        || base < 0
        || i64::from(base) + i64::from(height - 1) * i64::from(stride) + i64::from(width)
            > available
    {
        return Ok((template, -1));
    }
    let mut params = [0, 0, width, height, 1, 1, 0, 0];
    if let Some(opts) = options {
        opts.copy_i32_range_to_slice(&mut c, 3, &mut params)?;
    }
    let [x, y, w, h, dx, dy, ox, oy] = params;
    let (Some((x, w)), Some((y, h))) =
        (samples(x, w, width, ox, dx), samples(y, h, height, oy, dy))
    else {
        return Ok((template, -1));
    };
    let bits = depth as usize;
    let mut density = [0; 3];
    let mut settings = [75, 0, 0, 0, 0, 3];
    if let Some(opts) = options {
        opts.copy_i32_range_to_slice(&mut c, 0, &mut density)?;
        opts.copy_i32_range_to_slice(&mut c, 11, &mut settings)?;
    }
    let mut colors = indexed::colors(&mut c, palette)?;
    if !colors.is_empty()
        && (!matches!(kind, 12 | 13 | GRAY2 | GRAY4) || colors.len() > (1 << bits))
    {
        return Ok((template, -1));
    }
    let order = transparency_order(&mut colors);
    let output = png_output::Output {
        key: png_output::color_key(settings[1], settings[3], settings[4]),
        dimensions: png_output::dimensions(density),
        width: w as usize,
        height: h as usize,
        depth,
        color: if let Some(ref bands) = selection {
            bands.color()
        } else if kind == 13 || !colors.is_empty() {
            png::ColorType::Indexed
        } else if matches!(kind, GRAY_ALPHA8 | GRAY_ALPHA16) {
            png::ColorType::GrayscaleAlpha
        } else {
            png::ColorType::Grayscale
        },
        interlaced: settings[2] != 0,
        compression: settings[5],
        quality: settings[0],
    };
    let mut chunk = [0i32; 4096];
    let mut invalid = false;
    let text = png_text::for_output(&mut c, text)?;
    let bytes = output.encode(&colors, text.as_ref(), |x0, j, pass_step, ncols, row| {
        let step = if ncols == 1 {
            1
        } else {
            dx as usize * pass_step
        };
        let capacity = 1 + (chunk.len() / words - 1) / step;
        let start = base as usize
            + (y as usize + j * dy as usize) * stride as usize
            + x as usize
            + x0 * dx as usize;
        for first in (0..ncols).step_by(capacity) {
            let n = capacity.min(ncols - first);
            let span = (n - 1) * step + 1;
            let offset = start + first * step;
            if components != 0 {
                // Preserve association until after setSourceBands selects
                // the child raster. Its final band supplies the divisor.
                let raw: &mut [u8] = bytemuck::cast_slice_mut(&mut chunk);
                let data = &mut raw[..span * components];
                pixels.copy_i8_range_to_slice(&mut c, (offset * components) as u32, data)?;
                let bands = selection.as_ref().expect("component raster bands");
                for (i, p) in data.chunks_exact(components).step_by(step).enumerate() {
                    let pixel = i32::from_be_bytes([p.get(3).copied().unwrap_or(255), p[0], p[1], p[2]]);
                    if !bands.write(pixel, first + i, row) {
                        invalid = true;
                        return Ok(());
                    }
                }
                continue;
            }
            pixels.copy_i32_range_to_slice(
                &mut c,
                (offset * words) as u32,
                &mut chunk[..span * words],
            )?;
            if words == 2 {
                let bands = selection.as_ref().expect("wide raster bands");
                for (i, pair) in chunk[..span * 2].chunks_exact(2).step_by(step).enumerate() {
                    bands.write_wide(pair, first + i, row);
                }
                continue;
            }
            if let Some(ref map) = order {
                // Remap only sampled indices in the scratch buffer. The guest
                // raster and its color model remain unchanged across writes.
                for pixel in chunk[..span].iter_mut().step_by(step) {
                    *pixel = i32::from(map[*pixel as u8 as usize]);
                }
            }
            for (i, &value) in chunk[..span].iter().step_by(step).enumerate() {
                let col = first + i;
                if let Some(ref bands) = selection {
                    if !bands.write(value, col, row) {
                        invalid = true;
                        return Ok(());
                    }
                    continue;
                }
                if kind == GRAY_ALPHA8 {
                    row[2 * col] = value as u8;
                    row[2 * col + 1] = (value >> 16) as u8;
                    continue;
                }
                if kind == GRAY_ALPHA16 {
                    row[4 * col..4 * col + 4].copy_from_slice(&value.rotate_left(16).to_be_bytes());
                    continue;
                }
                match bits {
                    16 => row[2 * col..2 * col + 2].copy_from_slice(&(value as u16).to_be_bytes()),
                    8 => row[col] = value as u8,
                    _ => {
                        let bit = col * bits;
                        row[bit / 8] |= (value as u8 & ((1 << bits) - 1)) << (8 - bits - bit % 8);
                    }
                }
            }
        }
        Ok(())
    })?;
    if invalid {
        return Ok((template, -2));
    }
    Ok((bytes_array(&mut c, &template, &bytes)?, 1))
}

// PNGImageReader pads PLTE to the next supported palette size with black.
pub(super) fn palette_entries(n: usize) -> usize {
    match n {
        1..=2 => 2,
        3..=4 => 4,
        5..=16 => 16,
        _ => 256,
    }
}

// OpenJDK emits non-opaque entries first so tRNS ends at the last
// non-opaque index. Preserve relative order within both groups.
fn transparency_order(colors: &mut [i32]) -> Option<[u8; 256]> {
    let opaque = |argb: i32| argb as u32 >> 24 == 255;
    if !colors
        .windows(2)
        .any(|pair| opaque(pair[0]) && !opaque(pair[1]))
    {
        return None;
    }
    let mut order = std::array::from_fn(|i| i as u8);
    let mut sorted = [0; 256];
    let mut next = [0, colors.iter().filter(|&&c| !opaque(c)).count()];
    for (i, &color) in colors.iter().enumerate() {
        let slot = &mut next[usize::from(opaque(color))];
        sorted[*slot] = color;
        order[i] = *slot as u8;
        *slot += 1;
    }
    colors.copy_from_slice(&sorted[..colors.len()]);
    Some(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_rows_skip_padding_and_rescale_before_transfer() {
        let mut file = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut file, 9, 2);
            encoder.set_color(png::ColorType::Grayscale);
            encoder.set_depth(png::BitDepth::One);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&[0, 0xff, 0x80, 0]).unwrap();
        }
        let gray = Samples::decode(&file, false, true, true).unwrap();
        assert_eq!(gray.sample(8, 0), 1);
        assert_eq!(gray.sample(8, 1), 0);
        assert_eq!(gray.scaled_sample(0, 1, 10), 255);
        assert_eq!(gray.scaled_sample(0, 1, 11), 65535);
        assert!(Samples::decode(&file[..file.len() / 2], false, true, true).is_none());
    }

    #[test]
    fn round_short_samples_to_nearest_destination_level() {
        let gray = Samples {
            width: 4,
            height: 1,
            layout: Layout {
                kind: 11,
                key: None,
            },
            stride: 8,
            colors: Vec::new(),
            data: vec![0, 128, 0, 129, 127, 255, 128, 0],
        };
        assert_eq!(gray.scaled_sample(0, 0, 10), 0);
        assert_eq!(gray.scaled_sample(1, 0, 10), 1);
        assert_eq!(gray.scaled_sample(2, 0, 12), 0);
        assert_eq!(gray.scaled_sample(3, 0, 12), 1);
    }
}
