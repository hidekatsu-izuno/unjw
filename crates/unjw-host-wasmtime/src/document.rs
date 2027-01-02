//! Shared operations on guest buffers, property entries and document handles.
use crate::{
    GuestArray, Handle, Input, InputData, MutexExt, host_ref, host_ref_opt,
    object::{Payload, PayloadAllocator, RootedGcExt as _},
    units,
};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, Result, Rooted, StructRef, Val, error::Context};

pub type GuestRef = Option<Rooted<wasmtime::EqRef>>;
pub trait Document: std::any::Any + Send + Sync {
    fn kind(&self) -> i32;
    fn select(&self, op: i32, name: Option<&str>, index: i32) -> Option<DocumentHandle>;
    fn int(&self, op: i32) -> i32;
    fn text(&self, op: i32, name: Option<&str>) -> Option<Vec<u16>>;
}
pub type DocumentHandle = Box<dyn Document>;
pub fn document(value: impl Document) -> DocumentHandle {
    Box::new(value)
}
pub fn document_ref<'a, D: Document, T>(
    caller: &'a Caller<'_, T>,
    handle: &Handle,
) -> Result<Option<&'a D>> {
    Ok(host_ref_opt::<DocumentHandle, _>(caller, handle)?
        .and_then(|doc| (doc.as_ref() as &dyn std::any::Any).downcast_ref()))
}
pub fn java_string<T>(
    caller: &mut Caller<'_, T>,
    string: &PayloadAllocator,
    chars: &GuestArray,
    text: Vec<u16>,
) -> Result<Val> {
    let chars = crate::string_storage(caller, chars, text)?;
    let payload = Val::AnyRef(Some(chars.to_anyref().into()));
    let string = PayloadAllocator::allocate(caller, string, &[payload])?;
    Ok(Val::AnyRef(Some(string.to_anyref().into())))
}

pub fn as_guest<T>(
    caller: &mut Caller<'_, T>,
    chars: &Rooted<ArrayRef>,
    string: &Rooted<StructRef>,
    result: Rooted<ArrayRef>,
    entries: Vec<(Vec<u16>, Vec<u16>)>,
) -> Result<Rooted<ArrayRef>> {
    if entries.is_empty() {
        return Ok(result);
    }
    let ty = string.ty(&*caller)?;
    let string = PayloadAllocator::new(&mut *caller, ty);
    let fields = entries
        .into_iter()
        .flat_map(|(key, value)| [key, value])
        .map(|text| java_string(caller, &string, chars, text))
        .collect::<Result<Vec<_>>>()?;
    let ty = result.ty(&*caller)?;
    let result = ArrayRefPre::new(&mut *caller, ty);
    ArrayRef::new_fixed(caller, &result, &fields)
}

pub fn string_units<T>(caller: &mut Caller<'_, T>, value: &wasmtime::Val) -> Result<Vec<u16>> {
    let string = value
        .unwrap_anyref()
        .context("null stored property")?
        .unwrap_rooted_struct(&mut *caller)?;
    let text = string
        .payload_field(&mut *caller, 0)?
        .unwrap_anyref()
        .context("missing property contents")?
        .unwrap_rooted_array(&mut *caller)?;
    units(caller, &text)
}

// Move the buffer out once and release its lock before invoking a parser.
pub fn take_input<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<InputData> {
    let mut buffer =
        host_ref::<Input, _>(caller, handle, "invalid document reference")?.lock_unpoisoned();
    Ok(std::mem::replace(
        &mut *buffer,
        InputData::Bytes(Vec::new()),
    ))
}

pub fn take_chars<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Vec<u16>> {
    let mut input =
        host_ref::<Input, _>(caller, handle, "invalid document reference")?.lock_unpoisoned();
    match &mut *input {
        InputData::Chars(chars) => Ok(std::mem::take(chars)),
        InputData::Bytes(_) => wasmtime::bail!("character stream buffer required"),
    }
}
