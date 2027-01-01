//! Incremental Base64 calls into guest stream implementations.

use crate::runtime_cli::archive::object::RootedGcExt as _;
mod decoder;
mod encoder;

use unjw::wasm::archive_runtime::{Import, MODULE, base64::stream as abi};
use wasmtime::{AsContextMut, EqRef, Func, Linker, Result, Rooted, StructRef, Val};

use super::{GuestArray, char_array};
use crate::runtime_cli::archive::object::Payload;

type GuestObject = Option<Rooted<EqRef>>;
type Reply = (i32, Option<GuestArray>);

enum Outcome {
    Count(i32),
    Null,
    Bounds(Option<String>),
    Io(String),
}

pub(in crate::runtime_cli::archive) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::Base64StreamRead.name(), decoder::read::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::Base64StreamWrite.name(),
        encoder::write::<T>,
    )?;
    Ok(())
}

impl Outcome {
    fn reply(self, caller: &mut impl AsContextMut, chars: &GuestArray) -> Result<Reply> {
        let (code, message) = match self {
            Self::Count(count) => (count, None),
            Self::Null => (abi::NULL, None),
            Self::Bounds(message) => (abi::BOUNDS, message),
            Self::Io(message) => (abi::IO, Some(message)),
        };
        let chars = message
            .as_deref()
            .map(|text| char_array(caller, chars, text.encode_utf16()))
            .transpose()?;
        Ok((code, chars))
    }
}

fn require_callback(callback: Option<Func>) -> Result<Func> {
    callback.ok_or_else(|| wasmtime::Error::msg("missing Base64 stream callback"))
}

fn number(store: impl AsContextMut, wrapper: &Rooted<StructRef>, field: u32) -> Result<i32> {
    Ok(wrapper.payload_field(store, field as usize)?.unwrap_i32())
}

fn set_number(
    store: impl AsContextMut,
    wrapper: &Rooted<StructRef>,
    field: u32,
    value: i32,
) -> Result<()> {
    wrapper.set_payload_field(store, field as usize, Val::I32(value))
}

fn source(mut store: impl AsContextMut, wrapper: &Rooted<StructRef>) -> Result<GuestObject> {
    let reference = wrapper.payload_field(&mut store, abi::SOURCE as usize)?;
    reference
        .unwrap_anyref()
        .ok_or_else(|| wasmtime::Error::msg("missing Base64 stream"))?
        .rooted_eqref(store)
}

fn array(
    mut store: impl AsContextMut,
    wrapper: &Rooted<StructRef>,
    field: u32,
) -> Result<Option<GuestArray>> {
    let reference = wrapper.payload_field(&mut store, field as usize)?;
    reference
        .unwrap_anyref()
        .map(|value| value.unwrap_rooted_array(store))
        .transpose()
}

fn bounds(offset: i32, length: i32, capacity: u32, describe: bool) -> Outcome {
    Outcome::Bounds(describe.then(|| {
        format!("Range [{offset}, {offset} + {length}) out of bounds for length {capacity}")
    }))
}

fn valid_range(offset: i32, length: i32, capacity: u32) -> bool {
    offset >= 0
        && length >= 0
        && u64::from(offset as u32) + u64::from(length as u32) <= u64::from(capacity)
}
