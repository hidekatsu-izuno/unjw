//! Classic TIFF adapter for Skia raster images. skia-rs-codec 0.6
//! recognizes TIFF magic as camera RAW and has no general TIFF writer.
use super::*;
use unjw::wasm::archive_runtime::image_storage::{GRAY_INDEXED, GRAY2, GRAY4};
use std::borrow::Cow;

pub(super) fn magic(b: &[u8]) -> bool {
    b.starts_with(b"II*\0") || b.starts_with(b"MM\0*")
}

mod fax;
use super::jpeg_tables::{self as shared, table_segments};
mod write;
pub(super) use write::{Source, encode};

struct Directory<'a> {
    data: &'a [u8],
    entries: &'a [u8],
    le: bool,
}
impl Directory<'_> {
    fn short(&self, b: &[u8]) -> u16 {
        let a = [b[0], b[1]];
        if self.le {
            u16::from_le_bytes(a)
        } else {
            u16::from_be_bytes(a)
        }
    }
    fn long(&self, b: &[u8]) -> u32 {
        let a = [b[0], b[1], b[2], b[3]];
        if self.le {
            u32::from_le_bytes(a)
        } else {
            u32::from_be_bytes(a)
        }
    }
    // Read offset/count tables in place. A large tiled image can have one
    // entry per pixel and must not require two extra heap-sized vectors.
    fn values(
        &self,
        tag: u16,
        limit: usize,
        default: u32,
    ) -> Option<impl ExactSizeIterator<Item = u32> + '_> {
        let (bytes, size) =
            if let Some(e) = self.entries.chunks_exact(12).find(|e| self.short(e) == tag) {
                let size = match self.short(&e[2..]) {
                    3 => 2,
                    4 => 4,
                    _ => return None,
                };
                let n = self.long(&e[4..]) as usize;
                if n == 0 || n > limit {
                    return None;
                }
                let len = size * n;
                let bytes = if len <= 4 {
                    &e[8..]
                } else {
                    self.data.get(self.long(&e[8..]) as usize..)?
                };
                (bytes.get(..len)?, size)
            } else {
                (&[][..], 1)
            };
        let n = (bytes.len() / size).max(1);
        Some((0..n).map(move |i| match size {
            2 => u32::from(self.short(&bytes[i * 2..])),
            4 => self.long(&bytes[i * 4..]),
            _ => default,
        }))
    }

    // TIFF Technical Note #2 stores a JPEG tables-only stream in tag 347.
    // No tag means each JPEG block is self-contained.
    fn jpeg_tables(&self) -> Option<&[u8]> {
        let Some(e) = self.entries.chunks_exact(12).find(|e| self.short(e) == 347) else {
            return Some(&[]);
        };
        let len = self.long(&e[4..]) as usize;
        if self.short(&e[2..]) != 7 || len < 4 {
            return None;
        }
        let bytes = if len == 4 {
            &e[8..]
        } else {
            self.data.get(self.long(&e[8..]) as usize..)?.get(..len)?
        };
        table_segments(bytes)
    }

    fn scalar(&self, tag: u16, default: u32) -> Option<u32> {
        self.values(tag, 1, default)?.next()
    }
}

fn unpack(input: &[u8], len: usize, compression: u32) -> Option<Cow<'_, [u8]>> {
    match compression {
        1 => Some(Cow::Borrowed(input.get(..len)?)),
        5 => {
            // TIFF increases LZW code width one entry earlier than GIF.
            // One extra byte distinguishes exact fills from excess output.
            let mut out = vec![0; len + 1];
            let mut decoder =
                weezl::decode::Decoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8);
            let (mut read, mut written) = (0, 0);
            loop {
                let result = decoder.decode_bytes(&input[read..], &mut out[written..]);
                read += result.consumed_in;
                written += result.consumed_out;
                if written > len {
                    return None;
                }
                match result.status.ok()? {
                    weezl::LzwStatus::Done => break,
                    weezl::LzwStatus::NoProgress => return None,
                    weezl::LzwStatus::Ok => {}
                }
            }
            if written != len {
                return None;
            }
            out.truncate(len);
            Some(Cow::Owned(out))
        }
        8 | 32946 => {
            let mut out = vec![0; len];
            let (bytes, status) =
                zlib_rs::inflate::decompress_slice(&mut out, input, Default::default());
            if status != zlib_rs::ReturnCode::Ok || bytes.len() != len {
                return None;
            }
            Some(Cow::Owned(out))
        }
        32773 => {
            let mut out = Vec::with_capacity(len);
            let mut bytes = input;
            while out.len() < len {
                let n = *bytes.split_off_first()? as i8;
                if n == -128 {
                    continue;
                }
                let count = 1 + usize::from(n.unsigned_abs());
                if count > len - out.len() {
                    return None;
                }
                if n < 0 {
                    out.resize(out.len() + count, *bytes.split_off_first()?);
                } else {
                    out.extend_from_slice(bytes.split_off(..count)?);
                }
            }
            Some(Cow::Owned(out))
        }
        _ => None,
    }
}

