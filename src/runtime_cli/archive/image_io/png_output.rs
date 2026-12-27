//! Stream a single zlib datastream across all nonempty Adam7 passes.
//! The PNG crate owns the header, chunk lengths, CRCs and end marker.
use super::*;
use std::io::Write;

pub(super) const ADAM7: [(usize, usize, usize, usize); 7] = [
    (0, 0, 8, 8),
    (4, 0, 8, 8),
    (0, 4, 4, 8),
    (2, 0, 4, 4),
    (0, 2, 2, 4),
    (1, 0, 2, 2),
    (0, 1, 1, 2),
];

pub(super) fn dimensions([marker, x, y]: [i32; 3]) -> Option<png::PixelDimensions> {
    use unjw::wasm::archive_runtime::image_storage::{PNG_METER, PNG_UNKNOWN};
    let unit = match marker {
        PNG_METER => png::Unit::Meter,
        PNG_UNKNOWN => png::Unit::Unspecified,
        _ => return None,
    };
    Some(png::PixelDimensions {
        xppu: x as u32,
        yppu: y as u32,
        unit,
    })
}

pub(super) enum ColorKey {
    Gray(u16),
    Rgb([u16; 3]),
}

pub(super) fn color_key(marker: i32, rg: i32, blue: i32) -> Option<ColorKey> {
    let first = (rg as u32 >> 16) as u16;
    match marker {
        -1 => Some(ColorKey::Gray(first)),
        -3 => Some(ColorKey::Rgb([first, rg as u16, blue as u16])),
        _ => None,
    }
}

pub(super) struct Output {
    pub key: Option<ColorKey>,
    pub dimensions: Option<png::PixelDimensions>,
    pub width: usize,
    pub height: usize,
    pub depth: png::BitDepth,
    pub color: png::ColorType,
    pub interlaced: bool,
    pub compression: i32,
    pub quality: i32,
}

impl Output {
    pub fn encode(
        &self,
        colors: &[i32],
        metadata: Option<&png_text::OutputMetadata>,
        mut fill: impl FnMut(usize, usize, usize, usize, &mut [u8]) -> Result<()>,
    ) -> Result<Vec<u8>> {
        use flate2::{Compression, write::ZlibEncoder};
        let text = metadata.map(|meta| meta.text.as_ref());
        let mut bytes = Vec::new();
        let mut info = png::Info::with_size(self.width as u32, self.height as u32);
        info.pixel_dims = self.dimensions;
        info.bit_depth = self.depth;
        info.color_type = self.color;
        info.interlaced = self.interlaced;
        if !colors.is_empty() {
            let mut rgb = Vec::with_capacity(colors.len() * 3);
            let mut alpha = Vec::with_capacity(colors.len());
            for argb in colors {
                let [a, r, g, b] = argb.to_be_bytes();
                rgb.extend_from_slice(&[r, g, b]);
                alpha.push(a);
            }
            while alpha.last() == Some(&255) {
                alpha.pop();
            }
            info.palette = Some(rgb.into());
            if !alpha.is_empty() {
                info.trns = Some(alpha.into());
            }
        } else if self.color == png::ColorType::Indexed {
            info.palette = Some(std::borrow::Cow::Borrowed(&gray_png::DEFAULT_PALETTE[..]));
        }
        // PNG stores even low-bit-depth color keys as big-endian u16 samples.
        match (&self.key, self.color) {
            (Some(ColorKey::Gray(g)), png::ColorType::Grayscale) => {
                info.trns = Some(g.to_be_bytes().to_vec().into());
            }
            (Some(key), png::ColorType::Rgb) => {
                let rgb = match key {
                    ColorKey::Gray(g) => [*g; 3],
                    ColorKey::Rgb(rgb) => *rgb,
                };
                info.trns = Some(
                    rgb.into_iter()
                        .flat_map(u16::to_be_bytes)
                        .collect::<Vec<_>>()
                        .into(),
                );
            }
            _ => {}
        }
        if let Some(metadata) = text {
            metadata.color_info(&mut info);
        }
        let histogram = text.and_then(|meta| meta.histogram_packet(&info));
        let background = text.and_then(|meta| meta.background_packet(&info));
        let mut writer = png::Encoder::with_info(&mut bytes, info)?.write_header()?;
        let profile = text.and_then(|meta| meta.profile_packet(self.color));
        if let Some(packet) = profile {
            writer.write_chunk(png::chunk::iCCP, packet)?;
        }
        let significant = text.and_then(|meta| meta.significant_bits(self.color, self.depth));
        if let Some(values) = significant {
            writer.write_chunk(png::chunk::sBIT, values)?;
        }
        if let Some(text) = text {
            if let Some(packet) = background {
                writer.write_chunk(png::chunk::ChunkType(*b"bKGD"), packet)?;
            }
            if let Some(packet) = histogram {
                writer.write_chunk(png::chunk::ChunkType(*b"hIST"), packet)?;
            }
            text.write(&mut writer)?;
        }
        if let Some(meta) = metadata {
            meta.write_chunks(&mut writer, false)?;
        }
        let bits = self.depth as usize * self.color.samples();
        if !self.interlaced && !matches!(self.compression, 0 | 2) {
            let mut stream = writer.stream_writer()?;
            let mut row = vec![0; (self.width * bits).div_ceil(8)];
            for y in 0..self.height {
                row.fill(0);
                fill(0, y, 1, self.width, &mut row)?;
                stream.write_all(&row)?;
            }
            stream.finish()?;
        } else {
            let level = match self.compression {
                0 => 0,
                2 => 9 - self.quality.clamp(0, 9) as u32,
                _ => 4,
            };
            let mut stream = ZlibEncoder::new(Vec::new(), Compression::new(level));
            let passes = if self.interlaced {
                &ADAM7[..]
            } else {
                &[(0, 0, 1, 1)][..]
            };
            let mut row = Vec::new();
            for &(x0, y0, dx, dy) in passes {
                if x0 >= self.width || y0 >= self.height {
                    continue;
                }
                let n = (self.width - x0).div_ceil(dx);
                row.resize(1 + (n * bits).div_ceil(8), 0);
                for y in (y0..self.height).step_by(dy) {
                    row.fill(0);
                    fill(x0, y, dx, n, &mut row[1..])?;
                    // Sub filter. Walk backwards to preserve the left neighbor.
                    if bits >= 8 && level != 0 {
                        row[0] = 1;
                        let stride = bits / 8;
                        for i in (1 + stride..row.len()).rev() {
                            row[i] = row[i].wrapping_sub(row[i - stride]);
                        }
                    }
                    stream.write_all(&row)?;
                    if stream.get_ref().len() >= 65536 {
                        writer.write_chunk(png::chunk::IDAT, stream.get_ref())?;
                        stream.get_mut().clear();
                    }
                }
            }
            let tail = stream.finish()?;
            writer.write_chunk(png::chunk::IDAT, &tail)?;
        }
        if let Some(meta) = metadata {
            meta.write_chunks(&mut writer, true)?;
        }
        writer.finish()?;
        if (significant.is_some() || profile.is_some()) && self.color == png::ColorType::Indexed {
            let length =
                significant.map_or(0, |s| 12 + s.len()) + profile.map_or(0, |p| 12 + p.len());
            place_before_palette(&mut bytes, length)?;
        }
        Ok(bytes)
    }
}

