//! Keep encoded bytes and straight-alpha RGBA on the host only for the duration
//! of one codec call. Java retains the resulting packed pixels in WasmGC.
mod bmp;
mod cmyk;
mod convert;
use unjw::wasm::archive_runtime::image_storage::CMYK8;
mod gif_codec;
mod gray_png;
mod icc;
mod indexed;
mod jpeg;
mod jpeg_huffman;
mod jpeg_tables;
mod png_bands;
mod png_output;
mod png_text;
mod reader;
mod tiff;
mod transfer;
use transfer::Transfer;
use unjw_host_wasmtime::{GuestArray, bytes_array, string};
use unjw::wasm::archive_runtime::{Import, MODULE};
use skia_rs::core::{AlphaType, ColorType};
use skia_rs_codec::{
    Image, ImageEncoder, ImageFormat, ImageInfo, PngEncoder, WbmpEncoder, decode_image,
    get_image_dimensions,
};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, ExternRef, Linker, Result, Rooted, Val};

// Do not let a small, compressed input request an unbounded decoder allocation.
const MAX_PIXELS: i32 = 64 * 1024 * 1024;
fn valid_size(width: i32, height: i32) -> bool {
    width > 0 && height > 0 && width.checked_mul(height).is_some_and(|n| n <= MAX_PIXELS)
}

// Intersect the source region with the raster before applying offsets.
// Avoid adding an untrusted extent to its origin or rounding up with step-1.
fn samples(origin: i32, extent: i32, limit: i32, offset: i32, step: i32) -> Option<(i32, i32)> {
    if origin < 0 || origin >= limit || step <= 0 || !(0..step).contains(&offset) {
        return None;
    }
    let available = extent.min(limit - origin);
    if available <= offset {
        return None;
    }
    Some((origin + offset, 1 + (available - offset - 1) / step))
}

pub(super) const fn services<T: 'static>() -> &'static [super::Service<T>] {
    &[
        service!([ImageIccCmyk], |l, _, _, _| {
            l.func_wrap(
                MODULE,
                Import::ImageIccCmyk.name(),
                convert::profile::cmyk_color::<_>,
            )
            .map(|_| ())
        }),
        service!([ImageIccColor], |l, _, _, _| {
            l.func_wrap(
                MODULE,
                Import::ImageIccColor.name(),
                convert::profile::color::<_>,
            )
            .map(|_| ())
        }),
        service!(
            [ImageBmpPixel, ImageBmpProfile, ImageConvertPixel],
            |l, _, _, _| {
                l.func_wrap(
                    MODULE,
                    Import::ImageBmpProfile.name(),
                    convert::profile::bmp_profile::<_>,
                )?;
                l.func_wrap(
                    MODULE,
                    Import::ImageBmpPixel.name(),
                    convert::profile::bmp_pixel::<_>,
                )?;
                l.func_wrap(MODULE, Import::ImageConvertPixel.name(), convert::pixel)
                    .map(|_| ())
            }
        ),
        service!([ImageCmyk], |l, _, _, _| {
            l.func_wrap(MODULE, Import::ImageCmyk.name(), cmyk::convert)
                .map(|_| ())
        }),
        service!([ImageIccData], |l, _, _, _| icc::link_data(l)),
        service!([ImageIccIdentify], |l, _, _, _| icc::link_identify(l)),
        service!([ImageIccEdit], |l, _, _, _| icc::link_edit(l)),
        service!([ImageIccPlan, ImageIccRow], |l, _, _, _| {
            convert::plan::link(l)
        }),
        service!(
            [
                ImageGifFinish,
                ImageGifHeader,
                ImageGifMerge,
                ImageGifOutput,
                ImageGifStart,
                ImageGifTree,
                ImageMetadataStep,
                ImagePngColors,
                ImagePngTextOpen,
                ImageReaderFrame,
                ImageReaderOpen,
                ImageReaderRead,
                ImageSniff
            ],
            |l, _, _, _| reader::link(l)
        ),
        service!([ImagePngFields, ImagePngTextValue], |l, _, _, _| {
            png_text::link(l)
        }),
        service!([ImageJpegOptions], |l, _, _, _| jpeg::link(l)),
        service!([ImagePngSamples, ImagePngSamplesText], |l, _, _, _| {
            gray_png::link(l)
        }),
        service!([ImageDecode], |l, _, _, _| link_decoders(l)),
        service!([ImageEncode, ImageEncodeText], |l, _, _, _| link_encoders(
            l
        )),
    ]
}

