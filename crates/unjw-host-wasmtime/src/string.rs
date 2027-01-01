use crate::GuestArray;
use std::borrow::Cow;
use unjw_host_abi as abi;
use wasmtime::{
    ArrayRef, ArrayRefPre, ArrayType, AsContextMut, Caller, Result, StorageType, ensure,
    error::Context,
};

/// Widen Latin-1 or copy UTF-16 verbatim, including unpaired surrogates.
pub fn units(caller: &mut impl AsContextMut, text: &GuestArray) -> Result<Vec<u16>> {
    let len = text.len(caller.as_context())? as usize;
    if matches!(
        text.ty(caller.as_context())?.element_type(),
        StorageType::I8
    ) {
        return text.with_i8_range(caller, 0, len, |bytes| {
            bytes.iter().map(|&b| u16::from(b)).collect()
        });
    }
    let mut units = vec![0; len];
    text.copy_i16_range_to_slice(caller, 0, &mut units)?;
    Ok(units)
}

/// Decode Java string storage, replacing unpaired UTF-16 surrogates.
pub fn string(caller: &mut impl AsContextMut, text: &GuestArray) -> Result<String> {
    // The checked, no-GC borrow validates the packed element type and
    // keeps the source alive until the owned string has been constructed.
    let len = text.len(caller.as_context())? as usize;
    if matches!(
        text.ty(caller.as_context())?.element_type(),
        StorageType::I8
    ) {
        return text.with_i8_range(caller, 0, len, |bytes| {
            bytes.iter().map(|&b| char::from(b)).collect()
        });
    }
    text.with_i16_range(caller, 0, len, String::from_utf16_lossy)
}

// UTF-8 byte length bounds the number of UTF-16 code units. Return no
// borrow of the source so the caller can re-enter the Store to allocate
// the Java array even when the original text belongs to its host state.
pub fn utf16_text<'a>(text: &str, scratch: &'a mut [u16]) -> Cow<'a, [u16]> {
    if text.len() > scratch.len() {
        return Cow::Owned(text.encode_utf16().collect());
    }
    let len = encoding_rs::mem::convert_str_to_utf16(text, scratch);
    Cow::Borrowed(&scratch[..len])
}

fn exported_type<T>(caller: &mut Caller<'_, T>, name: &str) -> Result<Option<ArrayType>> {
    let Some(global) = caller.get_export(name).and_then(|e| e.into_global()) else {
        return Ok(None);
    };
    let ty = global.ty(&*caller);
    let array = ty
        .content()
        .as_ref()
        .and_then(|r| r.heap_type().as_concrete_array())
        .context("expected guest string array type")?;
    Ok(Some(array.clone()))
}

/// Use a string payload as a UTF-16 template. Reuse wide storage and widen
/// Latin-1 with the guest's char[] type. The returned array is read-only to callers.
pub fn utf16_storage<T>(caller: &mut Caller<'_, T>, text: GuestArray) -> Result<GuestArray> {
    match text.ty(&*caller)?.element_type() {
        StorageType::I16 => return Ok(text),
        StorageType::I8 => {}
        _ => wasmtime::bail!("expected guest string storage"),
    }
    let ty =
        exported_type(caller, abi::STRING_CHARS)?.context("missing guest UTF-16 array type")?;
    let data = units(caller, &text)?;
    let allocator = ArrayRefPre::new(&mut *caller, ty);
    ArrayRef::new_from_i16_slice(caller, &allocator, &data)
}

/// A String witness can have a different width from the result. Only use
/// these types for immutable String payloads, never for Java char[] results.
pub fn string_storage<T>(
    caller: &mut Caller<'_, T>,
    template: &GuestArray,
    text: impl IntoIterator<Item = u16>,
) -> Result<GuestArray> {
    let units: Vec<u16> = text.into_iter().collect();
    let narrow = units.iter().all(|&unit| unit <= 255);
    let mut ty = template.ty(&*caller)?;
    if narrow != matches!(ty.element_type(), StorageType::I8) {
        let name = if narrow {
            abi::STRING_BYTES
        } else {
            abi::STRING_CHARS
        };
        if let Some(array) = exported_type(caller, name)? {
            ty = array;
        }
    }
    let bytes = matches!(ty.element_type(), StorageType::I8);
    let allocator = ArrayRefPre::new(&mut *caller, ty);
    if bytes {
        ensure!(narrow, "missing guest UTF-16 array type");
        let data: Vec<_> = units.into_iter().map(|unit| unit as u8).collect();
        ArrayRef::new_from_i8_slice(caller, &allocator, &data)
    } else {
        ArrayRef::new_from_i16_slice(caller, &allocator, &units)
    }
}
