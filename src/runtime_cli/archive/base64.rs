//! Base64 conversion of guest byte arrays.

use unjw_base64 as codec;
mod streams;
pub(super) use streams::link as link_streams;

use unjw::wasm::archive_runtime::{Import, MODULE, base64 as abi};
use wasmtime::{AsContextMut, Caller, Linker, Result};

use unjw_host_wasmtime::{GuestArray, GuestBytes, bytes_array, char_array};

type DecodeResult = (i32, Option<GuestArray>, Option<GuestArray>);

pub(super) fn link_encode<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::Base64Encode.name(), encode::<T>)?;
    Ok(())
}

pub(super) fn link_decode<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::Base64Decode.name(), decode::<T>)?;
    Ok(())
}

pub(super) fn link_separator<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::Base64Separator.name(), separator::<T>)?;
    Ok(())
}

const BLOCK: usize = 4096;

fn bytes<'a>(store: &impl AsContextMut, array: &'a GuestArray) -> Result<GuestBytes<'a>> {
    GuestBytes::new(store, array, 0, i32::try_from(array.len(store)?)?)
}

// A caller-provided destination needs just one block of staging space.
// Fresh Java arrays use Wasmtime's packed slice constructor at the end.
struct Destination<'a> {
    array: Option<GuestBytes<'a>>,
    buffer: Vec<u8>,
    written: usize,
}

impl<'a> Destination<'a> {
    fn new(array: Option<GuestBytes<'a>>, length: usize, block: usize) -> Result<Self, i32> {
        if array.as_ref().is_some_and(|a| a.len() < length) {
            return Err(abi::TOO_SMALL);
        }
        let mut buffer = Vec::new();
        let capacity = if array.is_some() {
            length.min(block)
        } else {
            length
        };
        buffer
            .try_reserve_exact(capacity)
            .map_err(|_| abi::OUT_OF_MEMORY)?;
        Ok(Self {
            array,
            buffer,
            written: 0,
        })
    }

    fn flush(&mut self, store: &mut impl AsContextMut) -> Result<()> {
        if let Some(array) = &self.array {
            array.copy_from(store, self.written, &self.buffer)?;
            self.written += self.buffer.len();
            self.buffer.clear();
        }
        Ok(())
    }

    fn finish(
        self,
        store: &mut impl AsContextMut,
        template: &GuestArray,
    ) -> Result<Option<GuestArray>> {
        if self.array.is_some() {
            Ok(None)
        } else {
            bytes_array(store, template, &self.buffer).map(Some)
        }
    }
}

fn encode<T: 'static>(
    mut caller: Caller<'_, T>,
    dialect: i32,
    padding: i32,
    line_length: i32,
    newline: Option<GuestArray>,
    input: GuestArray,
    output: Option<GuestArray>,
) -> Result<(i32, Option<GuestArray>)> {
    let line_length = usize::try_from(line_length)?;
    wasmtime::ensure!(line_length % 4 == 0, "invalid Base64 line length");
    let padding = padding != 0;
    let source = bytes(&caller, &input)?;
    let newline = newline.as_ref().map(|a| bytes(&caller, a)).transpose()?;
    let separator_len = newline.as_ref().map_or(0, GuestBytes::len);
    let Some(length) = codec::encoded_length(source.len(), padding, line_length, separator_len)
        .and_then(|length| i32::try_from(length).ok())
    else {
        return Ok((
            if output.is_some() {
                abi::TOO_SMALL
            } else {
                abi::OUT_OF_MEMORY
            },
            None,
        ));
    };
    let array = output.as_ref().map(|a| bytes(&caller, a)).transpose()?;
    let mut dest = match Destination::new(array, length as usize, BLOCK + 128) {
        Ok(dest) => dest,
        Err(status) => return Ok((status, None)),
    };
    // A nonempty encoded result is longer than its input, so capacity
    // validation has already ruled out an aliased input and destination.
    let width = if separator_len == 0 { 0 } else { line_length };
    let line_bytes = width / 4 * 3;
    // Cache small separators for batching. Larger separators occur only
    // between batches, so copy them in bounded ranges as needed.
    let mut cached = [0; 128];
    let separator = if let Some(newline) = &newline
        && width != 0
        && source.len() > line_bytes
        && separator_len <= cached.len()
    {
        newline.copy_to(&mut caller, 0, &mut cached[..separator_len])?;
        &cached[..separator_len]
    } else {
        &[]
    };
    // A fresh destination needs no intermediate flush. Only an uncached
    // separator requires releasing the input borrow between lines.
    let whole = output.is_none() && (width == 0 || !separator.is_empty());
    // Batch complete MIME lines where possible. Split wider lines only
    // at a triplet boundary and do not insert a separator mid-line.
    let batch = if whole {
        source.len()
    } else if width == 0 || width > BLOCK {
        BLOCK / 4 * 3
    } else if separator.is_empty() {
        line_bytes
    } else {
        line_bytes * (BLOCK / (width + separator_len)).max(1)
    };
    let mut offset = 0;
    while offset < source.len() {
        let mut n = batch.min(source.len() - offset);
        if width != 0 {
            let column = offset % line_bytes;
            if column == 0 && offset != 0 {
                if separator.is_empty() {
                    let newline = newline.as_ref().expect("nonempty MIME separator");
                    for start in (0..separator_len).step_by(BLOCK) {
                        let len = BLOCK.min(separator_len - start);
                        newline.with_range(&mut caller, start, len, |part| {
                            dest.buffer.extend_from_slice(part)
                        })?;
                        dest.flush(&mut caller)?;
                    }
                } else {
                    dest.buffer.extend_from_slice(separator);
                }
            }
            if width > BLOCK && !whole {
                n = n.min(line_bytes - column);
            }
        }
        source.with_range(&mut caller, offset, n, |chunk| {
            codec::encode(
                chunk,
                dialect == abi::URL,
                padding,
                width,
                separator,
                &mut dest.buffer,
            );
        })?;
        dest.flush(&mut caller)?;
        offset += n;
    }
    Ok((length, dest.finish(&mut caller, &input)?))
}

