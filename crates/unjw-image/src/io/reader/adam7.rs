//! Partial reads stop at the last requested Adam7 pass. PNG shares one
//! Deflate stream across passes, so preceding pass rows must be consumed.
use super::*;
use gray_png::Samples;
use unjw::wasm::archive_runtime::image_storage::{SPARSE_RGB, SPARSE_SAMPLE};
use png::ColorType;

// Visit only headers before the first IDAT. Never scan compressed pixels
// for chunk names or allocate a buffer based on a chunk's declared length.
fn before_pixels<'a>(data: &'a [u8], name: &[u8; 4]) -> Option<&'a [u8]> {
    let mut chunks = data.get(8..)?;
    while let Some(header) = chunks.get(..8) {
        let len = u32::from_be_bytes(header[..4].try_into().ok()?) as usize;
        let rest = chunks[8..].get(len..)?.get(4..)?;
        if &header[4..] == name {
            return chunks[8..].get(..len);
        }
        if matches!(&header[4..], b"IDAT" | b"IEND") {
            break;
        }
        chunks = rest;
    }
    None
}

pub(super) fn static_image(data: &[u8]) -> bool {
    before_pixels(data, b"acTL").is_none()
}

pub(super) fn dimensions(data: &[u8]) -> Option<[i32; 3]> {
    let bytes = before_pixels(data, b"pHYs")?;
    if bytes.len() != 9 || bytes[8] > 1 {
        return None;
    }
    Some([
        i32::from_be_bytes(bytes[..4].try_into().ok()?),
        i32::from_be_bytes(bytes[4..8].try_into().ok()?),
        i32::from(bytes[8]) + 1,
    ])
}

// In sampled coordinates the source Adam7 pattern still repeats every
// eight rows and columns, including after cropping and subsampling.
fn pass_mask(x: &Axis, y: &Axis, min: i32, count: i32) -> [i32; 8] {
    let mut mask = [0; 8];
    for (pass, &(x0, y0, dx, dy)) in png_output::ADAM7.iter().enumerate() {
        if (pass as i32) < min || pass as i32 >= min.saturating_add(count) {
            continue;
        }
        for (row, bits) in mask.iter_mut().enumerate() {
            let sy = (y.start + row * (y.step % 8)) % 8;
            if sy % dy != y0 {
                continue;
            }
            for col in 0..8 {
                if (x.start + col * (x.step % 8)) % dx == x0 {
                    *bits |= 1 << col;
                }
            }
        }
    }
    mask
}

pub(super) fn read<T>(
    c: &mut Caller<'_, T>,
    template: GuestArray,
    src: &Source,
    options: &[i32; 14],
    [min, count]: [i32; 2],
    x: &Axis,
    y: &Axis,
    selection: Option<&[i32; 12]>,
    palette: &mut indexed::Output,
) -> Result<ResultImage> {
    let failed = || (template, 0, 0, 0, 0, -1);
    let existing = options[10] > 0;
    let target = options[12];
    let (reader, layout) = if let Some((reader, kind, colors)) = Samples::reader(
        &src.data,
        existing,
        gray_png::Layout::use_key(src.java8, target),
        true,
    ) {
        let mut layout = kind;
        if !existing {
            let Some(output) = src.sample_destination(layout.kind, &colors, target) else {
                return Ok(failed());
            };
            layout.kind = output;
            if target == 0 {
                palette.set(c, template, &colors)?;
            }
        }
        (reader, Some(layout))
    } else {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(src.data.as_slice()));
        if selection.is_none() && src.data[25] != 0 && src.data[24] != 16 {
            decoder.set_transformations(png::Transformations::normalize_to_color8());
        }
        let Ok(reader) = decoder.read_info() else {
            return Ok(failed());
        };
        (reader, None)
    };
    let info = reader.info();
    let (width, height) = (src.width as usize, src.height as usize);
    if info.size() != (width as u32, height as u32) || info.animation_control.is_some() {
        return Ok(failed());
    }
    let explicit = selection.is_some_and(|bands| bands[0] != -1 || bands[5] != -1);
    let kind = if existing && selection.is_some() && (explicit || layout.is_none()) {
        target
    } else if let Some(gray) = layout {
        let kind = gray.kind;
        if existing && !gray.accepts(target) {
            return Ok(failed());
        }
        kind
    } else if !existing && matches!(src.data.get(24..26), Some([16, 2 | 6])) {
        wide_kind(info, src.java8)
    } else if src.data[24] == 8 && matches!(src.data[25], 2 | 6) {
        match src.png_destination(info.trns.is_some(), existing, target) {
            Ok(kind) => kind,
            Err(status) => return Ok((template, 0, 0, 0, 0, status)),
        }
    } else if reader.output_color_type().0 == ColorType::Rgb {
        5
    } else {
        6
    };
    let mapping = if png_bands::wide_channels(kind).is_some() || selection.is_some() && (explicit || layout.is_none()) {
        let extra = selection.unwrap_or(&[-1; 12]);
        match bands::Mapping::new(info, kind, extra, src.java8) {
            Ok(mapping) => Some(mapping),
            Err(status) => return Ok((template, 0, 0, 0, 0, status)),
        }
    } else {
        None
    };
    transfer(
        c,
        template,
        reader,
        layout,
        kind,
        options,
        [min, count],
        x,
        y,
        selection,
        mapping,
    )
}

