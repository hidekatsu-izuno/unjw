//! Preserve PNG ancillary data independently of the reader and its pixels.
//! Store compressed profiles and text as supplied until a tree is requested.
use unjw_host_wasmtime::char_array;
use super::*;
use crate::runtime_cli::MutexExt;
use std::io::Write;
use std::sync::{Arc, Mutex};
use wasmtime::OwnedRooted;

// Unlike iCCP, the native UnknownChunk node exposes the live byte[].
// Transfer ownership on first access and keep only the primitive array rooted.
struct UnknownChunk {
    name: [u8; 4],
    after_data: bool,
    payload: Mutex<Packet>,
}

enum Packet {
    Original(Arc<[u8]>),
    Exposed(OwnedRooted<ArrayRef>),
}

impl UnknownChunk {
    fn expose<T>(&self, c: &mut Caller<'_, T>, template: &GuestArray) -> Result<GuestArray> {
        let mut payload = self.payload.lock_unpoisoned();
        match &*payload {
            Packet::Exposed(array) => Ok(array.to_rooted(c)),
            Packet::Original(bytes) => {
                let array = bytes_array(&mut *c, template, bytes)?;
                *payload = Packet::Exposed(array.to_owned_rooted(c)?);
                Ok(array)
            }
        }
    }
}

use unjw::wasm::archive_runtime::zoned_date_time as time;
use wasmtime::error::Context;

const NAMES: [[u8; 4]; 3] = [*b"tEXt", *b"iTXt", *b"zTXt"];
const LIMIT: usize = 262_144;

#[derive(Default)]
pub(super) struct Text {
    unknown: Vec<UnknownChunk>,
    profile: Option<(bool, NamedPacket)>,
    suggested: Option<NamedPacket>,
    background: Option<Background>,
    // Histogram entries are keyed by their exact source palette positions.
    histogram: Option<(Box<[u8]>, Box<[u8]>)>,
    significant: Option<(png::ColorType, [u8; 4])>,
    gamma: Option<u32>,
    intent: Option<u8>,
    chromaticity: Option<[u32; 8]>,
    modified: Option<[u8; 7]>,
    created: Option<[i32; 6]>,
    pub(super) groups: [Vec<Vec<u8>>; 3],
}

// bKGD stores unscaled samples, including for sub-byte grayscale images.
enum Background {
    Index([u8; 1]),
    Gray([u8; 2]),
    Rgb([u8; 6]),
}

impl Background {
    fn fields(&self) -> [i32; 8] {
        let mut fields = [0; 8];
        let sample = |bytes| i32::from(u16::from_be_bytes(bytes));
        let (kind, values) = match self {
            Self::Index([i]) => (3, [i32::from(*i), 0, 0]),
            Self::Gray(gray) => (0, [sample(*gray); 3]),
            Self::Rgb([r, r1, g, g1, b, b1]) => {
                (2, [sample([*r, *r1]), sample([*g, *g1]), sample([*b, *b1])])
            }
        };
        fields[..3].copy_from_slice(&values);
        fields[3] = kind;
        fields
    }
}

// iCCP and sPLT both start with a NUL-terminated Latin-1 name and a
// one-byte descriptor (compression method or sample depth).
struct NamedPacket {
    bytes: Vec<u8>,
    name_len: usize,
}

impl NamedPacket {
    fn parse(packet: &[u8]) -> Option<Self> {
        let mut tail = packet;
        let name_len = terminated(&mut tail)?.len();
        if !(1..=79).contains(&name_len) || tail.len() < 2 {
            return None;
        }
        Some(Self {
            bytes: packet.to_vec(),
            name_len,
        })
    }

    fn descriptor(&self) -> u8 {
        self.bytes[self.name_len + 1]
    }

    fn payload(&self) -> &[u8] {
        &self.bytes[self.name_len + 2..]
    }

    fn entry_size(&self) -> Option<usize> {
        match self.descriptor() {
            8 => Some(6),
            16 => Some(10),
            _ => None,
        }
    }

    fn entry(&self, index: usize) -> Option<[i32; 8]> {
        let size = self.entry_size()?;
        let bytes = self
            .payload()
            .get(index.checked_mul(size)?..)?
            .get(..size)?;
        let mut values = [0; 8];
        for (i, out) in values[..4].iter_mut().enumerate() {
            *out = if size == 6 {
                i32::from(bytes[i])
            } else {
                i32::from(u16::from_be_bytes([bytes[2 * i], bytes[2 * i + 1]]))
            };
        }
        values[4] = i32::from(u16::from_be_bytes([bytes[size - 2], bytes[size - 1]]));
        Some(values)
    }
}

