//! In-memory audio containers. No device, native audio library or mixer is opened.
mod pcm;
use super::http::GuestArray;
use crate::runtime_cli::http_io::{GuestBytes, bytes_array};
use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{Caller, Linker, Result};

// type, encoding, rate, bit depth, channels, sample-data offset, frames, byte length
type Info = (i32, i32, i32, i32, i32, i32, i32, i32);
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::SampledInspect.name(),
        |mut caller: Caller<'_, T>, data: GuestArray| -> Result<Info> {
            let bytes = GuestBytes::new(&caller, &data, 0, data.len(&caller)? as i32)?;
            Ok(bytes
                .with_range(&mut caller, 0, bytes.len(), inspect)?
                .unwrap_or_default())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::SampledEncode.name(),
        |mut caller: Caller<'_, T>,
         data: GuestArray,
         kind: i32,
         encoding: i32,
         rate: i32,
         bits: i32,
         channels: i32,
         big: i32|
         -> Result<Option<GuestArray>> {
            let bytes = GuestBytes::new(&caller, &data, 0, data.len(&caller)? as i32)?;
            let packed = bytes.with_range(&mut caller, 0, bytes.len(), |s| {
                encode(s, kind, encoding, rate, bits, channels, big != 0)
            })?;
            packed
                .map(|s| bytes_array(&mut caller, &data, &s))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::SampledConvert.name(),
        |mut caller: Caller<'_, T>,
         data: GuestArray,
         count: i32,
         source: i32,
         target: i32,
         from: i32,
         to: i32,
         output: GuestArray,
         offset: i32,
         capacity: i32|
         -> Result<i32> {
            let bytes = GuestBytes::new(&caller, &data, 0, count)?;
            let destination = GuestBytes::new(&caller, &output, offset, capacity)?;
            let src_size = i64::from((source & 255) / 8) * i64::from(from);
            let dst_size = i64::from((target & 255) / 8) * i64::from(to);
            if src_size <= 0
                || dst_size <= 0
                || i64::from(count) % src_size != 0
                || i64::from(count) / src_size > i64::from(capacity) / dst_size
            {
                return Ok(-1);
            }
            let converted = bytes.with_range(&mut caller, 0, bytes.len(), |input| {
                pcm::convert(input, source, target, from, to)
            })?;
            let Some(buffer) = converted else {
                return Ok(-1);
            };
            destination.copy_from(&mut caller, 0, &buffer)?;
            Ok(buffer.len() as i32)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::SampledResample.name(),
        |mut caller: Caller<'_, T>,
         data: GuestArray,
         source: i32,
         target: i32,
         from: i32,
         to: i32,
         pitch: f32,
         index: f32,
         end: i32,
         output: GuestArray,
         offset: i32,
         capacity: i32|
         -> Result<(i32, f32)> {
            let bytes = GuestBytes::new(&caller, &data, 0, data.len(&caller)? as i32)?;
            let destination = GuestBytes::new(&caller, &output, offset, capacity)?;
            let Some(frame) = ((target & 255) / 8).checked_mul(to).filter(|f| *f > 0) else {
                return Ok((-1, index));
            };
            let converted = bytes.with_range(&mut caller, 0, bytes.len(), |input| {
                pcm::resample(
                    input,
                    source,
                    target,
                    from,
                    to,
                    pitch,
                    index,
                    end,
                    capacity / frame,
                )
            })?;
            let Some((buffer, next)) = converted else {
                return Ok((-1, index));
            };
            destination.copy_from(&mut caller, 0, &buffer)?;
            Ok((buffer.len() as i32, next))
        },
    )?;
    Ok(())
}
fn inspect(d: &[u8]) -> Option<Info> {
    let wave = d.get(..4)? == b"RIFF";
    let short = |i: usize| -> Option<i32> {
        let b = d.get(i..i + 2)?.try_into().ok()?;
        Some(i32::from(if wave {
            u16::from_le_bytes(b)
        } else {
            u16::from_be_bytes(b)
        }))
    };
    let long = |i: usize| -> Option<usize> {
        let b = d.get(i..i + 4)?.try_into().ok()?;
        Some(if wave {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        } as usize)
    };
    let (mut code, mut rate, mut bits, mut channels, mut frames) = (0, 0, 0, 0, None);
    let (kind, offset, length, total) = if d.starts_with(b".snd") {
        let offset = long(4)?;
        if offset < 24 {
            return None;
        }
        let size = long(8)?;
        let length = if size == u32::MAX as usize {
            d.len().checked_sub(offset)?
        } else {
            size
        };
        (code, bits) = match long(12)? {
            1 => (5, 8),
            k @ 2..=5 => (1, (k as i32 - 1) * 8),
            6 => (3, 32),
            7 => (3, 64),
            27 => (4, 8),
            _ => return None,
        };
        rate = i32::try_from(long(16)?).ok()?;
        channels = i32::try_from(long(20)?).ok()?;
        (2, offset, length, offset + length)
    } else {
        if !(wave && d.get(8..12)? == b"WAVE" || d.starts_with(b"FORM") && d.get(8..12)? == b"AIFF")
        {
            return None;
        }
        let total = long(4)? + 8;
        if !wave && total > d.len() {
            return None;
        }
        let mut pos = 12;
        loop {
            // AIFF permits a COMM-only file if it contains no sample frames.
            if !wave && pos == total && frames == Some(0) {
                break (3, pos, 0, total);
            }
            let tag = d.get(pos..pos + 4)?;
            let size = long(pos + 4)?;
            let start = pos + 8;
            if !wave && start + size > total {
                return None;
            }
            if wave && tag == b"fmt " && size >= 16 {
                channels = short(start + 2)?;
                rate = i32::try_from(long(start + 4)?).ok()?;
                bits = short(start + 14)?;
                code = match short(start)? {
                    1 if bits == 8 => 2,
                    1 => 1,
                    3 => 3,
                    6 => 4,
                    7 => 5,
                    _ => return None,
                };
            } else if !wave && tag == b"COMM" && size >= 18 {
                code = 1;
                channels = short(start)?;
                frames = Some(long(start + 2)?);
                bits = short(start + 6)?;
                let exp = short(start + 8)? - 16383;
                if !(0..=30).contains(&exp) {
                    return None;
                }
                rate = (long(start + 10)? >> (31 - exp)) as i32;
            } else if wave && tag == b"data" {
                break (1, start, size, total);
            } else if !wave && tag == b"SSND" && size >= 8 {
                let pad = long(start)?;
                break (3, start + 8 + pad, size.checked_sub(8 + pad)?, total);
            }
            pos = start + size + (size & 1);
        }
    };
    if code == 0
        || channels < 1
        || channels > 65535
        || rate < 1
        || !(1..=64).contains(&bits)
        || offset > d.len()
    {
        return None;
    }
    let frame_size = (channels * ((bits + 7) / 8)) as usize;
    if kind == 3 && frames?.checked_mul(frame_size)? > length {
        return None;
    }
    Some((
        kind,
        code,
        rate,
        bits,
        channels,
        offset as i32,
        i32::try_from(frames.unwrap_or(length / frame_size)).ok()?,
        i32::try_from(total).ok()?,
    ))
}
fn encode(
    data: &[u8],
    kind: i32,
    encoding: i32,
    rate: i32,
    bits: i32,
    channels: i32,
    big: bool,
) -> Option<Vec<u8>> {
    if !matches!(bits, 8 | 16 | 24 | 32 | 64)
        || rate <= 0
        || channels < 1
        || !(1..=5).contains(&encoding)
    {
        return None;
    }
    let width = (bits / 8) as usize;
    let frame = u16::try_from(channels.checked_mul(width as i32)?).ok()?;
    let len = u32::try_from(data.len()).ok()?;
    let mut out = Vec::with_capacity(data.len() + 64);
    match kind {
        1 => {
            let tag: u16 = match encoding {
                1 | 2 => 1,
                3 => 3,
                4 => 6,
                5 => 7,
                _ => return None,
            };
            let fmt = if tag == 1 { 16u32 } else { 18u32 };
            out.extend(b"RIFF");
            out.extend((len + 20 + fmt).to_le_bytes());
            out.extend(b"WAVEfmt ");
            out.extend(fmt.to_le_bytes());
            out.extend(tag.to_le_bytes());
            out.extend((channels as u16).to_le_bytes());
            out.extend(rate.to_le_bytes());
            out.extend((rate as u32).checked_mul(frame.into())?.to_le_bytes());
            out.extend(frame.to_le_bytes());
            out.extend((bits as u16).to_le_bytes());
            if fmt == 18 {
                out.extend([0, 0]);
            }
            out.extend(b"data");
            out.extend(len.to_le_bytes());
        }
        2 => {
            let tag = match (encoding, bits) {
                (1 | 2, 8 | 16 | 24 | 32) => width as u32 + 1,
                (3, 32) => 6,
                (3, 64) => 7,
                (4, 8) => 27,
                (5, 8) => 1,
                _ => return None,
            };
            out.extend(b".snd");
            for i in [24, len, tag, rate as u32, channels as u32] {
                out.extend(i.to_be_bytes());
            }
        }
        3 if encoding <= 2 => {
            out.extend(b"FORM");
            // FORM includes the SSND pad byte, but SSND's own size excludes it.
            out.extend((len + 46 + (len & 1)).to_be_bytes());
            out.extend(b"AIFFCOMM");
            out.extend(18u32.to_be_bytes());
            out.extend((channels as u16).to_be_bytes());
            out.extend((len / u32::from(frame)).to_be_bytes());
            out.extend((bits as u16).to_be_bytes());
            let exp = rate.ilog2();
            out.extend((16383 + exp as u16).to_be_bytes());
            out.extend(((rate as u64) << (63 - exp)).to_be_bytes());
            out.extend(b"SSND");
            out.extend((len + 8).to_be_bytes());
            out.extend([0; 8]);
        }
        _ => return None,
    }
    let sign_flip = encoding <= 2 && ((encoding == 2) != (kind == 1 && bits == 8));
    for sample in data.chunks_exact(width) {
        let pos = out.len();
        if big != (kind != 1) {
            out.extend(sample.iter().rev())
        } else {
            out.extend(sample)
        }
        if sign_flip {
            out[pos + if kind == 1 { width - 1 } else { 0 }] ^= 128;
        }
    }
    if kind == 3 && len & 1 != 0 {
        out.push(0);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_pcm_containers_match_openjdk() {
        let samples = [0, 1, 254, 3, 4, 251, 6, 7, 8, 9, 10, 11];
        for (kind, offset, hash) in [(1, 44, 1733172690), (2, 24, 748904765), (3, 54, 954649962)] {
            let bytes = encode(&samples, kind, 1, 44100, 16, 2, false).unwrap();
            assert_eq!(
                inspect(&bytes),
                Some((kind, 1, 44100, 16, 2, offset, 3, offset + 12))
            );
            // java.util.Arrays.hashCode(byte[]) of the matching AudioSystem.write output.
            let actual = bytes.iter().fold(1i32, |sum, &b| {
                sum.wrapping_mul(31).wrapping_add(b as i8 as i32)
            });
            assert_eq!(actual, hash);
            for end in 0..offset as usize {
                assert!(inspect(&bytes[..end]).is_none());
            }
        }
    }

    #[test]
    fn pcm_sign_and_endianness_change_only_when_required() {
        let signed = encode(&[0, 127, 128, 255], 1, 1, 8000, 8, 1, false).unwrap();
        assert_eq!(&signed[44..], &[128, 255, 0, 127]);
        let unsigned = encode(&signed[44..], 2, 2, 8000, 8, 1, false).unwrap();
        assert_eq!(&unsigned[24..], &[0, 127, 128, 255]);
        let little = encode(&[1, 2, 3, 4], 1, 1, 8000, 16, 1, true).unwrap();
        assert_eq!(&little[44..], &[2, 1, 4, 3]);
        assert!(encode(&[], 1, 1, 8000, 16, 0, false).is_none());
    }
}