fn wide_kind(info: &png::Info<'_>, legacy: bool) -> i32 {
    use unjw::wasm::archive_runtime::image_storage::{RGB16, RGBA16};
    if info.color_type == ColorType::Rgba || (!legacy && info.trns.is_some()) {
        RGBA16
    } else {
        RGB16
    }
}

pub(in super::super) fn full_wide<T>(
    c: &mut Caller<'_, T>, template: GuestArray, data: &[u8], legacy: bool,
) -> Result<(GuestArray, i32, i32, i32)> {
    let Ok(reader) = png::Decoder::new(std::io::Cursor::new(data)).read_info() else {
        return Ok((template, 0, 0, -1));
    };
    let info = reader.info();
    let (w, h) = info.size();
    if !valid_size(w as i32, h as i32) || info.animation_control.is_some() {
        return Ok((template, 0, 0, -1));
    }
    let kind = wide_kind(info, legacy);
    let Ok(mapping) = bands::Mapping::new(info, kind, &[-1; 12], legacy) else {
        return Ok((template, 0, 0, -1));
    };
    let axis = |n| Axis { start: 0, step: 1, count: n as usize, dst: 0 };
    let (pixels, _, _, width, height, kind) = transfer(
        c, template, reader, None, kind, &[0;14], [0,7], &axis(w), &axis(h), None, Some(mapping),
    )?;
    Ok((pixels, width, height, kind))
}

// ImageIO.read has no selection or translated destination. Use the same row
// transfer as ImageReader without cloning the compressed input into a Source.
pub(in super::super) fn full_samples<T>(
    c: &mut Caller<'_, T>,
    template: GuestArray,
    reader: png::Reader<std::io::Cursor<&[u8]>>,
    layout: gray_png::Layout,
) -> Result<(GuestArray, i32, i32, i32)> {
    let (w, h) = reader.info().size();
    let full = |size| Axis {
        start: 0,
        step: 1,
        count: size as usize,
        dst: 0,
    };
    let (pixels, _, _, width, height, kind) = transfer(
        c,
        template,
        reader,
        Some(layout),
        layout.kind,
        &[0; 14],
        [0, 7],
        &full(w),
        &full(h),
        None,
        None,
    )?;
    Ok((pixels, width, height, kind))
}

