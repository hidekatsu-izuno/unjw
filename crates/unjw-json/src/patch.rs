//! Sequential RFC 6902 operations over immutable JSON values.

mod diff;
mod retained;

use std::fmt;

use unjw::wasm::archive_runtime::{
    Import, MODULE, document as doc, json_patch as abi, json_pointer,
};
use sonic_rs::JsonContainerTrait;
use wasmtime::{Caller, ExternRef, Linker, Result};

use super::{Handle, Json, comparison, pointer::Pointer, stored};

#[derive(Clone, Copy, Debug)]
enum Failure {
    Invalid,
    WrongMemberType,
}

impl fmt::Display for Failure {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid => output.write_str("invalid JSON patch operation"),
            Self::WrongMemberType => output.write_str("wrong JSON patch member type"),
        }
    }
}

impl std::error::Error for Failure {}

type PatchResult<T> = std::result::Result<T, Failure>;

fn required(operation: &Json, member: &str) -> PatchResult<Json> {
    if let Json::Parsed(value) = operation
        && let Some(object) = value.as_object()
        && object.iter().filter(|(name, _)| *name == member).count() > 1
    {
        return Err(Failure::Invalid);
    }
    operation.member(member).ok_or(Failure::Invalid)
}

fn pointer(operation: &Json, member: &str) -> PatchResult<Pointer> {
    let pointer = required(operation, member)?;
    Pointer::parse(pointer.string().ok_or(Failure::WrongMemberType)?).ok_or(Failure::Invalid)
}

fn apply(source: &Json, patch: &Json) -> PatchResult<Option<Json>> {
    let mut target = source.clone();
    let mut changed = false;
    for index in 0..patch.size() {
        let operation = patch.item(index).ok_or(Failure::Invalid)?;
        let path = pointer(&operation, "path")?;
        let name = required(&operation, "op")?;
        let name = name.string().ok_or(Failure::WrongMemberType)?;
        let update = match name {
            "add" | "replace" => {
                let value = required(&operation, "value")?;
                let mode = if name == "add" {
                    json_pointer::ADD
                } else {
                    json_pointer::REPLACE
                };
                path.edit_document(&target, mode, Some(&value))
            }
            "remove" => path.edit_document(&target, json_pointer::REMOVE, None),
            "copy" => {
                let from = pointer(&operation, "from")?;
                let value = from.value(&target).ok_or(Failure::Invalid)?;
                path.edit_document(&target, json_pointer::ADD, Some(&value))
            }
            "move" => {
                let from = pointer(&operation, "from")?;
                let value = from.value(&target).ok_or(Failure::Invalid)?;
                if from.is_ancestor_of(&path) {
                    return Err(Failure::Invalid);
                }
                if from == path {
                    continue;
                }
                let without = from
                    .edit_document(&target, json_pointer::REMOVE, None)
                    .ok_or(Failure::Invalid)?;
                path.edit_document(&without, json_pointer::ADD, Some(&value))
            }
            "test" => {
                let expected = required(&operation, "value")?;
                let actual = path.value(&target).ok_or(Failure::Invalid)?;
                if !comparison::equal(&actual, &expected, true) {
                    return Err(Failure::Invalid);
                }
                continue;
            }
            _ => return Err(Failure::Invalid),
        };
        target = update.ok_or(Failure::Invalid)?;
        changed = true;
    }
    Ok(changed.then_some(target))
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    retained::link(linker)?;
    diff::retained::link(linker)?;
    linker.func_wrap(
        MODULE,
        Import::JsonPatchApply.name(),
        |mut caller: Caller<'_, T>, source: Handle, patch: Handle| {
            let source = stored(&caller, &source)?;
            let patch = stored(&caller, &patch)?;
            Ok(match apply(source, patch) {
                Ok(Some(value)) if matches!(value.kind(), doc::OBJECT | doc::ARRAY) => (
                    value.kind(),
                    Some(ExternRef::new(&mut caller, unjw_host_wasmtime::document(value))?),
                ),
                Ok(None) => (abi::UNCHANGED, None),
                Err(Failure::WrongMemberType) => (abi::WRONG_MEMBER_TYPE, None),
                _ => (abi::INVALID, None),
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JsonPatchDiff.name(),
        |mut caller: Caller<'_, T>, source: Handle, target: Handle| {
            let source = stored(&caller, &source)?;
            let target = stored(&caller, &target)?;
            let patch = diff::generate(source, target);
            ExternRef::new(&mut caller, unjw_host_wasmtime::document(patch))
        },
    )?;
    Ok(())
}
