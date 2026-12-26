//! Packed PCM conversion through the single-precision intermediate used by
//! OpenJDK AudioFloatConverter. Channel mapping follows AudioFloatFormatConverter.

const UNSIGNED: i32 = 1 << 8;
const FLOAT: i32 = 1 << 9;
const BIG_ENDIAN: i32 = 1 << 10;

#[derive(Clone, Copy)]
struct Format {
    width: usize,
    big: bool,
    float: bool,
    // Toggle the sign bit to center unsigned PCM at zero.
    bias: u32,
    positive: f32,
    negative: f32,
}

impl Format {
    fn parse(code: i32) -> Option<Self> {
        let bits = code & 255;
        let big = code & BIG_ENDIAN != 0;
        let flags = code & !(255 | BIG_ENDIAN);
        let common = Self {
            width: bits as usize / 8,
            big,
            float: flags == FLOAT,
            bias: 0,
            positive: 1.,
            negative: 1.,
        };
        match (flags, bits) {
            (FLOAT, 32 | 64) => Some(common),
            (0 | UNSIGNED, 8 | 16 | 24 | 32 | 64) => {
                let mid = 1_u32 << (bits.min(32) - 1);
                Some(Self {
                    bias: if flags == UNSIGNED { mid } else { 0 },
                    positive: (mid - 1) as f32,
                    negative: mid as f32,
                    ..common
                })
            }
            _ => None,
        }
    }

    fn decode(self, bytes: &[u8]) -> f32 {
        if self.width == 8 && self.float {
            let raw = bytes.try_into().unwrap();
            return (if self.big {
                f64::from_be_bytes(raw)
            } else {
                f64::from_le_bytes(raw)
            }) as f32;
        }
        // OpenJDK uses the most significant 32 bits of wide integer PCM.
        let width = self.width.min(4);
        let mut data = [0; 4];
        let raw = if self.big {
            data[4 - width..].copy_from_slice(&bytes[..width]);
            u32::from_be_bytes(data)
        } else {
            data[..width].copy_from_slice(&bytes[self.width - width..]);
            u32::from_le_bytes(data)
        };
        if self.float {
            return f32::from_bits(raw);
        }
        let shift = (4 - width) * 8;
        let value = (((raw ^ self.bias) << shift) as i32) >> shift;
        value as f32
            / if value > 0 {
                self.positive
            } else {
                self.negative
            }
    }

    fn encode(self, value: f32, output: &mut Vec<u8>) {
        if self.width == 8 && self.float {
            let f = f64::from(value);
            output.extend(if self.big {
                f.to_be_bytes()
            } else {
                f.to_le_bytes()
            });
            return;
        }
        let raw = if self.float {
            value.to_bits()
        } else {
            let scaled = value
                * if value > 0. {
                    self.positive
                } else {
                    self.negative
                };
            // Java casts float to int before narrowing to byte/short. Its
            // unsigned 8-bit converter alone adds the offset before truncation.
            if self.width == 1 && self.bias != 0 {
                (scaled + 128.) as i32 as u32
            } else {
                (scaled as i32 as u32) ^ self.bias
            }
        };
        if self.width == 8 {
            let wide = u64::from(raw) << 32;
            output.extend(if self.big {
                wide.to_be_bytes()
            } else {
                wide.to_le_bytes()
            });
        } else if self.big {
            output.extend_from_slice(&raw.to_be_bytes()[4 - self.width..]);
        } else {
            output.extend_from_slice(&raw.to_le_bytes()[..self.width]);
        }
    }
}

struct Layout {
    source: Format,
    target: Format,
    src: usize,
    dst: usize,
    source_frame: usize,
    target_frame: usize,
}

