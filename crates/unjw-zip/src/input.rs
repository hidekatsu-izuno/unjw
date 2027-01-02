//! Local ZIP headers and streaming checksums for guest archive streams.

use jiff::{SignedDuration, Span, civil::DateTime, tz::TimeZone};
use wasmtime::{
    AsContext, Caller, Linker, Result, Rooted, StructRef, WeakGcRef, bail, ensure, error::Context,
};

use unjw::wasm::archive_runtime::{Import, MODULE, zip_codec};

use crate::Streams;
use unjw::java::encoding::Encoding;
use unjw_host_wasmtime::{GuestArray, GuestBytes, bytes_array, char_array, units, zeroed};

const ZIP64_MARKER: i64 = u32::MAX as i64;
const CRC_SIGNATURE: u32 = 0x0807_4b50;
const INPUT_BUFFER: usize = 512;
const MAX_BUFFERED_OUTPUT: usize = 1024 * 1024;

pub fn link<T: 'static>(
    linker: &mut Linker<T>,
    streams: impl Fn(&mut T) -> &Streams + Copy + Send + Sync + 'static,
) -> Result<()> {
    // ZIP metadata must round-trip without replacing malformed or unmappable
    // characters. A null result lets the guest throw the release-specific error.
    linker.func_wrap(
        MODULE,
        Import::ZipDecodeText.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, label: GuestArray, template: GuestArray| {
            let label = String::from_utf16_lossy(&units(&mut caller, &label)?);
            let len = i32::try_from(input.len(&caller)?)?;
            let mut raw = vec![0; len as usize];
            GuestBytes::new(&caller, &input, 0, len)?.copy_to(&mut caller, 0, &mut raw)?;
            Encoding::open(&label)
                .and_then(|codec| codec.decode_strict(&raw))
                .map(|text| char_array(&mut caller, &template, text.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipEncodeText.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, label: GuestArray, template: GuestArray| {
            let label = String::from_utf16_lossy(&units(&mut caller, &label)?);
            let Ok(text) = String::from_utf16(&units(&mut caller, &input)?) else {
                return Ok(None);
            };
            Encoding::open(&label)
                .and_then(|codec| codec.encode_strict(&text))
                .map(|raw| bytes_array(&mut caller, &template, &raw))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipLocalHeader.name(),
        |mut caller: Caller<'_, T>, header: GuestArray| {
            let mut bytes = [0; 30];
            GuestBytes::new(&caller, &header, 0, 30)?.copy_to(&mut caller, 0, &mut bytes)?;
            let short =
                |start: usize| u16::from_le_bytes(bytes[start..start + 2].try_into().unwrap());
            let word =
                |start: usize| u32::from_le_bytes(bytes[start..start + 4].try_into().unwrap());
            if word(0) != 0x0403_4b50 {
                return Ok((-1, 0, 0, 0, 0, 0, 0));
            }
            Ok((
                i32::from(short(6)),
                i32::from(short(8)),
                i64::from(word(14)),
                i64::from(word(22)),
                i64::from(word(18)),
                i32::from(short(26)),
                i32::from(short(28)),
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipExtraTimes.name(),
        |mut caller: Caller<'_, T>, extra: GuestArray, legacy: i32| {
            let length = extra.len(&caller)? as usize;
            let [modified, access, created] = extra
                .with_i8_range(&mut caller, 0, length, |bytes| {
                    extra_times(bytes, legacy != 0)
                })?
                .map(|time| time.unwrap_or(i64::MIN));
            Ok((modified, access, created))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipLocalSizes.name(),
        |mut caller: Caller<'_, T>, array: GuestArray, size: i64, compressed: i64| {
            let length = array.len(&caller)? as usize;
            array.with_i8_range(&mut caller, 0, length, |bytes| {
                local_sizes(bytes, size, compressed)
            })
        },
    )?;
    for (import, update) in [
        (
            Import::ZipEntryCrc,
            zlib_rs::crc32::crc32 as fn(u32, &[u8]) -> u32,
        ),
        (Import::ZipAdler32, zlib_rs::adler32::adler32),
        (Import::ZipCrc32c, crc32c),
    ] {
        linker.func_wrap(
            MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>,
                  state: i32,
                  array: GuestArray,
                  offset: i32,
                  len: i32| {
                array.with_i8_range(
                    &mut caller,
                    u32::try_from(offset)?,
                    usize::try_from(len)?,
                    |bytes| update(state as u32, bytes) as i32,
                )
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::ZipInflateOpen.name(),
        move |mut caller: Caller<'_, T>| streams(caller.data_mut()).open(1, 0, 0, 1),
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipInflateClose.name(),
        move |mut caller: Caller<'_, T>, id: i64| streams(caller.data_mut()).close(id, true),
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipInflateStep.name(),
        move |mut caller: Caller<'_, T>,
              id: i64,
              source: GuestArray,
              position: i32,
              remaining: i32,
              target: GuestArray,
              offset: i32,
              capacity: i32,
              crc: i32| {
            let source = GuestBytes::new(&caller, &source, position, remaining)?;
            let target = GuestBytes::new(&caller, &target, offset, capacity)?;
            let mut input = [0; INPUT_BUFFER];
            ensure!(source.len() <= input.len(), "oversize ZIP inflater input");
            let input = &mut input[..source.len()];
            source.copy_to(&mut caller, 0, input)?;
            let (read, finished, status, output) = streams(caller.data_mut()).inflate_entry(
                id,
                input,
                target.len().min(MAX_BUFFERED_OUTPUT),
            )?;
            if status != 0 {
                return Ok((0, 0, 0, crc, status));
            }
            target.copy_from(&mut caller, 0, &output)?;
            let crc = zlib_rs::crc32::crc32(crc as u32, &output);
            Ok((
                read,
                output.len() as i32,
                i32::from(finished),
                crc as i32,
                0,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipDataDescriptor.name(),
        |mut caller: Caller<'_, T>, buffer: GuestArray, wide: i32| {
            let length = if wide != 0 { 24 } else { 16 };
            let mut raw = [0u8; 24];
            let input = GuestBytes::new(&caller, &buffer, 0, length as i32)?;
            input.copy_to(&mut caller, 0, &mut raw[..length])?;
            let word = |offset| u32::from_le_bytes(raw[offset..offset + 4].try_into().unwrap());
            let start = if word(0) == CRC_SIGNATURE { 4 } else { 0 };
            let crc = i64::from(word(start));
            let (compressed, size) = if wide != 0 {
                let long = |offset| i64::from_le_bytes(raw[offset..offset + 8].try_into().unwrap());
                (long(start + 4), long(start + 12))
            } else {
                (i64::from(word(start + 4)), i64::from(word(start + 8)))
            };
            Ok((crc, size, compressed, (length - 4 + start) as i32))
        },
    )?;
    link_codecs(linker, streams)
}

pub fn dos_time(raw: u32, zone: &TimeZone, legacy: bool) -> i64 {
    let year = 1980 + ((raw >> 25) & 127) as i16;
    let month = ((raw >> 21) & 15) as i8;
    let day = ((raw >> 16) & 31) as i8;
    let hour = ((raw >> 11) & 31) as i8;
    let minute = ((raw >> 5) & 63) as i8;
    let second = ((raw & 31) * 2) as i8;
    let (date, legacy) = match DateTime::new(year, month, day, hour, minute, second, 0) {
        Ok(date) => (date, legacy),
        Err(_) => {
            // Java's fallback uses the lenient Date constructor for invalid DOS fields.
            let seconds = (i64::from(day) - 1) * 86_400
                + i64::from(hour) * 3600
                + i64::from(minute) * 60
                + i64::from(second);
            let date = DateTime::new(year, 1, 1, 0, 0, 0, 0)
                .and_then(|date| date.checked_add(Span::new().months(i64::from(month) - 1)))
                .and_then(|date| date.checked_add(SignedDuration::from_secs(seconds)));
            let Ok(date) = date else {
                return i64::MIN;
            };
            (date, true)
        }
    };
    let ambiguous = zone.to_ambiguous_timestamp(date);
    let timestamp = if legacy {
        ambiguous.later()
    } else {
        ambiguous.compatible()
    };
    timestamp.map_or(i64::MIN, |value| value.as_millisecond())
}

// Stop at the first incomplete field, keeping any values already decoded.
fn take_extra_field<'a>(extra: &mut &'a [u8]) -> Option<(u16, &'a [u8])> {
    let (header, rest) = extra.split_first_chunk::<4>()?;
    let id = u16::from_le_bytes([header[0], header[1]]);
    let len = u16::from_le_bytes([header[2], header[3]]) as usize;
    let (field, rest) = rest.split_at_checked(len)?;
    *extra = rest;
    Some((id, field))
}

fn local_sizes(mut extra: &[u8], size: i64, compressed: i64) -> (i64, i64, i32) {
    // As in ZipInputStream, ignore a final header with no data following it.
    while extra.len() > 4 {
        let Some((id, field)) = take_extra_field(&mut extra) else {
            break;
        };
        if id == 1 {
            if field.len() >= 16 && (size == ZIP64_MARKER || compressed == ZIP64_MARKER) {
                let size = i64::from_le_bytes(field[..8].try_into().unwrap());
                let compressed = i64::from_le_bytes(field[8..16].try_into().unwrap());
                return (size, compressed, 1);
            }
            return (size, compressed, 1);
        }
    }
    (size, compressed, 0)
}

pub fn extra_time(extra: &[u8], legacy: bool) -> Option<i64> {
    extra_times(extra, legacy)[0].map(|t| t / 1000)
}

// Times are in microseconds, matching the precision used by FileTime for NTFS.
pub fn extra_times(mut extra: &[u8], legacy: bool) -> [Option<i64>; 3] {
    const WINDOWS_EPOCH_MICROS: i64 = 11_644_473_600_000_000;
    let mut times = [None; 3];
    while let Some((tag, field)) = take_extra_field(&mut extra) {
        match tag {
            0x5455 if field.len() >= 5 => {
                let unix = field;
                let mut start = 1;
                for (bit, time) in times.iter_mut().enumerate() {
                    if unix[0] & (1 << bit) == 0 {
                        continue;
                    }
                    if start + 4 > unix.len() {
                        break;
                    }
                    let raw = unix[start..start + 4].try_into().unwrap();
                    let seconds = if legacy {
                        i64::from(u32::from_le_bytes(raw))
                    } else {
                        i64::from(i32::from_le_bytes(raw))
                    };
                    *time = Some(seconds * 1_000_000);
                    start += 4;
                }
            }
            0x000a if field.len() >= 32 => {
                let ntfs = &field[4..32];
                if ntfs[..4] == [1, 0, 24, 0] {
                    for (time, raw) in times.iter_mut().zip(ntfs[4..].chunks_exact(8)) {
                        let ticks = i64::from_le_bytes(raw.try_into().unwrap());
                        if ticks != i64::MIN {
                            *time = Some(ticks / 10 - WINDOWS_EPOCH_MICROS);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    times
}

fn link_codecs<T: 'static>(
    linker: &mut Linker<T>,
    streams: impl Fn(&mut T) -> &Streams + Copy + Send + Sync + 'static,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ZipCodecOpen.name(),
        move |mut caller: Caller<'_, T>, owner: Rooted<StructRef>, inflate, level, nowrap| {
            let owner = WeakGcRef::new(&mut caller, owner.to_anyref())?;
            let epoch = caller.as_context().gc_weak_collection_epoch();
            streams(caller.data_mut()).open_owned(inflate, level, nowrap, owner, epoch)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipCodecControl.name(),
        move |mut caller: Caller<'_, T>, id: i64, inflate: i32, operation: i32| {
            let streams = streams(caller.data_mut());
            let inflate = inflate != 0;
            match operation {
                zip_codec::ADLER => streams.adler(id, inflate),
                zip_codec::RESET => streams.reset(id, inflate),
                zip_codec::END => {
                    streams.close(id, inflate)?;
                    Ok(0)
                }
                _ => bail!("invalid Java ZIP codec operation"),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipCodecDictionary.name(),
        move |mut caller: Caller<'_, T>,
              id: i64,
              inflate: i32,
              source: GuestArray,
              offset,
              count| {
            let source = GuestBytes::new(&caller, &source, offset, count)?;
            let Some(mut input) = codec_buffer(source.len()) else {
                return Ok(zlib_rs::ReturnCode::MemError as i32);
            };
            source.copy_to(&mut caller, 0, &mut input)?;
            streams(caller.data_mut()).dictionary(id, inflate != 0, &input)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipCodecStep.name(),
        move |mut caller: Caller<'_, T>,
              id: i64,
              inflate: i32,
              source: Option<GuestArray>,
              position: i32,
              remaining: i32,
              target: GuestArray,
              offset: i32,
              capacity: i32,
              flush: i32,
              params: i32| {
            let target = GuestBytes::new(&caller, &target, offset, capacity)?;
            let Some(output) = codec_buffer(target.len()) else {
                return Ok((0, zlib_rs::ReturnCode::MemError as i32));
            };
            let mut input = Vec::new();
            if remaining != 0 {
                let source = source.as_ref().context("missing Java ZIP codec input")?;
                let source = GuestBytes::new(&caller, source, position, remaining)?;
                let Some(buffer) = zeroed(source.len()) else {
                    return Ok((0, zlib_rs::ReturnCode::MemError as i32));
                };
                input = buffer;
                source.copy_to(&mut caller, 0, &mut input)?;
            }
            let (packed, status, output) = streams(caller.data_mut()).codec_step(
                id,
                inflate != 0,
                &input,
                output,
                flush,
                params,
            )?;
            target.copy_from(&mut caller, 0, &output)?;
            Ok((packed, status))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipCodecError.name(),
        move |mut caller: Caller<'_, T>, id: i64, inflate: i32, chars: GuestArray| {
            let message = streams(caller.data_mut()).message(id, inflate != 0)?;
            message
                .map(|value| char_array(&mut caller, &chars, value))
                .transpose()
        },
    )?;
    Ok(())
}

fn codec_buffer(length: usize) -> Option<Vec<u8>> {
    if length == 0 {
        Some(Vec::new())
    } else {
        zeroed(length)
    }
}

// Reflected Castagnoli polynomial. The ZIP codec itself uses IEEE CRC-32.
fn crc32c(state: u32, input: &[u8]) -> u32 {
    // Table k includes the effect of k trailing zero bytes.
    static TABLE: [[u32; 256]; 8] = {
        let mut table = [[0; 256]; 8];
        let mut n = 0;
        while n < 256 {
            let mut x = n as u32;
            let mut k = 0;
            while k < 8 {
                let mut bit = 0;
                while bit < 8 {
                    x = (x >> 1) ^ (0x82f6_3b78 & 0u32.wrapping_sub(x & 1));
                    bit += 1;
                }
                table[k][n] = x;
                k += 1;
            }
            n += 1;
        }
        table
    };
    let mut crc = !state;
    let (blocks, tail) = input.as_chunks::<8>();
    for block in blocks {
        let [a, b, c, d, e, f, g, h] = (u64::from_le_bytes(*block) ^ u64::from(crc)).to_le_bytes();
        crc = TABLE[7][a as usize]
            ^ TABLE[6][b as usize]
            ^ TABLE[5][c as usize]
            ^ TABLE[4][d as usize]
            ^ TABLE[3][e as usize]
            ^ TABLE[2][f as usize]
            ^ TABLE[1][g as usize]
            ^ TABLE[0][h as usize];
    }
    for &byte in tail {
        crc = (crc >> 8) ^ TABLE[0][usize::from((crc as u8) ^ byte)];
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::{ZIP64_MARKER, crc32c, extra_times, local_sizes};

    #[test]
    fn zip_extra_fields_stop_at_truncation() {
        let mut extra = vec![0x55, 0x54, 5, 0, 1, 42, 0, 0, 0, 1, 0, 16, 0];
        extra.extend_from_slice(&100_i64.to_le_bytes());
        extra.extend_from_slice(&80_i64.to_le_bytes());
        for end in 0..extra.len() {
            let bytes = &extra[..end];
            assert_eq!(
                extra_times(bytes, false)[0],
                (end >= 9).then_some(42_000_000)
            );
            assert_eq!(local_sizes(bytes, ZIP64_MARKER, 0), (ZIP64_MARKER, 0, 0));
        }
        assert_eq!(local_sizes(&extra, ZIP64_MARKER, 0), (100, 80, 1));
        assert_eq!(local_sizes(&extra, 1, 2), (1, 2, 1));
        assert_eq!(local_sizes(&[1, 0, 0, 0], 1, 2), (1, 2, 0));
    }

    #[test]
    fn crc32c_unaligned_blocks_and_split_updates() {
        assert_eq!(crc32c(0, b"123456789"), 0xe306_9283);
        let data: Vec<_> = (0..16_402).map(|i| (i * 97 + i / 251) as u8).collect();
        let seed = 0x89ab_cdef_u32;
        let mut reference = !seed;
        for (index, &byte) in data[1..].iter().enumerate() {
            reference ^= u32::from(byte);
            for _ in 0..8 {
                reference = (reference >> 1) ^ if reference & 1 == 0 { 0 } else { 0x82f6_3b78 };
            }
            let len = index + 1;
            if len <= 32 || len >= 16_383 {
                let input = &data[1..=len];
                for split in 0..=len.min(16) {
                    let state = crc32c(seed, &input[..split]);
                    assert_eq!(crc32c(state, &input[split..]), !reference);
                }
            }
        }
    }
}
