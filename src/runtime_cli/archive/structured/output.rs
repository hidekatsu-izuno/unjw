//! In-memory Java byte and character streams and their text encodings.

use crate::runtime_cli::MutexExt;
use std::borrow::Cow;
use wasmtime::{ArrayRef, ArrayRefPre, AsContextMut, Val};

use super::*;
use abi::charset_decoder::Utf32;

pub(in crate::runtime_cli) use unjw::java::encoding::Encoding;
pub(in crate::runtime_cli::archive) fn encode_string(encoding: Encoding, units: &[u16]) -> Vec<u8> {
    if units.is_empty() {
        return Vec::new();
    }
    if let Some(bytes) = super::super::decoder::encode_replacing(encoding, units) {
        return bytes;
    }
    let text: String = char::decode_utf16(units.iter().copied())
        .map(|unit| unit.unwrap_or('?'))
        .collect();
    if let Encoding::Other(codec) = encoding {
        let (bytes, _, unmappable) = codec.encode(&text);
        if !unmappable {
            return bytes.into_owned();
        }
        // The Java String API substitutes replacement bytes for characters
        // outside the charset. encoding_rs would write HTML references.
        let text: String = text
            .chars()
            .map(|ch| if encoding.can_encode(ch) { ch } else { '?' })
            .collect();
        return encoding.encode(&text);
    }
    encoding.encode(&text)
}

fn encoding<T>(
    caller: &mut Caller<'_, T>,
    label: Option<GuestArray>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
) -> Result<Option<Encoding>> {
    let Some(label) = label else {
        return Ok(Some(runtime(caller.data_mut()).default_charset()));
    };
    // StandardCharsets supplies short canonical names. Read those packed
    // units once without allocating either a Vec or a Rust String.
    let len = label.len(&*caller)? as usize;
    let mut buf = [0u16; 10];
    if let Some(name) = buf.get_mut(..len) {
        label.copy_i16_range_to_slice(&mut *caller, 0, name)?;
        for charset in [
            Encoding::Utf8,
            Encoding::Utf16,
            Encoding::Utf16Be,
            Encoding::Utf16Le,
            Encoding::Ascii,
            Encoding::Latin1,
        ] {
            let canonical = charset.name();
            if canonical.len() == len && name.iter().copied().eq(canonical.bytes().map(u16::from)) {
                return Ok(Some(charset));
            }
        }
        return Ok(Encoding::open(&String::from_utf16_lossy(name)));
    }
    Ok(Encoding::open(&string(caller, &label)?))
}

pub(in crate::runtime_cli::archive) struct StreamEncoder {
    encoding: Encoding,
    high: Option<u16>,
    started: bool,
    host: Option<&'static encoding_rs::java::host::Codec>,
    shifted: bool,
    iso2022: Option<(i32, encoding_rs::java::iso2022::Encoder)>,
    pending_base: Option<u16>,
    strict: bool,
    bytes: Vec<u8>,
}

impl StreamEncoder {
    pub(in crate::runtime_cli::archive) fn new(
        encoding: Encoding,
        release: i32,
        strict: bool,
    ) -> Self {
        Self {
            encoding: encoding.for_release(release),
            high: None,
            started: false,
            host: super::super::decoder::host_codec(encoding),
            shifted: false,
            iso2022: super::super::decoder::iso2022_kind(encoding.for_release(release))
                .map(|k| (k, Default::default())),
            pending_base: None,
            strict,
            bytes: Vec::new(),
        }
    }

