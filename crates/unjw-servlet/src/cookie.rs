//! Servlet Cookie values used by commands and HTTP deployments.

use hyper::header::HeaderName;
use unjw_host_abi::{self as abi, Import};
use unjw_host_wasmtime::object::RootedGcExt as _;
use wasmtime::{ArrayRef, ArrayRefPre, Caller, Linker, Result, Rooted, StructRef, Val};

use unjw_host_wasmtime::{GuestArray, object::Payload, string, units as guest_units};

pub const NAME: usize = 0;
pub const VALUE: usize = 1;
const ATTRIBUTES: usize = 2;

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::ServletCookieEquals.name(), equals::<T>)?;
    linker.func_wrap(abi::MODULE, Import::ServletCookieHash.name(), hash::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletCookieAttributeKeysEqual.name(),
        keys_equal::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletCookieAttribute.name(),
        attribute::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletCookieSetAttribute.name(),
        set_attribute::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServletCookieName.name(),
        |mut caller: Caller<'_, T>, name: Option<GuestArray>| -> Result<i32> {
            let label = name.map(|name| string(&mut caller, &name)).transpose()?;
            Ok(i32::from(
                label.is_some_and(|label| token(label.as_bytes())),
            ))
        },
    )?;
    Ok(())
}

pub fn token(value: &[u8]) -> bool {
    HeaderName::from_bytes(value).is_ok()
}

fn attribute<T>(
    mut caller: Caller<'_, T>,
    cookie: Rooted<StructRef>,
    name: Rooted<StructRef>,
) -> Result<Option<Rooted<StructRef>>> {
    let name = java_text(&mut caller, &name)?;
    for pair in entries(&mut caller, &cookie)?.chunks_exact(2) {
        if text(&mut caller, &pair[0])?.eq_ignore_ascii_case(&name) {
            return as_string(&mut caller, &pair[1]);
        }
    }
    Ok(None)
}

fn equals<T>(
    mut caller: Caller<'_, T>,
    left: Rooted<StructRef>,
    right: Rooted<StructRef>,
) -> Result<i32> {
    for field in [NAME, VALUE] {
        let left_value = left.payload_field(&mut caller, field)?;
        let right_value = right.payload_field(&mut caller, field)?;
        if units(&mut caller, &left_value)? != units(&mut caller, &right_value)? {
            return Ok(0);
        }
    }

    let left = attribute_entries(&mut caller, &left)?;
    let right = attribute_entries(&mut caller, &right)?;
    match (left, right) {
        (None, None) => Ok(1),
        (Some(left), Some(right)) if left.len() == right.len() => {
            // Both collections are stored in case-insensitive key order.
            for (left, right) in left.chunks_exact(2).zip(right.chunks_exact(2)) {
                if !text(&mut caller, &left[0])?
                    .eq_ignore_ascii_case(&text(&mut caller, &right[0])?)
                    || units(&mut caller, &left[1])? != units(&mut caller, &right[1])?
                {
                    return Ok(0);
                }
            }
            Ok(1)
        }
        _ => Ok(0),
    }
}

fn hash<T>(mut caller: Caller<'_, T>, cookie: Rooted<StructRef>) -> Result<i32> {
    let mut attributes = 0i32;
    for pair in entries(&mut caller, &cookie)?.chunks_exact(2) {
        // Map.hashCode uses the stored key spelling, even with a comparator.
        let entry = string_hash(&mut caller, &pair[0])? ^ string_hash(&mut caller, &pair[1])?;
        attributes = attributes.wrapping_add(entry);
    }
    let name = cookie.payload_field(&mut caller, NAME)?;
    let value = cookie.payload_field(&mut caller, VALUE)?;
    Ok([
        attributes,
        string_hash(&mut caller, &name)?,
        string_hash(&mut caller, &value)?,
    ]
    .into_iter()
    .fold(1i32, |hash, field| {
        hash.wrapping_mul(31).wrapping_add(field)
    }))
}

fn keys_equal<T>(
    mut caller: Caller<'_, T>,
    cookie: Rooted<StructRef>,
    previous: GuestArray,
) -> Result<i32> {
    let current = entries(&mut caller, &cookie)?;
    let previous = unjw_host_wasmtime::object::rooted_elems(&previous, &mut caller)?;
    if current.len() != previous.len() {
        return Ok(0);
    }
    for (current, previous) in current.iter().zip(&previous).step_by(2) {
        let current = current.unwrap_anyref().expect("cookie attribute key");
        let previous = previous.unwrap_anyref().expect("cookie attribute key");
        if !unjw_host_wasmtime::object::ref_eq(&caller, current, previous)? {
            return Ok(0);
        }
    }
    Ok(1)
}