struct Fields<'a> {
    keyword: &'a [u8],
    language: &'a [u8],
    translation: &'a [u8],
    content: &'a [u8],
    compressed: bool,
}

fn terminated<'a>(bytes: &mut &'a [u8]) -> Option<&'a [u8]> {
    let end = bytes.iter().position(|&x| x == 0)?;
    let (head, tail) = bytes.split_at(end);
    *bytes = &tail[1..];
    Some(head)
}

fn fields(group: usize, mut packet: &[u8]) -> Option<Fields<'_>> {
    let keyword = terminated(&mut packet)?;
    if keyword.len() > 79 {
        return None;
    }
    let mut language = &[][..];
    let mut translation = &[][..];
    let compressed = match group {
        0 => false,
        1 => {
            let flag = *packet.first()?;
            packet = packet.get(2..)?;
            language = terminated(&mut packet)?;
            translation = terminated(&mut packet)?;
            flag == 1
        }
        2 => {
            packet = packet.get(1..)?;
            true
        }
        _ => return None,
    };
    Some(Fields {
        keyword,
        language,
        translation,
        content: packet,
        compressed,
    })
}

// Check for an actual zlib stream end: a Read returning EOF by itself
// does not distinguish a truncated stream from a valid empty string.
fn inflated(input: &[u8]) -> Option<Vec<u8>> {
    let mut decoder = flate2::Decompress::new(true);
    let mut block = [0; 8192];
    let mut result = Vec::new();
    loop {
        let before = decoder.total_in() as usize;
        let status = decoder
            .decompress(&input[before..], &mut block, flate2::FlushDecompress::None)
            .ok()?;
        let n = decoder.total_out() as usize - result.len();
        result.extend_from_slice(&block[..n]);
        if status == flate2::Status::StreamEnd || result.len() >= LIMIT {
            return Some(result);
        }
        if n == 0 && decoder.total_in() as usize == before {
            return None;
        }
    }
}

// The standard tree reports the calendar fields as written, even if the
// text has a nonzero offset. A later invalid date leaves the last valid one.
fn creation_time(bytes: &[u8], release: i32) -> Option<[i32; 6]> {
    if !bytes.is_ascii() {
        return None;
    }
    let units: Vec<_> = bytes.iter().copied().map(u16::from).collect();
    let (date, _) = [
        time::RFC_1123,
        time::ISO_OPTIONAL_DATE_TIME,
        time::LOCAL_DATE_TIME_PARSE,
    ]
    .into_iter()
    .find_map(|mode| time::parse(&units, mode, release).ok())?;
    Some(
        [
            time::YEAR,
            time::MONTH,
            time::DAY,
            time::HOUR,
            time::MINUTE,
            time::SECOND,
        ]
        .map(|field| date.field(field) as i32),
    )
}

fn significant_channels(color: png::ColorType) -> usize {
    if color == png::ColorType::Indexed {
        3
    } else {
        color.samples()
    }
}

