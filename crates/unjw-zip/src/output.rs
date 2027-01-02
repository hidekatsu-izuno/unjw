//! ZIP framing. Compressed data and its CRC are produced by the guest's Deflater.

use std::{collections::HashSet, sync::Mutex};
use unjw_host_wasmtime::MutexExt;

use jiff::{Timestamp, tz::TimeZone};
use unjw::wasm::archive_runtime::{Import, MODULE, zip_file as abi};
use wasmtime::{Caller, ExternRef, Linker, Result};

use unjw_host_wasmtime::{GuestArray, char_array, units};
use unjw_host_wasmtime::{GuestBytes, bytes_array};

use unjw_host_wasmtime::Handle;
type Frame = (Option<GuestArray>, Option<GuestArray>);
const STORED: u16 = 0;
const DESCRIPTOR: u16 = 8;
const ZIP64_LIMIT: u64 = u32::MAX as u64;

#[derive(Default)]
struct Writer {
    entries: Vec<Entry>,
    names: HashSet<Vec<u16>>,
    offset: u64,
    central: Option<CentralDirectory>,
    // A local header may fail to reach the Java output stream. Commit its
    // name and offset only when the guest closes a successfully opened entry.
    current: Option<(Vec<u16>, Entry, u64)>,
}

struct CentralDirectory {
    cursor: usize,
    start: u64,
}

struct Entry {
    name: Vec<u8>,
    extra: Vec<u8>,
    timestamps: [Option<i64>; 3],
    legacy: bool,
    comment: Vec<u8>,
    method: u16,
    flags: u16,
    time: u32,
    size: u64,
    compressed: u64,
    crc: u32,
    offset: u64,
}