    pub(in crate::runtime_cli::archive) fn console_name(&self) -> &'static str {
        self.encoding.name()
    }

    pub(in crate::runtime_cli::archive) fn print(
        &mut self,
        units: &[u16],
        output: &mut dyn std::io::Write,
    ) -> std::io::Result<()> {
        let mut packets = Vec::new();
        self.write(units, &mut packets)
            .and_then(|()| self.finish(false, &mut packets))
            .map_err(|_| std::io::Error::other("console encoding failed"))?;
        for packet in packets {
            output.write_all(&packet)?;
        }
        output.flush()
    }

    const CAPACITY: usize = 8192;

    // ASCII occupies exactly one UTF-8 byte. Keep the normal encoder's
    // packet boundaries even if a previous write left a partial packet.
    fn write_text(
        &mut self,
        text: &[u16],
        separator: &[u16],
        packets: &mut Vec<Vec<u8>>,
    ) -> Result<(), i32> {
        if self.high.is_none()
            && matches!(self.encoding, Encoding::Utf8)
            && text.iter().chain(separator).all(|&unit| unit < 128)
        {
            let mut units = text.iter().chain(separator).map(|&unit| unit as u8);
            let mut remaining = text.len() + separator.len();
            self.started |= remaining != 0;
            while remaining != 0 {
                if self.bytes.len() == Self::CAPACITY {
                    packets.push(std::mem::take(&mut self.bytes));
                }
                let count = remaining.min(Self::CAPACITY - self.bytes.len());
                self.bytes.extend(units.by_ref().take(count));
                remaining -= count;
            }
            return Ok(());
        }
        self.write(text, packets)?;
        self.write(separator, packets)
    }

    fn name(&self) -> &'static str {
        if let Some((kind, _)) = self.iso2022 {
            return encoding_rs::java::iso2022::historical(kind).unwrap();
        }
        if let Some(host) = self.host {
            return host.historical;
        }
        match self.encoding {
            Encoding::Utf8 => "UTF8",
            Encoding::Utf16 => "UTF-16",
            Encoding::Utf16Be => "UnicodeBigUnmarked",
            Encoding::Utf16Le => "UnicodeLittleUnmarked",
            Encoding::Ascii => "ASCII",
            Encoding::Latin1 => "ISO8859_1",
            Encoding::Double(codec) => codec.historical,
            Encoding::Single(codec) => codec.historical,
            Encoding::Other(codec) if codec.name() == "x-ISCII91" => "ISCII91",
            Encoding::Other(codec) if codec.name() == "CESU-8" => "CESU8",
            Encoding::Other(codec) if codec.name() == "x-UTF-16LE-BOM" => "UnicodeLittle",
            other => other.name(),
        }
    }

    fn write(&mut self, input: &[u16], packets: &mut Vec<Vec<u8>>) -> Result<(), i32> {
        for &unit in input {
            if let Some(high) = self.high.take() {
                if (0xdc00..=0xdfff).contains(&unit) {
                    let cp =
                        0x10000 + ((u32::from(high) - 0xd800) << 10) + (u32::from(unit) - 0xdc00);
                    self.put(char::from_u32(cp), packets)?;
                    continue;
                }
                self.put(None, packets)?;
            }
            if (0xd800..=0xdbff).contains(&unit) {
                // A high surrogate cannot combine with a pending JIS base.
                if let Some(base) = self.pending_base.take() {
                    self.push(&base.to_be_bytes(), packets);
                }
                self.high = Some(unit);
            } else {
                self.put(char::from_u32(u32::from(unit)), packets)?;
            }
        }
        Ok(())
    }

    fn put(&mut self, scalar: Option<char>, packets: &mut Vec<Vec<u8>>) -> Result<(), i32> {
        if let Encoding::Double(codec) = self.encoding
            && (abi::double_byte::jis0213::FIRST..=abi::double_byte::jis0213::LAST)
                .contains(&codec.kind)
        {
            let map = codec.encoder();
            if let Some(base) = self.pending_base.take() {
                let joined = scalar
                    .and_then(|ch| u16::try_from(ch as u32).ok())
                    .and_then(|next| map.combine(base, next));
                self.push(&joined.unwrap_or(base).to_be_bytes(), packets);
                if joined.is_some() {
                    return Ok(());
                }
            }
            if let Some(base) = scalar.and_then(|ch| map.pending_base(ch)) {
                self.pending_base = Some(base);
                return Ok(());
            }
        }
        if self.strict {
            let scalar = scalar.ok_or(1)?;
            if !self.encoding.can_encode(scalar) {
                return Err(-(scalar.len_utf16() as i32));
            }
        }
        if let Some((kind, mut state)) = self.iso2022 {
            use encoding_rs::java::iso2022 as iso;
            if let Some(ch) = scalar {
                state.write(
                    kind,
                    iso::mapped(kind, ch),
                    iso::replacement(kind),
                    |bytes| {
                        self.push(bytes, packets);
                        true
                    },
                );
                self.iso2022 = Some((kind, state));
            } else {
                self.push(iso::replacement(kind), packets);
            }
            return Ok(());
        }
        if let Some(codec) = self.host {
            use encoding_rs::java::host;
            if let Some(value) = scalar.and_then(|ch| codec.encode(ch)) {
                let pair = value >= 256;
                if codec.kind >= host::MIXED && self.shifted != pair {
                    self.push(&[if pair { host::SO } else { host::SI }], packets);
                    self.shifted = pair;
                }
                self.push(&value.to_be_bytes()[usize::from(!pair)..], packets);
            } else {
                self.push(host::replacement(codec.kind), packets);
            }
            return Ok(());
        }
        let mut storage = [0; 4];
        match self.encoding {
            Encoding::Utf32(order) => self.push(
                &order.encode(scalar.unwrap_or(char::REPLACEMENT_CHARACTER)),
                packets,
            ),
            Encoding::Utf8 => self.push(
                scalar.unwrap_or('?').encode_utf8(&mut storage).as_bytes(),
                packets,
            ),
            Encoding::Utf16 | Encoding::Utf16Be | Encoding::Utf16Le => {
                if matches!(self.encoding, Encoding::Utf16) && !self.started {
                    self.push(&[0xfe, 0xff], packets);
                }
                let mut units = [0; 2];
                let units = scalar
                    .unwrap_or(char::REPLACEMENT_CHARACTER)
                    .encode_utf16(&mut units);
                for (index, unit) in units.iter().enumerate() {
                    let bytes = if matches!(self.encoding, Encoding::Utf16Le) {
                        unit.to_le_bytes()
                    } else {
                        unit.to_be_bytes()
                    };
                    storage[index * 2..index * 2 + 2].copy_from_slice(&bytes);
                }
                self.push(&storage[..units.len() * 2], packets);
            }
            Encoding::Double(codec) => {
                let encoder = codec.encoder();
                if let Some(n) = scalar.and_then(|ch| encoder.write(ch, &mut storage)) {
                    self.push(&storage[..n], packets);
                } else {
                    self.push(encoder.replacement(), packets);
                }
            }
            Encoding::Single(codec) => self.push(
                &[scalar
                    .and_then(|ch| codec.mapping().encode(ch))
                    .unwrap_or(b'?')],
                packets,
            ),
            Encoding::Other(codec) if codec.name() == "x-ISCII91" => {
                let mut bytes = [0; 4];
                if let Some(n) =
                    scalar.and_then(|ch| encoding_rs::java::iscii::write(ch, &mut bytes))
                {
                    self.push(&bytes[..n], packets);
                } else {
                    self.push(b"?", packets);
                }
            }
            Encoding::Other(codec)
                if matches!(
                    codec.name(),
                    "x-UTF-16LE-BOM" | "X-UTF-32BE-BOM" | "X-UTF-32LE-BOM"
                ) =>
            {
                let kind = abi::charsets::registry(25).kind_for(codec.name()).unwrap();
                if !self.started {
                    self.push(abi::charset_decoder::bom(kind), packets);
                }
                let ch = scalar.unwrap_or(char::REPLACEMENT_CHARACTER);
                if let Some(order) = Utf32::from_kind(kind) {
                    self.push(&order.encode(ch), packets);
                } else {
                    for u in ch.encode_utf16(&mut [0; 2]) {
                        self.push(&u.to_le_bytes(), packets);
                    }
                }
            }
            encoding => {
                let ch = scalar.filter(|&ch| encoding.can_encode(ch)).unwrap_or('?');
                self.push(&encoding.encode(ch.encode_utf8(&mut storage)), packets);
            }
        }
        self.started = true;
        Ok(())
    }

    fn push(&mut self, bytes: &[u8], packets: &mut Vec<Vec<u8>>) {
        if self.bytes.len() + bytes.len() > Self::CAPACITY {
            packets.push(std::mem::replace(
                &mut self.bytes,
                Vec::with_capacity(Self::CAPACITY),
            ));
        }
        self.bytes.extend_from_slice(bytes);
    }

    fn finish(&mut self, close: bool, packets: &mut Vec<Vec<u8>>) -> Result<(), i32> {
        if close && self.high.take().is_some() {
            self.put(None, packets)?;
        }
        if close && let Some(base) = self.pending_base.take() {
            self.push(&base.to_be_bytes(), packets);
        }
        if close
            && let Some((kind, state)) = self.iso2022
            && kind < encoding_rs::java::iso2022::KR
            && state.0 != 0
        {
            self.push(encoding_rs::java::iso2022::RESET, packets);
            self.iso2022 = None;
        }
        if close && self.shifted {
            self.push(&[encoding_rs::java::host::SI], packets);
            self.shifted = false;
        }
        if !self.bytes.is_empty() {
            packets.push(std::mem::take(&mut self.bytes));
        }
        Ok(())
    }
}