fn link_decoders<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ImageDecode.name(),
        move |caller: Caller<'_, T>,
              input: Rooted<ExternRef>,
              release: i32,
              template: GuestArray|
              -> Result<_> {
            let mut palette = indexed::Output::default();
            let (pixels, width, height, kind) =
                decode(caller, input, release, template, &mut palette)?;
            Ok((pixels, width, height, kind, palette.table))
        },
    )?;
    Ok(())
}

fn link_encoders<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ImageEncode.name(),
        |caller: Caller<'_, T>,
         name: GuestArray,
         pixels: GuestArray,
         width: i32,
         height: i32,
         kind: i32,
         release: i32,
         options: Option<GuestArray>,
         template: GuestArray,
         palette: Option<GuestArray>| {
            encode(
                caller, name, pixels, width, height, kind, release, options, template, palette,
                None,
            )
        },
    )?;
    linker.func_wrap(MODULE, Import::ImageEncodeText.name(), encode::<T>)?;
    Ok(())
}
fn decode<T>(
    mut caller: Caller<'_, T>,
    input: Rooted<ExternRef>,
    release: i32,
    template: GuestArray,
    palette: &mut indexed::Output,
) -> Result<(GuestArray, i32, i32, i32)> {
    let buffer = super::structured::take_bytes(&caller, &input)?;
    let bytes = buffer.as_slice();
    let format = ImageFormat::from_magic(bytes);
    let tiff = release >= 9 && tiff::magic(bytes);
    if format == ImageFormat::Bmp && bmp::profile_eof(bytes) {
        return Ok((template, 0, 0, bmp::PROFILE_EOF));
    }
    if format == ImageFormat::Bmp
        && let Some(raster) = bmp::Raster::open(bytes)
    {
        raster.metadata(&mut caller, template, palette)?;
        return raster.into_guest(&mut caller, template);
    }
    let (format, bytes) = if format == ImageFormat::Bmp
        && let Some((inner, range)) = bmp::embedded(bytes)
    {
        (inner, &bytes[range])
    } else {
        (format, bytes)
    };
    if format == ImageFormat::Gif {
        return gif_codec::decode(&mut caller, bytes, template, palette);
    }
    if !tiff
        && !matches!(
            format,
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Bmp | ImageFormat::Wbmp
        )
    {
        return Ok((template, 0, 0, 0));
    }
    if format == ImageFormat::Png && matches!(bytes.get(24..26), Some([16, 2 | 6])) {
        return reader::full_wide(&mut caller, template, bytes, release == 8);
    }
    if format == ImageFormat::Png
        && let Some((reader, layout, colors)) =
            gray_png::Samples::reader(bytes, false, release != 8, true)
    {
        palette.set(&mut caller, template, &colors)?;
        return reader::full_samples(&mut caller, template, reader, layout);
    }
    let mut jpeg_frame = (format == ImageFormat::Jpeg)
        .then(|| jpeg::frame(bytes))
        .flatten();
    if let Some(frame) = &mut jpeg_frame
        && let Err(status) = frame.prepare_rgb(bytes)
    {
        return Ok((template, 0, 0, if release < 17 { status } else { -1 }));
    }
    let jpeg_channels = jpeg_frame.as_ref().map(|frame| frame.channels);
    let image;
    let planes;
    let (rgba, width, height, kind) = if jpeg_channels == Some(4) {
        let Some((w, h)) = get_image_dimensions(bytes).ok() else {
            return Ok((template, 0, 0, -1));
        };
        let Some(data) = cmyk::decode(bytes, w, h, true) else {
            return Ok((template, 0, 0, -1));
        };
        let flags = data.metadata(&mut caller, template, palette)?;
        planes = data.pixels;
        (planes.as_slice(), w, h, CMYK8 | flags)
    } else {
        let decoded = if tiff {
            match tiff::decode_for(bytes, 0, None, true, None) {
                Some(tiff::Decoded::Samples(samples)) => {
                    palette.set(&mut caller, template, &samples.colors)?;
                    return samples.into_guest(&mut caller, template);
                }
                Some(tiff::Decoded::Color(image)) => Some(image),
                None => None,
            }
        } else {
            get_image_dimensions(bytes)
                .ok()
                .filter(|&(w, h)| valid_size(w, h))
                .and_then(|(w, h)| match jpeg_frame {
                    Some(frame) => frame.decode(bytes, w, h),
                    None => decode_image(bytes).ok(),
                })
        };
        let Some(decoded) = decoded else {
            return Ok((template, 0, 0, -1));
        };
        image = decoded;
        let (width, height) = image.dimensions();
        let Some(rgba) = image.peek_pixels() else {
            return Ok((template, 0, 0, -1));
        };
        if image.color_type() != ColorType::Rgba8888
            || !valid_size(width, height)
            || rgba.len() != width as usize * height as usize * 4
        {
            return Ok((template, 0, 0, -1));
        }
        // BufferedImage stores TYPE_3BYTE_BGR and TYPE_4BYTE_ABGR as
        // packed 0x00RRGGBB and 0xAARRGGBB values, respectively.
        let kind = if jpeg_channels == Some(1) {
            10
        } else if tiff && image.alpha_type() == AlphaType::Premul {
            7
        } else if format == ImageFormat::Wbmp {
            12 // TYPE_BYTE_BINARY stores palette indices.
        } else if format == ImageFormat::Png && matches!(bytes.get(24..26), Some([8, 2 | 6])) {
            reader::png_default(bytes[25], !image.is_opaque(), release == 8)
        } else if image.is_opaque() {
            5
        } else {
            6
        };
        (rgba, width, height, kind)
    };
    let ty = template.ty(&caller)?;
    let pre = ArrayRefPre::new(&mut caller, ty);
    let result = ArrayRef::new(&mut caller, &pre, &Val::I32(0), (width * height) as u32)?;
    let mut packed = [0i32; 4096];
    let mut offset = 0;
    for chunk in rgba.chunks(4 * packed.len()) {
        let dst = &mut packed[..chunk.len() / 4];
        for (pixel, &[r, g, b, a]) in dst.iter_mut().zip(chunk.as_chunks::<4>().0) {
            *pixel = match kind {
                10 => i32::from(r),
                12 => i32::from(r != 0),
                5 => i32::from_be_bytes([0, r, g, b]),
                _ => i32::from_be_bytes([a, r, g, b]),
            };
        }
        result.copy_i32_range_from_slice(&mut caller, offset, dst)?;
        offset += dst.len() as u32;
    }
    let kind = if tiff && matches!(kind, 5..=7) {
        kind | unjw::wasm::archive_runtime::image_storage::TIFF_LAYOUT
    } else {
        kind
    };
    Ok((result, width, height, kind))
}