fn transfer<T>(
    c: &mut Caller<'_, T>,
    template: GuestArray,
    mut reader: png::Reader<std::io::Cursor<&[u8]>>,
    layout: Option<gray_png::Layout>,
    kind: i32,
    options: &[i32; 14],
    [min, count]: [i32; 2],
    x: &Axis,
    y: &Axis,
    selection: Option<&[i32; 12]>,
    mapping: Option<bands::Mapping>,
) -> Result<ResultImage> {
    let failed = || (template, 0, 0, 0, 0, -1);
    let existing = options[10] > 0;
    let target = options[12];
    let info = reader.info();
    let (width, height) = (info.width as usize, info.height as usize);
    let (color, depth) = reader.output_color_type();
    let raw = layout.is_some();
    let transparency = info.trns.as_deref().and_then(|key| match key {
        [v] => Some(i32::from(*v)),
        [hi, lo] => Some(i32::from(u16::from_be_bytes([*hi, *lo]))),
        _ => None,
    });
    let interlaced = info.interlaced;
    let (w, h) = if existing {
        (x.count, y.count)
    } else {
        (x.dst + x.count, y.dst + y.count)
    };
    let words = if png_bands::wide_channels(kind).is_some() { 2 } else { 1 };
    let direct = existing && selection.is_some();
    let (result, base, stride) = if let Some(extra) = selection.filter(|_| existing) {
        let Some((base, stride)) = bands::destination(options, extra, template.len(&*c)? / words as u32) else {
            return Ok(failed());
        };
        (template, base, stride)
    } else {
        let ty = template.ty(&*c)?;
        let pre = ArrayRefPre::new(&mut *c, ty);
        let result = ArrayRef::new(
            &mut *c,
            &pre,
            &Val::I32(0),
            (w * h * words) as u32 + if existing { 8 } else { 0 },
        )?;
        if existing {
            result.copy_i32_range_from_slice(
                &mut *c,
                (w * h) as u32,
                &pass_mask(x, y, min, count),
            )?;
        }
        (result, 0, w)
    };
    let mut chunk = [0i32; 4096];
    let passes: &[_] = if interlaced {
        &png_output::ADAM7
    } else {
        &[(0, 0, 1, 1)]
    };
    for (pass, &(x0, y0, dx, dy)) in passes.iter().enumerate() {
        if pass as i32 >= min.saturating_add(count) {
            break;
        }
        if width <= x0 {
            continue;
        }
        let column = (0..dx.min(x.count)).find(|&i| (x.start + i * x.step) % dx == x0);
        // Adam7 strides are powers of two. Intersect the pass grid with
        // the requested sampling grid in output coordinates.
        let step = (dx >> x.step.trailing_zeros().min(dx.trailing_zeros())).max(1);
        for sy in (y0..height).step_by(dy) {
            let Ok(Some(row)) = reader.next_row() else {
                return Ok(failed());
            };
            if (pass as i32) < min || sy < y.start || !(sy - y.start).is_multiple_of(y.step) {
                continue;
            }
            let Some(column) = column else {
                continue;
            };
            let j = (sy - y.start) / y.step;
            if j >= y.count {
                continue;
            }
            let data = row.data();
            let offset = if direct {
                base + (j + y.dst) * stride + x.dst
            } else if existing {
                j * w
            } else {
                (j + y.dst) * w + x.dst
            };
            // Preserve samples from previous passes in the guest output.
            // At most one short row segment is copied back at a time.
            let capacity = chunk.len() / words;
            for first in (column..x.count).step_by(capacity) {
                let len = capacity.min(x.count - first);
                let dst = ((offset + first) * words) as u32;
                if words == 2 {
                    let Some(mapping) = &mapping else { return Ok(failed()) };
                    let pairs = &mut chunk[..len * 2];
                    if direct || step > 1 {
                        result.copy_i32_range_to_slice(&mut *c, dst, pairs)?;
                    }
                    for (i, pair) in pairs.chunks_exact_mut(2).enumerate().step_by(step) {
                        let sx = x.start + (first + i) * x.step;
                        let old = if direct { pair[0] as u32 as u64 | ((pair[1] as u64) << 32) } else { 0 };
                        let pixel = mapping.transfer_bits(data, sx / dx, old);
                        pair[0] = pixel as i32;
                        pair[1] = (pixel >> 32) as i32;
                    }
                    result.copy_i32_range_from_slice(&mut *c, dst, pairs)?;
                    continue;
                }
                if direct && (mapping.is_some() || step > 1) {
                    result.copy_i32_range_to_slice(&mut *c, dst, &mut chunk[..len])?;
                } else if step > 1 {
                    if pass as i32 == min || y0 != 0 {
                        chunk[..len].fill(0);
                    } else {
                        result.copy_i32_range_to_slice(&mut *c, dst, &mut chunk[..len])?;
                    }
                }
                for i in (0..len).step_by(step) {
                    let sx = x.start + (first + i) * x.step;
                    let px = &mut chunk[i];
                    let col = sx / dx;
                    *px = if let Some(ref mapping) = mapping {
                        mapping.transfer(data, col, *px)
                    } else if let Some(gray) = layout {
                        gray.sample(data, col, if existing { target } else { kind })
                    } else {
                        let pos = col * color.samples();
                        let (r, g, b, a) = match color {
                            ColorType::Rgb => (data[pos], data[pos + 1], data[pos + 2], 255),
                            ColorType::Rgba => {
                                (data[pos], data[pos + 1], data[pos + 2], data[pos + 3])
                            }
                            ColorType::GrayscaleAlpha => {
                                (data[pos], data[pos], data[pos], data[pos + 1])
                            }
                            ColorType::Grayscale => {
                                let value = Samples::row_sample(Samples::kind(depth), data, col);
                                let transparent = transparency == Some(value);
                                let v = Samples::scale(Samples::kind(depth), value, 10) as u8;
                                (v, v, v, if transparent { 0 } else { 255 })
                            }
                            _ => return Ok(failed()),
                        };
                        match (existing, kind) {
                            (false, 1 | 5) => i32::from_be_bytes([0, r, g, b]),
                            (false, 4) => i32::from_be_bytes([0, b, g, r]),
                            _ => i32::from_be_bytes([a, r, g, b]),
                        }
                    };
                }
                result.copy_i32_range_from_slice(&mut *c, dst, &chunk[..len])?;
            }
        }
    }
    // Finish the final IDAT just as next_frame does. A partial Adam7
    // request must not force decoding of any later pass.
    if (!interlaced || min.saturating_add(count) >= 7) && !matches!(reader.next_row(), Ok(None)) {
        return Ok(failed());
    }
    let status = if !existing {
        kind
    } else if direct {
        unjw::wasm::archive_runtime::image_storage::BANDS_WRITTEN
    } else if raw {
        SPARSE_SAMPLE
    } else {
        SPARSE_RGB
    };
    Ok((
        result,
        x.dst as i32,
        y.dst as i32,
        w as i32,
        h as i32,
        status,
    ))
}

