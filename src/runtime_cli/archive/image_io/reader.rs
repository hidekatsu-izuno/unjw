//! Explicit ImageReader instances retain compressed input until reset or
//! disposal. Bounds queries parse headers only. Each read owns its result.
use super::*;
mod adam7;
pub(super) use adam7::{full_samples, full_wide};
mod bands;
pub(super) mod gif_metadata;
use unjw::wasm::archive_runtime::image_storage::{
    BAND_OPTIONS, RGB16, RGBA16, GRAY_ALPHA16, PNG_HEADER, PNG_PIXELS_X, PNG_PIXELS_Y,
};
use std::sync::Arc;
use wasmtime::error::Context;

struct Source {
    data: Vec<u8>,
    frames: std::sync::OnceLock<Option<Vec<usize>>>,
    width: i32,
    height: i32,
    format: ImageFormat,
    tiff: bool,
    embedded: bool,
    java8: bool,
}
// An RGB color key adds ABGR to the destination choices from Java 11,
// even if no pixel matches it. Explicit RGBA always retains its alpha.
pub(super) fn png_default(color: u8, alpha: bool, legacy: bool) -> i32 {
    if color == 6 || (alpha && !legacy) {
        6
    } else {
        5
    }
}

impl Source {
    // Java 8 compares the layout and transparency of indexed color models.
    // Newer JDKs also compare palette entries. An explicit standard type
    // always supplies its own palette, even when Java 8 accepts a mismatch.
    fn sample_destination(&self, kind: i32, colors: &[i32], target: i32) -> Option<i32> {
        use unjw::wasm::archive_runtime::image_storage::GRAY_INDEXED;
        if target == 0 {
            return Some(kind);
        }
        if self.java8
            && matches!((kind, target), (12, 12) | (13 | GRAY_INDEXED, 13))
            && colors.iter().all(|&argb| argb >> 24 == -1)
        {
            return Some(target);
        }
        (kind == target && (self.tiff || colors.is_empty())).then_some(kind)
    }

    fn png_destination(
        &self,
        alpha: bool,
        existing: bool,
        target: i32,
    ) -> std::result::Result<i32, i32> {
        let color = self.data[25];
        let default = png_default(color, alpha, self.java8);
        if existing {
            // A supplied raster is checked by band count, whereas
            // setDestinationType must select one of the advertised types.
            return match target {
                1 | 4 | 5 | 8 | 9 if color == 2 => Ok(default),
                2 | 3 | 6 | 7 if default == 6 => Ok(default),
                // Incompatible destination images are I/O failures. Explicit
                // band selections are validated separately by the band mapper.
                _ => Err(-1),
            };
        }
        match target {
            0 => Ok(default),
            1 | 4 | 5 if color == 2 => Ok(target),
            2 if color == 6 => Ok(target),
            6 if default == 6 => Ok(target),
            _ => Err(-1),
        }
    }

    fn open(mut data: Vec<u8>, name: &str, java8: bool) -> Option<Self> {
        let format = ImageFormat::from_magic(&data);
        let tiff = name == "tiff";
        let mut embedded = false;
        let (name, format) = if name == "bmp"
            && format == ImageFormat::Bmp
            && let Some((inner, range)) = bmp::embedded(&data)
        {
            // Retain only the inner compressed bytes in the original allocation.
            data.truncate(range.end);
            data.drain(..range.start);
            embedded = true;
            (
                if inner == ImageFormat::Png {
                    "png"
                } else {
                    "jpeg"
                },
                inner,
            )
        } else {
            (name, format)
        };
        let (width, height) = match (name, format) {
            ("tiff", _) => tiff::dimensions(&data, 0)?,
            ("gif", ImageFormat::Gif) => gif_codec::dimensions(&data[..])?,
            ("bmp", ImageFormat::Bmp) => bmp::Raster::open(&data)
                .map(|r| (r.width, r.height))
                .or_else(|| get_image_dimensions(&data).ok())?,
            ("png", ImageFormat::Png)
            | ("wbmp", ImageFormat::Wbmp)
            | ("jpeg", ImageFormat::Jpeg) => get_image_dimensions(&data).ok()?,
            _ => return None,
        };
        valid_size(width, height).then_some(Self {
            data,
            frames: Default::default(),
            width,
            height,
            format,
            tiff,
            embedded,
            java8,
        })
    }
}

