//! Apply patch operations to native views with GC-traced reference carriers.

use unjw_host_wasmtime::object::RootedGcExt as _;
use unjw::wasm::archive_runtime::{Import, MODULE, json_patch as abi, json_pointer};
use wasmtime::{
    Caller, EqRef, ExternRef, Func, Linker, Result, Rooted, TypedFunc, Val, error::Context,
};

use super::super::pointer::retained::{self, Templates, View};
use super::super::{GuestArray, Handle, comparison, stored};
use super::{Failure, pointer, required};
use unjw_host_wasmtime::{char_array, object::PayloadAllocator};

use unjw_host_wasmtime::GuestRef;
type ResultParts = (i32, Option<Handle>, GuestRef, Option<GuestArray>);
type Compare = TypedFunc<(GuestRef, GuestRef, GuestRef), i32>;

struct Test {
    callback: Compare,
    numbers: PayloadAllocator,
    strings: PayloadAllocator,
    chars: GuestArray,
}

impl Test {
    fn new<T>(caller: &mut Caller<'_, T>, templates: &GuestArray, callback: Func) -> Result<Self> {
        let chars = templates.get(&mut *caller, 5)?;
        let chars = chars
            .anyref()
            .flatten()
            .context("missing JSON character template")?;
        let chars = chars
            .rooted_array(&mut *caller)?
            .context("invalid JSON character template")?;
        Ok(Self {
            callback: callback.typed(&*caller)?,
            numbers: Templates::allocator(caller, templates, 3)?,
            strings: Templates::allocator(caller, templates, 4)?,
            chars,
        })
    }

    fn text<T>(&self, caller: &mut Caller<'_, T>, text: &str) -> Result<Rooted<EqRef>> {
        let chars = char_array(caller, &self.chars, text.encode_utf16())?;
        let string =
            PayloadAllocator::allocate(caller, &self.strings, &[Val::AnyRef(Some(chars.into()))])?;
        Ok(string.to_eqref())
    }

    fn failure<T>(
        &self,
        caller: &mut Caller<'_, T>,
        templates: &Templates,
        path: &str,
        expected: &View,
    ) -> Result<()> {
        let value = if let Some(alias) = expected.alias(caller)? {
            alias
        } else if expected.cells.is_some() {
            templates.wrapper(caller, expected)?.to_eqref()
        } else {
            self.text(caller, &sonic_rs::to_string(&expected.native)?)?
        };
        let path = self.text(caller, path)?;
        self.callback
            .call(caller, (Some(value), None, Some(path)))?;
        Err(Failure::Invalid.into())
    }

    fn equal<T>(&self, caller: &mut Caller<'_, T>, expected: View, actual: View) -> Result<bool> {
        comparison::retained::equal(
            caller,
            expected,
            actual,
            true,
            &self.numbers,
            |caller, expected, actual| {
                self.callback
                    .call(caller, (Some(expected), Some(actual), None))
                    .map(|same| same != 0)
            },
        )
    }
}

fn apply<T>(
    caller: &mut Caller<'_, T>,
    mut target: View,
    patch: View,
    templates: &Templates,
    test: &Test,
) -> Result<Option<View>> {
    let mut changed = false;
    for index in 0..patch.native.size() {
        let operation = patch.native.item(index).ok_or(Failure::Invalid)?;
        let operation = patch.child(operation).container(caller)?;
        let path = pointer(&operation.native, "path")?;
        let name = required(&operation.native, "op")?;
        let name = name
            .string()
            .ok_or(Failure::WrongMemberType)?
            .to_ascii_lowercase();
        let (mode, value) = match name.as_str() {
            "add" | "replace" => {
                let value = operation.child(required(&operation.native, "value")?);
                let mode = if name == "add" {
                    json_pointer::ADD
                } else {
                    json_pointer::REPLACE
                };
                (mode, Some(value))
            }
            "remove" => (json_pointer::REMOVE, None),
            "copy" | "move" => {
                let from = pointer(&operation.native, "from")?;
                let value =
                    retained::select(caller, &from, target.clone())?.ok_or(Failure::Invalid)?;
                if name == "move" {
                    if from.is_ancestor_of(&path) {
                        return Err(Failure::Invalid.into());
                    }
                    if from == path {
                        continue;
                    }
                    target = retained::edit(
                        caller,
                        &from,
                        target,
                        json_pointer::REMOVE,
                        None,
                        Some(templates),
                    )?
                    .ok_or(Failure::Invalid)?;
                }
                (json_pointer::ADD, Some(value))
            }
            "test" => {
                let expected = operation.child(required(&operation.native, "value")?);
                let actual =
                    retained::select(caller, &path, target.clone())?.ok_or(Failure::Invalid)?;
                if !test.equal(caller, expected.clone(), actual)? {
                    let path = required(&operation.native, "path")?;
                    test.failure(
                        caller,
                        templates,
                        path.string().ok_or(Failure::WrongMemberType)?,
                        &expected,
                    )?;
                }
                continue;
            }
            _ => return Err(Failure::Invalid.into()),
        };
        target = retained::edit(caller, &path, target, mode, value, Some(templates))?
            .ok_or(Failure::Invalid)?;
        changed = true;
    }
    Ok(changed.then_some(target))
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::JsonPatchRetainedApply.name(),
        |mut caller: Caller<'_, T>,
         source: Handle,
         original: GuestRef,
         source_cells: Option<GuestArray>,
         patch: Handle,
         patch_cells: Option<GuestArray>,
         refs: GuestArray,
         callback: Option<Func>|
         -> Result<ResultParts> {
            let templates = Templates::new(&mut caller, refs)?;
            let test = Test::new(
                &mut caller,
                &refs,
                callback.context("missing JSON patch comparison callback")?,
            )?;
            let native = stored(&caller, &source)?.clone();
            let target = if source_cells.is_some() {
                templates.reference(
                    &mut caller,
                    native.kind(),
                    original.context("missing JSON patch target")?,
                )?
            } else {
                View {
                    native,
                    cells: None,
                }
            };
            let patch = View {
                native: stored(&caller, &patch)?.clone(),
                cells: patch_cells,
            };
            Ok(match apply(&mut caller, target, patch, &templates, &test) {
                Ok(Some(value)) => {
                    let kind = value.native.kind();
                    if let Some(alias) = value.alias(&mut caller)? {
                        (kind, None, Some(alias), None)
                    } else {
                        (
                            kind,
                            Some(ExternRef::new(&mut caller, unjw_host_wasmtime::document(value.native))?),
                            None,
                            value.cells,
                        )
                    }
                }
                Ok(None) => (abi::UNCHANGED, None, None, None),
                Err(error) => match error.downcast_ref::<Failure>() {
                    Some(Failure::Invalid) => (abi::INVALID, None, None, None),
                    Some(Failure::WrongMemberType) => (abi::WRONG_MEMBER_TYPE, None, None, None),
                    None => return Err(error),
                },
            })
        },
    )?;
    Ok(())
}
