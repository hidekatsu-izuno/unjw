//! Native StAX cursor imports for archive applications.

mod cursor;
mod output;
pub(super) mod position;
mod worker;

use std::{
    io,
    sync::{Arc, Mutex},
};

use unjw::wasm::archive_runtime::{Import, MODULE, stax as abi};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, ExternRef, Func, Linker, Result, Rooted, StructRef, Val,
    error::Context,
};

use self::cursor::Cursor;
use super::{GuestArray, Handle, char_array, data, string, xml_input};
use unjw_host_wasmtime::object::PayloadAllocator;

type State = Arc<Mutex<Cursor>>;
use unjw_host_wasmtime::GuestRef;

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    output::link(linker)?;
    linker.func_wrap(
        MODULE,
        Import::StaxOpen.name(),
        |mut caller: Caller<'_, T>, flags: i32, label: Option<GuestArray>, coalescing: i32| {
            let label = label.map(|label| string(&mut caller, &label)).transpose()?;
            let cursor = Cursor::new(flags, label, coalescing != 0);
            ExternRef::new(&mut caller, Arc::new(Mutex::new(cursor)))
        },
    )?;
    linker.func_wrap(MODULE, Import::StaxAdvance.name(), advance::<T>)?;
    linker.func_wrap(MODULE, Import::StaxCopyText.name(), copy_text::<T>)?;
    linker.func_wrap(MODULE, Import::StaxPrefixes.name(), prefixes::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::StaxSnapshot.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let state = data::<State, _>(&caller, &handle)?;
            let snapshot = state
                .try_lock()
                .map_err(|_| wasmtime::Error::msg("StAX reader is active"))?
                .snapshot();
            ExternRef::new(&mut caller, Arc::new(Mutex::new(snapshot)))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::StaxLocation.name(),
        |caller: Caller<'_, T>, handle: Handle| {
            let state = data::<State, _>(&caller, &handle)?;
            let position = state
                .try_lock()
                .map_err(|_| wasmtime::Error::msg("StAX reader is active"))?
                .position;
            Ok((position.line, position.column, position.offset))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::StaxInt.name(),
        |caller: Caller<'_, T>, handle: Handle, selector: i32, index: i32| {
            let state = data::<State, _>(&caller, &handle)?;
            let cursor = state
                .try_lock()
                .map_err(|_| wasmtime::Error::msg("StAX reader is active"))?;
            Ok(cursor
                .integer(selector, index)
                .unwrap_or_else(std::convert::identity))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::StaxText.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         selector: i32,
         index: i32,
         first: Option<GuestArray>,
         second: Option<GuestArray>,
         template: GuestArray|
         -> Result<(i32, Option<GuestArray>)> {
            let first = first.map(|first| string(&mut caller, &first)).transpose()?;
            let second = second
                .map(|second| string(&mut caller, &second))
                .transpose()?;
            let state = data::<State, _>(&caller, &handle)?.clone();
            let cursor = state
                .try_lock()
                .map_err(|_| wasmtime::Error::msg("StAX reader is active"))?;
            let result = cursor.text(selector, index, first.as_deref(), second.as_deref());
            match result {
                Ok(Some(text)) => Ok((
                    abi::OK,
                    Some(char_array(&mut caller, &template, text.encode_utf16())?),
                )),
                Ok(None) => Ok((abi::OK, None)),
                Err(error) => Ok((error, None)),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::StaxClose.name(),
        |caller: Caller<'_, T>, handle: Handle| {
            let state = data::<State, _>(&caller, &handle)?;
            state
                .try_lock()
                .map_err(|_| wasmtime::Error::msg("StAX reader is active"))?
                .close();
            Ok(())
        },
    )?;
    Ok(())
}

fn prefixes<T>(
    mut caller: Caller<'_, T>,
    handle: Handle,
    uri: GuestArray,
    chars: GuestArray,
    text: Rooted<StructRef>,
    array: GuestArray,
) -> Result<GuestArray> {
    let uri = string(&mut caller, &uri)?;
    let state = data::<State, _>(&caller, &handle)?.clone();
    let cursor = state
        .try_lock()
        .map_err(|_| wasmtime::Error::msg("StAX reader is active"))?;
    let ty = text.ty(&caller)?;
    let string_allocator = PayloadAllocator::new(&mut caller, ty);
    let mut values = Vec::new();
    for prefix in cursor.prefixes(&uri) {
        let chars = char_array(&mut caller, &chars, prefix.encode_utf16())?;
        let string = PayloadAllocator::allocate(
            &mut caller,
            &string_allocator,
            &[Val::AnyRef(Some(chars.into()))],
        )?;
        values.push(Val::AnyRef(Some(string.into())));
    }
    let ty = array.ty(&caller)?;
    let array_allocator = ArrayRefPre::new(&mut caller, ty);
    ArrayRef::new_fixed(&mut caller, &array_allocator, &values)
}

fn copy_text<T>(
    mut caller: Caller<'_, T>,
    handle: Handle,
    target: GuestArray,
    source_start: i32,
    target_start: i32,
    length: i32,
) -> Result<i32> {
    let capacity = target.len(&caller)?;
    if source_start < 0
        || target_start < 0
        || length < 0
        || target_start as u32 >= capacity
        || length as u32 > capacity - target_start as u32
    {
        return Ok(abi::BAD_INDEX);
    }
    let state = data::<State, _>(&caller, &handle)?.clone();
    let cursor = state
        .try_lock()
        .map_err(|_| wasmtime::Error::msg("StAX reader is active"))?;
    let text = match cursor.text(abi::TEXT, 0, None, None) {
        Ok(Some(text)) => text,
        _ => return Ok(abi::ILLEGAL_STATE),
    };
    let units = text.encode_utf16();
    let Some(available) = units.clone().count().checked_sub(source_start as usize) else {
        return Ok(abi::BAD_INDEX);
    };
    let copied = available.min(length as usize);
    for (offset, unit) in units.skip(source_start as usize).take(copied).enumerate() {
        target.set(
            &mut caller,
            target_start as u32 + offset as u32,
            Val::I32(i32::from(unit)),
        )?;
    }
    Ok(copied as i32)
}

fn advance<T: 'static>(
    mut caller: Caller<'_, T>,
    handle: Handle,
    context: Rooted<StructRef>,
    read: Option<Func>,
    scratch: GuestArray,
    operation: i32,
) -> Result<(i32, GuestRef)> {
    let state = data::<State, _>(&caller, &handle)?.clone();
    let mut cursor = state
        .try_lock()
        .map_err(|_| wasmtime::Error::msg("StAX reader is active"))?;
    let characters = cursor.characters;
    let read = read
        .context("missing StAX input callback")?
        .typed(&caller)?;
    let mut failure = None;
    let status = cursor.advance(operation, || {
        match xml_input::read_guest(&mut caller, context, &read, scratch, characters) {
            Ok((None, bytes)) => Ok(bytes),
            result => {
                failure = Some(result);
                Err(io::Error::other("Java XML input failed"))
            }
        }
    });
    match failure {
        Some(Ok((Some(exception), _))) => {
            Ok((abi::STREAM_ERROR, Some(exception.to_rooted(&mut caller))))
        }
        Some(Err(error)) => Err(error),
        _ => Ok((status, None)),
    }
}