// Skip length-prefixed segments (including embedded thumbnails) and
// stuffed bytes in entropy data. Only a top-level SOI starts another image.
fn jpeg_frames(data: &[u8]) -> Option<Vec<usize>> {
    let mut offsets = Vec::new();
    let mut pos = 0;
    while let Some(delta) = data.get(pos..)?.iter().position(|&v| v == 0xff) {
        pos += delta + 1;
        while data.get(pos) == Some(&0xff) {
            pos += 1;
        }
        let marker = *data.get(pos)?;
        pos += 1;
        match marker {
            0xd8 => offsets.push(pos - 2),
            0x00 | 0x01 | 0xd0..=0xd7 => (),
            0xd9 => {
                let Some(next) = data.get(pos..)?.windows(2).position(|b| b == [0xff, 0xd8]) else {
                    break;
                };
                pos += next;
            }
            _ => {
                let len = usize::from(u16::from_be_bytes(data.get(pos..pos + 2)?.try_into().ok()?));
                if len < 2 {
                    return None;
                }
                pos += len;
            }
        }
    }
    Some(offsets)
}

impl Source {
    fn offsets(&self) -> Option<&[usize]> {
        self.frames
            .get_or_init(|| {
                if self.embedded {
                    return Some(vec![0]);
                }
                if self.tiff {
                    return tiff::pages(&self.data);
                }
                match self.format {
                    ImageFormat::Gif => gif_codec::frames(&self.data),
                    ImageFormat::Jpeg => jpeg_frames(&self.data),
                    _ => Some(vec![0]),
                }
            })
            .as_deref()
    }

    fn locate(&self, index: i32) -> Result<(usize, i32, i32), i32> {
        if index == 0 {
            return Ok((0, self.width, self.height));
        }
        let &offset = self.offsets().ok_or(-1)?.get(index as usize).ok_or(-3)?;
        let (w, h) = if self.tiff {
            tiff::dimensions(&self.data, offset)
        } else if self.format == ImageFormat::Gif {
            gif_codec::frame(&self.data, offset).and_then(gif_codec::dimensions)
        } else {
            get_image_dimensions(&self.data[offset..]).ok()
        }
        .ok_or(-1)?;
        if !valid_size(w, h) {
            return Err(-1);
        }
        Ok((offset, w, h))
    }
}

struct Axis {
    start: usize,
    step: usize,
    count: usize,
    dst: usize,
}
impl Axis {
    fn block_window(&mut self, block: usize, size: i32) -> std::ops::Range<usize> {
        let low = self.start / block * block;
        let last = self.start + self.count.saturating_sub(1) * self.step;
        self.start -= low;
        low..((last / block + 1) * block).min(size as usize)
    }

    // The TIFF reader projects each selected tile or strip onto the
    // destination, clipping against the raster bounds. A larger supplied
    // destination may therefore receive extra samples from the same block.
    fn cover_blocks(&mut self, block: usize, size: usize, limit: usize, offset: i32) {
        let low = self.start / block * block;
        let last = self.start + (self.count - 1) * self.step;
        let high = ((last / block + 1) * block).min(size);
        let first = self.start - (self.start - low) / self.step * self.step;
        let target = i64::from(offset) - ((self.start - first) / self.step) as i64;
        let skip = (-target).max(0) as usize;
        self.dst = target.max(0) as usize;
        self.count = (high - first)
            .div_ceil(self.step)
            .saturating_sub(skip)
            .min(limit.saturating_sub(self.dst));
        if self.count > 0 {
            self.start = first + skip * self.step;
        }
    }

