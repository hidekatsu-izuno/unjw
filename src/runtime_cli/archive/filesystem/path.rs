//! Lexical operations on the default filesystem's Unix-style paths.

use crate::runtime_cli::archive::object::RootedGcExt as _;
mod mime;
mod utf8;
use utf8::{compare, hash};

use unjw::wasm::archive_runtime::{
    self as abi, Import,
    filesystem::{SEPARATOR, attribute, path},
};
use wasmtime::{Caller, Linker, Result};

use super::{
    GuestArray, Location, Runtime, absolute, char_array, cwd, join, normalize, parent_units, units,
};
use crate::runtime_cli::archive::{object::Payload, uri};

const ROOT: &[u16] = &[SEPARATOR];
const DOT: &[u16] = &[b'.' as u16];
const DOT_DOT: &[u16] = &[b'.' as u16, b'.' as u16];

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::NioPathNew.name(),
        |mut caller: Caller<'_, T>, first: GuestArray, rest: Option<GuestArray>| {
            let mut input = units(&mut caller, &first)?;
            if let Some(rest) = rest {
                for index in 0..rest.len(&caller)? {
                    let name = rest.get(&mut caller, index)?;
                    let Some(name) = name.unwrap_anyref() else {
                        return Ok((path::NULL, first));
                    };
                    let name = name.unwrap_rooted_struct(&mut caller)?;
                    let chars = name.payload_field(&mut caller, 0)?;
                    let chars = chars.unwrap_anyref().unwrap().unwrap_rooted_array(&mut caller)?;
                    let part = units(&mut caller, &chars)?;
                    if !part.is_empty() {
                        if !input.is_empty() {
                            input.push(SEPARATOR);
                        }
                        input.extend(part);
                    }
                }
            }
            let status = if input.contains(&0) {
                path::NUL
            } else if char::decode_utf16(input.iter().copied()).any(|unit| unit.is_err()) {
                path::UNMAPPABLE
            } else {
                path::OK
            };
            let value = if status == path::OK {
                normalize(&input)
            } else {
                input
            };
            Ok((status, char_array(&mut caller, &first, value)?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::NioPathText.name(),
        move |mut caller: Caller<'_, T>,
              base: GuestArray,
              other: Option<GuestArray>,
              op: i32,
              from: i32,
              to: i32| {
            let original = units(&mut caller, &base)?;
            if op == path::ABSOLUTE && original.starts_with(&[SEPARATOR]) {
                return Ok(Some(base));
            }
            if op == path::CONTENT_TYPE {
                let name = String::from_utf16_lossy(&original);
                let state = runtime(caller.data_mut());
                let full = from == 8 && to == path::FULL_PATH;
                let file = if full {
                    name.rsplit('/').next().unwrap_or_default()
                } else {
                    &name
                };
                #[cfg(target_os = "linux")]
                if full && let Some(value) = mime::sniff(state, &original, file) {
                    return Ok(Some(char_array(&mut caller, &base, value.encode_utf16())?));
                }
                let mime = mime::lookup(state, file, from).map(str::to_owned);
                return mime
                    .map(|value| char_array(&mut caller, &base, value.encode_utf16()))
                    .transpose();
            }
            if op == path::TO_URI {
                let state = runtime(caller.data_mut());
                let absolute = String::from_utf16(&absolute(&original, cwd(state)))?;
                let directory = Location::absolute(state, &absolute)
                    .is_some_and(|location| location.attribute(attribute::IS_DIRECTORY) != 0);
                let mut address = format!(
                    "file://{}",
                    uri::escape(absolute.as_bytes(), uri::path_char)
                );
                if directory && !address.ends_with('/') {
                    address.push('/');
                }
                return char_array(&mut caller, &base, address.encode_utf16()).map(Some);
            }
            let other = other.map(|value| units(&mut caller, &value)).transpose()?;
            let value = transform(
                &original,
                other.as_deref(),
                op,
                from,
                to,
                cwd(runtime(caller.data_mut())),
            );
            if matches!(op, path::ABSOLUTE | path::NORMALIZE)
                && value.as_deref() == Some(original.as_slice())
            {
                return Ok(Some(base));
            }
            value
                .map(|value| char_array(&mut caller, &base, value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::NioPathNumber.name(),
        |mut caller: Caller<'_, T>, base: GuestArray, other: Option<GuestArray>, op: i32| {
            let base = units(&mut caller, &base)?;
            let other = other.map(|value| units(&mut caller, &value)).transpose()?;
            let operand = || {
                other.as_deref().ok_or_else(|| wasmtime::format_err!("missing NIO path operand"))
            };
            let value = match op {
                path::IS_ABSOLUTE => i32::from(base.starts_with(ROOT)),
                path::ATTRIBUTE_MASK | path::WRITE_ATTRIBUTE => attribute_mask(
                    &String::from_utf16_lossy(&base),
                    op == path::WRITE_ATTRIBUTE,
                ),
                path::COUNT => names(&base).count() as i32,
                path::COMPARE => compare(&base, operand()?),
                path::HASH => hash(&base),
                path::STARTS_WITH => i32::from(starts_with(&base, operand()?)),
                path::ENDS_WITH => i32::from(ends_with(&base, operand()?)),
                _ => wasmtime::bail!("unknown NIO path operation {op}"),
            };
            Ok(value)
        },
    )?;
    Ok(())
}

fn attribute_mask(query: &str, write: bool) -> i32 {
    use unjw::wasm::archive_runtime::filesystem::path_attributes::*;
    let (view, fields) = query.split_once(':').unwrap_or(("basic", query));
    let allowed = match view {
        "basic" => BASIC,
        "posix" => POSIX,
        "unix" => UNIX,
        "dos" => BASIC | DOS_FLAGS,
        "owner" => OWNER,
        "user" => {
            if !write
                && (fields.is_empty()
                    || fields
                        .trim_end_matches(',')
                        .split_terminator(',')
                        .take_while(|&name| name != "*")
                        .any(str::is_empty))
            {
                return BAD_NAME;
            }
            return USER;
        }
        "" => return BAD_NAME,
        _ => return UNKNOWN_VIEW,
    };
    if write && fields.contains([',', '*']) {
        return BAD_NAME;
    }
    // Match Java String.split(",") which drops trailing empty elements.
    if fields.is_empty() {
        return BAD_NAME;
    }
    let mut mask = if view == "dos" && !write { DOS_VIEW } else { 0 };
    for field in fields.trim_end_matches(',').split_terminator(',') {
        if field == "*" {
            mask |= allowed;
            continue;
        }
        let Some(bit) = NAMES.iter().position(|&s| s == field) else {
            return BAD_NAME;
        };
        if allowed & (1 << bit) == 0 {
            return BAD_NAME;
        }
        mask |= 1 << bit;
    }
    mask
}

fn transform(
    base: &[u16],
    other: Option<&[u16]>,
    op: i32,
    from: i32,
    to: i32,
    cwd: &str,
) -> Option<Vec<u16>> {
    Some(match op {
        path::NAME if base == ROOT => return None,
        path::NAME => names(base).next_back()?.to_vec(),
        path::PARENT => parent_units(base)?.to_vec(),
        path::ROOT => base.starts_with(ROOT).then_some(ROOT)?.to_vec(),
        path::ELEMENT => names(base).nth(usize::try_from(from).ok()?)?.to_vec(),
        path::SUBPATH => {
            let parts: Vec<_> = names(base).collect();
            let (from, to) = (usize::try_from(from).ok()?, usize::try_from(to).ok()?);
            if from >= to {
                return None;
            }
            parts.get(from..to)?.join(&SEPARATOR)
        }
        path::ABSOLUTE => absolute(base, cwd).into_owned(),
        path::NORMALIZE => collapse_dots(base),
        path::RESOLVE => resolve(base, other?),
        path::SIBLING => resolve(parent_units(base).unwrap_or_default(), other?),
        path::RELATIVIZE => relativize(base, other?)?,
        _ => return None,
    })
}

fn names(path: &[u16]) -> impl DoubleEndedIterator<Item = &[u16]> {
    path.strip_prefix(ROOT)
        .unwrap_or(path)
        .split(|&unit| unit == SEPARATOR)
        .filter(|part| !part.is_empty() || path.is_empty())
}

fn resolve(base: &[u16], child: &[u16]) -> Vec<u16> {
    if child.starts_with(ROOT) || base.is_empty() {
        child.to_vec()
    } else {
        join(base, child)
    }
}

pub(super) fn collapse_dots(path: &[u16]) -> Vec<u16> {
    let absolute = path.starts_with(ROOT);
    let mut result = Vec::new();
    for name in names(path) {
        if name == DOT_DOT {
            if result.last().is_some_and(|&name| name != DOT_DOT) {
                result.pop();
            } else if !absolute {
                result.push(name);
            }
        } else if name != DOT {
            result.push(name);
        }
    }
    let names = result.join(&SEPARATOR);
    if absolute {
        [ROOT, &names].concat()
    } else {
        names
    }
}

fn relativize(base: &[u16], other: &[u16]) -> Option<Vec<u16>> {
    if base.starts_with(ROOT) != other.starts_with(ROOT) {
        return None;
    }
    if base.is_empty() {
        return Some(other.to_vec());
    }
    let base = collapse_dots(base);
    let other = collapse_dots(other);
    let source: Vec<_> = names(&base).filter(|name| !name.is_empty()).collect();
    let target: Vec<_> = names(&other).filter(|name| !name.is_empty()).collect();
    let prefix = source
        .iter()
        .zip(&target)
        .take_while(|(a, b)| a == b)
        .count();
    let remaining = &source[prefix..];
    if remaining.contains(&DOT_DOT) {
        return None;
    }
    let parts: Vec<_> = std::iter::repeat_n(DOT_DOT, remaining.len())
        .chain(target[prefix..].iter().copied())
        .collect();
    Some(parts.join(&SEPARATOR))
}

fn starts_with(base: &[u16], start: &[u16]) -> bool {
    if base.starts_with(ROOT) != start.starts_with(ROOT) || start.is_empty() {
        return base == start;
    }
    base == start
        || base
            .strip_prefix(start)
            .is_some_and(|rest| start == ROOT || rest.starts_with(ROOT))
}

fn ends_with(base: &[u16], end: &[u16]) -> bool {
    if end.starts_with(ROOT) || end.is_empty() {
        return base == end;
    }
    base == end
        || base
            .strip_suffix(end)
            .is_some_and(|prefix| prefix.ends_with(ROOT))
}
