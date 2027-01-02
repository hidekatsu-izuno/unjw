//! External JPEG tables for JPEGImageReadParam, JPEGImageWriteParam and TIFF. The JPEG encoder emits
//! complete images, so separate its tables just before storing each block.

use jpeg_encoder::QuantizationTableType;

// JPEG zig-zag sequence to the row-major order expected by jpeg-encoder.
pub(super) const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

// Validate the entire stream before joining any abbreviated image. Marker
// lengths include their two length bytes, never the marker itself.
pub(super) fn table_segments(stream: &[u8]) -> Option<&[u8]> {
    let segments = stream.strip_suffix(&[0xff, 0xd9])?;
    let mut rest = segments.strip_prefix(&[0xff, 0xd8])?;
    while !rest.is_empty() {
        rest = rest.strip_prefix(&[0xff])?;
        while rest.first() == Some(&0xff) {
            rest = &rest[1..];
        }
        let (&marker, body) = rest.split_first()?;
        if !matches!(marker, 0xdb | 0xc4 | 0xcc | 0xdd | 0xe0..=0xef | 0xfe) {
            return None;
        }
        let n = u16::from_be_bytes(body.get(..2)?.try_into().ok()?) as usize;
        if n < 2 {
            return None;
        }
        rest = body.get(n..)?;
    }
    Some(segments)
}

// Empty or malformed metadata requests default tables. Quantizers are
// supplied in the stream independently of the requested quality.
pub(super) fn quantizers(stream: &[u8]) -> Option<[[u16; 64]; 2]> {
    read_quantizers(stream, false)
}

pub(super) fn read_quantizers(stream: &[u8], allow_wide: bool) -> Option<[[u16; 64]; 2]> {
    let mut rest = &table_segments(stream)?[2..];
    let mut quant = [[0; 64]; 2];
    while !rest.is_empty() {
        while rest.first() == Some(&0xff) {
            rest = &rest[1..];
        }
        let (&marker, body) = rest.split_first()?;
        let size = u16::from_be_bytes(body.get(..2)?.try_into().ok()?) as usize;
        rest = body.get(size..)?;
        if marker != 0xdb {
            continue;
        }
        let mut values = body.get(2..size)?;
        while !values.is_empty() {
            let (&id, tail) = values.split_first()?;
            let stride = match id >> 4 {
                0 => 1,
                1 if allow_wide => 2,
                _ => return None,
            };
            let id = id & 15;
            if id > 3 {
                return None;
            }
            let data = tail.get(..64 * stride)?;
            values = &tail[data.len()..];
            if id > 1 {
                continue;
            }
            let table = &mut quant[id as usize];
            for (index, bytes) in ZIGZAG.into_iter().zip(data.chunks_exact(stride)) {
                let value = if stride == 1 {
                    u16::from(bytes[0])
                } else {
                    u16::from_be_bytes([bytes[0], bytes[1]])
                };
                if !(1..=32767).contains(&value) {
                    return None;
                }
                table[index] = value;
            }
        }
    }
    quant.iter().all(|q| q[0] != 0).then_some(quant)
}