// The encoder writes PLTE and tRNS inside write_header. Move the complete
// iCCP and sBIT chunks with their CRCs, leaving the pixel data in place.
fn place_before_palette(bytes: &mut [u8], chunk_bytes: usize) -> Result<()> {
    let mut offset = 8;
    let mut palette = None;
    while let Some(header) = bytes.get(offset..offset + 8) {
        let length = u32::from_be_bytes(header[..4].try_into().unwrap()) as usize + 12;
        let end = offset + length;
        match &header[4..] {
            b"PLTE" => palette = Some(offset),
            b"iCCP" | b"sBIT" => {
                if let Some(start) = palette {
                    bytes[start..offset + chunk_bytes].rotate_right(chunk_bytes);
                }
                return Ok(());
            }
            b"IDAT" => break,
            _ => {}
        }
        offset = end;
    }
    Err(wasmtime::format_err!(
        "missing encoded PNG color information"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_passes_and_multiple_idat_chunks() {
        for (width, height) in [(1, 1), (2, 1), (1, 3), (5, 7), (513, 389)] {
            let output = Output {
                key: None,
                dimensions: None,
                width,
                height,
                depth: png::BitDepth::Eight,
                color: png::ColorType::Rgb,
                interlaced: true,
                compression: 0,
                quality: 0,
            };
            let rgb = |x: usize, y: usize| [x as u8, y as u8, (x ^ y) as u8];
            let data = output
                .encode(&[], None, |x, y, step, n, row| {
                    assert_eq!(n * 3, row.len());
                    for (i, pixel) in row.chunks_exact_mut(3).enumerate() {
                        pixel.copy_from_slice(&rgb(x + i * step, y));
                    }
                    Ok(())
                })
                .unwrap();
            if width == 513 {
                assert!(data.windows(4).filter(|&s| s == b"IDAT").count() > 1);
            }
            let mut decoder = png::Decoder::new(std::io::Cursor::new(data))
                .read_info()
                .unwrap();
            assert!(decoder.info().interlaced);
            let mut decoded = vec![0; width * height * 3];
            decoder.next_frame(&mut decoded).unwrap();
            for (i, pixel) in decoded.chunks_exact(3).enumerate() {
                assert_eq!(pixel, rgb(i % width, i / width));
            }
        }
    }
}