fn directory(data: &[u8], offset: usize) -> Option<Directory<'_>> {
    if !magic(data) {
        return None;
    }
    let mut d = Directory {
        data,
        entries: &[],
        le: data[0] == b'I',
    };
    let offset = if offset == 0 {
        d.long(data.get(4..8)?) as usize
    } else {
        offset
    };
    let ifd = data.get(offset..)?;
    let n = d.short(ifd.get(..2)?) as usize;
    d.entries = ifd.get(2..2 + 12 * n)?;
    Some(d)
}

// Directory offsets are absolute, including offsets to shared tag data.
pub(super) fn pages(data: &[u8]) -> Option<Vec<usize>> {
    let mut offsets = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let first = directory(data, 0)?;
    let mut pos = first.long(data.get(4..8)?) as usize;
    while pos != 0 {
        if !seen.insert(pos) {
            return None;
        }
        let d = directory(data, pos)?;
        offsets.push(pos);
        let next = pos + 2 + d.entries.len();
        pos = d.long(data.get(next..next + 4)?) as usize;
    }
    Some(offsets)
}

pub(super) struct Layout {
    pub block_width: usize,
    pub block_height: usize,
    pub tiled: bool,
    pub channels: usize,
    pub indexed: bool,
    pub palette_bits: u32,
    pub gray16: bool,
    pub wide: bool,
    pub jpeg: bool,
}

pub(super) fn layout(data: &[u8], offset: usize) -> Option<Layout> {
    let d = directory(data, offset)?;
    let width = d.scalar(256, 0)?;
    let height = d.scalar(257, 0)?;
    let tile = d.scalar(322, 0)?;
    let (w, h) = if tile != 0 {
        (tile, d.scalar(323, 0)?)
    } else {
        (width, d.scalar(278, height)?.min(height))
    };
    let channels = d.scalar(277, 1)? as usize;
    let palette = d.scalar(262, 0)? == 3;
    let bits = if channels == 1 { d.scalar(258, 1)? } else { 0 };
    valid_size(w as i32, h as i32).then_some(Layout {
        block_width: w as usize,
        block_height: h as usize,
        tiled: tile != 0,
        channels,
        indexed: palette || bits == 1,
        gray16: !palette && bits == 16,
        wide: channels > 1 && d.values(258, 4, 1)?.eq(std::iter::repeat_n(16, channels)),
        jpeg: d.scalar(259, 1)? == 7,
        palette_bits: if palette { bits } else { 0 },
    })
}

pub(super) fn dimensions(data: &[u8], offset: usize) -> Option<(i32, i32)> {
    let d = directory(data, offset)?;
    Some((d.scalar(256, 0)? as i32, d.scalar(257, 0)? as i32))
}

pub(super) enum Decoded {
    Color(Image),
    Samples(gray_png::Samples),
}

#[cfg(test)]
fn decode(data: &[u8], offset: usize) -> Option<Decoded> {
    decode_for(data, offset, None, true, None)
}

pub(super) enum Window {
    Blocks([std::ops::Range<usize>; 2]),
    Prototype,
}