    fn new(size: i32, options: &[i32], axis: usize, existing: bool) -> Option<Self> {
        let step = options[4 + axis];
        let (start, count) = samples(
            options[axis],
            options[2 + axis],
            size,
            options[6 + axis],
            step,
        )?;
        let dest = options[8 + axis];
        let skip = dest.saturating_neg().max(0);
        let dst = dest.max(0);
        let mut count = count - skip;
        if existing {
            count = count.min(options[10 + axis] - dst);
        }
        if count <= 0 {
            return None;
        }
        Some(Self {
            start: (start + skip * step) as usize,
            step: step as usize,
            count: count as usize,
            dst: dst as usize,
        })
    }
}
type ResultImage = (GuestArray, i32, i32, i32, i32, i32);
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    gif_metadata::link(linker)?;
    linker.func_wrap(
        MODULE,
        Import::ImageSniff.name(),
        |mut c: Caller<'_, T>, array: GuestArray, len: i32| -> Result<i32> {
            array.with_i8_range(&mut c, 0, usize::try_from(len)?, |data| {
                if tiff::magic(data) {
                    return 1;
                }
                match ImageFormat::from_magic(data) {
                    ImageFormat::Png => 2,
                    ImageFormat::Gif => 3,
                    ImageFormat::Bmp => 4,
                    ImageFormat::Jpeg => 5,
                    ImageFormat::Wbmp => 6,
                    _ => 0,
                }
            })
        },
    )?;
    for (name, java8) in [
        (Import::ImageReaderOpen.name(), false),
        (Import::ImageReaderOpen.java8_decode_name().unwrap(), true),
    ] {
        linker.func_wrap(
            MODULE,
            name,
            move |mut c: Caller<'_, T>, input: Rooted<ExternRef>, name: GuestArray| -> Result<_> {
                let bytes = super::super::structured::take_bytes(&c, &input)?;
                let name = string(&mut c, &name)?;
                if name == "bmp" && bmp::profile_eof(&bytes) {
                    return Ok((None, bmp::PROFILE_EOF, 0));
                }
                let Some(src) = Source::open(bytes, &name, java8) else {
                    return Ok((None, 0, 0));
                };
                let (w, h) = (src.width, src.height);
                Ok((Some(ExternRef::new(&mut c, Arc::new(src))?), w, h))
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::ImagePngTextOpen.name(),
        |mut c: Caller<'_, T>, handle: Rooted<ExternRef>, ignore: i32, release: i32| -> Result<_> {
            let src = handle
                .data(&c)?
                .and_then(|v| v.downcast_ref::<Arc<Source>>())
                .context("PNG text input")?;
            let Some(text) = png_text::Text::parse(&src.data, ignore != 0, release) else {
                return Ok((None, -1, 0, 0));
            };
            let Some(text) = text else {
                return Ok((None, 0, 0, 0));
            };
            let [plain, international, compressed] =
                text.groups.each_ref().map(|entries| entries.len() as i32);
            Ok((
                Some(ExternRef::new(&mut c, text)?),
                plain,
                international,
                compressed,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ImagePngColors.name(),
        |mut c: Caller<'_, T>,
         handle: Rooted<ExternRef>,
         template: GuestArray|
         -> Result<Option<GuestArray>> {
            let src = handle
                .data(&c)?
                .and_then(|v| v.downcast_ref::<Arc<Source>>())
                .context("PNG metadata input")?;
            let Some(colors) = adam7::metadata_colors(&src.data) else {
                return Ok(None);
            };
            let ty = template.ty(&c)?;
            let pre = ArrayRefPre::new(&mut c, ty);
            let table = ArrayRef::new(&mut c, &pre, &Val::I32(0), colors.len() as u32)?;
            table.copy_i32_range_from_slice(&mut c, 0, &colors)?;
            Ok(Some(table))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ImageReaderFrame.name(),
        |c: Caller<'_, T>, handle: Rooted<ExternRef>, index: i32, axis: i32| -> Result<i32> {
            let src = handle
                .data(&c)?
                .and_then(|v| v.downcast_ref::<Arc<Source>>())
                .context("image reader input")?;
            Ok(if index == -1 {
                src.offsets()
                    .and_then(|v| i32::try_from(v.len()).ok())
                    .filter(|&n| n > 0)
                    .unwrap_or(-1)
            } else {
                src.locate(index).map_or_else(
                    |err| err,
                    |(offset, w, h)| match axis {
                        unjw::wasm::archive_runtime::image_storage::TIFF_LITTLE_ENDIAN if src.tiff =>
                            i32::from(src.data.starts_with(b"II")),
                        PNG_HEADER => match src.data.get(24..29) {
                            Some(&[depth, color, 0, 0, interlace])
                                if src.format == ImageFormat::Png =>
                            {
                                let unit = adam7::dimensions(&src.data).map_or(0, |d| d[2] as u8);
                                i32::from_le_bytes([depth, color, interlace, unit])
                            }
                            _ => -1,
                        },
                        PNG_PIXELS_X | PNG_PIXELS_Y if src.format == ImageFormat::Png => {
                            adam7::dimensions(&src.data)
                                .map_or(0, |d| d[usize::from(axis == PNG_PIXELS_Y)])
                        }
                        4 => {
                            if src.tiff {
                                tiff::layout(&src.data, offset)
                                    .map_or(-1, |layout| i32::from(layout.tiled))
                            } else {
                                0
                            }
                        }
                        2 | 3 if src.tiff => tiff::layout(&src.data, offset).map_or(-1, |layout| {
                            if axis == 2 {
                                layout.block_width as i32
                            } else {
                                layout.block_height as i32
                            }
                        }),
                        0 | 2 => w,
                        _ => h,
                    },
                )
            })
        },
    )?;

    linker.func_wrap(
        MODULE,
        Import::ImageReaderRead.name(),
        move |c: Caller<'_, T>,
              handle: Rooted<ExternRef>,
              opts: GuestArray,
              template: GuestArray|
              -> Result<_> {
            let mut palette = indexed::Output::default();
            let (pixels, x, y, width, height, kind) =
                read(c, handle, opts, template, &mut palette)?;
            Ok((pixels, x, y, width, height, kind, palette.table))
        },
    )?;
    Ok(())
}
fn read<T>(
    mut c: Caller<'_, T>,
    handle: Rooted<ExternRef>,
    opts: GuestArray,
    template: GuestArray,
    palette: &mut indexed::Output,
) -> Result<ResultImage> {
    let src = handle
        .data(&c)?
        .and_then(|v| v.downcast_ref::<Arc<Source>>())
        .context("image reader input")?
        .clone();
    let mut options = [0; 14];
    let len = (opts.len(&c)? as usize).clamp(12, 14);
    opts.copy_i32_range_to_slice(&mut c, 0, &mut options[..len])?;
    let existing = options[10] > 0;
    let invalid = || (template, 0, 0, 0, 0, -2);
    let failed = || (template, 0, 0, 0, 0, -1);
    let (offset, mut width, mut height) = match src.locate(options[13]) {
        Ok(info) => info,
        Err(status) => return Ok((template, 0, 0, 0, 0, status)),
    };
    let (Some(mut x), Some(mut y)) = (
        Axis::new(width, &options, 0, existing),
        Axis::new(height, &options, 1, existing),
    ) else {
        return Ok(invalid());
    };
    let (mut w, mut h) = if existing {
        (x.count, y.count)
    } else {
        (x.dst + x.count, y.dst + y.count)
    };
    if !valid_size(w as i32, h as i32) {
        return Ok(invalid());
    }
    let mut tiff_window = None;
    let mut raster_mapping = None;
    let mut destination = None;
    let mut raster_kind = None;
    let mut jpeg_prefix = 14;
    let mut four_components = false;
    let mut jpeg_luma = false;
    let mut jpeg_frame = None;
    if src.format == ImageFormat::Jpeg {
        jpeg_frame = jpeg::frame(&src.data[offset..]);
        let channels = jpeg_frame.as_ref().map_or(3, |frame| frame.channels);
        four_components = channels == 4;
        if !existing && !src.embedded && options[12] != 0 {
            if !matches!((channels, options[12]), (1 | 3, 5 | 10) | (4, CMYK8)) {
                return Ok(failed());
            }
            jpeg_luma = channels == 3 && options[12] == 10;
            if jpeg_luma && jpeg_frame.as_ref().is_some_and(|frame| frame.rgb) {
                return Ok(invalid());
            }
        }
        let default = match channels {
            1 => 10,
            4 => CMYK8,
            _ => 5,
        };
        let mut marker = [0];
        if opts.len(&c)? as usize >= BAND_OPTIONS {
            opts.copy_i32_range_to_slice(&mut c, 14, &mut marker)?;
        }
        let extended = marker[0] == -1 || (src.embedded && opts.len(&c)? as usize == BAND_OPTIONS);
        let mut extra = [0; BAND_OPTIONS - 16];
        if extended {
            jpeg_prefix = BAND_OPTIONS as u32;
            opts.copy_i32_range_to_slice(&mut c, 16, &mut extra)?;
        } else {
            extra[0] = -1;
            extra[5] = -1;
        }
        // A one-channel JPEG stores gray samples, including inside
        // BI_JPEG. setRGB would reinterpret them as sRGB and apply
        // the transfer curve again when writing TYPE_BYTE_GRAY.
        let gray_copy = existing && channels == 1 && options[12] == 10;
        if four_components || (extended && (gray_copy || extra[0] >= 0 || extra[5] >= 0)) {
            let target = if options[12] == 0 {
                default
            } else {
                options[12]
            };
            let mapping = match bands::Mapping::jpeg(channels, target, &extra) {
                Ok(value) => value,
                Err(status) => return Ok((template, 0, 0, 0, 0, status)),
            };
            if existing {
                destination = bands::destination(&options, &extra, template.len(&c)?);
                if destination.is_none() {
                    return Ok(failed());
                }
            }
            raster_mapping = Some(mapping);
            raster_kind = Some(target);
        } else if channels == 1 && !existing && matches!(options[12], 0 | 10) {
            raster_kind = Some(10);
        }
        if options[12] != 10
            && raster_mapping.is_none()
            && let Some(frame) = &mut jpeg_frame
            && let Err(status) = frame.prepare_rgb(&src.data[offset..])
        {
            return Ok((template, 0, 0, 0, 0, status));
        }
    }
    if src.tiff {
        let Some(layout) = tiff::layout(&src.data, offset) else {
            return Ok(failed());
        };
        // TIFF color rasters store RGB(A) in increasing byte order.
        // No standard BufferedImage type has this component layout.
        if !existing && options[12] != 0 && (layout.channels > 1 || options[12] > 13) {
            return Ok(failed());
        }
        let channels = layout.channels;
        if opts.len(&c)? as usize == BAND_OPTIONS {
            let mut extra = [0; BAND_OPTIONS - 16];
            opts.copy_i32_range_to_slice(&mut c, 16, &mut extra)?;
            let target = if existing {
                options[12]
            } else {
                match channels {
                    4 if layout.wide => RGBA16,
                    3 if layout.wide => RGB16,
                    2 if layout.wide => GRAY_ALPHA16,
                    2 => unjw::wasm::archive_runtime::image_storage::GRAY_ALPHA8,
                    1 if layout.gray16 => 11,
                    1 => 10,
                    4 => 6,
                    _ => 5,
                }
            };
            // The TIFF bilevel transfer only accepts a one-bit source palette.
            if target == 12 && layout.palette_bits > 1 {
                return Ok(invalid());
            }
            let mapping = match bands::Mapping::tiff(&layout, target, &extra) {
                Ok(value) => value,
                Err(status) => return Ok((template, 0, 0, 0, 0, status)),
            };
            // A new indexed image keeps its own palette and sample depth.
            if !layout.indexed || existing {
                if existing {
                    let words = if matches!(target, RGB16 | RGBA16) { 2 } else { 1 };
                    destination = bands::destination(&options, &extra, template.len(&c)? / words);
                    if destination.is_none() {
                        return Ok(failed());
                    }
                }
                raster_mapping = Some(mapping);
                raster_kind = Some(target);
            }
        }
        let padded = layout.tiled && destination.is_some();
        x.cover_blocks(
            layout.block_width,
            if padded { usize::MAX } else { width as usize },
            if existing { options[10] as usize } else { w },
            options[8],
        );
        y.cover_blocks(
            layout.block_height,
            if padded { usize::MAX } else { height as usize },
            if existing { options[11] as usize } else { h },
            options[9],
        );
        if padded {
            width = width.max((x.start + x.count.saturating_sub(1) * x.step + 1) as i32);
            height = height.max((y.start + y.count.saturating_sub(1) * y.step + 1) as i32);
        }
        // A private 1x1 read with minimum pass -1 asks for the native
        // color/sample models without opening any compressed blocks.
        let mut pass = [0];
        if !existing && w == 1 && h == 1 && opts.len(&c)? == 16 {
            opts.copy_i32_range_to_slice(&mut c, 14, &mut pass)?;
        }
        tiff_window = Some(if pass[0] == -1 && x.start == 0 && y.start == 0 {
            tiff::Window::Prototype
        } else {
            tiff::Window::Blocks([
                x.block_window(layout.block_width, width),
                y.block_window(layout.block_height, height),
            ])
        });
        if existing {
            (w, h) = (x.count, y.count);
        }
    }
    if src.format == ImageFormat::Bmp
        && opts.len(&c)? as usize == BAND_OPTIONS
        && (!existing || options[12] == 5)
        && src.data.get(28..30) == Some(&[24, 0])
        && src.data.get(30..34) == Some(&[0; 4])
    {
        let mut extra = [0; BAND_OPTIONS - 16];
        opts.copy_i32_range_to_slice(&mut c, 16, &mut extra)?;
        let full =
            x.dst == 0 && y.dst == 0 && w == options[10] as usize && h == options[11] as usize;
        match bands::Mapping::bmp(&extra, existing, full) {
            Err(status) => return Ok((template, 0, 0, 0, 0, status)),
            Ok(None) => {}
            Ok(Some(mapping)) => {
                if existing {
                    destination = bands::destination(&options, &extra, template.len(&c)?);
                    if destination.is_none() {
                        return Ok(failed());
                    }
                }
                use unjw::wasm::archive_runtime::image_storage::{
                    BMP_LAYOUT, BMP_LAYOUT_REQUEST,
                };
                let mut marker = [0];
                opts.copy_i32_range_to_slice(&mut c, 14, &mut marker)?;
                raster_kind = Some(
                    if !existing && marker[0] == BMP_LAYOUT_REQUEST && extra[1..4] != [0, 1, 2] {
                        // Mapping::bmp validated all three source bands. Pixel
                        // storage remains packed RGB, but the public sample
                        // model preserves the selected BGR byte offsets.
                        BMP_LAYOUT | (2 - extra[1]) | ((2 - extra[2]) << 8) | ((2 - extra[3]) << 16)
                    } else {
                        5
                    },
                );
                raster_mapping = Some(mapping);
            }
        }
    }
    if src.format == ImageFormat::Png {
        let wide_rgb = matches!(src.data.get(24..26), Some([16, 2 | 6]));
        // The 16-bit truecolor reader advertises no standard BufferedImage
        // type. A caller-supplied raster can still receive scaled samples.
        if !src.embedded && wide_rgb && !existing && options[12] != 0 {
            return Ok(failed());
        }
        let interlaced = src.data.get(28) == Some(&1);
        let mut passes = [0, 7];
        let len = opts.len(&c)? as usize;
        if !src.embedded && interlaced && (len == 16 || len == BAND_OPTIONS) {
            opts.copy_i32_range_to_slice(&mut c, 14, &mut passes)?;
        }
        let reduced = x.count < width as usize || y.count < height as usize;
        let stream_rgb = !src.embedded
            && (reduced || existing)
            && matches!(src.data.get(24..26), Some([8, 2 | 6]))
            && adam7::static_image(&src.data);
        let stream_samples = !src.embedded
            && matches!(src.data.get(25), Some(0 | 3 | 4))
            && adam7::static_image(&src.data);
        let mut extra = [0; BAND_OPTIONS - 16];
        let mut selection = None;
        if len == BAND_OPTIONS {
            opts.copy_i32_range_to_slice(&mut c, 16, &mut extra)?;
            // Transfer raw samples directly to the supplied raster, including
            // packed and premultiplied layouts, without a setRGB conversion.
            if extra[0] != -1
                || extra[5] != -1
                || (existing && (wide_rgb || stream_rgb || stream_samples))
            {
                selection = Some(&extra);
            }
        }
        if selection.is_some()
            || passes[0] != 0
            || passes[1] < 7
            || ((stream_rgb || stream_samples || (wide_rgb && !src.embedded)) && !existing)
        {
            return adam7::read(
                &mut c, template, &src, &options, passes, &x, &y, selection, palette,
            );
        }
    }
    // Abbreviated JPEGs share table restoration across all output types.
    let bytes = &src.data[offset..];
    let restored;
    let input = if src.format == ImageFormat::Jpeg && opts.len(&c)? > jpeg_prefix.max(16) {
        let tables = jpeg::tables(&mut c, opts, jpeg_prefix)?;
        let Some(data) = jpeg::restore(bytes, &tables) else {
            return Ok(failed());
        };
        restored = data;
        restored.as_slice()
    } else {
        bytes
    };
    let mut tiff_image = None;
    let samples = if jpeg_luma {
        let Some(samples) = jpeg::luma(input, width, height) else {
            return Ok(failed());
        };
        Some(samples)
    } else if src.tiff {
        let dimensions = destination.map(|_| (width, height));
        (width, height) = match &tiff_window {
            Some(tiff::Window::Blocks([xs, ys])) => (xs.len() as i32, ys.len() as i32),
            Some(tiff::Window::Prototype) => (1, 1),
            None => (width, height),
        };
        match tiff::decode_for(&src.data, offset, dimensions, true, tiff_window) {
            Some(tiff::Decoded::Samples(s)) => {
                if let Some(mapping) = &mut raster_mapping {
                    mapping.gray_input(s.layout.kind);
                    if !existing {
                        raster_kind = Some(s.layout.kind);
                    }
                }
                Some(s)
            }
            Some(tiff::Decoded::Color(image)) => {
                tiff_image = Some(image);
                None
            }
            None => return Ok(failed()),
        }
    } else if src.format == ImageFormat::Png && (!existing || options[12] != 0) {
        gray_png::Samples::decode(
            &src.data,
            existing,
            gray_png::Layout::use_key(src.java8, options[12]),
            true,
        )
    } else {
        None
    };
    let mut bmp = if src.format == ImageFormat::Bmp
        && (!existing || opts.len(&c)? as usize == BAND_OPTIONS)
    {
        bmp::Raster::open(&src.data).filter(|r| {
            (r.width, r.height) == (width, height)
                && (!existing || options[12] == r.kind)
                && (raster_mapping.is_none() || r.kind == 5)
        })
    } else {
        None
    };
    let mut merge_packed = false;
    if let Some(raster) = &bmp
        && raster_mapping.is_none()
        && opts.len(&c)? as usize == BAND_OPTIONS
    {
        let mut extra = [0; BAND_OPTIONS - 16];
        opts.copy_i32_range_to_slice(&mut c, 16, &mut extra)?;
        if !existing {
            if let Err(status) = raster.check_bands(&extra) {
                return Ok((template, 0, 0, 0, 0, status));
            }
        } else {
            destination = bands::destination(&options, &extra, template.len(&c)?);
            if destination.is_none() {
                return Ok(failed());
            }
            // BMPImageReader ORs individual bits and nibbles into the
            // destination for transformed reads. Full rows replace bytes.
            let full = x.dst == 0
                && y.dst == 0
                && w == options[10] as usize
                && h == options[11] as usize
                && ((w == width as usize && h == height as usize)
                    || (extra[0] >= 0 && extra[5] >= 0));
            merge_packed = !full && raster.packed();
        }
    }
    let mut mask = [255; 8];
    let gif;
    let image;
    let planes;
    let kind;
    let rgba: &[u8];
    let mut profile_flags = 0;
    if four_components {
        let Some(data) = cmyk::decode(input, width, height, !existing) else {
            return Ok(failed());
        };
        profile_flags = data.metadata(&mut c, template, palette)?;
        planes = data.pixels;
        kind = CMYK8;
        gif = None;
        rgba = &planes;
    } else if let Some(ref raster) = bmp {
        if !existing {
            raster.metadata(&mut c, template, palette)?;
        }
        kind = raster.kind;
        gif = None;
        rgba = &[];
    } else if let Some(ref source) = samples {
        if (source.width, source.height) != (width, height) {
            return Ok(failed());
        }
        if existing && !src.tiff && !source.layout.accepts(options[12]) {
            return Ok(failed());
        }
        kind = if existing {
            13
        } else {
            let Some(output) =
                src.sample_destination(source.layout.kind, &source.colors, options[12])
            else {
                return Ok(failed());
            };
            if options[12] == 0 || src.tiff {
                palette.set(&mut c, template, &source.colors)?;
            }
            output
        };
        gif = None;
        rgba = source.data.as_slice();
    } else if src.format == ImageFormat::Gif {
        let mut passes = [0, 4];
        if opts.len(&c)? == 16 {
            opts.copy_i32_range_to_slice(&mut c, 14, &mut passes)?;
        }
        let count = if passes[0] == 0 { passes[1] } else { 4 };
        let Some(indexed) = gif_codec::frame(&src.data, offset)
            .and_then(|data| gif_codec::first_frame(data, count, true))
        else {
            return Ok(failed());
        };
        kind = if existing {
            13
        } else {
            let Some(output) =
                src.sample_destination(indexed.kind(), indexed.palette(), options[12])
            else {
                return Ok(failed());
            };
            if options[12] == 0 {
                palette.set(&mut c, template, indexed.palette())?;
            }
            output
        };
        mask = indexed.row_mask(y.start, y.step);
        gif = Some(indexed);
        rgba = &[][..];
    } else {
        let decoded = if src.tiff {
            tiff_image
        } else if let Some(frame) = jpeg_frame {
            frame.decode(input, width, height)
        } else {
            decode_image(input).ok()
        };
        let Some(decoded) = decoded else {
            return Ok(failed());
        };
        image = decoded;
        if image.dimensions() != (width, height) || image.color_type() != ColorType::Rgba8888 {
            return Ok(failed());
        }
        let Some(data) = image.peek_pixels() else {
            return Ok(failed());
        };
        if data.len() != width as usize * height as usize * 4 {
            return Ok(failed());
        }
        rgba = data;
        if src.tiff && !existing && image.alpha_type() == AlphaType::Premul {
            raster_kind = Some(7);
        }
        // PNG IHDR bytes 24 and 25 identify the sample depth and
        // color type. Keep alpha even when every sample is opaque.
        kind = if src.format == ImageFormat::Png && matches!(src.data.get(24..26), Some([8, 2 | 6]))
        {
            match src.png_destination(!image.is_opaque(), existing, options[12]) {
                Ok(kind) => kind,
                Err(status) => return Ok((template, 0, 0, 0, 0, status)),
            }
        } else if src.format == ImageFormat::Wbmp {
            12
        } else if image.is_opaque() {
            5
        } else {
            6
        };
        gif = None;
    }
    let ty = template.ty(&c)?;
    let pre = ArrayRefPre::new(&mut c, ty);
    let sparse = existing && mask.contains(&0);
    let fill = if !existing && (mask.contains(&0) || x.dst != 0 || y.dst != 0) {
        gif.as_ref().map_or(0, |frame| frame.color(0))
    } else {
        0
    };
    let wide = src.tiff && matches!(if existing { options[12] } else { kind }, RGB16 | RGBA16);
    let words = if wide { 2 } else { 1 };
    let size = w * h * words + if sparse { mask.len() } else { 0 };
    let result = if destination.is_some() {
        template
    } else {
        ArrayRef::new(&mut c, &pre, &Val::I32(fill), size as u32)?
    };
    let kind = if sparse {
        result.copy_i32_range_from_slice(&mut c, (w * h) as u32, &mask)?;
        unjw::wasm::archive_runtime::image_storage::SPARSE_SAMPLE
    } else {
        kind
    };
    let mut chunk = [0i32; 4096];
    let reverse = bmp.as_ref().is_some_and(bmp::Raster::reverse);
    for index in 0..y.count {
        let row = if reverse { y.count - 1 - index } else { index };
        if mask[row % 8] == 0 {
            continue;
        }
        let sy = y.start + row * y.step;
        if let Some(raster) = &mut bmp {
            match raster.prepare(sy) {
                None => return Ok(failed()),
                Some(false) => continue,
                Some(true) => {}
            }
        }
        let gif_row = gif.as_ref().map(|frame| (frame, frame.row(sy)));
        let dst = if let Some((base, stride)) = destination {
            base + (row + y.dst) * stride + x.dst
        } else if existing {
            row * w
        } else {
            (row + y.dst) * w + x.dst
        };
        for first in (0..x.count).step_by(chunk.len() / words) {
            let len = (chunk.len() / words).min(x.count - first);
            if wide {
                let offset = (2 * (dst + first)) as u32;
                let out = &mut chunk[..2 * len];
                if destination.is_some() {
                    result.copy_i32_range_to_slice(&mut c, offset, out)?;
                }
                for (i, pair) in out.chunks_exact_mut(2).enumerate() {
                    let index = sy * width as usize + x.start + (first + i) * x.step;
                    let pixel = if let Some(mapping) = &raster_mapping {
                        let old = if existing {
                            u64::from(pair[0] as u32) | ((pair[1] as u64) << 32)
                        } else {
                            0
                        };
                        mapping.transfer_bits(rgba, index, old)
                    } else if let Some(source) = &samples {
                        source.wide_sample(index)
                    } else {
                        return Ok(failed());
                    };
                    pair.copy_from_slice(&[pixel as i32, (pixel >> 32) as i32]);
                }
                result.copy_i32_range_from_slice(&mut c, offset, out)?;
                continue;
            }
            if destination.is_some() && (bmp.is_none() || merge_packed || raster_mapping.is_some())
            {
                result.copy_i32_range_to_slice(&mut c, (dst + first) as u32, &mut chunk[..len])?;
            }
            for (i, px) in chunk[..len].iter_mut().enumerate() {
                let sx = x.start + (first + i) * x.step;
                if let Some(raster) = &bmp {
                    let sample = raster.sample(sx, sy);
                    *px = if let Some(mapping) = &raster_mapping {
                        // Use the selected BGR bytes directly, without decoding
                        // the entire input into an intermediate RGBA image.
                        mapping.transfer_bmp(sample, if existing { *px } else { 0 })
                    } else if merge_packed {
                        sample | *px
                    } else {
                        sample
                    };
                    continue;
                }
                if let Some(mapping) = &raster_mapping {
                    *px = mapping.transfer(
                        rgba,
                        sy * width as usize + sx,
                        if existing { *px } else { 0 },
                    );
                    continue;
                }
                if let Some(source) = &samples {
                    *px = source.scaled_sample(sx, sy, if existing { options[12] } else { kind });
                    continue;
                }
                let color = if let Some((frame, indices)) = gif_row {
                    if existing {
                        i32::from(indices[sx])
                    } else {
                        frame.color(indices[sx])
                    }
                } else {
                    let pos = (sy * width as usize + sx) * 4;
                    let [r, g, b, a] = rgba[pos..pos + 4] else {
                        unreachable!()
                    };
                    i32::from_be_bytes([a, r, g, b])
                };
                *px = match (existing, kind) {
                    (false, _) if raster_kind == Some(10) => color & 255,
                    (false, 1 | 5) => color & 0xffffff,
                    (false, 4) => (color & 0xff) << 16 | (color & 0xff00) | ((color >> 16) & 0xff),
                    (false, 12) => i32::from(color & 0xffffff != 0),
                    _ => color,
                };
            }
            result.copy_i32_range_from_slice(&mut c, (dst + first) as u32, &chunk[..len])?;
        }
    }
    let kind = if destination.is_some() {
        unjw::wasm::archive_runtime::image_storage::BANDS_WRITTEN
    } else {
        raster_kind.unwrap_or(kind)
    };
    let kind = if kind == CMYK8 {
        kind | profile_flags
    } else if !existing && let Some(raster) = &bmp {
        kind | raster.profile_flags
    } else if src.tiff && !existing && matches!(kind, 5..=7) {
        kind | unjw::wasm::archive_runtime::image_storage::TIFF_LAYOUT
    } else {
        kind
    };
    Ok((result, x.dst as i32, y.dst as i32, w as i32, h as i32, kind))
}