impl Layout {
    fn new(source: i32, target: i32, from: i32, to: i32) -> Option<Self> {
        let source = Format::parse(source)?;
        let target = Format::parse(target)?;
        let src = usize::try_from(from).ok()?;
        let dst = usize::try_from(to).ok()?;
        let source_frame = src.checked_mul(source.width)?;
        let target_frame = dst.checked_mul(target.width)?;
        let valid = 1..=i32::MAX as usize;
        if !valid.contains(&source_frame) || !valid.contains(&target_frame) {
            return None;
        }
        Some(Self {
            source,
            target,
            src,
            dst,
            source_frame,
            target_frame,
        })
    }

    fn output(&self, frames: usize) -> Option<Vec<u8>> {
        let size = frames.checked_mul(self.target_frame)?;
        if size > i32::MAX as usize {
            return None;
        }
        let mut output = Vec::new();
        output.try_reserve_exact(size).ok()?;
        Some(output)
    }

    fn mixed(&self, frame: &[u8], channel: usize) -> f32 {
        if self.src == 1 {
            return self.source.decode(frame);
        }
        if self.dst == 1 {
            // The JDK sums in channel order and multiplies by the pre-rounded reciprocal.
            let (first, rest) = frame.split_at(self.source.width);
            let sum = rest
                .chunks_exact(self.source.width)
                .fold(self.source.decode(first), |acc, x| {
                    acc + self.source.decode(x)
                });
            return sum * (1.0 / self.src as f32);
        }
        if channel >= self.src {
            return 0.;
        }
        let offset = channel * self.source.width;
        self.source
            .decode(&frame[offset..offset + self.source.width])
    }

    fn write(&self, output: &mut Vec<u8>, mut sample: impl FnMut(usize) -> f32) {
        if self.src == 1 {
            let mono = sample(0);
            for _ in 0..self.dst {
                self.target.encode(mono, output);
            }
        } else {
            for channel in 0..self.dst {
                self.target.encode(sample(channel), output);
            }
        }
    }
}

/// Convert a bounded read of whole interleaved frames. The caller supplies
/// at most the number of frames that fit its destination buffer.
pub(super) fn convert(
    input: &[u8],
    source: i32,
    target: i32,
    source_channels: i32,
    target_channels: i32,
) -> Option<Vec<u8>> {
    let layout = Layout::new(source, target, source_channels, target_channels)?;
    let frames = input.chunks_exact(layout.source_frame);
    if !frames.remainder().is_empty() {
        return None;
    }
    let mut output = layout.output(frames.len())?;
    if layout.src == layout.dst && source ^ target == BIG_ENDIAN {
        // A byte-order change must preserve every bit, including the low
        // bits of wide samples that would be lost in an f32 round trip.
        for sample in input.chunks_exact(layout.source.width) {
            output.extend(sample.iter().rev());
        }
    } else if layout.src == layout.dst {
        for sample in input.chunks_exact(layout.source.width) {
            layout
                .target
                .encode(layout.source.decode(sample), &mut output);
        }
    } else {
        for frame in frames {
            layout.write(&mut output, |channel| layout.mixed(frame, channel));
        }
    }
    Some(output)
}

