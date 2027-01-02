//! Bulk transfer between the guest EntityPart API and MIME framing.
//! One flat Object[] holds records terminated by null. Only metadata is text.
use super::{
    GuestArray, array, array_field,
    cookie_value::{Object, new_string, read_string},
    structure,
};
use crate::runtime_cli::{
    archive::object::{RootedGcExt as _, rooted_elems},
    binary_servlet::multipart_form as form,
    http_io::{GuestBytes, bytes_array},
};
use std::hash::{BuildHasher, RandomState};
use unjw::wasm::archive_runtime::{self as abi, Import};
use wasmtime::{Caller, Linker, Result, Val};

fn text<T>(caller: &mut Caller<'_, T>, val: &Val) -> Result<Option<String>> {
    let Some(reference) = val.anyref().flatten() else {
        return Ok(None);
    };
    let object = reference.rooted_struct(&mut *caller)?;
    read_string(caller, object)
}

fn encode<T>(
    caller: &mut Caller<'_, T>,
    values: GuestArray,
    boundary: &str,
) -> Result<Option<Vec<u8>>> {
    let values = rooted_elems(&values, &mut *caller)?;
    let mut entries = values.iter();
    let marker = format!("--{boundary}");
    let finder = memchr::memmem::Finder::new(marker.as_bytes());
    let mut out = Vec::new();
    while let Some(body) = entries.next() {
        let Some(reference) = body.anyref().flatten() else {
            return Ok(None);
        };
        let Some(data) = reference.rooted_array(&mut *caller)? else {
            return Ok(None);
        };
        out.extend_from_slice(marker.as_bytes());
        out.extend_from_slice(b"\r\n");
        let mut disposition = false;
        loop {
            let Some(key) = entries.next() else {
                return Ok(None);
            };
            if key.anyref().flatten().is_none() {
                break;
            }
            let Some(name) = text(caller, key)? else {
                return Ok(None);
            };
            let Some(val) = entries.next() else {
                return Ok(None);
            };
            let Some(value) = text(caller, val)? else {
                return Ok(None);
            };
            if hyper::header::HeaderName::from_bytes(name.as_bytes()).is_err()
                || hyper::header::HeaderValue::from_bytes(value.as_bytes()).is_err()
            {
                return Ok(None);
            }
            if name.eq_ignore_ascii_case("Content-Disposition") {
                if disposition {
                    return Ok(None);
                }
                disposition = true;
            }
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(b": ");
            out.extend_from_slice(value.as_bytes());
            out.extend_from_slice(b"\r\n");
        }
        if !disposition {
            return Ok(None);
        }
        out.extend_from_slice(b"\r\n");
        let data = GuestBytes::new(&*caller, &data, 0, data.len(&*caller)? as i32)?;
        let valid = data.with_range(&mut *caller, 0, data.len(), |bytes| {
            // A user-supplied boundary must not split a part. A longer
            // unrelated token with the same prefix is legal binary data.
            for at in finder.find_iter(bytes) {
                if at != 0 && !bytes[..at].ends_with(b"\r\n") {
                    continue;
                }
                let suffix = &bytes[at + marker.len()..];
                if suffix.is_empty()
                    || suffix.starts_with(b"--")
                    || suffix.starts_with(b"\r\n")
                    || matches!(suffix.first(), Some(b' ' | b'\t'))
                {
                    return false;
                }
            }
            out.extend_from_slice(bytes);
            true
        })?;
        if !valid {
            return Ok(None);
        }
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(marker.as_bytes());
    out.extend_from_slice(b"--\r\n");
    Ok(Some(out))
}

pub(in crate::runtime_cli::archive) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RestMultipart.name(),
        |mut caller: Caller<'_, T>,
         write: i32,
         source: Object,
         items: GuestArray,
         bytes: GuestArray|
         -> Result<Option<GuestArray>> {
            let Some(media) = read_string(&mut caller, Some(source))? else {
                return Ok(None);
            };
            let Some(boundary) = form::form_boundary(&media) else {
                return Ok(None);
            };
            let chars = array_field(&mut caller, &source, 0)?;
            let string = |caller: &mut Caller<'_, T>, s: &str| {
                new_string(caller, &source, &chars, s).map(structure)
            };
            let mut result = Vec::new();
            if write != 0 {
                let (header, delimiter) = match boundary {
                    Some(b) => (media, b),
                    None => {
                        let rng = RandomState::new();
                        let b =
                            format!("unjw-{:016x}{:016x}", rng.hash_one(0u8), rng.hash_one(1u8));
                        (format!("{media};boundary={b}"), b)
                    }
                };
                let Some(body) = encode(&mut caller, items, &delimiter)? else {
                    return Ok(None);
                };
                result.push(string(&mut caller, &header)?);
                result.push(Val::AnyRef(Some(
                    bytes_array(&mut caller, &bytes, &body)?.into(),
                )));
            } else {
                let Some(delimiter) = boundary else {
                    return Ok(None);
                };
                let input = GuestBytes::new(&caller, &bytes, 0, bytes.len(&caller)? as i32)?;
                let Some(parts) = input.with_range(&mut caller, 0, input.len(), |data| {
                    form::read_memory(&delimiter, data)
                })?
                else {
                    return Ok(None);
                };
                for part in parts {
                    result.push(string(&mut caller, &part.name)?);
                    result.push(match part.filename {
                        Some(s) => string(&mut caller, &s)?,
                        None => Val::AnyRef(None),
                    });
                    result.push(Val::AnyRef(Some(
                        bytes_array(&mut caller, &bytes, &part.body)?.into(),
                    )));
                    for (key, values) in part.headers {
                        let key = string(&mut caller, &key)?;
                        for value in values {
                            result.push(key.clone());
                            result.push(string(&mut caller, &value)?);
                        }
                    }
                    result.push(Val::AnyRef(None));
                }
            }
            array(&mut caller, &items, &result).map(Some)
        },
    )?;
    Ok(())
}