pub fn link<T: 'static>(
    linker: &mut Linker<T>,
    default_zone: impl Fn(&mut T) -> TimeZone + Copy + Send + Sync + 'static,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ZipPackTime.name(),
        move |mut caller: Caller<'_, T>, millis: i64| {
            let zone = default_zone(caller.data_mut());
            let year = Timestamp::from_millisecond(millis)
                .ok()
                .map(|ts| ts.to_zoned_datetime(zone.clone()).year());
            let dos = i64::from(dos_time(millis, &zone));
            let remainder = if year.is_some_and(|y| y >= 1980) {
                millis.rem_euclid(2000)
            } else {
                0
            };
            (
                dos | (remainder << 32),
                i32::from(!matches!(year, Some(1980..=2099))),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipUnpackTime.name(),
        move |mut caller: Caller<'_, T>, packed: i64, legacy: i32| {
            let zone = default_zone(caller.data_mut());
            let millis = crate::input::dos_time(packed as u32, &zone, legacy != 0);
            millis.saturating_add(packed >> 32)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipOutputOpen.name(),
        |mut caller: Caller<'_, T>| ExternRef::new(&mut caller, Mutex::new(Writer::default())),
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipOutputEntryTimed.name(),
        move |caller: Caller<'_, T>,
              handle: Handle,
              display: GuestArray,
              name: GuestArray,
              extra: Option<GuestArray>,
              comment: Option<GuestArray>,
              method_flags: i32,
              size: i64,
              compressed: i64,
              crc: i64,
              millis: i64,
              modified: i64,
              access: i64,
              creation: i64,
              options: i32,
              template: GuestArray| {
            begin(
                caller,
                default_zone,
                handle,
                display,
                name,
                extra,
                comment,
                method_flags,
                size,
                compressed,
                crc,
                millis,
                template,
                Some(([modified, access, creation], options)),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipOutputEndEntry.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         size: i64,
         compressed: i64,
         crc: i64,
         template: GuestArray,
         chars: GuestArray| {
            let value = writer(&caller, &handle)?.lock_unpoisoned().end(
                size as u64,
                compressed as u64,
                crc as u32,
            );
            frame(&mut caller, &template, &chars, value)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ZipOutputFinishEntry.name(),
        |mut caller: Caller<'_, T>, handle: Handle, comment, template: GuestArray| {
            let mut comment = read_bytes(&mut caller, comment)?;
            comment.truncate(u16::MAX as usize);
            let bytes = {
                let mut out = writer(&caller, &handle)?.lock_unpoisoned();
                let index = out.central.as_ref().map_or(0, |central| central.cursor);
                if let Some(entry) = out.entries.get_mut(index) {
                    entry.comment = std::mem::take(&mut comment);
                }
                out.finish(&comment)
            };
            bytes
                .map(|bytes| bytes_array(&mut caller, &template, &bytes))
                .transpose()
        },
    )?;
    Ok(())
}

fn writer<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a Mutex<Writer>> {
    unjw_host_wasmtime::host_ref(caller, &handle, "invalid ZIP output stream")
}

fn read_bytes<T>(caller: &mut Caller<'_, T>, array: Option<GuestArray>) -> Result<Vec<u8>> {
    let Some(array) = array else {
        return Ok(Vec::new());
    };
    let length = i32::try_from(array.len(&*caller)?)?;
    let source = GuestBytes::new(&*caller, &array, 0, length)?;
    let mut data = vec![0; source.len()];
    source.copy_to(caller, 0, &mut data)?;
    Ok(data)
}

fn frame<T>(
    caller: &mut Caller<'_, T>,
    template: &GuestArray,
    chars: &GuestArray,
    value: std::result::Result<Vec<u8>, String>,
) -> Result<Frame> {
    match value {
        Ok(bytes) if bytes.is_empty() => Ok((None, None)),
        Ok(bytes) => Ok((Some(bytes_array(caller, template, &bytes)?), None)),
        Err(error) => Ok((None, Some(char_array(caller, chars, error.encode_utf16())?))),
    }
}

impl Writer {
    fn start(&mut self, name: Vec<u16>, mut entry: Entry) -> std::result::Result<Vec<u8>, String> {
        if self.names.contains(&name) {
            return Err(format!(
                "duplicate entry: {}",
                String::from_utf16_lossy(&name)
            ));
        }
        entry.comment.truncate(u16::MAX as usize);
        if 46
            + entry.name.len()
            + entry.comment.len()
            + entry.extra.len()
            + entry.timestamp_field(true).len()
            > u16::MAX as usize
        {
            return Err("invalid CEN header (bad header size)".into());
        }
        let wide = entry.flags & DESCRIPTOR == 0
            && (entry.size >= ZIP64_LIMIT || entry.compressed >= ZIP64_LIMIT);
        if entry.extra.len() + entry.timestamp_field(false).len() + if wide { 20 } else { 0 }
            > u16::MAX as usize
        {
            return Err("invalid extra field length".into());
        }
        entry.offset = self.offset;
        let bytes = entry.local_header();
        self.current = Some((name, entry, bytes.len() as u64));
        Ok(bytes)
    }

    fn end(
        &mut self,
        size: u64,
        compressed: u64,
        crc: u32,
    ) -> std::result::Result<Vec<u8>, String> {
        let Some((_, entry, _)) = self.current.as_mut() else {
            return Ok(Vec::new());
        };
        let mut bytes = Vec::new();
        if entry.flags & DESCRIPTOR != 0 {
            entry.size = size;
            entry.compressed = compressed;
            entry.crc = crc;
            u32le(&mut bytes, 0x0807_4b50);
            u32le(&mut bytes, crc);
            if compressed >= ZIP64_LIMIT || size >= ZIP64_LIMIT {
                u64le(&mut bytes, compressed);
                u64le(&mut bytes, size);
            } else {
                u32le(&mut bytes, compressed as u32);
                u32le(&mut bytes, size as u32);
            }
        } else {
            if entry.size != size {
                return Err(format!(
                    "invalid entry size (expected {} but got {size} bytes)",
                    entry.size
                ));
            }
            if entry.compressed != compressed {
                return Err(format!(
                    "invalid entry compressed size (expected {} but got {compressed} bytes)",
                    entry.compressed
                ));
            }
            if entry.crc != crc {
                let label = if entry.method == STORED {
                    "crc-32"
                } else {
                    "CRC-32"
                };
                return Err(format!(
                    "invalid entry {label} (expected 0x{:x} but got 0x{crc:x})",
                    entry.crc
                ));
            }
        }
        let (name, entry, header_size) = self.current.take().expect("open zip entry");
        self.offset += header_size + compressed + bytes.len() as u64;
        self.names.insert(name);
        self.entries.push(entry);
        Ok(bytes)
    }

    fn finish(&mut self, comment: &[u8]) -> Option<Vec<u8>> {
        let central = self.central.get_or_insert(CentralDirectory {
            cursor: 0,
            start: self.offset,
        });
        if let Some(entry) = self.entries.get(central.cursor) {
            let bytes = entry.central_header();
            central.cursor += 1;
            self.offset += bytes.len() as u64;
            return Some(bytes);
        }
        if central.cursor > self.entries.len() {
            return None;
        }
        central.cursor += 1;
        let count = self.entries.len() as u64;
        let length = self.offset - central.start;
        let mut bytes = Vec::with_capacity(98 + comment.len());
        if count >= u16::MAX as u64 || central.start >= ZIP64_LIMIT || length >= ZIP64_LIMIT {
            u32le(&mut bytes, 0x0606_4b50);
            u64le(&mut bytes, 44);
            u16le(&mut bytes, 45);
            u16le(&mut bytes, 45);
            u32le(&mut bytes, 0);
            u32le(&mut bytes, 0);
            u64le(&mut bytes, count);
            u64le(&mut bytes, count);
            u64le(&mut bytes, length);
            u64le(&mut bytes, central.start);
            u32le(&mut bytes, 0x0706_4b50);
            u32le(&mut bytes, 0);
            u64le(&mut bytes, self.offset);
            u32le(&mut bytes, 1);
        }
        u32le(&mut bytes, 0x0605_4b50);
        u32le(&mut bytes, 0);
        u16le(&mut bytes, count.min(u16::MAX as u64) as u16);
        u16le(&mut bytes, count.min(u16::MAX as u64) as u16);
        u32le(&mut bytes, length.min(ZIP64_LIMIT) as u32);
        u32le(&mut bytes, central.start.min(ZIP64_LIMIT) as u32);
        u16le(&mut bytes, comment.len() as u16);
        bytes.extend_from_slice(comment);
        Some(bytes)
    }
}

impl Entry {
    fn version(&self, zip64: bool) -> u16 {
        if zip64 {
            45
        } else if self.method == STORED {
            10
        } else {
            20
        }
    }

    fn local_header(&self) -> Vec<u8> {
        let timestamp = self.timestamp_field(false);
        let descriptor = self.flags & DESCRIPTOR != 0;
        let wide = !descriptor && (self.size >= ZIP64_LIMIT || self.compressed >= ZIP64_LIMIT);
        let mut bytes = Vec::new();
        u32le(&mut bytes, 0x0403_4b50);
        u16le(&mut bytes, self.version(wide));
        self.flags_and_time(&mut bytes);
        if descriptor {
            bytes.extend_from_slice(&[0; 12]);
        } else {
            u32le(&mut bytes, self.crc);
            u32le(
                &mut bytes,
                if wide {
                    u32::MAX
                } else {
                    self.compressed as u32
                },
            );
            u32le(&mut bytes, if wide { u32::MAX } else { self.size as u32 });
        }
        u16le(&mut bytes, self.name.len() as u16);
        u16le(
            &mut bytes,
            (self.extra.len() + timestamp.len() + if wide { 20 } else { 0 }) as u16,
        );
        bytes.extend_from_slice(&self.name);
        if wide {
            u16le(&mut bytes, 1);
            u16le(&mut bytes, 16);
            u64le(&mut bytes, self.size);
            u64le(&mut bytes, self.compressed);
        }
        bytes.extend_from_slice(&timestamp);
        bytes.extend_from_slice(&self.extra);
        bytes
    }

    fn central_header(&self) -> Vec<u8> {
        let timestamp = self.timestamp_field(true);
        let wide = [self.size, self.compressed, self.offset].map(|value| value >= ZIP64_LIMIT);
        let count = wide.iter().filter(|&&value| value).count();
        let wide_length = if count == 0 { 0 } else { 4 + count * 8 };
        let mut bytes = Vec::new();
        u32le(&mut bytes, 0x0201_4b50);
        u16le(&mut bytes, self.version(count != 0));
        u16le(&mut bytes, self.version(count != 0));
        self.flags_and_time(&mut bytes);
        u32le(&mut bytes, self.crc);
        u32le(&mut bytes, self.compressed.min(ZIP64_LIMIT) as u32);
        u32le(&mut bytes, self.size.min(ZIP64_LIMIT) as u32);
        u16le(&mut bytes, self.name.len() as u16);
        u16le(
            &mut bytes,
            (self.extra.len() + timestamp.len() + wide_length) as u16,
        );
        u16le(&mut bytes, self.comment.len() as u16);
        bytes.extend_from_slice(&[0; 8]);
        u32le(&mut bytes, self.offset.min(ZIP64_LIMIT) as u32);
        bytes.extend_from_slice(&self.name);
        if count != 0 {
            u16le(&mut bytes, 1);
            u16le(&mut bytes, (wide_length - 4) as u16);
            for (flag, value) in wide
                .into_iter()
                .zip([self.size, self.compressed, self.offset])
            {
                if flag {
                    u64le(&mut bytes, value);
                }
            }
        }
        bytes.extend_from_slice(&timestamp);
        bytes.extend_from_slice(&self.extra);
        bytes.extend_from_slice(&self.comment);
        bytes
    }

    fn flags_and_time(&self, bytes: &mut Vec<u8>) {
        u16le(bytes, self.flags);
        u16le(bytes, self.method);
        u32le(bytes, self.time);
    }
}

pub fn dos_time(millis: i64, zone: &TimeZone) -> u32 {
    let Ok(timestamp) = Timestamp::from_millisecond(millis) else {
        return if millis < 0 { 33 << 16 } else { 0xff9f_bf7d };
    };
    let date = timestamp.to_zoned_datetime(zone.clone());
    let year = i32::from(date.year());
    if year < 1980 {
        return 33 << 16;
    }
    if year > 2107 {
        return 0xff9f_bf7d;
    }
    ((year as u32 - 1980) << 25)
        | (u32::from(date.month() as u8) << 21)
        | (u32::from(date.day() as u8) << 16)
        | (u32::from(date.hour() as u8) << 11)
        | (u32::from(date.minute() as u8) << 5)
        | u32::from(date.second() as u8 / 2)
}

fn u16le(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend(value.to_le_bytes());
}
fn u32le(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend(value.to_le_bytes());
}
fn u64le(bytes: &mut Vec<u8>, value: u64) {
    bytes.extend(value.to_le_bytes());
}

fn begin<T>(
    mut caller: Caller<'_, T>,
    default_zone: impl Fn(&mut T) -> TimeZone + Copy + Send + Sync + 'static,
    handle: Handle,
    display: GuestArray,
    name: GuestArray,
    extra: Option<GuestArray>,
    comment: Option<GuestArray>,
    method_flags: i32,
    size: i64,
    compressed: i64,
    crc: i64,
    millis: i64,
    template: GuestArray,
    times: Option<([i64; 3], i32)>,
) -> Result<Frame> {
    let logical_name = units(&mut caller, &display)?;
    let raw = times.is_some_and(|(_, flags)| flags & abi::RAW_DOS != 0);
    let mut extra = read_bytes(&mut caller, extra)?;
    let mut timestamps = [None; 3];
    if let Some((values, _)) = times {
        timestamps = values.map(|v| (v != i64::MIN).then_some(v));
        if !raw {
            let zone = default_zone(caller.data_mut());
            // setTime(long) normally uses DOS time alone. Preserve dates
            // outside its range in a timestamp extension as well.
            let year = Timestamp::from_millisecond(millis)
                .ok()
                .map(|t| t.to_zoned_datetime(zone.clone()).year());
            if timestamps[0].is_none() && !matches!(year, Some(1980..=2099)) {
                timestamps[0] = Some(millis.saturating_mul(1000));
            }
        }
        remove_generated_fields(&mut extra);
    }
    let entry = Entry {
        name: read_bytes(&mut caller, Some(name))?,
        extra,
        timestamps,
        legacy: times.is_some_and(|(_, flags)| flags & abi::LEGACY != 0),
        comment: read_bytes(&mut caller, comment)?,
        method: method_flags as u16,
        flags: (method_flags >> 16) as u16,
        time: if raw {
            millis as u32
        } else {
            let zone = default_zone(caller.data_mut());
            dos_time(millis, &zone)
        },
        size: size as u64,
        compressed: compressed as u64,
        crc: crc as u32,
        offset: 0,
    };
    let value = writer(&caller, &handle)?
        .lock_unpoisoned()
        .start(logical_name, entry);
    frame(&mut caller, &template, &display, value)
}

fn remove_generated_fields(extra: &mut Vec<u8>) {
    let mut pos = 0;
    let mut kept = 0;
    while pos + 4 <= extra.len() {
        let id = u16::from_le_bytes([extra[pos], extra[pos + 1]]);
        let len = usize::from(u16::from_le_bytes([extra[pos + 2], extra[pos + 3]])) + 4;
        if pos + len > extra.len() {
            break;
        }
        if !matches!(id, 1 | 0x5455) {
            extra.copy_within(pos..pos + len, kept);
            kept += len;
        }
        pos += len;
    }
    extra.copy_within(pos.., kept);
    extra.truncate(kept + extra.len() - pos);
}

impl Entry {
    fn timestamp_field(&self, central: bool) -> Vec<u8> {
        let mut out = Vec::new();
        let times = self.timestamps;
        if times.iter().all(Option::is_none) {
            return out;
        }
        // Only use extended timestamps when the reader can recover the seconds.
        // Java 8 reads unsigned seconds, later releases read signed seconds.
        if times.iter().flatten().any(|t| {
            let seconds = t.div_euclid(1_000_000);
            if self.legacy {
                u32::try_from(seconds).is_err()
            } else {
                i32::try_from(seconds).is_err()
            }
        }) {
            u16le(&mut out, 10);
            u16le(&mut out, 32);
            u32le(&mut out, 0);
            u16le(&mut out, 1);
            u16le(&mut out, 24);
            for time in times {
                let ticks = time.map_or(i64::MIN, |us| {
                    us.wrapping_add(11_644_473_600_000_000).wrapping_mul(10)
                });
                u64le(&mut out, ticks as u64);
            }
        } else {
            // The central header carries the same flags but only mtime.
            u16le(&mut out, 0x5455);
            let flags = times
                .iter()
                .enumerate()
                .fold(0u8, |flags, (i, t)| flags | (u8::from(t.is_some()) << i));
            let count = if central {
                flags & 1
            } else {
                flags.count_ones() as u8
            };
            u16le(&mut out, 1 + 4 * u16::from(count));
            out.push(flags);
            for time in times.iter().take(if central { 1 } else { 3 }).flatten() {
                u32le(&mut out, (time / 1_000_000) as u32);
            }
        }
        out
    }
}