impl Text {
    pub(super) fn parse(data: &[u8], ignore: bool, release: i32) -> Option<Option<Arc<Self>>> {
        if ignore && data.get(25) != Some(&3) {
            return Some(None);
        }
        let mut chunks = data.get(8..)?;
        let mut text = Text::default();
        let mut palette = None;
        let mut after_data = false;
        while let Some(header) = chunks.get(..8) {
            let name = &header[4..];
            if name == b"IEND" || (release < 11 && name == b"IDAT") {
                break;
            }
            let len = u32::from_be_bytes(header[..4].try_into().ok()?) as usize;
            let Some(rest) = chunks[8..].get(len..).and_then(|s| s.get(4..)) else {
                break;
            };
            let packet = &chunks[8..8 + len];
            chunks = rest;
            match name {
                b"PLTE" if !packet.is_empty() && packet.len() <= 768 && packet.len() % 3 == 0 => {
                    palette = Some(packet);
                }
                b"hIST" => {
                    let colors = palette?;
                    if packet.len() != colors.len() / 3 * 2 {
                        return None;
                    }
                    text.histogram = Some((colors.into(), packet.into()));
                }
                b"bKGD" => {
                    text.background = Some(match *data.get(25)? {
                        0 | 4 => Background::Gray(packet.try_into().ok()?),
                        2 | 6 => Background::Rgb(packet.try_into().ok()?),
                        3 => Background::Index(packet.try_into().ok()?),
                        _ => return None,
                    });
                }
                b"tIME" => text.modified = Some(packet.try_into().ok()?),
                b"iCCP" => {
                    let profile = NamedPacket::parse(packet)?;
                    if profile.descriptor() != 0 {
                        return None;
                    }
                    text.profile = Some((matches!(data.get(25), Some(0 | 4)), profile));
                }
                b"sPLT" => {
                    let palette = NamedPacket::parse(packet)?;
                    if palette.payload().len() % palette.entry_size()? != 0 {
                        return None;
                    }
                    text.suggested = Some(palette);
                }
                b"sBIT" => {
                    let color = png::ColorType::from_u8(*data.get(25)?)?;
                    let mut bits = [0; 4];
                    if packet.len() != significant_channels(color) {
                        return None;
                    }
                    bits[..packet.len()].copy_from_slice(packet);
                    text.significant = Some((color, bits));
                }
                b"gAMA" => text.gamma = Some(u32::from_be_bytes(packet.try_into().ok()?)),
                b"sRGB" => {
                    let &[intent @ 0..=3] = packet else {
                        return None;
                    };
                    text.intent = Some(intent);
                }
                b"cHRM" => {
                    let bytes: &[u8; 32] = packet.try_into().ok()?;
                    text.chromaticity = Some(std::array::from_fn(|i| {
                        u32::from_be_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap())
                    }));
                }
                b"IDAT" => after_data = true,
                b"pHYs" | b"tRNS" | b"iTXt" | b"tEXt" | b"zTXt" => {}
                _ if name[0].is_ascii_lowercase()
                    && name[2].is_ascii_uppercase()
                    && name.iter().all(u8::is_ascii_alphabetic) =>
                {
                    text.unknown.push(UnknownChunk {
                        name: name.try_into().ok()?,
                        after_data,
                        payload: Mutex::new(Packet::Original(packet.into())),
                    });
                }
                _ => {}
            }
            let Some(group) = NAMES.iter().position(|n| n == name) else {
                continue;
            };
            if ignore && group != 0 {
                continue;
            }
            let entry = fields(group, packet)?;
            let expanded = if entry.compressed {
                Some(inflated(entry.content)?)
            } else {
                None
            };
            let value = expanded.as_deref().unwrap_or(entry.content);
            if entry.keyword == b"Creation Time" && release >= 11 {
                text.created = creation_time(value, release).or(text.created);
            }
            if entry.compressed {
                if value.len() == LIMIT {
                    // Re-saving must not restore bytes beyond the JDK limit.
                    let prefix = packet[..packet.len() - entry.content.len()].to_vec();
                    let mut encoder =
                        flate2::write::ZlibEncoder::new(prefix, flate2::Compression::default());
                    encoder.write_all(value).ok()?;
                    text.groups[group].push(encoder.finish().ok()?);
                    continue;
                }
            }
            text.groups[group].push(packet.to_vec());
        }
        let present = !text.unknown.is_empty()
            || text.modified.is_some()
            || text.profile.is_some()
            || text.suggested.is_some()
            || text.significant.is_some()
            || text.background.is_some()
            || text.histogram.is_some()
            || text.gamma.is_some()
            || text.chromaticity.is_some()
            || text.intent.is_some()
            || text.groups.iter().any(|g| !g.is_empty());
        Some(present.then(|| Arc::new(text)))
    }

    // Color-space chunks must precede PLTE, which is emitted by write_header.
    pub(super) fn color_info(&self, info: &mut png::Info<'_>) {
        use png::{ScaledFloat, SrgbRenderingIntent::*};
        info.source_gamma = self.gamma.map(ScaledFloat::from_scaled);
        info.source_chromaticities = self.chromaticity.map(|values| {
            let [wx, wy, rx, ry, gx, gy, bx, by] = values.map(ScaledFloat::from_scaled);
            png::SourceChromaticities {
                white: (wx, wy),
                red: (rx, ry),
                green: (gx, gy),
                blue: (bx, by),
            }
        });
        info.srgb = self.intent.map(|i| {
            [
                Perceptual,
                RelativeColorimetric,
                Saturation,
                AbsoluteColorimetric,
            ][i as usize]
        });
    }

    pub(super) fn profile_packet(&self, color: png::ColorType) -> Option<&[u8]> {
        let (gray, packet) = self.profile.as_ref()?;
        let target_gray = matches!(
            color,
            png::ColorType::Grayscale | png::ColorType::GrayscaleAlpha
        );
        (self.intent.is_none() && *gray == target_gray).then_some(packet.bytes.as_slice())
    }

    pub(super) fn histogram_packet(&self, info: &png::Info<'_>) -> Option<&[u8]> {
        let (colors, histogram) = self.histogram.as_ref()?;
        (info.palette.as_deref()? == colors.as_ref()).then_some(histogram)
    }

    pub(super) fn background_packet(&self, info: &png::Info<'_>) -> Option<&[u8]> {
        use png::ColorType::*;
        let background = self.background.as_ref()?;
        let bytes: &[u8] = match (background, info.color_type) {
            (Background::Index(index), Indexed) => {
                let count = info.palette.as_ref()?.len() / 3;
                return (usize::from(index[0]) < count).then_some(index);
            }
            (Background::Gray(gray), Grayscale | GrayscaleAlpha) => gray,
            (Background::Rgb(rgb), Rgb | Rgba) => rgb,
            _ => return None,
        };
        let limit = 1u32 << (info.bit_depth as u8);
        bytes
            .chunks_exact(2)
            .all(|s| u32::from(u16::from_be_bytes([s[0], s[1]])) < limit)
            .then_some(bytes)
    }

    pub(super) fn significant_bits(
        &self,
        color: png::ColorType,
        depth: png::BitDepth,
    ) -> Option<&[u8]> {
        let (source, values) = self.significant.as_ref()?;
        let bits = &values[..significant_channels(color)];
        let max = if color == png::ColorType::Indexed {
            8
        } else {
            depth as u8
        };
        (*source == color && bits.iter().all(|v| (1..=max).contains(v))).then_some(bits)
    }

    fn attributes(&self, group: i32) -> Option<[i32; 8]> {
        use unjw::wasm::archive_runtime::image_storage::png_fields::*;
        let mut result = [0; 8];
        match group {
            MODIFIED => {
                let [hi, lo, m, d, h, min, s] = self.modified?;
                result[..6].copy_from_slice(
                    &[
                        u16::from_be_bytes([hi, lo]),
                        m.into(),
                        d.into(),
                        h.into(),
                        min.into(),
                        s.into(),
                    ]
                    .map(i32::from),
                );
            }
            SUGGESTED => {
                let palette = self.suggested.as_ref()?;
                result[0] = i32::from(palette.descriptor());
                result[1] = (palette.payload().len() / palette.entry_size()?) as i32;
            }
            n if n < 0 => {
                return self
                    .suggested
                    .as_ref()?
                    .entry((FIRST_SUGGESTED_ENTRY - n) as usize);
            }
            PROFILE => {
                self.profile.as_ref()?;
            }
            HISTOGRAM => result[0] = (self.histogram.as_ref()?.1.len() / 2) as i32,
            UNKNOWN => {
                if self.unknown.is_empty() {
                    return None;
                }
                result[0] = self.unknown.len().try_into().ok()?;
            }
            n if n >= FIRST_HISTOGRAM_ENTRY => {
                let offset = ((n - FIRST_HISTOGRAM_ENTRY) as usize).checked_mul(2)?;
                let pair = self.histogram.as_ref()?.1.get(offset..)?.get(..2)?;
                result[0] = i32::from(u16::from_be_bytes([pair[0], pair[1]]));
            }
            BACKGROUND => return Some(self.background.as_ref()?.fields()),
            SIGNIFICANT_BITS => {
                let (color, bits) = self.significant?;
                result[..4].copy_from_slice(&bits.map(i32::from));
                result[4] = significant_channels(color) as i32;
            }
            CREATED => result[..6].copy_from_slice(&self.created?),
            GAMMA => result[0] = self.gamma? as i32,
            INTENT => result[0] = i32::from(self.intent?),
            CHROMATICITY => result = self.chromaticity?.map(|v| v as i32),
            _ => return None,
        }
        Some(result)
    }

    pub(super) fn write<W: Write>(&self, writer: &mut png::Writer<W>) -> Result<()> {
        if let Some(palette) = &self.suggested {
            writer.write_chunk(png::chunk::ChunkType(*b"sPLT"), &palette.bytes)?;
        }
        for i in [1, 0, 2] {
            if i == 2
                && let Some(packet) = &self.modified
            {
                writer.write_chunk(png::chunk::ChunkType(*b"tIME"), packet)?;
            }
            for packet in &self.groups[i] {
                writer.write_chunk(png::chunk::ChunkType(NAMES[i]), packet)?;
            }
        }
        Ok(())
    }
}

