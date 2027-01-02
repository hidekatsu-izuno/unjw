//! Shared host handles and in-memory guest streams for archives, images and fonts.
use crate::{
    GuestArray,
    object::{Payload, RootedGcExt},
    units,
};
use std::sync::{Arc, Mutex};
use wasmtime::{AsContextMut, Caller, Result, StorageType, Val, ensure, error::Context};

pub trait MutexExt<T> {
    fn lock_unpoisoned(&self) -> std::sync::MutexGuard<'_, T>;
    fn get_mut_unpoisoned(&mut self) -> &mut T;
}

impl<T> MutexExt<T> for std::sync::Mutex<T> {
    fn lock_unpoisoned(&self) -> std::sync::MutexGuard<'_, T> {
        self.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn get_mut_unpoisoned(&mut self) -> &mut T {
        self.get_mut()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

pub type Handle = wasmtime::Rooted<wasmtime::ExternRef>;
pub type Object = wasmtime::Rooted<wasmtime::StructRef>;

pub fn host_ref_opt<'a, T: 'static, S>(
    caller: &'a wasmtime::Caller<'_, S>,
    handle: &Handle,
) -> wasmtime::Result<Option<&'a T>> {
    Ok(handle
        .data(caller)?
        .and_then(|data| data.downcast_ref::<T>()))
}

pub fn host_ref<'a, T: 'static, S>(
    caller: &'a wasmtime::Caller<'_, S>,
    handle: &Handle,
    message: &'static str,
) -> wasmtime::Result<&'a T> {
    host_ref_opt(caller, handle)?.context(message)
}
pub fn char_range(
    caller: &mut impl AsContextMut,
    input: &GuestArray,
    offset: i32,
    length: i32,
) -> Result<Vec<u16>> {
    let mut out = Vec::new();
    append_chars(caller, input, offset, length, &mut out)?;
    Ok(out)
}

pub fn append_chars(
    caller: &mut impl AsContextMut,
    input: &GuestArray,
    offset: i32,
    length: i32,
    out: &mut Vec<u16>,
) -> Result<()> {
    let start = u32::try_from(offset)?;
    let end = start
        .checked_add(u32::try_from(length)?)
        .context("character stream range")?;
    ensure!(
        matches!(
            input.ty(caller.as_context())?.element_type(),
            StorageType::I16
        ) && end <= input.len(caller.as_context())?,
        "invalid character stream range"
    );
    let old = out.len();
    let count = (end - start) as usize;
    out.try_reserve(count).context("growing character stream")?;
    out.resize(old + count, 0);
    if let Err(error) = input.copy_i16_range_to_slice(caller, start, &mut out[old..]) {
        out.truncate(old);
        return Err(error);
    }
    Ok(())
}

pub type Input = Arc<Mutex<InputData>>;

pub enum InputData {
    Bytes(Vec<u8>),
    Chars(Vec<u16>),
}

impl InputData {
    pub fn append(
        &mut self,
        caller: &mut impl wasmtime::AsContextMut,
        array: &GuestArray,
        offset: i32,
        length: i32,
    ) -> Result<()> {
        match self {
            Self::Bytes(buffer) => array.with_i8_range(
                caller,
                u32::try_from(offset)?,
                usize::try_from(length)?,
                |bytes| {
                    buffer
                        .try_reserve(bytes.len())
                        .context("growing byte stream")?;
                    buffer.extend_from_slice(bytes);
                    Ok(())
                },
            )?,
            Self::Chars(buffer) => append_chars(caller, array, offset, length, buffer),
        }
    }
}

pub fn take_bytes<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Vec<u8>> {
    let mut input =
        host_ref::<Input, _>(caller, handle, "invalid document reference")?.lock_unpoisoned();
    match &mut *input {
        InputData::Bytes(bytes) => Ok(std::mem::take(bytes)),
        InputData::Chars(_) => wasmtime::bail!("binary stream buffer required"),
    }
}

pub fn read_string<T>(caller: &mut Caller<'_, T>, field: Val) -> Result<Vec<u16>> {
    let string = field
        .anyref()
        .flatten()
        .context("missing locale component")?
        .rooted_struct(&mut *caller)?
        .context("locale component must be a String")?;
    let field = string.payload_field(&mut *caller, 0)?;
    let chars = field
        .anyref()
        .flatten()
        .context("missing locale text")?
        .rooted_array(&mut *caller)?
        .context("locale component must contain a char array")?;
    units(caller, &chars)
}

pub fn zeroed(bytes: usize) -> Option<Vec<u8>> {
    if bytes == 0 {
        return None;
    }
    // Keep zeroed allocation fallible without eagerly writing every page.
    bytemuck::try_zeroed_vec(bytes).ok()
}