// Metadata needs the original tRNS length, including explicit opaque entries.
// The raster palette has already lost that information. Transfer one bounded
// array: transparency count, three color-key samples, then padded ARGB entries.
pub(super) fn metadata_colors(data: &[u8]) -> Option<Vec<i32>> {
    let depth = *data.get(24)?;
    let color = *data.get(25)?;
    let key = before_pixels(data, b"tRNS").unwrap_or_default();
    let palette = if matches!(color, 2 | 3 | 6) {
        before_pixels(data, b"PLTE").unwrap_or_default()
    } else {
        &[]
    };
    let limit = if color == 3 { 1 << depth.min(8) } else { 256 };
    let n = (palette.len() / 3).min(limit);
    let count = if n == 0 {
        0
    } else {
        gray_png::palette_entries(n)
    };
    let alpha = match color {
        0 if key.len() == 2 => 1,
        2 if key.len() == 6 => 3,
        3 => key.len().min(count),
        _ => 0,
    };
    if count == 0 && alpha == 0 {
        return None;
    }
    let mut values = vec![0; 4 + count];
    values[0] = alpha as i32;
    if color != 3 {
        for (dst, pair) in values[1..4].iter_mut().zip(key.chunks_exact(2).take(alpha)) {
            *dst = i32::from(u16::from_be_bytes([pair[0], pair[1]]));
        }
    }
    for (i, dst) in values[4..].iter_mut().enumerate() {
        let rgb = palette.get(i * 3..i * 3 + 3).unwrap_or(&[0; 3]);
        let a = if color == 3 && i < alpha { key[i] } else { 255 };
        *dst = i32::from_be_bytes([a, rgb[0], rgb[1], rgb[2]]);
    }
    Some(values)
}
