use crate::runtime_cli::MutexExt;
use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::sync::Mutex;
use unjw::java::properties::Lines;

use unjw::wasm::archive_runtime::{self as abi, Import};
use wasmtime::{
    ArrayRef, Caller, ExternRef, Linker, Result, Rooted, StructRef, ensure, error::Context,
};

use super::{
    Runtime,
    http::{char_array, units},
    object::{Payload, PayloadAllocator},
    structured,
};

// A missing property at class initialization is itself a cached choice.
fn bundle_encoding(state: &Runtime) -> Option<&str> {
    state
        .bundle_encoding
        .get_or_init(|| {
            state
                .properties
                .get("java.util.PropertyResourceBundle.encoding")
                .cloned()
        })
        .as_deref()
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::InitializePropertyBundle.name(),
        move |mut caller: Caller<'_, T>| {
            bundle_encoding(runtime(caller.data_mut()));
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PropertyLookup.name(),
        |mut caller: Caller<'_, T>,
         input: Rooted<ArrayRef>,
         key: Rooted<StructRef>|
         -> Result<Option<Rooted<StructRef>>> {
            let bytes = crate::runtime_cli::http_io::GuestBytes::new(
                &caller,
                &input,
                0,
                i32::try_from(input.len(&caller)?)?,
            )?;
            // Reuse the key's backing array as a type template for the result.
            let chars = key
                .payload_field(&mut caller, 0)?
                .unwrap_anyref()
                .context("missing property key contents")?
                .unwrap_rooted_array(&mut caller)?;
            let name = units(&mut caller, &chars)?;
            let Some(value) = bytes.with_range(&mut caller, 0, bytes.len(), |data| {
                unjw::java::properties::index::find(data, &name)
            })?
            else {
                return Ok(None);
            };
            let ty = key.ty(&caller)?;
            let string = PayloadAllocator::new(&mut caller, ty);
            let contents = char_array(&mut caller, &chars, value)?;
            PayloadAllocator::allocate(
                &mut caller,
                &string,
                &[wasmtime::Val::AnyRef(Some(contents.to_anyref().into()))],
            )
            .map(Some)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PackedBundleEntries.name(),
        |mut caller: Caller<'_, T>,
         input: Rooted<ArrayRef>,
         chars: Rooted<ArrayRef>,
         string: Rooted<StructRef>,
         result: Rooted<ArrayRef>| {
            let bytes = crate::runtime_cli::http_io::GuestBytes::new(
                &caller,
                &input,
                0,
                i32::try_from(input.len(&caller)?)?,
            )?;
            let entries = bytes
                .with_range(
                    &mut caller,
                    0,
                    bytes.len(),
                    unjw::java::properties::unpack_bundle,
                )?
                .context("invalid packed property bundle")?;
            as_guest(&mut caller, &chars, &string, result, entries)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PropertyBundleEntries.name(),
        move |mut caller: Caller<'_, T>,
              input: Rooted<ExternRef>,
              chars: Rooted<ArrayRef>,
              string: Rooted<StructRef>,
              result: Rooted<ArrayRef>,
              characters: i32,
              release: i32| {
            let text = if characters != 0 {
                structured::take_chars(&caller, &input)?
            } else {
                let bytes = structured::take_bytes(&caller, &input)?;
                let encoding = bundle_encoding(runtime(caller.data_mut()));
                match decode(&bytes, release, encoding) {
                    Ok(text) => text,
                    Err(length) => return Ok((length, None)),
                }
            };
            let (entries, malformed) = Lines::new(release >= 11).feed(&text, true);
            if malformed {
                return Ok((-1, None));
            }
            as_guest(&mut caller, &chars, &string, result, entries).map(|array| (0, Some(array)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PropertyLoadChunk.name(),
        |mut caller: Caller<'_, T>,
         state: Option<Rooted<ExternRef>>,
         buffer: Rooted<ArrayRef>,
         count: i32,
         chars: Rooted<ArrayRef>,
         string: Rooted<StructRef>,
         result: Rooted<ArrayRef>,
         characters: i32,
         release: i32| {
            let state = match state {
                Some(state) => state,
                None => ExternRef::new(&mut caller, Mutex::new(Lines::new(release >= 11)))?,
            };
            let count = count.max(0) as u32;
            ensure!(
                count <= buffer.len(&caller)?,
                "invalid properties input range"
            );
            let text = buffer
                .elems(&mut caller)?
                .take(count as usize)
                .map(|value| {
                    let unit = value.unwrap_i32();
                    if characters != 0 {
                        unit as u16
                    } else {
                        u16::from(unit as u8)
                    }
                })
                .collect::<Vec<_>>();
            let (entries, malformed) = crate::runtime_cli::archive::host_ref::<Mutex<Lines>, _>(
                &caller,
                &state,
                "invalid properties loading state",
            )?
            .lock_unpoisoned()
            .feed(&text, count == 0);
            let array = as_guest(&mut caller, &chars, &string, result, entries)?;
            Ok((state, array, i32::from(malformed)))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PropertyStoreText.name(),
        |mut caller: Caller<'_, T>,
         pairs: Rooted<ArrayRef>,
         chars: Rooted<ArrayRef>,
         sorted: i32,
         unicode: i32| {
            let entries = crate::runtime_cli::archive::object::rooted_elems(&pairs, &mut caller)?;
            let mut decoded = Vec::with_capacity(entries.len() / 2);
            for pair in entries.chunks_exact(2) {
                let key = string_units(&mut caller, &pair[0])?;
                let value = string_units(&mut caller, &pair[1])?;
                decoded.push((key, value));
            }
            if sorted != 0 {
                decoded.sort_by(|(key, _), (other, _)| key.cmp(other));
            }
            let mut output = Vec::new();
            for (key, value) in decoded {
                escape(&mut output, &key, true, unicode != 0);
                output.push(u16::from(b'='));
                escape(&mut output, &value, false, unicode != 0);
                output.push(10);
            }
            char_array(&mut caller, &chars, output)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::PropertyStoreComment.name(),
        |mut caller: Caller<'_, T>, chars: Rooted<ArrayRef>| {
            let comment = units(&mut caller, &chars)?;
            let mut input = comment.into_iter().peekable();
            let mut output = vec![u16::from(b'#')];
            while let Some(unit) = input.next() {
                match unit {
                    10 | 13 => {
                        if unit == 13 && input.peek() == Some(&10) {
                            input.next();
                        }
                        output.push(10);
                        if !matches!(input.peek(), Some(33 | 35)) {
                            output.push(u16::from(b'#'));
                        }
                    }
                    256.. => unicode_escape(&mut output, unit),
                    _ => output.push(unit),
                }
            }
            output.push(10);
            char_array(&mut caller, &chars, output)
        },
    )?;
    Ok(())
}

pub(super) use unjw_host_wasmtime::{as_guest, string_units};
fn unicode_escape(output: &mut Vec<u16>, unit: u16) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    output.extend([BACKSLASH, u16::from(b'u')]);
    output.extend([12, 8, 4, 0].map(|shift| u16::from(HEX[(unit >> shift & 15) as usize])));
}

fn escape(output: &mut Vec<u16>, text: &[u16], key: bool, unicode: bool) {
    for (index, &unit) in text.iter().enumerate() {
        let escaped = match unit {
            9 => Some(u16::from(b't')),
            10 => Some(u16::from(b'n')),
            13 => Some(u16::from(b'r')),
            12 => Some(u16::from(b'f')),
            33 | 35 | 58 | 61 | BACKSLASH => Some(unit),
            32 if key || index == 0 => Some(unit),
            _ => None,
        };
        if let Some(unit) = escaped {
            output.extend([BACKSLASH, unit]);
        } else if unicode && !(32..=126).contains(&unit) {
            unicode_escape(output, unit);
        } else {
            output.push(unit);
        }
    }
}

fn decode(bytes: &[u8], release: i32, encoding: Option<&str>) -> Result<Vec<u16>, i32> {
    if release >= 9 && !encoding.is_some_and(|value| value.eq_ignore_ascii_case("ISO-8859-1")) {
        match std::str::from_utf8(bytes) {
            Ok(text) => return Ok(text.encode_utf16().collect()),
            // The decoder can switch modes on malformed input during a read. A partial
            // sequence at EOF is reported when the decoder is finished.
            Err(error) if error.error_len().is_none() => {
                return Err((bytes.len() - error.valid_up_to()) as i32);
            }
            Err(error) if encoding.is_some_and(|value| value.eq_ignore_ascii_case("UTF-8")) => {
                return Err(error.error_len().expect("malformed UTF-8 sequence") as i32);
            }
            Err(_) => {}
        }
    }
    Ok(bytes.iter().map(|&unit| u16::from(unit)).collect())
}

const BACKSLASH: u16 = b'\\' as u16;