fn decode<T: 'static>(
    mut caller: Caller<'_, T>,
    dialect: i32,
    base: i32,
    input: GuestArray,
    output: Option<GuestArray>,
    chars: GuestArray,
) -> Result<DecodeResult> {
    let base = usize::try_from(base)?;
    let mime = dialect == abi::MIME;
    let source = bytes(&caller, &input)?;
    // Match the JDK capacity check before reporting malformed input. MIME
    // ignores non-alphabet bytes and stops counting at the first padding.
    if !mime && source.len() == 1 {
        return invalid(&mut caller, &chars, codec::DecodeError::TooShort);
    }
    let length = source.with_range(&mut caller, 0, source.len(), |bytes| {
        if mime {
            let digits = bytes
                .iter()
                .take_while(|&&b| b != b'=')
                .filter(|&&b| codec::digit(b, false).is_some())
                .count();
            codec::decoded_length(digits, 0)
        } else {
            let padding = bytes
                .iter()
                .rev()
                .take(2)
                .take_while(|&&b| b == b'=')
                .count();
            codec::decoded_length(bytes.len(), padding)
        }
    })?;
    let array = output.as_ref().map(|a| bytes(&caller, a)).transpose()?;
    let mut dest = match Destination::new(array, length, BLOCK / 4 * 3 + 3) {
        Ok(dest) => dest,
        Err(status) => return Ok((status, None, None)),
    };
    let mut decoder = codec::Decoder::default();
    let batch = if output.is_some() {
        BLOCK
    } else {
        source.len().max(1)
    };
    for offset in (0..source.len()).step_by(batch) {
        let n = batch.min(source.len() - offset);
        // End the borrow before flushing. Even in place, decoded output
        // cannot overwrite any input that the next batch will read.
        let status = source.with_range(&mut caller, offset, n, |chunk| {
            decoder.push(
                chunk,
                dialect == abi::URL,
                mime,
                base + offset,
                &mut dest.buffer,
            )
        })?;
        dest.flush(&mut caller)?;
        if let Err(error) = status {
            return invalid(&mut caller, &chars, error);
        }
    }
    if let Err(error) = decoder.end(&mut dest.buffer) {
        return invalid(&mut caller, &chars, error);
    }
    dest.flush(&mut caller)?;
    let actual = i32::try_from(dest.written + dest.buffer.len())?;
    Ok((actual, dest.finish(&mut caller, &input)?, None))
}

fn invalid(
    caller: &mut impl AsContextMut,
    chars: &GuestArray,
    error: codec::DecodeError,
) -> Result<DecodeResult> {
    let message = char_array(caller, chars, error.to_string().encode_utf16())?;
    Ok((abi::INVALID, None, Some(message)))
}

fn separator<T: 'static>(
    mut caller: Caller<'_, T>,
    separator: GuestArray,
    chars: GuestArray,
) -> Result<Option<GuestArray>> {
    let len = separator.len(&caller)? as usize;
    if let Some(byte) = separator.with_i8_range(&mut caller, 0, len, codec::invalid_separator)? {
        let message = format!("Illegal base64 line separator character 0x{byte:x}");
        return char_array(&mut caller, &chars, message.encode_utf16()).map(Some);
    }
    Ok(None)
}
