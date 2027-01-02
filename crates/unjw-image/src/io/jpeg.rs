//! The option vector has a fixed prefix and, only for abbreviated JPEG,
//! a tables-only stream. It lives for a single read or write.
use unjw_host_wasmtime::object::RootedGcExt as _;
use unjw_host_wasmtime::object::Payload;
use super::*;

pub(super) fn push_packed(out: &mut Vec<u8>, pixel: i32, kind: i32, order: [usize; 3], luma: bool) {
    let (shift, green_mask) = if kind == 8 { (11, 63) } else { (10, 31) };
    let samples = [(pixel >> shift) & 31, (pixel >> 5) & green_mask, pixel & 31];
    let max = [31, green_mask, 31];
    let scale = |v: i32, limit: i32| ((v * 255 + limit / 2) / limit) as u8;
    if luma {
        let src = order[0];
        out.push(scale(samples[src], max[src]));
        return;
    }
    // JPEGImageWriter keeps the original sample sizes for a full permutation.
    // Keep source scaling if a green sample would exceed a five-bit slot.
    let overflow = samples[1] > 31 && order[1] != 1;
    for (dst, src) in order.into_iter().enumerate() {
        out.push(scale(samples[src], max[if overflow { src } else { dst }]));
    }
    out.push(255);
}

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ImageJpegOptions.name(),
        |mut c: Caller<'_, T>,
         opts: GuestArray,
         q: GuestArray,
         dc: GuestArray,
         ac: GuestArray|
         -> Result<Option<GuestArray>> {
            let n = opts.len(&c)? as usize;
            // The two pass-selection fields are unused by abbreviated JPEG.
            let n = if n == 16 { 14 } else { n };
            if !matches!(n, 14 | 17..=22)
                && n != unjw::wasm::archive_runtime::image_storage::BAND_OPTIONS
            {
                return Ok(None);
            }
            let mut words = vec![0i32; n];
            opts.copy_i32_range_to_slice(&mut c, 0, &mut words)?;
            let mut stream = vec![0xff, 0xd8];
            for (kind, tables) in [q, dc, ac].into_iter().enumerate() {
                let count = tables.len(&c)?;
                if count > 4 {
                    return Ok(None);
                }
                for index in 0..count {
                    let value = tables.get(&mut c, index)?;
                    let Some(table) = value.unwrap_anyref() else {
                        return Ok(None);
                    };
                    let table = table.unwrap_rooted_struct(&mut c)?;
                    let value = table.payload_field(&mut c, 0)?;
                    let Some(a) = value.unwrap_anyref() else {
                        return Ok(None);
                    };
                    let a = a.unwrap_rooted_array(&mut c)?;
                    if kind == 0 {
                        if a.len(&c)? != 64 {
                            return Ok(None);
                        }
                        let mut values = [0; 64];
                        a.copy_i32_range_to_slice(&mut c, 0, &mut values)?;
                        let wide = values.iter().any(|&v| v > 255);
                        let (len, precision) = if wide { (131, 16) } else { (67, 0) };
                        stream.extend([0xff, 0xdb, 0, len, precision | index as u8]);
                        for i in jpeg_tables::ZIGZAG {
                            let value = values[i];
                            if !(1..=32767).contains(&value) {
                                return Ok(None);
                            }
                            if wide {
                                stream.extend((value as u16).to_be_bytes());
                            } else {
                                stream.push(value as u8);
                            }
                        }
                    } else {
                        let value = table.payload_field(&mut c, 1)?;
                        let Some(symbols) = value.unwrap_anyref() else {
                            return Ok(None);
                        };
                        let symbols = symbols.unwrap_rooted_array(&mut c)?;
                        let len = a.len(&c)? as usize;
                        let num = symbols.len(&c)? as usize;
                        if len > 16 || num > 256 {
                            return Ok(None);
                        }
                        let mut sizes = [0u16; 16];
                        let mut values = [0u16; 256];
                        a.copy_i16_range_to_slice(&mut c, 0, &mut sizes[..len])?;
                        symbols.copy_i16_range_to_slice(&mut c, 0, &mut values[..num])?;
                        if sizes.iter().map(|&x| x as usize).sum::<usize>() != num
                            || sizes.iter().chain(&values[..num]).any(|&v| v > 255)
                        {
                            return Ok(None);
                        }
                        stream.extend([0xff, 0xc4]);
                        stream.extend(((19 + num) as u16).to_be_bytes());
                        stream.push(((kind - 1) * 16 + index as usize) as u8);
                        stream.extend(sizes.iter().chain(&values[..num]).map(|&v| v as u8));
                    }
                }
            }
            stream.extend([0xff, 0xd9]);
            words.push(stream.len() as i32);
            for part in stream.chunks(4) {
                let mut bytes = [0; 4];
                bytes[..part.len()].copy_from_slice(part);
                words.push(i32::from_le_bytes(bytes));
            }
            let ty = opts.ty(&c)?;
            let pre = ArrayRefPre::new(&mut c, ty);
            let result = ArrayRef::new(&mut c, &pre, &Val::I32(0), words.len() as u32)?;
            result.copy_i32_range_from_slice(&mut c, 0, &words)?;
            Ok(Some(result))
        },
    )?;
    Ok(())
}