// Freeze guest edits before starting the row callbacks that borrow the store.
pub(super) struct OutputMetadata {
    pub(super) text: Arc<Text>,
    chunks: Vec<([u8; 4], bool, Arc<[u8]>)>,
}

impl OutputMetadata {
    pub(super) fn write_chunks<W: Write>(
        &self,
        writer: &mut png::Writer<W>,
        after_data: bool,
    ) -> Result<()> {
        for (name, after, bytes) in &self.chunks {
            if *after == after_data {
                writer.write_chunk(png::chunk::ChunkType(*name), bytes)?;
            }
        }
        Ok(())
    }
}

pub(super) fn for_output<T>(
    caller: &mut Caller<'_, T>,
    handle: Option<Rooted<ExternRef>>,
) -> Result<Option<OutputMetadata>> {
    let Some(text) = get(caller, handle)? else {
        return Ok(None);
    };
    let mut chunks = Vec::new();
    for chunk in &text.unknown {
        // IDAT is re-encoded. Only copy ancillary chunks marked safe to copy.
        if !chunk.name[3].is_ascii_lowercase() {
            continue;
        }
        let bytes = match &*chunk.payload.lock_unpoisoned() {
            Packet::Original(bytes) => Arc::clone(bytes),
            Packet::Exposed(array) => {
                let array = array.to_rooted(&mut *caller);
                let len = array.len(&*caller)? as usize;
                array.with_i8_range(&mut *caller, 0, len, |bytes| Arc::<[u8]>::from(bytes))?
            }
        };
        chunks.push((chunk.name, chunk.after_data, bytes));
    }
    Ok(Some(OutputMetadata { text, chunks }))
}

