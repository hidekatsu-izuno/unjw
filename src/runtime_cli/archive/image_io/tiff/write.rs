//! Classic TIFF in the stream metadata's byte order. Offset and count tables are patched as each
//! independently compressed tile or strip is appended.
use super::*;

pub(in crate::runtime_cli::archive::image_io) struct Source<'a> {
    pub pixels: &'a [u8],
    pub width: i32,
    pub height: i32,
    pub alpha: AlphaType,
    pub wide: bool,
    pub little_endian: bool,
    pub gray_extra: Option<u16>,
    pub single_kind: i32,
    pub palette: &'a [i32],
}

pub(in crate::runtime_cli::archive::image_io) fn encode(
    image: Source<'_>,
    compression: i32,
    tw: i32,
    th: i32,
    quality: u8,
    tables: Option<&[u8]>,
) -> Option<Vec<u8>> {
    let (w, h) = (image.width, image.height);
    let opaque = image.alpha == AlphaType::Opaque;
    let pair = image.gray_extra.is_some();
    let gray = pair || matches!(image.single_kind, 10 | 11);
    let binary = image.single_kind == 12 && image.palette.is_empty();
    let indexed =
        !image.palette.is_empty() || matches!(image.single_kind, 13 | GRAY2 | GRAY4 | GRAY_INDEXED);
    let depth = match image.single_kind {
        12 => 1,
        GRAY2 => 2,
        GRAY4 => 4,
        _ => 8,
    };
    let colors = 1usize << depth;
    let single = image.single_kind != 0;
    let (w, h) = (w as usize, h as usize);
    let jpeg = compression == 7;
    let tables = tables.filter(|_| jpeg);
    let quantizers = tables.and_then(shared::quantizers);
    let mut shared = Vec::new();
    let mut recode = None;
    let fax = matches!(compression, 2..=4);
    if (pair && jpeg) || (fax && (!opaque || gray || indexed)) || (jpeg && (!opaque || image.single_kind > 10)) {
        return None;
    }
    let channels = if pair {
        2
    } else if fax || single {
        1
    } else if opaque {
        3usize
    } else {
        4
    };
    let sample_bits = if image.wide || image.single_kind == 11 { 16 } else { 8 };
    let pixel_bytes = channels * (sample_bits / 8);
    let packed = depth < 8 && !fax;
    let tiled = tw != 0 || th != 0;
    let tile = |v: i32| -> Option<usize> {
        if v <= 0 {
            return None;
        }
        Some((((v as usize + 8) / 16).max(1)) * 16)
    };
    let (bw, bh) = if tiled {
        (tile(tw)?, tile(th)?)
    } else if jpeg {
        // Non-final strips end on a complete 4:2:0 MCU row.
        (
            w,
            ((8192 / (w * pixel_bytes)).max(1).next_multiple_of(16)).min(h),
        )
    } else if fax || packed && compression != 1 {
        (w, (8192 / (w * depth).div_ceil(8)).clamp(1, h))
    } else if compression == 1 {
        (w, h)
    } else {
        (w, (8192 / (w * pixel_bytes)).clamp(1, h))
    };
    let cols = w.div_ceil(bw);
    let blocks = cols * h.div_ceil(bh);
    if !valid_size(bw as i32, bh as i32) || blocks.checked_mul(bw * bh)? > 4 * MAX_PIXELS as usize {
        return None;
    }
    let count = 10
        + u16::from(tables.is_some())
        + u16::from(compression == 3)
        + u16::from(jpeg && !gray)
        + u16::from(!opaque || pair)
        + u16::from(indexed)
        + u16::from(tiled);
    let bits = 8 + 2 + 12 * usize::from(count) + 4;
    let table = bits
        + if indexed {
            colors * 3 * 2
        } else if channels <= 2 {
            0
        } else {
            2 * channels
        };
    let stride = if packed {
        (bw * depth).div_ceil(8)
    } else {
        bw * pixel_bytes
    };
    let pixels = table + if blocks > 1 { 8 * blocks } else { 0 };
    let mut out = Vec::with_capacity(
        pixels
            + if compression == 1 {
                stride * bh * blocks
            } else {
                0
            },
    );
    let short = |v: u16| if image.little_endian { v.to_le_bytes() } else { v.to_be_bytes() };
    let long = |v: u32| if image.little_endian { v.to_le_bytes() } else { v.to_be_bytes() };
    out.extend_from_slice(if image.little_endian { b"II" } else { b"MM" });
    out.extend(short(42));
    out.extend(long(8));
    out.extend(short(count));
    let mut entry = |tag: u16, kind: u16, n: usize, value: usize| {
        out.extend(short(tag));
        out.extend(short(kind));
        out.extend(long(n as u32));
        let pos = out.len();
        // Inline SHORTs occupy the first bytes of the field in either order.
        if kind == 3 && n <= 2 {
            out.extend(short(value as u16));
            out.extend(short((value >> 16) as u16));
        } else {
            out.extend(long(value as u32));
        }
        if n == 1 { pos } else { value }
    };
    entry(256, 4, 1, w);
    entry(257, 4, 1, h);
    entry(
        258,
        3,
        channels,
        if fax {
            1
        } else if pair {
            // Two SHORTs fit inline in the four-byte IFD value.
            sample_bits | (sample_bits << 16)
        } else if packed {
            depth
        } else if single {
            pixel_bytes * 8
        } else {
            bits
        },
    );
    entry(259, 3, 1, compression as usize);
    entry(
        262,
        3,
        1,
        if fax {
            0
        } else if indexed {
            3
        } else if gray || binary {
            1
        } else if jpeg {
            6
        } else {
            2
        },
    );
    let (offsets, sizes) = if tiled {
        entry(277, 3, 1, channels);
        entry(284, 3, 1, 1);
        if compression == 3 {
            entry(292, 4, 1, 1);
        }
        if indexed {
            entry(320, 3, colors * 3, bits);
        }
        entry(322, 4, 1, bw);
        entry(323, 4, 1, bh);
        (
            entry(324, 4, blocks, table),
            entry(325, 4, blocks, table + 4 * blocks),
        )
    } else {
        let offsets = entry(273, 4, blocks, table);
        entry(277, 3, 1, channels);
        entry(278, 4, 1, bh);
        let sizes = entry(279, 4, blocks, table + 4 * blocks);
        entry(284, 3, 1, 1);
        if compression == 3 {
            entry(292, 4, 1, 1);
        }
        if indexed {
            entry(320, 3, colors * 3, bits);
        }
        (offsets, sizes)
    };
    if let Some(extra) = image.gray_extra {
        entry(338, 3, 1, usize::from(extra));
    } else if !opaque {
        entry(
            338,
            3,
            1,
            if image.alpha == AlphaType::Premul {
                1
            } else {
                2
            },
        );
    }
    // Reserve tag 347 and patch its length and offset after all blocks.
    let shared_entry = tables.map(|_| entry(347, 7, 1, 0) - 4);
    if jpeg && !gray {
        entry(530, 3, 2, 0x00020002);
    }
    out.extend([0; 4]);
    if indexed {
        // TIFF ColorMap stores red, green and blue as separate 16-bit planes.
        for component in 0..3 {
            for i in 0..colors {
                let value = if !image.palette.is_empty() {
                    // A short source palette is padded with black to 2^depth.
                    image
                        .palette
                        .get(i)
                        .map_or(0, |color| color.to_be_bytes()[component + 1])
                } else if image.single_kind == 13 {
                    gray_png::DEFAULT_PALETTE[3 * i + component]
                } else {
                    (255 * i / (colors - 1)) as u8
                };
                out.extend(short(u16::from(value) * 257));
            }
        }
    } else if channels > 2 {
        for _ in 0..channels {
            out.extend(short(sample_bits as u16));
        }
    }
    out.resize(pixels, 0);
    let input = image.pixels;
    let input_bytes = if single || pair || image.wide { pixel_bytes } else { 4 };
    if input.len() != w * h * input_bytes {
        return None;
    }
    let mut scratch = Vec::new();
    // Edge tiles pad the original image with black. WhiteIsZero reverses
    // both visible and padding samples before CCITT compression.
    let padding = u8::from(fax);
    for i in 0..blocks {
        let (x, y) = (i % cols * bw, i / cols * bh);
        let (width, height) = (bw.min(w - x), bh.min(h - y));
        let start = out.len();
        let block = if compression == 1 {
            &mut out
        } else {
            scratch.clear();
            &mut scratch
        };
        for row in y..y + height {
            let pos = input_bytes * (row * w + x);
            let data = &input[pos..pos + input_bytes * width];
            if packed {
                let start = block.len();
                block.resize(start + stride, 0);
                for (i, &index) in data.iter().enumerate() {
                    let bit = i * depth;
                    block[start + bit / 8] |= (index & (colors - 1) as u8) << (8 - depth - bit % 8);
                }
                continue;
            } else if gray || indexed || image.wide {
                block.extend_from_slice(data);
            } else if binary {
                block.extend(data.iter().map(|&index| 1 - (index & 1)));
            } else if fax {
                block.extend(data.chunks_exact(4).map(|p| u8::from(p[0] == 0)));
            } else if opaque {
                for pixel in data.chunks_exact(4) {
                    block.extend_from_slice(&pixel[..3]);
                }
            } else {
                block.extend_from_slice(data);
            }
            block.resize(block.len() + (bw - width) * pixel_bytes, padding);
        }
        if tiled {
            block.resize(block.len() + (bh - height) * stride, padding);
        }
        match compression {
            1 => {}
            2..=4 => fax::encode(&scratch, bw, compression, &mut out),
            5 => out.extend(
                weezl::encode::Encoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8)
                    .encode(&scratch)
                    .ok()?,
            ),
            7 => {
                let mut encoder = jpeg_encoder::Encoder::new(&mut out, quality);
                if let Some(q) = &quantizers {
                    shared::configure(&mut encoder, q);
                }
                if !gray {
                    encoder.set_sampling_factor(jpeg_encoder::SamplingFactor::F_2_2);
                }
                encoder
                    .encode(
                        &scratch,
                        bw.try_into().ok()?,
                        (if tiled { bh } else { height }).try_into().ok()?,
                        if gray {
                            jpeg_encoder::ColorType::Luma
                        } else {
                            jpeg_encoder::ColorType::Rgb
                        },
                    )
                    .ok()?;
                if let Some(tables) = tables {
                    shared::abbreviate(&mut out, start, &mut shared)?;
                    if i == 0 && shared::table_segments(tables).is_some() {
                        recode = jpeg_huffman::Recode::new(&shared, tables);
                    }
                    if let Some(map) = &recode {
                        map.apply(&mut out, start)?;
                    }
                }
            }
            8 | 32946 => {
                use zlib_rs::deflate::{compress_bound, compress_slice};
                out.resize(start + compress_bound(scratch.len()), 0);
                let (bytes, status) =
                    compress_slice(&mut out[start..], &scratch, Default::default());
                if status != zlib_rs::ReturnCode::Ok {
                    return None;
                }
                let n = bytes.len();
                out.truncate(start + n);
            }
            32773 => {
                for row in scratch.chunks_exact(stride) {
                    packbits(row, &mut out);
                }
            }
            _ => return None,
        }
        let len = out.len() - start;
        for (base, value) in [(offsets, start), (sizes, len)] {
            let at = base + 4 * i;
            out[at..at + 4].copy_from_slice(&long(u32::try_from(value).ok()?));
        }
    }
    if let Some(at) = shared_entry {
        if let Some(map) = recode {
            map.update_tables(&mut shared)?;
        }
        if out.len() % 2 != 0 {
            out.push(0);
        }
        let offset = u32::try_from(out.len()).ok()?;
        out[at..at + 4].copy_from_slice(&long(u32::try_from(shared.len()).ok()?));
        out[at + 4..at + 8].copy_from_slice(&long(offset));
        out.extend_from_slice(&shared);
    }
    Some(out)
}

fn packbits(mut row: &[u8], out: &mut Vec<u8>) {
    while !row.is_empty() {
        let run = row.iter().take(128).take_while(|&&v| v == row[0]).count();
        if run >= 3 {
            out.extend([(257 - run) as u8, row[0]]);
            row = &row[run..];
        } else {
            let n = row
                .windows(3)
                .take(128)
                .position(|p| p[0] == p[1] && p[0] == p[2])
                .unwrap_or(row.len().min(128));
            out.push((n - 1) as u8);
            out.extend_from_slice(&row[..n]);
            row = &row[n..];
        }
    }
}