pub(super) fn tables<T>(c: &mut Caller<'_, T>, opts: GuestArray, base: u32) -> Result<Vec<u8>> {
    let count = opts.len(&*c)?;
    if count <= base {
        return Ok(Vec::new());
    }
    // Four 16-bit DQT and eight DHT markers with at most 256 symbols each.
    if count - base > 689 {
        return Ok(vec![0]);
    }
    let mut words = vec![0; (count - base) as usize];
    opts.copy_i32_range_to_slice(&mut *c, base, &mut words)?;
    let size = words[0] as usize;
    if size > 4 * (words.len() - 1) || size < 4 {
        return Ok(vec![0]);
    }
    Ok(words[1..]
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .take(size)
        .collect())
}

pub(super) fn restore(input: &[u8], tables: &[u8]) -> Option<Vec<u8>> {
    let header = jpeg_tables::table_segments(tables)?;
    let mut bytes = Vec::with_capacity(input.len().checked_add(header.len())?);
    bytes.extend_from_slice(header);
    bytes.extend_from_slice(input.strip_prefix(&[0xff, 0xd8])?);
    Some(bytes)
}

use jpeg_decoder::{ColorTransform, Decoder, PixelFormat};

fn triples(bytes: &[u8], width: i32, height: i32, transform: ColorTransform) -> Option<Vec<u8>> {
    if !valid_size(width, height) {
        return None;
    }
    let n = width as usize * height as usize;
    let mut decoder = Decoder::new(bytes);
    decoder.set_max_decoding_buffer_size(n * 3);
    decoder.set_color_transform(transform);
    decoder.read_info().ok()?;
    let info = decoder.info()?;
    if info.pixel_format != PixelFormat::RGB24
        || (i32::from(info.width), i32::from(info.height)) != (width, height)
    {
        return None;
    }
    let pixels = decoder.decode().ok()?;
    if pixels.len() != n * 3 {
        return None;
    }
    Some(pixels)
}

// Keep Y before clipping in RGB conversion. Compact in place without
// allocating another full-size raster.
pub(super) fn luma(bytes: &[u8], width: i32, height: i32) -> Option<gray_png::Samples> {
    let mut pixels = triples(bytes, width, height, ColorTransform::RGB)?;
    let n = pixels.len() / 3;
    for i in 0..n {
        pixels[i] = pixels[3 * i];
    }
    pixels.truncate(n);
    Some(gray_png::Samples::single(width, height, 10, pixels))
}

pub(super) struct Frame {
    pub channels: usize,
    pub rgb: bool,
    override_transform: Option<ColorTransform>,
    has_icc: bool,
    conversion: Option<icc::Transform>,
}