fn get<T>(c: &Caller<'_, T>, handle: Option<Rooted<ExternRef>>) -> Result<Option<Arc<Text>>> {
    let Some(handle) = handle else {
        return Ok(None);
    };
    let text = handle
        .data(c)?
        .and_then(|v| v.downcast_ref::<Arc<Text>>())
        .context("PNG text handle")?;
    Ok(Some(text.clone()))
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ImagePngFields.name(),
        |c: Caller<'_, T>, handle: Rooted<ExternRef>, group: i32| -> Result<_> {
            let metadata = handle
                .data(&c)?
                .and_then(|v| v.downcast_ref::<Arc<Text>>())
                .context("PNG metadata")?;
            let values = metadata.attributes(group);
            let [a, b, c, d, e, f, g, h] = values.unwrap_or_default();
            Ok((i32::from(values.is_some()), a, b, c, d, e, f, g, h))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ImagePngTextValue.name(),
        |mut c: Caller<'_, T>,
         handle: Rooted<ExternRef>,
         group: i32,
         index: i32,
         column: i32,
         template: GuestArray|
         -> Result<GuestArray> {
            let text = get(&c, Some(handle))?.context("missing PNG text")?;
            use unjw::wasm::archive_runtime::image_storage::png_fields;
            if group == png_fields::UNKNOWN {
                let chunk = text
                    .unknown
                    .get(index as usize)
                    .context("PNG chunk index")?;
                return match column {
                    0 => char_array(&mut c, &template, chunk.name.into_iter().map(u16::from)),
                    1 => chunk.expose(&mut c, &template),
                    _ => Err(wasmtime::format_err!("invalid PNG chunk field")),
                };
            }
            if matches!(group, png_fields::PROFILE | png_fields::SUGGESTED) {
                let packet = if group == png_fields::PROFILE {
                    &text.profile.as_ref().context("missing PNG profile")?.1
                } else {
                    text.suggested.as_ref().context("missing PNG palette")?
                };
                return match column {
                    0 => char_array(
                        &mut c,
                        &template,
                        packet.bytes[..packet.name_len]
                            .iter()
                            .copied()
                            .map(u16::from),
                    ),
                    1 => bytes_array(&mut c, &template, packet.payload()),
                    _ => Err(wasmtime::format_err!("invalid PNG packet field")),
                };
            }
            let entry = text
                .groups
                .get(group as usize)
                .and_then(|g| g.get(index as usize))
                .and_then(|packet| fields(group as usize, packet))
                .context("PNG text entry")?;
            let decompressed;
            let data = match column {
                0 => entry.keyword,
                1 if entry.compressed => {
                    decompressed = inflated(entry.content).context("PNG text compression")?;
                    &decompressed[..]
                }
                1 => entry.content,
                2 => entry.language,
                3 => entry.translation,
                4 => {
                    if entry.compressed {
                        &b"TRUE"[..]
                    } else {
                        b"FALSE"
                    }
                }
                5 => {
                    if entry.compressed {
                        &b"zip"[..]
                    } else {
                        b"none"
                    }
                }
                _ => return Err(wasmtime::Error::msg("PNG text field")),
            };
            if group == 1 && column != 0 {
                char_array(
                    &mut c,
                    &template,
                    String::from_utf8_lossy(data).encode_utf16(),
                )
            } else {
                char_array(&mut c, &template, data.iter().copied().map(u16::from))
            }
        },
    )?;
    Ok(())
}