/// One OpenJDK SoftLinearResampler2 block. The caller retains four frames
/// of history, fills the next 512 frames and pads short reads with silence.
/// The returned index remains relative to this block, even when exhausted.
#[allow(clippy::too_many_arguments)]
pub(super) fn resample(
    input: &[u8],
    source: i32,
    target: i32,
    from: i32,
    to: i32,
    pitch: f32,
    mut index: f32,
    end: i32,
    max_frames: i32,
) -> Option<(Vec<u8>, f32)> {
    const BLOCK: usize = 512;
    const PAD: usize = 2;
    const UNIT: u32 = 1 << 15;

    let layout = Layout::new(source, target, from, to)?;
    let end = usize::try_from(end).ok()?;
    let limit = usize::try_from(max_frames).ok()?;
    if input.len() != layout.source_frame.checked_mul(BLOCK + 2 * PAD)?
        || end > BLOCK + PAD
        || !pitch.is_finite()
        || pitch < 0.
        || !index.is_finite()
        || index < 0.
    {
        return None;
    }
    if index >= end as f32 || limit == 0 {
        return Some((Vec::new(), index));
    }

    // OpenJDK uses a 15-bit fixed-point cursor to select the sample pair.
    // It separately accumulates the fractional position in single precision.
    let mut cursor = (index * UNIT as f32) as u32;
    let step = ((pitch * UNIT as f32) as i32).max(1) as u32;
    let increment = step as f32 / UNIT as f32;
    let count = ((end as u32 * UNIT - cursor).div_ceil(step) as usize).min(limit);
    let mut output = layout.output(count)?;
    for _ in 0..count {
        let frame = (cursor / UNIT) as usize;
        let fraction = index - frame as f32;
        let pair = &input[frame * layout.source_frame..(frame + 2) * layout.source_frame];
        let (left, right) = pair.split_at(layout.source_frame);
        layout.write(&mut output, |channel| {
            let a = layout.mixed(left, channel);
            let b = layout.mixed(right, channel);
            a + (b - a) * fraction
        });
        cursor += step;
        index += increment;
    }
    Some((output, index))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mono(input: &[u8], source: i32, target: i32) -> Option<Vec<u8>> {
        convert(input, source, target, 1, 1)
    }

    #[test]
    fn upmix_downmix_and_channel_mapping() {
        let u = UNSIGNED | 8;
        assert_eq!(convert(&[0, 255], u, u, 1, 2), Some(vec![0, 0, 255, 255]));
        assert_eq!(
            convert(&[0, 255, 255, 255], u, u, 2, 1),
            Some(vec![128, 255])
        );
        assert_eq!(
            convert(&[0, 255, 128, 0], u, u, 2, 3),
            Some(vec![0, 255, 128, 128, 0, 128])
        );
        assert_eq!(convert(&[255, 0, 128], u, u, 3, 2), Some(vec![255, 0]));
        assert!(convert(&[1, 2, 3], u, u, 2, 3).is_none());
        assert!(convert(&[1, 2], u, u, 0, 2).is_none());
        assert!(convert(&[1, 2], u, u, 1, -1).is_none());
        assert!(convert(&[1, 2], u, u, 1, i32::MAX).is_none());
    }

    #[test]
    fn packed_pcm_matches_openjdk_25() {
        let values = [
            f32::NEG_INFINITY,
            -1.5,
            -1.,
            -0.875,
            -0.5,
            -0.1,
            -0.001,
            -0.,
            0.,
            0.001,
            0.1,
            0.5,
            0.875,
            1.,
            1.5,
            f32::INFINITY,
            f32::NAN,
        ];
        let input: Vec<_> = values.into_iter().flat_map(f32::to_le_bytes).collect();
        // Arrays.hashCode of AudioFloatConverter.toByteArray(values), then
        // Arrays.hashCode of toFloatArray on those bytes for each format.
        let reference = [
            (8, 1507306871, -1657838296),
            (1032, 1507306871, -1657838296),
            (16, -1464982592, 522677241),
            (1040, 1653129762, 522677241),
            (24, 749057999, 564771109),
            (1048, 1403013519, 564771109),
            (32, 2040636671, 683923903),
            (1056, -1871400893, 683923903),
            (264, -783866025, 446653736),
            (1288, -783866025, 446653736),
            (272, -1134861760, 522677241),
            (1296, -998026334, 522677241),
            (280, 1600542799, 564771109),
            (1304, -658847217, 564771109),
            (288, -725736577, 683923903),
            (1312, 1230610883, 683923903),
            (64, 1895037567, 683923903),
            (1088, 506316995, 683923903),
            (320, -219350785, 683923903),
            (1344, 1347516995, 683923903),
            (544, 2097054154, -2032830305),
            (1568, 2109356056, -2032830305),
            (576, 979001226, -2032830305),
            (1600, -644035368, -2032830305),
        ];
        for (code, packed, decoded) in reference {
            let bytes = mono(&input, FLOAT | 32, code).unwrap();
            let hash = bytes.iter().fold(1_i32, |h, &b| {
                h.wrapping_mul(31).wrapping_add(i32::from(b as i8))
            });
            assert_eq!(hash, packed, "packing {code}");
            let floats = mono(&bytes, code, FLOAT | 32).unwrap();
            let hash = floats.chunks_exact(4).fold(1_i32, |h, s| {
                h.wrapping_mul(31)
                    .wrapping_add(i32::from_le_bytes(s.try_into().unwrap()))
            });
            assert_eq!(hash, decoded, "unpacking {code}");
        }
    }

    #[test]
    fn rejects_unknown_formats_and_truncated_samples() {
        for invalid in [0, 12, 40, FLOAT | 16, FLOAT | UNSIGNED | 32, 0x800 | 16, -1] {
            assert!(mono(&[], invalid, 8).is_none());
            assert!(mono(&[], 8, invalid).is_none());
        }
        assert!(mono(&[1, 2], 24, 16).is_none());
        assert_eq!(mono(&[], 24, 16), Some(vec![]));
    }

    #[test]
    fn interleaved_channels_keep_order_and_independent_signs() {
        let input = [0, 128, 255, 64];
        let expected = [-32768_i16, 0, 32767, -16384]
            .into_iter()
            .flat_map(i16::to_be_bytes)
            .collect::<Vec<_>>();
        assert_eq!(
            convert(&input, UNSIGNED | 8, BIG_ENDIAN | 16, 2, 2),
            Some(expected)
        );
    }

    #[test]
    fn linear_blocks_match_openjdk_25() {
        let format = FLOAT | 32;
        let input: Vec<_> = (0..516)
            .flat_map(|i| {
                let f = if i < 4 {
                    0.
                } else {
                    (i * i % 337 - 168) as f32 / 193.
                };
                f.to_le_bytes()
            })
            .collect();
        // Output lengths, final index bits and Arrays.hashCode(float[]) for
        // a 13-frame read followed by a request larger than the block.
        for (pitch, expected) in [
            (
                48000. / 44100.,
                [(13, 1098985936, 1269313786), (458, 1140893954, 1008257423)],
            ),
            (
                44100. / 48000.,
                [(13, 1096751264, -827697289), (545, 1140894142, -1947192640)],
            ),
            (
                1.1234567,
                [(13, 1099224720, -1098943645), (443, 1140888212, 1398444148)],
            ),
            (
                0.5,
                [(13, 1091043328, -82721359), (1011, 1140883456, 833670074)],
            ),
        ] {
            let mut ix = 2.;
            for (size, (len, bits, hash)) in [13, 1200].into_iter().zip(expected) {
                let (out, next) =
                    resample(&input, format, format, 1, 1, pitch, ix, 514, size).unwrap();
                assert_eq!(out.len(), len * 4);
                assert_eq!(next.to_bits(), bits);
                let result = out.chunks_exact(4).fold(1_i32, |h, s| {
                    h.wrapping_mul(31)
                        .wrapping_add(i32::from_le_bytes(s.try_into().unwrap()))
                });
                assert_eq!(result, hash);
                ix = next;
            }
        }
    }

    #[test]
    fn eof_and_channel_mixing() {
        let mut input = [0; 516 * 2];
        input[4..8].copy_from_slice(&[127, 127, 127, 128]);
        let (data, ix) = resample(&input, 8, 8, 2, 1, 0.5, 2., 4, 32).unwrap();
        assert_eq!(data, [127, 63, 0, 0]);
        assert_eq!(ix, 4.);
        assert_eq!(
            resample(&input, 8, 8, 2, 1, 0.5, ix, 4, 32),
            Some((vec![], 4.))
        );
        assert!(resample(&input, 8, 8, 2, 1, 0.5, ix, 515, 32).is_none());
        assert!(resample(&input, 8, 8, 2, 1, f32::NAN, ix, 4, 32).is_none());
        assert!(resample(&input[1..], 8, 8, 2, 1, 1., 2., 4, 32).is_none());
    }
}