fn encode_batch<T>(
    caller: &mut Caller<'_, T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
    handle: &Handle,
    input: Option<(GuestArray, i32, i32)>,
    mode: i32,
    bytes: &GuestArray,
    batch: &GuestArray,
) -> Result<(GuestArray, i32)> {
    let chars = input
        .map(|(input, offset, length)| char_range(caller, &input, offset, length))
        .transpose()?;
    let separator: Cow<'_, [u16]> = if mode == abi::text_writer::PRINTLN && chars.is_some() {
        match runtime(caller.data_mut()).line_separator() {
            "\n" => Cow::Borrowed(&[10]),
            "\r\n" => Cow::Borrowed(&[13, 10]),
            other => Cow::Owned(other.encode_utf16().collect()),
        }
    } else {
        Cow::Borrowed(&[])
    };
    let mut packets = Vec::new();
    let result = {
        let mut encoder = data::<Mutex<StreamEncoder>, _>(caller, handle)?.lock_unpoisoned();
        match chars {
            Some(chars) => encoder
                .write_text(&chars, &separator, &mut packets)
                .and_then(|()| {
                    if matches!(mode, abi::text_writer::PRINT | abi::text_writer::PRINTLN) {
                        encoder.finish(false, &mut packets)
                    } else {
                        Ok(())
                    }
                }),
            None => encoder.finish(mode == 2, &mut packets),
        }
    };
    let chunks = packets
        .into_iter()
        .map(|packet| {
            bytes_array(&mut *caller, bytes, &packet).map(|bytes| Val::AnyRef(Some(bytes.into())))
        })
        .collect::<Result<Vec<_>>>()?;
    let ty = batch.ty(&*caller)?;
    let constructor = ArrayRefPre::new(&mut *caller, ty);
    let result = result.err().unwrap_or(0);
    Ok((ArrayRef::new_fixed(caller, &constructor, &chunks)?, result))
}