// jpeg-encoder limits divisors to 2048. With 8-bit samples an AC
// coefficient has magnitude < 1024, so any divisor >= 2048 yields zero.
// The only possible tie is DC = -1024 (an entirely zero component block).
// For larger DC divisors, replace that constant block with neutral samples.
// Its AC terms remain zero. External tables are never changed.
pub(super) fn prepare_pixels(
    rgba: &mut Vec<u8>,
    width: u16,
    height: u16,
    tables: &[[u16; 64]; 2],
    sampling: jpeg_encoder::SamplingFactor,
) -> jpeg_encoder::ColorType {
    use jpeg_encoder::{ColorType, SamplingFactor, rgb_to_ycbcr};
    if tables.iter().all(|q| q[0] <= 2048) {
        return ColorType::Rgba;
    }
    let (w, h) = (width as usize, height as usize);
    for i in 0..w * h {
        let (y, cb, cr) = rgb_to_ycbcr(rgba[4 * i], rgba[4 * i + 1], rgba[4 * i + 2]);
        rgba[3 * i..3 * i + 3].copy_from_slice(&[y, cb, cr]);
    }
    rgba.truncate(w * h * 3);
    for channel in 0..3 {
        if tables[channel.min(1)][0] <= 2048 {
            continue;
        }
        // Match get_block's chroma stride and replicated right/bottom edges.
        let step = if channel != 0 && sampling == SamplingFactor::F_2_2 {
            2
        } else {
            1
        };
        for y in (0..h).step_by(8 * step) {
            for x in (0..w).step_by(8 * step) {
                let sample = |i: usize| {
                    let row = (y + i / 8 * step).min(h - 1);
                    let col = (x + i % 8 * step).min(w - 1);
                    (row * w + col) * 3 + channel
                };
                if (0..64).all(|i| rgba[sample(i)] == 0) {
                    for i in 0..64 {
                        rgba[sample(i)] = 128;
                    }
                }
            }
        }
    }
    ColorType::Ycbcr
}

pub(super) fn configure(
    encoder: &mut jpeg_encoder::Encoder<&mut Vec<u8>>,
    tables: &[[u16; 64]; 2],
) {
    encoder.set_quantization_tables(
        QuantizationTableType::Custom(Box::new(tables[0])),
        QuantizationTableType::Custom(Box::new(tables[1])),
    );
}

// Compact in place, copying only DQT and DHT segments to the shared stream.
// Stop at SOS so entropy-coded bytes are never interpreted as markers.
pub(super) fn abbreviate(out: &mut Vec<u8>, start: usize, shared: &mut Vec<u8>) -> Option<()> {
    separate(out, start, shared, false, false)
}