impl Frame {
    // Explicit band transfers and luma reads bypass the RGB color conversion.
    // Keep the common case on the existing decoder without a second header scan.
    pub fn prepare_rgb(&mut self, bytes: &[u8]) -> std::result::Result<(), i32> {
        use skia_rs_core::{IccColorSpace, IccProfile};
        if self.channels != 3 || !self.has_icc {
            return Ok(());
        }
        // jpeg-decoder reassembles APP2 chunks in sequence-number order.
        let mut decoder = Decoder::new(bytes);
        if decoder.read_info().is_err() {
            return Ok(());
        }
        let Some(data) = decoder.icc_profile() else {
            return Ok(());
        };
        let Some(size) = data.first_chunk::<4>().map(|b| u32::from_be_bytes(*b) as usize) else {
            return Ok(());
        };
        let Some(data) = data.get(..size) else {
            return Ok(());
        };
        let Some(profile) = IccProfile::from_bytes(data) else {
            return Ok(());
        };
        match profile.color_space {
            IccColorSpace::Gray | IccColorSpace::Cmyk => return Err(-2),
            IccColorSpace::Rgb => {
                self.conversion = icc::Transform::from_profile(data)
                    .map_err(|()| unjw::wasm::archive_runtime::image_storage::PROFILE_CONVERSION_ERROR)?;
            }
            _ => {}
        }
        Ok(())
    }

    pub fn decode(self, bytes: &[u8], width: i32, height: i32) -> Option<Image> {
        let transform = if self.conversion.is_some() {
            if self.rgb {
                ColorTransform::RGB
            } else {
                ColorTransform::YCbCr
            }
        } else if let Some(transform) = self.override_transform {
            transform
        } else {
            return decode_image(bytes).ok();
        };
        let mut data = triples(bytes, width, height, transform)?;
        if let Some(conversion) = self.conversion {
            conversion.apply(&mut data);
        }
        let count = data.len() / 3;
        data.resize(count * 4, 255);
        for i in (0..count).rev() {
            data.copy_within(i * 3..i * 3 + 3, i * 4);
            data[i * 4 + 3] = 255;
        }
        let info = ImageInfo::new(width, height, ColorType::Rgba8888, AlphaType::Opaque);
        Image::from_raster_data_owned(info, data, width as usize * 4)
    }
}

pub(super) fn components(bytes: &[u8]) -> Option<usize> {
    frame(bytes).map(|frame| frame.channels)
}

// Inspect the first frame header only. Skip APP segments by length so
// embedded thumbnails do not override the main image's component count.
pub(super) fn frame(bytes: &[u8]) -> Option<Frame> {
    let mut jfif = false;
    let mut adobe = None;
    let mut has_icc = false;
    let mut data = bytes.strip_prefix(&[0xff, 0xd8])?;
    loop {
        data = data.strip_prefix(&[0xff])?;
        while data.first() == Some(&0xff) {
            data = &data[1..];
        }
        let (&marker, rest) = data.split_first()?;
        if matches!(marker, 0xda | 0xd9) {
            return None;
        }
        let len = usize::from(u16::from_be_bytes(rest.get(..2)?.try_into().ok()?));
        if len < 2 {
            return None;
        }
        let segment = rest.get(..len)?;
        if marker == 0xe0 && segment[2..].starts_with(b"JFIF\0") {
            jfif = true;
        }
        if marker == 0xe2 && segment[2..].starts_with(b"ICC_PROFILE\0") {
            has_icc = true;
        }
        if marker == 0xee && len >= 14 && segment[2..].starts_with(b"Adobe") {
            adobe = Some(segment[13]);
        }
        if matches!(marker,0xc0..=0xc3|0xc5..=0xc7|0xc9..=0xcb|0xcd..=0xcf) {
            let count = usize::from(*segment.get(7)?);
            if len < 8 + count * 3 {
                return None;
            }
            // OpenJDK gives JFIF and Adobe APP14 precedence over component
            // identifiers. jpeg-decoder prefers the identifiers R,G,B or 1,2,3.
            let mut frame = Frame {
                channels: count,
                rgb: false,
                override_transform: None,
                has_icc,
                conversion: None,
            };
            if count == 3 {
                let ids = [segment[8], segment[11], segment[14]];
                frame.rgb = !jfif && adobe.map_or(ids == *b"RGB", |value| value == 0);
                frame.override_transform = match (ids, frame.rgb) {
                    ([1, 2, 3], true) => Some(ColorTransform::RGB),
                    ([b'R', b'G', b'B'], false) => Some(ColorTransform::YCbCr),
                    _ => None,
                };
            }
            return Some(frame);
        }
        data = &rest[len..];
    }
}