// The input remains rooted in WasmGC while the host encoder borrows it.
// Allocate the guest byte[] only after the no-GC borrow has ended.
pub(in crate::runtime_cli::archive) fn encode_array(
    caller: &mut impl AsContextMut,
    chars: &GuestArray,
    template: &GuestArray,
    encode: impl FnOnce(&[u16]) -> Vec<u8>,
) -> Result<GuestArray> {
    let length = chars.len(caller.as_context())? as usize;
    let bytes = chars.with_i16_range(&mut *caller, 0, length, encode)?;
    bytes_array(caller, template, &bytes)
}

fn encode_for<T>(
    mut caller: Caller<'_, T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
    chars: GuestArray,
    charset: Option<GuestArray>,
    template: GuestArray,
    release: i32,
) -> Result<Option<GuestArray>> {
    let Some(encoding) = encoding(&mut caller, charset, runtime)? else {
        return Ok(None);
    };
    let encoding = encoding.for_release(release);
    encode_array(&mut caller, &chars, &template, |units| {
        encode_string(encoding, units)
    })
    .map(Some)
}

fn open_writer<T>(
    mut caller: Caller<'_, T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
    label: Option<GuestArray>,
    strict: i32,
    release: i32,
) -> Result<Option<Handle>> {
    // Files.newBufferedWriter(path, options) requires UTF-8 regardless of
    // file.encoding. It uses REPORT, unlike OutputStreamWriter's REPLACE.
    let encoding = if strict != 0 && label.is_none() {
        Encoding::Utf8
    } else if let Some(encoding) = encoding(&mut caller, label, runtime)? {
        encoding
    } else {
        return Ok(None);
    };
    let encoder = Mutex::new(StreamEncoder::new(encoding, release, strict != 0));
    ExternRef::new(&mut caller, encoder).map(Some)
}

// Generated by tools/charset-containment.py. Containment is a provider
// decision, including whether a null argument is rejected or returns false.
struct Containment {
    rejects_null: bool,
    platform: Vec<&'static str>,
    custom: Vec<&'static str>,
}