fn encode<T>(
    mut caller: Caller<'_, T>,
    name: GuestArray,
    pixels: GuestArray,
    width: i32,
    height: i32,
    kind: i32,
    release: i32,
    options: Option<GuestArray>,
    template: GuestArray,
    palette: Option<GuestArray>,
    text: Option<Rooted<ExternRef>>,
) -> Result<(GuestArray, i32)> {
    let name = string(&mut caller, &name)?;
    use unjw::wasm::archive_runtime::image_storage::{
        RGB16, RGBA16, GRAY_ALPHA8, GRAY_ALPHA16, GRAY_AUX8, GRAY_AUX16,
        GRAY_ALPHA_PRE8, GRAY_ALPHA_PRE16,
    };
    let (kind, transfer) = Transfer::decode(kind);
    let opaque = !matches!(kind, 2 | 3 | 6 | 7 | RGBA16);
    let tiff = release >= 9 && matches!(name.as_str(), "tiff" | "TIFF" | "TIF" | "tif");
    let jpeg_name = matches!(name.as_str(), "jpeg" | "jpg" | "JPEG" | "JPG");
    let (bands, table_base) = if jpeg_name || tiff {
        write_bands(&mut caller, options)?
    } else {
        (None, 17)
    };
    if jpeg_name && kind == 11 && bands.as_deref() == Some(&[]) {
        return Ok((template, -2));
    }
    let format = if tiff {
        None
    } else {
        Some(match name.as_str() {
            "jpeg" | "jpg" | "JPEG" | "JPG" if (opaque || bands.is_some()) && kind != 11 => {
                ImageFormat::Jpeg
            }
            // Java 8 tries the writer and reports a codec failure. Later
            // releases reject images with alpha during writer selection.
            "jpeg" | "jpg" | "JPEG" | "JPG" if release == 8 && !opaque => {
                return Ok((template, -1));
            }
            "gif" | "GIF" => ImageFormat::Gif,
            "png" | "PNG" => ImageFormat::Png,
            "bmp" | "BMP" if opaque && kind != 11 => ImageFormat::Bmp,
            "wbmp" | "WBMP" if kind == 12 => ImageFormat::Wbmp,
            _ => return Ok((template, 0)),
        })
    };
    if !valid_size(width, height) {
        return Ok((template, -1));
    }
    let mut params = [1, 0, 0, 0, 0, width, height, 1, 1, 0, 0, 75, 0, 0, 0, 0, 3];
    if let Some(options) = options {
        options.copy_i32_range_to_slice(&mut caller, 0, &mut params)?;
    }
    let [
        compression,
        tile_width,
        tile_height,
        x,
        y,
        w,
        h,
        dx,
        dy,
        ox,
        oy,
        quality,
        orientation,
        progressive,
        optimize,
        share_tables,
        compression_mode,
    ] = params;
    use unjw::wasm::archive_runtime::image_storage::{GRAY_INDEXED, GRAY2, GRAY4};
    use jpeg_encoder::ColorType as Input;
    let gif_raw = format == Some(ImageFormat::Gif)
        && tile_width > 0
        && matches!(kind, 10 | 12 | 13 | GRAY2 | GRAY4 | GRAY_INDEXED);
    let single_kind = if gif_raw
        || (tiff && orientation > 0 && matches!(kind, 10..=13 | GRAY2 | GRAY4 | GRAY_INDEXED))
    {
        kind
    } else {
        0
    };
    let pair_input = tiff && orientation > 0 && matches!(kind,
        GRAY_ALPHA8 | GRAY_ALPHA16 | GRAY_AUX8 | GRAY_AUX16 | GRAY_ALPHA_PRE8 | GRAY_ALPHA_PRE16);
    let wide_rgb = tiff && matches!(kind, RGB16 | RGBA16) && orientation > 0;
    let wide = wide_rgb || (pair_input && matches!(kind, GRAY_ALPHA16 | GRAY_AUX16 | GRAY_ALPHA_PRE16));
    if (wide || pair_input) && compression == 7 {
        return Ok((template, -1));
    }
    let tiff_raw = wide_rgb || pair_input || tiff && single_kind != 0
        || (tiff && matches!(kind, 1..=7) && (bands.is_some() || !transfer.packed()) && orientation > 0);
    let associated = tiff_raw && matches!(kind, 3 | 7 | GRAY_ALPHA_PRE8 | GRAY_ALPHA_PRE16);
    let bmp_raw = format == Some(ImageFormat::Bmp) && tile_width > 0;
    let raw =
        bmp_raw || gif_raw || tiff_raw || (jpeg_name && matches!(kind, 1..=10) && tile_width > 0);
    let packed_jpeg = jpeg_name && raw && matches!(kind, 8 | 9);
    let gray = raw && kind == 10;
    let (stride, base) = if tiff_raw {
        (orientation, progressive)
    } else if raw {
        (tile_width, tile_height)
    } else {
        (width, 0)
    };
    let end = i64::from(base) + i64::from(height - 1) * i64::from(stride) + i64::from(width);
    let words = if wide_rgb { 2 } else { 1 };
    if !raw && !transfer.packed() {
        return Ok((template, -1));
    }
    let len = pixels.len(&caller)? / words / transfer.channels();
    if stride < width
        || base < 0
        || end > i64::from(len.min(i32::MAX as u32))
        || (!raw && end != i64::from(len))
    {
        return Ok((template, -1));
    }
    let mut order = [0, 1, 2];
    let mut color = if gray { Input::Luma } else { Input::Rgba };
    let mut tiff_order = [0, 1, 2, 3];
    let mut tiff_channels = if pair_input { 2 } else if opaque { 3 } else { 4 };
    if single_kind != 0 {
        if bands.as_deref().is_some_and(|list| list != [0]) {
            return Ok((template, -2));
        }
    } else if tiff_raw {
        if let Some(selection) = bands {
            if selection.is_empty() || selection.len() > tiff_channels {
                return Ok((template, -2));
            }
            let input_channels = tiff_channels;
            if selection.iter().any(|&index| index as usize >= input_channels) {
                return Ok((template, -2));
            }
            tiff_channels = selection.len();
            for (slot, index) in tiff_order.iter_mut().zip(selection) {
                *slot = index as usize;
            }
            if tiff_channels == 1 {
                color = Input::Luma;
                order[0] = tiff_order[0];
            }
        }
    } else if let Some(bands) = bands.filter(|_| jpeg_name && !matches!(kind, 12 | 13)) {
        let channels = if gray {
            1
        } else if opaque {
            3
        } else {
            4
        };
        if bands.len() > channels {
            return Ok((template, -1));
        }
        if bands.is_empty() || bands.iter().any(|&v| v as usize >= channels) {
            return Ok((template, -2));
        }
        // DirectColorModel requires all four components for coerceData.
        // ComponentColorModel selects the bands again on the child.
        if (kind == 3 && bands.len() < 4)
            || (kind == 7 && bands.iter().any(|&v| v as usize >= bands.len()))
        {
            return Ok((template, -2));
        }
        // A subset has no source color model. JPEG interprets three
        // such samples directly as YCbCr and a single sample as luma.
        color = match bands.len() {
            1 => Input::Luma,
            3 if channels == 4 => Input::Ycbcr,
            3 => Input::Rgba,
            _ => return Ok((template, -1)),
        };
        for (dst, src) in order.iter_mut().zip(bands) {
            *dst = src as usize;
        }
    }
    if format.is_none() && matches!(compression, 2..=4) && kind != 12 {
        // CCITT requires a one-bit sample. Do not quantize RGB silently.
        return Ok((template, -1));
    }
    let Some((x, width)) = samples(x, w, width, ox, dx) else {
        return Ok((template, -1));
    };
    let Some((y, height)) = samples(y, h, height, oy, dy) else {
        return Ok((template, -1));
    };
    if format == Some(ImageFormat::Bmp) {
        let output = bmp::Output {
            kind: if bmp_raw { kind } else { 5 },
            width,
            height,
            top_down: orientation != 0,
            base: base + y * stride + x,
            stride,
            dx,
            dy,
        };
        let colors = indexed::colors(&mut caller, palette)?;
        if !colors.is_empty() && !matches!(kind, 12 | 13 | GRAY2 | GRAY4) {
            return Ok((template, -1));
        }
        let bytes = output.encode(&mut caller, pixels, transfer, &colors)?;
        return Ok((bytes_array(&mut caller, &template, &bytes)?, 1));
    }
    let components = match color {
        _ if wide => 2 * tiff_channels as i32,
        _ if single_kind == 11 || (tiff && tiff_channels == 2) => 2,
        _ if single_kind != 0 => 1,
        Input::Luma => 1,
        Input::Ycbcr => 3,
        _ => 4,
    };
    let mut rgba = Vec::with_capacity((width * height * components) as usize);
    // Slot 14 is codec-specific. TIFF uses -1 for an explicit little-endian stream.
    let little_endian = tiff && optimize == -1;
    let sample_bytes = |v: u16| if little_endian { v.to_le_bytes() } else { v.to_be_bytes() };
    let mut packed = [0i32; 4096];
    let mut copy = |mut offset: i32, mut count: i32| -> Result<()> {
        while count > 0 {
            let capacity = (packed.len() / words as usize) as i32;
            let n = count.min(1 + (capacity - 1) / dx);
            let span = ((n - 1) * dx + 1) as usize;
            transfer.read(
                &mut caller,
                pixels,
                (base + offset) as u32 * words,
                &mut packed[..span * words as usize],
            )?;
            if pair_input || wide_rgb {
                for pair in packed[..span * words as usize].chunks_exact(words as usize).step_by(dx as usize) {
                    for &band in &tiff_order[..tiff_channels] {
                        let sample = pair[band / 2] >> ((band % 2) * 16);
                        if wide {
                            rgba.extend(sample_bytes(sample as u16));
                        } else {
                            rgba.push(sample as u8);
                        }
                    }
                }
            } else {
                for pixel in packed[..span].iter().step_by(dx as usize) {
                    if single_kind != 0 {
                        if single_kind == 11 {
                            rgba.extend(sample_bytes(*pixel as u16));
                        } else {
                            rgba.push(*pixel as u8);
                        }
                        continue;
                    }
                    if packed_jpeg {
                        jpeg::push_packed(&mut rgba, *pixel, kind, order, matches!(color, Input::Luma));
                        continue;
                    }
                    let [a, r, g, b] = pixel.to_be_bytes();
                    let samples = if raw && kind == 4 {
                        [b, g, r, a]
                    } else {
                        [r, g, b, a]
                    };
                    match color {
                        Input::Luma => rgba.push(if gray { b } else { samples[order[0]] }),
                        Input::Ycbcr if raw && kind == 7 => {
                            let mut child = order.map(|i| samples[i]);
                            // coerceData treats the child's last band as alpha.
                            if child[2] != 0 {
                                let inv = 1.0f32 / (child[2] as f32 * (1.0 / 255.0));
                                for v in &mut child[..2] {
                                    *v = (*v as f32 * inv + 0.5) as u32 as u8;
                                }
                            }
                            rgba.extend(order.map(|i| child[i]));
                        }
                        Input::Ycbcr => rgba.extend(order.map(|i| samples[i])),
                        _ if tiff_raw && tiff_channels == 2 => {
                            rgba.extend([samples[tiff_order[0]], samples[tiff_order[1]]]);
                        }
                        _ if tiff_raw => rgba.extend(tiff_order.map(|i| samples[i])),
                        _ if order == [0, 1, 2] => rgba.extend(samples),
                        _ => rgba.extend([samples[order[0]], samples[order[1]], samples[order[2]], a]),
                    }
                }
            }
            count -= n;
            if count > 0 {
                offset += n * dx;
            }
        }
        Ok(())
    };
    let interlaced = if options.is_some() && progressive != 3 {
        progressive != 0
    } else {
        !(2..=4).contains(&height)
    };
    // An indexed GIF can be collected directly in LZW input order.
    if gif_raw && interlaced {
        for (start, step) in gif_codec::PASSES {
            for i in (start as i32..height).step_by(step) {
                copy((y + i * dy) * stride + x, width)?;
            }
        }
    } else if width == stride && dy == 1 {
        copy(y * stride, width * height)?;
    } else {
        for i in 0..height {
            copy((y + i * dy) * stride + x, width)?;
        }
    }
    if format == Some(ImageFormat::Gif) {
        let encoded = if gif_raw {
            let colors = indexed::colors(&mut caller, palette)?;
            gif_codec::encode_samples(width, height, &rgba, interlaced, kind, &colors)
        } else {
            gif_codec::encode(width, height, rgba, interlaced)
        };
        let Some(mut bytes) = encoded else {
            return Ok((template, -1));
        };
        if let Some(metadata) = text {
            use wasmtime::error::Context;
            let output = metadata.data(&caller)?.and_then(|v| v.downcast_ref::<reader::gif_metadata::Output>())
                .context("GIF output metadata")?;
            if output.apply(&mut bytes, kind == 10).is_none() {
                return Ok((template, -1));
            }
        }
        return Ok((bytes_array(&mut caller, &template, &bytes)?, 1));
    }
    let quality = quality.clamp(0, 100) as u8;
    if format == Some(ImageFormat::Jpeg) {
        let (Ok(w), Ok(h)) = (u16::try_from(width), u16::try_from(height)) else {
            return Ok((template, -1));
        };
        if compression_mode == 0 {
            return Ok((template, -1));
        }
        let tables = if let Some(opts) = options {
            jpeg::tables(&mut caller, opts, table_base)?
        } else {
            vec![]
        };
        let mut bytes = Vec::new();
        let mut encoder = jpeg_encoder::Encoder::new(&mut bytes, quality);
        let mut wide = false;
        if !tables.is_empty() && compression_mode == 3 {
            let Some(q) = jpeg_tables::read_quantizers(&tables, true) else {
                return Ok((template, -1));
            };
            wide = q.iter().flatten().any(|&v| v > 255);
            if color == Input::Rgba {
                color = jpeg_tables::prepare_pixels(&mut rgba, w, h, &q, encoder.sampling_factor());
            }
            jpeg_tables::configure(&mut encoder, &q);
        }
        encoder.set_progressive(progressive != 0);
        encoder.set_optimized_huffman_tables(optimize != 0);
        if encoder.encode(&rgba, w, h, color).is_err() {
            return Ok((template, -1));
        }
        if !tables.is_empty() {
            let mut emitted = Vec::new();
            let keep = progressive != 0 || optimize != 0;
            if jpeg_tables::separate(&mut bytes, 0, &mut emitted, keep, wide).is_none()
                || (!keep
                    && jpeg_huffman::Recode::new(&emitted, &tables)
                        .and_then(|map| map.apply(&mut bytes, 0))
                        .is_none())
            {
                return Ok((template, -1));
            }
        }
        return Ok((bytes_array(&mut caller, &template, &bytes)?, 1));
    }
    let dimensions = png_output::dimensions([compression, tile_width, tile_height]);
    let text = png_text::for_output(&mut caller, text)?;
    let key = png_output::color_key(orientation, optimize, share_tables);
    if format == Some(ImageFormat::Png)
        && (dimensions.is_some()
            || text.is_some()
            || key.is_some()
            || progressive != 0
            || matches!(compression_mode, 0 | 2))
    {
        let output = png_output::Output {
            key,
            dimensions,
            width: width as usize,
            height: height as usize,
            depth: png::BitDepth::Eight,
            color: if opaque {
                png::ColorType::Rgb
            } else {
                png::ColorType::Rgba
            },
            interlaced: progressive != 0,
            compression: compression_mode,
            quality: quality.into(),
        };
        let channels = output.color.samples();
        let bytes = output.encode(&[], text.as_ref(), |x, y, step, _, row| {
            let start = (y * output.width + x) * 4;
            for (dst, src) in row
                .chunks_exact_mut(channels)
                .zip(rgba[start..].chunks_exact(4).step_by(step))
            {
                dst.copy_from_slice(&src[..channels]);
            }
            Ok(())
        })?;
        return Ok((bytes_array(&mut caller, &template, &bytes)?, 1));
    }
    let alpha = if opaque || (tiff && tiff_channels < 4) {
        AlphaType::Opaque
    } else if associated {
        AlphaType::Premul
    } else {
        AlphaType::Unpremul
    };
    let Some(format) = format else {
        let tables = if compression == 7 && share_tables != 0 {
            let mut data = vec![0u8; template.len(&caller)? as usize];
            template.copy_i8_range_to_slice(&mut caller, 0, &mut data)?;
            Some(data)
        } else {
            None
        };
        let Some(bytes) = tiff::encode(
            tiff::Source {
                little_endian,
                width,
                height,
                pixels: &rgba,
                wide,
                alpha,
                gray_extra: (tiff_channels == 2).then_some(if tiff_order[1] != (if pair_input { 1 } else { 3 })
                    || matches!(kind, GRAY_AUX8 | GRAY_AUX16) {
                    0 // Unspecified sample, even when the original had an alpha band.
                } else if associated { 1 } else { 2 }),
                // A single selected component is a gray sample, even when the
                // source raster is RGB or RGBA. It has no source palette.
                single_kind: if tiff_channels == 1 { if wide { 11 } else { 10 } } else { single_kind },
                palette: &indexed::colors(&mut caller, palette.filter(|_| single_kind != 0))?,
            },
            compression,
            tile_width,
            tile_height,
            quality,
            tables.as_deref(),
        ) else {
            return Ok((template, -1));
        };
        return Ok((bytes_array(&mut caller, &template, &bytes)?, 1));
    };
    let info = ImageInfo::new(width, height, ColorType::Rgba8888, alpha);
    let Some(image) = Image::from_raster_data_owned(info, rgba, width as usize * 4) else {
        return Ok((template, -1));
    };
    let encoded = match format {
        ImageFormat::Png => PngEncoder::new().encode_bytes(&image),
        ImageFormat::Wbmp => WbmpEncoder::new().encode_bytes(&image),
        _ => return Ok((template, 0)),
    };
    match encoded {
        Ok(bytes) => Ok((bytes_array(&mut caller, &template, &bytes)?, 1)),
        Err(_) => Ok((template, -1)),
    }
}

// TIFF and JPEG may append the source band list after the common options.
// Old JPEG writers append a table byte count directly at offset 17. A valid
// tables-only stream with DQT or DHT segments is longer than four bytes.
fn write_bands<T>(
    c: &mut Caller<'_, T>,
    opts: Option<GuestArray>,
) -> Result<(Option<Vec<i32>>, u32)> {
    let Some(opts) = opts else {
        return Ok((None, 17));
    };
    let len = opts.len(&*c)?;
    if len > 17 {
        let mut count = [0];
        opts.copy_i32_range_to_slice(&mut *c, 17, &mut count)?;
        let n = count[0] as u32;
        if n <= 4 && len >= 18 + n {
            let mut bands = vec![0; n as usize];
            opts.copy_i32_range_to_slice(&mut *c, 18, &mut bands)?;
            return Ok((Some(bands), 18 + n));
        }
    }
    Ok((None, 17))
}
