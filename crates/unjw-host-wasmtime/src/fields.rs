//! Read and construct fields of guest objects.
use crate::{
    GuestArray, Object,
    object::{Payload, PayloadAllocator, RootedGcExt},
    string, string_storage,
};
use wasmtime::{AnyRef, AsContextMut, Caller, Result, Rooted, StructRef, Val, error::Context};

pub fn reference_field(
    mut caller: impl AsContextMut,
    object: &Rooted<StructRef>,
    index: u32,
) -> Result<Option<Rooted<AnyRef>>> {
    let value = object.payload_field(caller.as_context_mut(), index as usize)?;
    value
        .anyref()
        .context("invalid guest object field")?
        .map(|r| r.to_rooted(caller.as_context_mut()))
        .transpose()
}

pub fn array_field(
    mut caller: impl AsContextMut,
    object: &Rooted<StructRef>,
    index: u32,
) -> Result<GuestArray> {
    reference_field(caller.as_context_mut(), object, index)?
        .context("missing guest array field")?
        .rooted_array(caller.as_context_mut())?
        .context("invalid guest array field")
}

pub fn struct_like(
    store: &mut impl AsContextMut,
    template: &Rooted<StructRef>,
    fields: &[Val],
) -> Result<Rooted<StructRef>> {
    let ty = template.ty(store.as_context())?;
    let allocator = PayloadAllocator::new(store.as_context_mut(), ty);
    PayloadAllocator::allocate(store, &allocator, fields)
}

pub fn structure(reference: Rooted<StructRef>) -> Val {
    Val::AnyRef(Some(reference.to_anyref().into()))
}

pub fn new_string<T>(
    caller: &mut Caller<'_, T>,
    witness: &Object,
    chars: &GuestArray,
    value: &str,
) -> Result<Object> {
    let chars = string_storage(caller, chars, value.encode_utf16())?;
    struct_like(caller, witness, &[Val::AnyRef(Some(chars.into()))])
}

pub fn read_string<T>(
    caller: &mut Caller<'_, T>,
    reference: Option<Object>,
) -> Result<Option<String>> {
    if let Some(reference) = reference {
        let chars = array_field(&mut *caller, &reference, 0)?;
        string(caller, &chars).map(Some)
    } else {
        Ok(None)
    }
}

pub fn string_field<T>(
    caller: &mut Caller<'_, T>,
    object: &Object,
    field: u32,
) -> Result<Option<Object>> {
    reference_field(&mut *caller, object, field)?
        .map(|value| {
            value
                .rooted_struct(&mut *caller)?
                .context("invalid HttpCookie string")
        })
        .transpose()
}