pub(super) fn separate(
    out: &mut Vec<u8>,
    start: usize,
    shared: &mut Vec<u8>,
    keep_huffman: bool,
    wide: bool,
) -> Option<()> {
    let first = shared.is_empty();
    let bytes = out.get_mut(start..)?;
    if !bytes.starts_with(&[0xff, 0xd8]) {
        return None;
    }
    if first {
        shared.extend_from_slice(&bytes[..2]);
    }
    let (mut read, mut write, mut table) = (2, 2, 2);
    loop {
        if *bytes.get(read)? != 0xff {
            return None;
        }
        let marker = *bytes.get(read + 1)?;
        if marker == 0xda {
            break;
        }
        let n = u16::from_be_bytes(bytes.get(read + 2..read + 4)?.try_into().ok()?) as usize;
        if n < 2 {
            return None;
        }
        let end = read + 2 + n;
        // Abbreviated sequential JPEG with a 16-bit DQT requires SOF1.
        if wide && marker == 0xc0 {
            bytes[read + 1] = 0xc1;
        }
        let segment = bytes.get(read..end)?;
        if marker == 0xdb || (marker == 0xc4 && !keep_huffman) {
            if first {
                shared.extend_from_slice(segment);
            } else if shared.get(table..table + segment.len())? != segment {
                return None;
            }
            table += segment.len();
        } else {
            bytes.copy_within(read..end, write);
            write += end - read;
        }
        read = end;
    }
    if first {
        shared.extend_from_slice(&[0xff, 0xd9]);
    }
    if table == 2 || table + 2 != shared.len() {
        return None;
    }
    bytes.copy_within(read.., write);
    out.truncate(out.len() - (read - write));
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(quality: u8, quant: Option<&[[u16; 64]; 2]>) -> Vec<u8> {
        let mut bytes = vec![];
        let mut encoder = jpeg_encoder::Encoder::new(&mut bytes, quality);
        if let Some(quant) = quant {
            configure(&mut encoder, quant);
        }
        encoder
            .encode(&[128; 16 * 16 * 3], 16, 16, jpeg_encoder::ColorType::Rgb)
            .unwrap();
        bytes
    }

    #[test]
    fn shared_tables_reassemble_and_override_quality() {
        let expected = [std::array::from_fn(|i| i as u16 + 1), [12; 64]];
        let mut shared = Vec::new();
        for quality in [33, 85] {
            let mut bytes = vec![0x11; 17];
            bytes.extend(image(quality, Some(&expected)));
            abbreviate(&mut bytes, 17, &mut shared).unwrap();
            assert_eq!(&bytes[..17], &[0x11; 17]);
            assert_eq!(quantizers(&shared), Some(expected));
            let mut jpeg = table_segments(&shared).unwrap().to_vec();
            jpeg.extend_from_slice(&bytes[19..]);
            let decoded = super::super::decode_image(&jpeg).unwrap();
            assert_eq!(decoded.dimensions(), (16, 16));
        }
        let original = shared.clone();
        assert!(abbreviate(&mut image(90, None), 0, &mut shared).is_none());
        assert_eq!(shared, original);
    }

    #[test]
    fn mixed_precision_quantizers_preserve_zigzag_and_check_range() {
        let mut tables = vec![0xff, 0xd8, 0xff, 0xdb, 0, 196, 0];
        tables.extend([12; 64]);
        tables.push(0x11);
        for i in ZIGZAG {
            tables.extend((1985 + i as u16).to_be_bytes());
        }
        tables.extend([0xff, 0xd9]);
        assert!(quantizers(&tables).is_none());
        assert_eq!(
            read_quantizers(&tables, true),
            Some([[12; 64], std::array::from_fn(|i| 1985 + i as u16)])
        );
        let last = tables.len() - 3;
        tables[last - 1..=last].copy_from_slice(&32767u16.to_be_bytes());
        assert_eq!(read_quantizers(&tables, true).unwrap()[1][63], 32767);
        tables[last - 1..=last].copy_from_slice(&32768u16.to_be_bytes());
        assert!(read_quantizers(&tables, true).is_none());
    }

    #[test]
    fn large_dc_only_changes_zero_blocks_in_the_selected_component() {
        use jpeg_encoder::{ColorType, SamplingFactor};
        for sampling in [SamplingFactor::F_1_1, SamplingFactor::F_2_2] {
            let mut q = [[1; 64]; 2];
            q[0][0] = 2048;
            q[1][1] = 32767;
            let mut pixels = [0, 0, 0, 255].repeat(17 * 9);
            pixels[0..3].fill(1);
            let mut rgba = pixels.clone();
            assert!(matches!(
                prepare_pixels(&mut rgba, 17, 9, &q, sampling),
                ColorType::Rgba
            ));
            assert_eq!(rgba, pixels);
            q[0][0] = 2049;
            assert!(matches!(
                prepare_pixels(&mut pixels, 17, 9, &q, sampling),
                ColorType::Ycbcr
            ));
            for (i, p) in pixels.chunks_exact(3).enumerate() {
                let y = if i == 0 {
                    1
                } else if i % 17 < 8 && i / 17 < 8 {
                    0
                } else {
                    128
                };
                assert_eq!(p, &[y, 128, 128]);
            }
        }
    }

    #[test]
    fn malformed_or_missing_quantizers_request_defaults() {
        let mut bytes = image(75, None);
        let mut shared = vec![];
        abbreviate(&mut bytes, 0, &mut shared).unwrap();
        for n in 0..shared.len() {
            assert!(quantizers(&shared[..n]).is_none());
        }
        let pos = shared.windows(2).position(|p| p == [0xff, 0xdb]).unwrap();
        shared[pos + 5] = 0;
        assert!(quantizers(&shared).is_none());
        assert!(abbreviate(&mut vec![0xff, 0xd8, 0xff, 0xdb, 0, 40], 0, &mut vec![]).is_none());
    }
}