fn string_hash<T>(caller: &mut Caller<'_, T>, value: &Val) -> Result<i32> {
    Ok(units(caller, value)?
        .into_iter()
        .flatten()
        .fold(0i32, |hash, unit| {
            hash.wrapping_mul(31).wrapping_add(i32::from(unit))
        }))
}

fn set_attribute<T>(
    mut caller: Caller<'_, T>,
    cookie: Rooted<StructRef>,
    name: Option<Rooted<StructRef>>,
    value: Option<Rooted<StructRef>>,
    template: GuestArray,
) -> Result<i32> {
    let Some(name) = name else {
        return Ok(abi::SERVLET_COOKIE_INVALID);
    };
    let label = java_text(&mut caller, &name)?;
    if !token(label.as_bytes()) {
        return Ok(abi::SERVLET_COOKIE_INVALID);
    }
    let key = label.to_ascii_lowercase();
    let mut result = entries(&mut caller, &cookie)?;
    let mut position = 0;
    while position < result.len() {
        let existing = text(&mut caller, &result[position])?.to_ascii_lowercase();
        if existing >= key {
            if existing == key {
                if let Some(value) = value {
                    result[position + 1] = Val::AnyRef(Some(value.into()));
                } else {
                    result.drain(position..position + 2);
                }
                return store(&mut caller, &cookie, &template, &result);
            }
            break;
        }
        position += 2;
    }
    if let Some(value) = value {
        result.splice(
            position..position,
            [
                Val::AnyRef(Some(name.into())),
                Val::AnyRef(Some(value.into())),
            ],
        );
        return store(&mut caller, &cookie, &template, &result);
    }
    Ok(abi::SERVLET_COOKIE_OK)
}

fn store<T>(
    caller: &mut Caller<'_, T>,
    cookie: &Rooted<StructRef>,
    template: &GuestArray,
    values: &[Val],
) -> Result<i32> {
    let ty = template.ty(&*caller)?;
    let constructor = ArrayRefPre::new(&mut *caller, ty);
    let array = ArrayRef::new_fixed(&mut *caller, &constructor, values)?;
    cookie.set_payload_field(caller, ATTRIBUTES, Val::AnyRef(Some(array.into())))?;
    Ok(abi::SERVLET_COOKIE_OK)
}

pub fn entries<T>(caller: &mut Caller<'_, T>, cookie: &Rooted<StructRef>) -> Result<Vec<Val>> {
    Ok(attribute_entries(caller, cookie)?.unwrap_or_default())
}

fn attribute_entries<T>(
    caller: &mut Caller<'_, T>,
    cookie: &Rooted<StructRef>,
) -> Result<Option<Vec<Val>>> {
    let attributes = cookie.payload_field(&mut *caller, ATTRIBUTES)?;
    let Some(attributes) = attributes.unwrap_anyref() else {
        return Ok(None);
    };
    let attributes = attributes.unwrap_rooted_array(&mut *caller)?;
    Ok(Some(unjw_host_wasmtime::object::rooted_elems(
        &attributes,
        caller,
    )?))
}

fn as_string<T>(caller: &mut Caller<'_, T>, value: &Val) -> Result<Option<Rooted<StructRef>>> {
    value
        .unwrap_anyref()
        .map(|value| value.unwrap_rooted_struct(&mut *caller))
        .transpose()
}

pub fn text<T>(caller: &mut Caller<'_, T>, value: &Val) -> Result<String> {
    as_string(caller, value)?
        .map(|value| java_text(caller, &value))
        .transpose()
        .map(Option::unwrap_or_default)
}

fn java_text<T>(caller: &mut Caller<'_, T>, text: &Rooted<StructRef>) -> Result<String> {
    let chars = chars(caller, text)?;
    string(caller, &chars)
}

fn units<T>(caller: &mut Caller<'_, T>, value: &Val) -> Result<Option<Vec<u16>>> {
    let chars = as_string(caller, value)?
        .map(|text| chars(caller, &text))
        .transpose()?;
    chars.map(|chars| guest_units(caller, &chars)).transpose()
}

fn chars<T>(caller: &mut Caller<'_, T>, text: &Rooted<StructRef>) -> Result<GuestArray> {
    let chars = text.payload_field(&mut *caller, 0)?;
    chars
        .unwrap_anyref()
        .expect("Java String contents")
        .unwrap_rooted_array(&mut *caller)
}