// TIFF copies the source raster into a supplied image, including associated
// alpha and palette indices. New images also take the source color map.
pub(super) fn decode_for(
    data: &[u8],
    offset: usize,
    destination: Option<(i32, i32)>,
    custom: bool,
    window: Option<Window>,
) -> Option<Decoded> {
    let d = directory(data, offset)?;
    let w = d.scalar(256, 0)? as i32;
    let h = d.scalar(257, 0)? as i32;
    if !valid_size(w, h) || d.scalar(284, 1)? != 1 || d.scalar(274, 1)? != 1 {
        return None;
    }
    let channels = d.scalar(277, 1)? as usize;
    let photo = d.scalar(262, 0)?;
    let compression = d.scalar(259, 1)?;
    let fax = matches!(compression, 2..=4);
    let fill = d.scalar(266, 1)?;
    let options = match compression {
        3 => d.scalar(292, 0)?,
        4 => d.scalar(293, 0)?,
        _ => 0,
    };
    let (bits, palette) = if photo <= 1 && channels == 1 && d.scalar(258, 1)? == 1 {
        if fill != 1 && !(fax && fill == 2) {
            return None;
        }
        let mut colors = vec![[255; 4], [0, 0, 0, 255]];
        if photo == 1 {
            colors.reverse();
        }
        (1, colors)
    } else if fax {
        return None;
    } else if photo <= 1 && channels == 1 {
        let bits = d.scalar(258, 1)? as usize;
        if !matches!(bits, 8 | 16) || d.scalar(339, 1)? != 1 || fill != 1 {
            return None;
        }
        (bits, Vec::new())
    } else if photo <= 1 && channels == 2 {
        let mut depths = d.values(258, 2, 1)?;
        let depth = depths.next()?;
        if fill != 1 || !matches!(depth, 8 | 16) || !depths.eq([depth]) || compression == 7
            || d.values(339, 2, 1)?.any(|format| format != 1)
        {
            return None;
        }
        (depth as usize, Vec::new())
    } else if (photo, channels) == (3, 1) {
        // Palette TIFF stores planar 16-bit tables and packed indices.
        let bits = d.scalar(258, 1)? as usize;
        if !matches!(bits, 1 | 2 | 4 | 8) || fill != 1 {
            return None;
        }
        let colors = 1usize << bits;
        let map = d.values(320, 3 * colors, 0)?;
        if map.len() != 3 * colors {
            return None;
        }
        let mut palette = vec![[0, 0, 0, 255]; colors];
        if destination.is_some() {
            // Each supported maximum (1, 3, 15, 255) divides 255 exactly.
            // Transfer will scale the first component to the destination depth.
            for (i, entry) in palette.iter_mut().enumerate() {
                entry[0] = (i * 255 / (colors - 1)) as u8;
            }
        } else {
            for (i, value) in map.enumerate() {
                palette[i % colors][i / colors] = (u16::try_from(value).ok()? / 257) as u8;
            }
        }
        (bits, palette)
    } else if photo == 2 && matches!(channels, 3 | 4)
        && d.values(258, 4, 1)?.eq(std::iter::repeat_n(16, channels))
    {
        if fill != 1 || compression == 7 || d.values(339, 4, 1)?.any(|v| v != 1)
            || (channels == 4 && d.scalar(338, 0)? != 2)
        {
            return None;
        }
        (16, Vec::new())
    } else {
        if !(matches!((photo, channels), (2, 3 | 4) | (0 | 1, 1))
            || (compression == 7 && photo == 6 && channels == 3))
            || d.values(258, 4, 1)?.any(|n| n != 8)
        {
            return None;
        }
        (8, Vec::new())
    };

    let predictor = d.scalar(317, 1)?;
    if !(1..=2).contains(&predictor) || (bits < 8 && predictor == 2) {
        return None;
    }
    let (width, height) = (w as usize, h as usize);
    let tiled = d
        .entries
        .chunks_exact(12)
        .any(|e| matches!(d.short(e), 322..=325));
    let (block_width, rows, offset_tag, size_tag) = if tiled {
        (
            d.scalar(322, 0)? as usize,
            d.scalar(323, 0)? as usize,
            324,
            325,
        )
    } else {
        (
            width,
            d.scalar(278, h as u32)?.min(h as u32) as usize,
            273,
            279,
        )
    };
    if !valid_size(block_width as i32, rows as i32) {
        return None;
    }
    let columns = width.div_ceil(block_width);
    let blocks = columns * height.div_ceil(rows);
    // Reject pathological padding (e.g. a huge repeated tile on a narrow image).
    if tiled && blocks.checked_mul(block_width * rows)? > 4 * MAX_PIXELS as usize {
        return None;
    }
    // The last tiles may include padding copied into a larger destination.
    // Keep only the extra rows and columns reached by the sampled region.
    let (w, h) = destination.unwrap_or((w, h));
    if !valid_size(w, h)
        || (w as usize) < width
        || (h as usize) < height
        || w as usize > columns * block_width
        || h as usize
            > if tiled {
                height.div_ceil(rows) * rows
            } else {
                height
            }
    {
        return None;
    }
    // Keep directory indexing in the original grid, but allocate only
    // the block-aligned rectangle containing the requested samples.
    let prototype = matches!(window, Some(Window::Prototype));
    let [xs, ys] = match window {
        Some(Window::Blocks(bounds)) => bounds,
        Some(Window::Prototype) => [0..1, 0..1],
        None => [0..w as usize, 0..h as usize],
    };
    if xs.is_empty()
        || ys.is_empty()
        || xs.end > w as usize
        || ys.end > h as usize
        || xs.start % block_width != 0
        || ys.start % rows != 0
        || (!prototype && ys.end != h as usize && ys.end % rows != 0)
    {
        return None;
    }
    let (width, height) = (xs.len(), ys.len());
    let (w, h) = (width as i32, height as i32);
    let offsets = d.values(offset_tag, blocks, 0)?;
    let sizes = d.values(size_tag, blocks, 0)?;
    if offsets.len() != blocks || sizes.len() != blocks {
        return None;
    }
    let associated = channels == 4 && d.scalar(338, 2)? == 1;
    let tables = if compression == 7 {
        d.jpeg_tables()?
    } else {
        &[]
    };
    let mut jpeg = Vec::new();
    let gray = channels == 1 && palette.is_empty();
    // Existing images own their palette. The transfer path scales the samples.
    let mut colors = Vec::new();
    let binary = destination.is_none() && bits == 1 && matches!(photo, 0 | 1);
    let palette_kind = if destination.is_some() || photo != 3 {
        None
    } else if bits == 8
        && palette
            .iter()
            .zip(gray_png::DEFAULT_PALETTE.chunks_exact(3))
            .all(|(entry, rgb)| &entry[..3] == rgb)
    {
        Some(13)
    } else {
        let gray_ramp = palette
            .iter()
            .enumerate()
            .all(|(i, entry)| entry[..3] == [(255 * i / (palette.len() - 1)) as u8; 3]);
        if !gray_ramp && custom {
            colors.extend(
                palette
                    .iter()
                    .map(|&[r, g, b, a]| i32::from_be_bytes([a, r, g, b])),
            );
        }
        (gray_ramp || custom).then_some(match bits {
            1 => 12,
            2 => GRAY2,
            4 => GRAY4,
            8 if !gray_ramp => 13,
            8 => GRAY_INDEXED,
            _ => return None,
        })
    };
    let indexed = palette_kind.is_some();
    let packed = binary || (indexed && bits < 8);
    let pair = if channels == 2 {
        use unjw::wasm::archive_runtime::image_storage::{
            GRAY_ALPHA8, GRAY_ALPHA_PRE8, GRAY_AUX8, GRAY_ALPHA16, GRAY_ALPHA_PRE16, GRAY_AUX16,
        };
        Some(match (bits, d.scalar(338, 0)?) {
            (8, 0) => GRAY_AUX8,
            (8, 1) => GRAY_ALPHA_PRE8,
            (8, 2) => GRAY_ALPHA8,
            (16, 0) => GRAY_AUX16,
            (16, 1) => GRAY_ALPHA_PRE16,
            (16, 2) => GRAY_ALPHA16,
            _ => return None,
        })
    } else {
        None
    };
    let pixel_bytes = if bits == 16 {
        channels * 2
    } else if pair.is_some() {
        2
    } else if gray {
        bits / 8
    } else if indexed {
        1
    } else {
        4
    };
    let row_bytes = if packed {
        (width * bits).div_ceil(8)
    } else {
        width * pixel_bytes
    };
    let mut rgba = vec![0; row_bytes * height];
    let stride = (block_width * channels * bits).div_ceil(8);
    let first = ys.start / rows * columns + xs.start / block_width;
    let end = if prototype {
        0
    } else {
        (ys.end - 1) / rows * columns + xs.end.div_ceil(block_width)
    };
    for (i, (offset, size)) in offsets.zip(sizes).enumerate().take(end).skip(first) {
        let x = (i % columns) * block_width;
        let y = (i / columns) * rows;
        if !xs.contains(&x) {
            continue;
        }
        let input = data.get(offset as usize..)?.get(..size as usize)?;
        let (x, y) = (x - xs.start, y - ys.start);
        let visible_rows = rows.min(height - y);
        let visible_width = block_width.min(width - x);
        // Edge tiles include padding, while the last strip ends at image height.
        let len = stride * if tiled { rows } else { visible_rows };
        if compression == 7 {
            // Retain the same scratch allocation across tiles. Leave ordinary
            // JPEG blocks borrowed and preserve any per-block table overrides.
            let input = if tables.is_empty() {
                input
            } else {
                let body = input.strip_prefix(&[0xff, 0xd8])?;
                jpeg.clear();
                jpeg.try_reserve(tables.len().checked_add(body.len())?)
                    .ok()?;
                jpeg.extend_from_slice(tables);
                jpeg.extend_from_slice(body);
                jpeg.as_slice()
            };
            let expected = (
                block_width as i32,
                if tiled { rows } else { visible_rows } as i32,
            );
            if (channels != 3 && !(gray && bits == 8 && jpeg::components(input) == Some(1)))
                || predictor != 1
                || ImageFormat::from_magic(input) != ImageFormat::Jpeg
                || get_image_dimensions(input).ok()? != expected
            {
                return None;
            }
            let image = decode_image(input).ok()?;
            if image.dimensions() != expected || image.color_type() != ColorType::Rgba8888 {
                return None;
            }
            let decoded = image.peek_pixels()?;
            for dy in 0..visible_rows {
                let start = ((y + dy) * width + x) * pixel_bytes;
                let row = decoded
                    .get(dy * block_width * 4..)?
                    .get(..visible_width * 4)?;
                if gray {
                    for (dst, pixel) in rgba[start..start + visible_width]
                        .iter_mut()
                        .zip(row.chunks_exact(4))
                    {
                        *dst = if photo == 0 { !pixel[0] } else { pixel[0] };
                    }
                } else {
                    rgba[start..start + row.len()].copy_from_slice(row);
                }
            }
            continue;
        }
        let mut block = if fax {
            Cow::Owned(fax::decode(
                input,
                block_width,
                len / stride,
                compression,
                options,
                fill == 2,
            )?)
        } else {
            unpack(input, len, compression)?
        };
        let visible_bytes = (visible_width * channels * bits).div_ceil(8);
        if predictor == 2 && bits == 8 {
            for row in block.to_mut().chunks_exact_mut(stride).take(visible_rows) {
                for j in channels..visible_bytes {
                    row[j] = row[j].wrapping_add(row[j - channels])
                }
            }
        }
        for (dy, row) in block.chunks_exact(stride).take(visible_rows).enumerate() {
            let row = &row[..visible_bytes];
            if packed {
                let target = &mut rgba[(y + dy) * row_bytes..][..row_bytes];
                // A tile may end in a partial byte. Never copy its padding
                // over samples belonging to the next tile.
                let mask = (1u8 << bits) - 1;
                for i in 0..visible_width {
                    let src = i * bits;
                    let dst = (x + i) * bits;
                    let value = (row[src / 8] >> (8 - bits - src % 8)) & mask;
                    target[dst / 8] |= (value ^ u8::from(photo == 0)) << (8 - bits - dst % 8);
                }
                continue;
            }
            let start = ((y + dy) * width + x) * pixel_bytes;
            let target = &mut rgba[start..start + visible_width * pixel_bytes];
            if indexed {
                target.copy_from_slice(row);
                continue;
            }
            if bits == 16 {
                // Predict each component independently, resetting at each tile row.
                let mut previous = [0u16; 4];
                for (i, (src, dst)) in row.chunks_exact(2).zip(target.chunks_exact_mut(2)).enumerate() {
                    let band = i % channels;
                    let value = d.short(src);
                    previous[band] = if predictor == 2 {
                        previous[band].wrapping_add(value)
                    } else {
                        value
                    };
                    let sample = if photo == 0 && band == 0 { !previous[band] } else { previous[band] };
                    dst.copy_from_slice(&sample.to_be_bytes());
                }
                continue;
            }
            if gray {
                if photo == 0 {
                    for (dst, src) in target.iter_mut().zip(row) {
                        *dst = !*src;
                    }
                } else {
                    target.copy_from_slice(row);
                }
                continue;
            }
            if channels == 2 {
                target.copy_from_slice(row);
                if photo == 0 {
                    for sample in target.iter_mut().step_by(2) {
                        *sample = !*sample;
                    }
                }
                continue;
            }
            if channels == 4 {
                target.copy_from_slice(row);
                continue;
            }
            if !palette.is_empty() {
                for (x, dst) in target.chunks_exact_mut(4).enumerate() {
                    let bit = x * bits;
                    let index = row[bit / 8] >> (8 - bits - bit % 8);
                    dst.copy_from_slice(&palette[usize::from(index) & (palette.len() - 1)]);
                }
                continue;
            }
            for (pixel, dst) in row.chunks_exact(channels).zip(target.chunks_exact_mut(4)) {
                let color = match *pixel {
                    [g] => {
                        let g = if photo == 0 { 255 - g } else { g };
                        [g, g, g, 255]
                    }
                    [r, g, b] => [r, g, b, 255],
                    _ => return None,
                };
                dst.copy_from_slice(&color)
            }
        }
    }
    if channels >= 3 && bits == 16 {
        use unjw::wasm::archive_runtime::image_storage::{RGB16, RGBA16};
        let kind = if channels == 3 { RGB16 } else { RGBA16 };
        return Some(Decoded::Samples(gray_png::Samples::single(w, h, kind, rgba)));
    }
    if let Some(kind) = pair {
        return Some(Decoded::Samples(gray_png::Samples::single(w, h, kind, rgba)));
    }
    if gray || binary || indexed {
        let kind = if binary {
            12
        } else if let Some(kind) = palette_kind {
            kind
        } else if bits == 16 {
            11
        } else {
            10
        };
        let mut samples = gray_png::Samples::single(w, h, kind, rgba);
        samples.colors = colors;
        return Some(Decoded::Samples(samples));
    }
    let info = ImageInfo::new(
        w,
        h,
        ColorType::Rgba8888,
        if associated {
            AlphaType::Premul
        } else if channels == 4 {
            AlphaType::Unpremul
        } else {
            AlphaType::Opaque
        },
    );
    Image::from_raster_data_owned(info, rgba, w as usize * 4).map(Decoded::Color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jpeg_tables_are_bounded_and_cannot_contain_image_data() {
        let comment = [0xff, 0xd8, 0xff, 0xfe, 0, 4, 0xff, 0xd9, 0xff, 0xd9];
        assert_eq!(table_segments(&comment), Some(&comment[..8]));
        for n in 0..comment.len() {
            assert!(table_segments(&comment[..n]).is_none());
        }
        for (marker, length) in [(0xda, 4), (0xc0, 4), (0xdb, 0), (0xc4, 1), (0xdb, 5)] {
            let mut bad = comment;
            bad[3] = marker;
            bad[5] = length;
            assert!(table_segments(&bad).is_none());
        }
    }

    #[test]
    fn page_offsets_reject_cycles_and_truncation() {
        let mut data = b"II*\0\x08\0\0\0".to_vec();
        for next in [26u32, 0] {
            data.extend(1u16.to_le_bytes());
            data.extend([0u8; 12]);
            data.extend(next.to_le_bytes());
        }
        assert_eq!(pages(&data), Some(vec![8, 26]));
        assert_eq!(pages(&data[..data.len() - 1]), None);
        for next in [8u32, 26, u32::MAX] {
            data[40..44].copy_from_slice(&next.to_le_bytes());
            assert_eq!(pages(&data), None);
        }
    }

    #[test]
    fn raw_blocks_borrow_and_packbits_checks_runs_before_expanding() {
        assert!(matches!(
            unpack(&[1, 2, 3], 2, 1),
            Some(Cow::Borrowed([1, 2]))
        ));
        assert!(unpack(&[1], 2, 1).is_none());
        let encoded = [128, 1, 1, 2, 254, 3];
        assert_eq!(&*unpack(&encoded, 5, 32773).unwrap(), &[1, 2, 3, 3, 3]);
        for len in [1, 4, 6] {
            assert!(unpack(&encoded, len, 32773).is_none());
        }
        assert!(unpack(&[1, 2], 2, 32773).is_none());
        assert!(unpack(&[255], 2, 32773).is_none());
    }

    #[test]
    fn lzw_is_bounded_by_the_declared_block_size() {
        let raw: Vec<u8> = (0..32768u32)
            .map(|i| (i.wrapping_mul(0x9e3779b9) >> 24) as u8)
            .collect();
        let compressed = weezl::encode::Encoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8)
            .encode(&raw)
            .unwrap();
        assert_eq!(unpack(&compressed, raw.len(), 5).unwrap(), raw);
        for len in [0, 1, raw.len() - 1, raw.len() + 1] {
            assert!(unpack(&compressed, len, 5).is_none());
        }
        for end in [0, 1, compressed.len() / 2, compressed.len() - 1] {
            assert!(unpack(&compressed[..end], raw.len(), 5).is_none());
        }
    }

    #[test]
    fn tiled_predictor_restarts_on_each_row_and_tile() {
        // 3x2 image in two 2x2 grayscale tiles. The fourth column is padding.
        let mut data = b"II*\0\x08\0\0\0".to_vec();
        let tags: [(u16, u32, u32); 9] = [
            (256, 1, 3),
            (257, 1, 2),
            (258, 1, 8),
            (262, 1, 1),
            (317, 1, 2),
            (322, 1, 2),
            (323, 1, 2),
            (324, 2, 122),
            (325, 2, 130),
        ];
        data.extend((tags.len() as u16).to_le_bytes());
        for (tag, count, value) in tags {
            data.extend(tag.to_le_bytes());
            data.extend(4u16.to_le_bytes());
            data.extend(count.to_le_bytes());
            data.extend(value.to_le_bytes());
        }
        let directory_end = data.len();
        for value in [0u32, 138, 142, 4, 4] {
            data.extend(value.to_le_bytes());
        }
        data.extend([250, 10, 30, 40, 100, 0, 120, 0]);
        let Decoded::Samples(gray) = decode(&data, 0).unwrap() else {
            panic!("expected grayscale")
        };
        assert_eq!(gray.data, [250, 4, 100, 30, 70, 120]);
        for end in 0..data.len() {
            assert!(decode(&data[..end], 0).is_none(), "prefix {end}");
        }
        // A 16-bit predictor wraps at 65536 and resets for every row.
        // WhiteIsZero inversion follows reconstruction, including at tile edges.
        data[42..46].copy_from_slice(&16u32.to_le_bytes());
        data[54..58].copy_from_slice(&0u32.to_le_bytes());
        data.truncate(directory_end);
        for value in [0u32, 138, 146, 8, 8] {
            data.extend(value.to_le_bytes());
        }
        for value in [65530u16, 10, 300, 400, 1000, 0, 1200, 0] {
            data.extend(value.to_le_bytes());
        }
        let Decoded::Samples(gray) = decode(&data, 0).unwrap() else {
            panic!("expected 16-bit gray")
        };
        assert_eq!(gray.layout.kind, 11);
        for (i, v) in [65530, 4, 1000, 300, 700, 1200].into_iter().enumerate() {
            assert_eq!(gray.sample(i % 3, i / 3), 65535 - v);
        }
        // Zero and overflowing dimensions must fail before allocation.
        for size in [0u32, u32::MAX, MAX_PIXELS as u32] {
            data[78..82].copy_from_slice(&size.to_le_bytes());
            assert!(decode(&data, 0).is_none());
        }
    }
}