fn containment(release: i32, name: &str) -> Option<&'static Containment> {
    use std::{collections::HashMap, sync::OnceLock};
    static TABLES: [OnceLock<HashMap<&str, Containment>>; 5] = [const { OnceLock::new() }; 5];
    let index =
        unjw::java::JavaVersion::from_release_i32(release).map(unjw::java::JavaVersion::index)?;
    TABLES[index]
        .get_or_init(|| {
            static TEXT: OnceLock<String> = OnceLock::new();
            let text = TEXT.get_or_init(|| {
                crate::runtime_cli::archive::release_data::read_runtime_table(
                    "charset-containment.tsv",
                )
            });
            let mut rows = HashMap::new();
            let version = release.to_string();
            for line in text.lines().skip(1) {
                let mut fields = line.split('\t');
                if !fields.next().unwrap().split(',').any(|s| s == version) {
                    continue;
                }
                let owner = fields.next().unwrap();
                rows.insert(
                    owner,
                    Containment {
                        rejects_null: fields.next() == Some("throws"),
                        platform: fields.next().unwrap().split(',').collect(),
                        custom: fields.next().unwrap().split(',').collect(),
                    },
                );
            }
            rows
        })
        .get(name)
}

pub(super) fn link_streams<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::StreamWriterFor.name(),
        move |caller: Caller<'_, T>, label, strict, release| {
            open_writer(caller, runtime, label, strict, release)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::StreamWriterEncoding.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let name = data::<Mutex<StreamEncoder>, _>(&caller, &handle)?
                .lock_unpoisoned()
                .name();
            char_array(&mut caller, &template, name.encode_utf16())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::StreamBufferBytes.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let buffer = data::<Input, _>(&caller, &handle)?.clone();
            let lock = buffer.lock_unpoisoned();
            let InputData::Bytes(bytes) = &*lock else {
                wasmtime::bail!("expected a byte stream");
            };
            bytes_array(&mut caller, &template, bytes)
        },
    )?;
    Ok(())
}

pub(super) fn link_write<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::StreamWriterEncode.name(),
        move |mut caller: Caller<'_, T>,
              handle: Handle,
              input: Option<GuestArray>,
              offset: i32,
              length: i32,
              mode: i32,
              bytes: GuestArray,
              batch: GuestArray| {
            encode_batch(
                &mut caller,
                runtime,
                &handle,
                input.map(|input| (input, offset, length)),
                mode,
                &bytes,
                &batch,
            )
            .map(|(batch, _)| batch)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::StreamWriterEncodeChecked.name(),
        move |mut caller: Caller<'_, T>,
              handle: Handle,
              input: Option<GuestArray>,
              offset: i32,
              length: i32,
              mode: i32,
              bytes: GuestArray,
              batch: GuestArray| {
            encode_batch(
                &mut caller,
                runtime,
                &handle,
                input.map(|input| (input, offset, length)),
                mode,
                &bytes,
                &batch,
            )
        },
    )?;
    Ok(())
}

pub(super) fn link_charsets<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CharsetContains.name(),
        |mut caller: Caller<'_, T>,
         owner: GuestArray,
         other: Option<GuestArray>,
         platform: i32,
         release: i32|
         -> Result<i32> {
            let name = string(&mut caller, &owner)?;
            let Some(row) = containment(release, &name) else {
                return Ok(0);
            };
            let Some(other) = other else {
                return Ok(-i32::from(row.rejects_null));
            };
            let other = string(&mut caller, &other)?;
            let names = if platform != 0 {
                &row.platform
            } else {
                &row.custom
            };
            Ok(i32::from(names.binary_search(&other.as_str()).is_ok()))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CharsetEntry.name(),
        |mut caller: Caller<'_, T>, label: GuestArray, release: i32, index: i32| -> Result<_> {
            ensure!(
                matches!(release, 8 | 11 | 17 | 21 | 25),
                "invalid charset release"
            );
            let registry = abi::charsets::registry(release as u16);
            let count = registry.entries.len() as i32;
            let slot = if index < 0 {
                registry.index(&string(&mut caller, &label)?)
            } else {
                Some(index as usize)
            };
            let Some(i) = slot.filter(|&i| i < registry.entries.len()) else {
                return Ok((None, -1, -1, count));
            };
            let name = registry.entries[i].name;
            let kind = registry.kind_for(name).unwrap_or(-1);
            Ok((
                Some(char_array(&mut caller, &label, name.encode_utf16())?),
                i as i32,
                kind,
                count,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CharsetAliases.name(),
        |mut caller: Caller<'_, T>,
         name: GuestArray,
         release: i32,
         array: GuestArray,
         object: wasmtime::Rooted<wasmtime::StructRef>| {
            ensure!(
                matches!(release, 8 | 11 | 17 | 21 | 25),
                "invalid charset release"
            );
            let registry = abi::charsets::registry(release as u16);
            let aliases = registry
                .index(&string(&mut caller, &name)?)
                .map(|i| {
                    registry.entries[i]
                        .aliases
                        .iter()
                        .map(|a| a.encode_utf16().collect())
                        .collect()
                })
                .unwrap_or_default();
            super::super::command_line::strings(&mut caller, name, array, object, aliases)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::JavaCharsetName.name(),
        |mut caller: Caller<'_, T>, name: GuestArray, release: i32| {
            let label = string(&mut caller, &name)?;
            ensure!(
                matches!(release, 8 | 11 | 17 | 21 | 25),
                "invalid Java charset release"
            );
            let registry = abi::charsets::registry(release as u16);
            registry
                .canonical(&label)
                .map(|canonical| char_array(&mut caller, &name, canonical.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextCharsetName.name(),
        move |mut caller: Caller<'_, T>, name: GuestArray, template: GuestArray| {
            encoding(&mut caller, Some(name), runtime)?
                .map(|encoding| char_array(&mut caller, &template, encoding.name().encode_utf16()))
                .transpose()
        },
    )?;
    Ok(())
}

pub(super) fn link_encode<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::TextEncodeKnown.name(),
        |mut caller: Caller<'_, T>, chars: GuestArray, kind: i32, template: GuestArray| {
            ensure!(
                abi::charset_decoder::valid_kind(kind),
                "invalid text encoding ID"
            );
            encode_array(&mut caller, &chars, &template, |units| {
                super::super::decoder::encode_known(kind, units)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextEncodeFor.name(),
        move |caller: Caller<'_, T>, chars, charset, template, release| {
            encode_for(caller, runtime, chars, charset, template, release)
        },
    )?;
    Ok(())
}

pub(super) fn link_decode<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut super::super::Runtime,
) -> Result<()> {
    for (name, legacy) in Import::TextDecodeKnown.utf16_bindings() {
        linker.func_wrap(
            abi::MODULE,
            name,
            move |mut caller: Caller<'_, T>,
                  array: GuestArray,
                  offset: i32,
                  length: i32,
                  kind: i32,
                  template: GuestArray| {
                use abi::charset_decoder as id;
                ensure!(id::valid_kind(kind), "invalid text encoding ID");
                decode_array(&mut caller, array, offset, length, template, |bytes| {
                    let capacity = if matches!(
                        kind,
                        id::UTF16 | id::UTF16_BE | id::UTF16_LE | id::UTF16_LE_BOM
                    ) {
                        bytes.len().div_ceil(2)
                    } else {
                        bytes.len()
                    };
                    let mut out = Vec::with_capacity(capacity);
                    super::super::decoder::decode_known(kind, bytes, legacy, &mut out);
                    Ok(out)
                })
            },
        )?;
    }
    for (name, release) in Import::TextDecode.named_decode_bindings() {
        let legacy = release <= 11;
        linker.func_wrap(
            abi::MODULE,
            name,
            move |mut caller: Caller<'_, T>,
                  array: GuestArray,
                  offset: i32,
                  length: i32,
                  charset: Option<GuestArray>,
                  template: GuestArray| {
                let Some(encoding) = encoding(&mut caller, charset, runtime)? else {
                    return Ok(None);
                };
                let encoding = encoding.for_release(i32::from(release));
                decode_array(&mut caller, array, offset, length, template, |bytes| {
                    decode_chars(encoding, bytes, legacy)
                })
                .map(Some)
            },
        )?;
    }
    Ok(())
}

fn decode_array<T>(
    caller: &mut Caller<'_, T>,
    array: GuestArray,
    offset: i32,
    length: i32,
    template: GuestArray,
    decode: impl FnOnce(&[u8]) -> Result<Vec<u16>>,
) -> Result<GuestArray> {
    let chars = array.with_i8_range(
        &mut *caller,
        u32::try_from(offset)?,
        usize::try_from(length)?,
        decode,
    )??;
    super::super::http::char_array_from_slice(caller, &template, &chars)
}

pub(in crate::runtime_cli::archive) fn decode_chars(
    encoding: Encoding,
    bytes: &[u8],
    legacy: bool,
) -> Result<Vec<u16>> {
    let capacity = match encoding {
        Encoding::Utf16 | Encoding::Utf16Be | Encoding::Utf16Le => bytes.len().div_ceil(2),
        _ => bytes.len(),
    };
    let mut out = Vec::with_capacity(capacity);
    super::super::decoder::decode_replacing(encoding, bytes, legacy, &mut out)?;
    Ok(out)
}
