//! Merge-object frames retain their member views without converting Java numbers.

use std::sync::Arc;

use indexmap::{IndexMap, map::IntoIter};
use unjw::wasm::archive_runtime::{Import, MODULE, document as doc};
use sonic_rs::Value;
use wasmtime::{Caller, ExternRef, Func, Linker, Result, TypedFunc, error::Context};

use super::super::{
    GuestArray, Handle, Json, comparison,
    pointer::retained::{Templates, View},
    retained, stored,
};
use unjw_host_wasmtime::object::PayloadAllocator;

use unjw_host_wasmtime::GuestRef;
type NumberComparison = TypedFunc<(GuestRef, GuestRef), i32>;

struct Output {
    members: IndexMap<String, Json>,
    sources: Vec<GuestArray>,
}

impl Output {
    fn finish<T>(self, caller: &mut Caller<'_, T>) -> Result<View> {
        let native = Json::Object(Arc::new(self.members));
        let cells = retained::project_sources(caller, &native, self.sources)?;
        Ok(View { native, cells })
    }

    fn insert<T>(
        &mut self,
        caller: &mut Caller<'_, T>,
        templates: &Templates,
        name: String,
        value: View,
    ) -> Result<()> {
        let value = templates.embed(caller, value)?;
        self.members.insert(name, value.native);
        self.sources.extend(value.cells);
        Ok(())
    }
}

struct Apply {
    name: Option<String>,
    target: Option<View>,
    patch: View,
    changes: IntoIter<String, Json>,
    result: Output,
}

impl Apply {
    fn new<T>(
        caller: &mut Caller<'_, T>,
        name: Option<String>,
        target: Option<View>,
        patch: View,
    ) -> Result<Self> {
        let target = target
            .filter(|value| value.native.kind() == doc::OBJECT)
            .map(|value| value.container(caller))
            .transpose()?;
        let patch = patch.container(caller)?;
        let result = Output {
            members: target
                .as_ref()
                .map(|value| value.native.object_members())
                .unwrap_or_default(),
            sources: [target.as_ref().and_then(|value| value.cells), patch.cells]
                .into_iter()
                .flatten()
                .collect(),
        };
        let changes = patch.native.object_members().into_iter();
        Ok(Self {
            name,
            target,
            patch,
            changes,
            result,
        })
    }
}

fn apply<T>(
    caller: &mut Caller<'_, T>,
    templates: &Templates,
    target: View,
    patch: View,
) -> Result<View> {
    let mut pending = vec![Apply::new(caller, None, Some(target), patch)?];
    loop {
        let frame = pending.last_mut().expect("initial merge patch");
        if let Some((name, value)) = frame.changes.next() {
            match value.kind() {
                doc::NULL => {
                    frame.result.members.shift_remove(&name);
                }
                doc::OBJECT => {
                    let existing = frame.target.as_ref().and_then(|target| {
                        target.native.member(&name).map(|value| target.child(value))
                    });
                    let nested =
                        Apply::new(caller, Some(name), existing, frame.patch.child(value))?;
                    pending.push(nested);
                }
                _ => {
                    frame.result.members.insert(name, value);
                }
            }
        } else {
            let frame = pending.pop().expect("completed merge patch");
            let result = frame.result.finish(caller)?;
            let Some(parent) = pending.last_mut() else {
                return Ok(result);
            };
            parent.result.insert(
                caller,
                templates,
                frame.name.expect("nested member name"),
                result,
            )?;
        }
    }
}

struct Diff {
    name: Option<String>,
    before: View,
    after: View,
    source: IntoIter<String, Json>,
    remaining: IndexMap<String, Option<Json>>,
    result: Output,
}

impl Diff {
    fn new<T>(
        caller: &mut Caller<'_, T>,
        name: Option<String>,
        before: View,
        after: View,
    ) -> Result<Self> {
        let before = before.container(caller)?;
        let after = after.container(caller)?;
        let source = before.native.object_members().into_iter();
        let remaining = after
            .native
            .object_members()
            .into_iter()
            .map(|(name, value)| (name, Some(value)))
            .collect();
        let result = Output {
            members: IndexMap::new(),
            sources: after.cells.into_iter().collect(),
        };
        Ok(Self {
            name,
            before,
            after,
            source,
            remaining,
            result,
        })
    }
}

fn diff<T>(
    caller: &mut Caller<'_, T>,
    templates: &Templates,
    before: View,
    after: View,
    numbers: &PayloadAllocator,
    compare: &NumberComparison,
) -> Result<View> {
    let mut pending = vec![Diff::new(caller, None, before, after)?];
    loop {
        let frame = pending.last_mut().expect("initial merge diff");
        if let Some((name, before)) = frame.source.next() {
            let Some(after) = frame.remaining.get_mut(&name).and_then(Option::take) else {
                frame
                    .result
                    .members
                    .insert(name, Json::Parsed(Value::new_null()));
                continue;
            };
            let before = frame.before.child(before);
            let after = frame.after.child(after);
            if comparison::retained::equal(
                caller,
                before.clone(),
                after.clone(),
                false,
                numbers,
                |caller, before, after| {
                    compare
                        .call(caller, (Some(before), Some(after)))
                        .map(|same| same != 0)
                },
            )? {
                continue;
            }
            if before.native.kind() == doc::OBJECT && after.native.kind() == doc::OBJECT {
                pending.push(Diff::new(caller, Some(name), before, after)?);
            } else {
                frame.result.members.insert(name, after.native);
            }
        } else {
            let mut frame = pending.pop().expect("completed merge diff");
            frame.result.members.extend(
                frame
                    .remaining
                    .into_iter()
                    .filter_map(|(key, value)| value.map(|value| (key, value))),
            );
            let result = frame.result.finish(caller)?;
            let Some(parent) = pending.last_mut() else {
                return Ok(result);
            };
            parent.result.insert(
                caller,
                templates,
                frame.name.expect("nested member name"),
                result,
            )?;
        }
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::JsonMergeRetained.name(),
        |mut caller: Caller<'_, T>,
         left: Handle,
         left_cells: Option<GuestArray>,
         right: Handle,
         right_cells: Option<GuestArray>,
         differences: i32,
         refs: GuestArray,
         compare: Option<Func>| {
            let left = View {
                native: stored(&caller, &left)?.clone(),
                cells: left_cells,
            };
            let right = View {
                native: stored(&caller, &right)?.clone(),
                cells: right_cells,
            };
            let templates = Templates::new(&mut caller, refs)?;
            let result = if differences == 0 {
                apply(&mut caller, &templates, left, right)?
            } else {
                let numbers = Templates::allocator(&mut caller, &refs, 3)?;
                let compare = compare
                    .context("missing merge diff comparison callback")?
                    .typed(&caller)?;
                diff(&mut caller, &templates, left, right, &numbers, &compare)?
            };
            let value = ExternRef::new(&mut caller, unjw_host_wasmtime::document(result.native))?;
            Ok((value, result.cells))
        },
    )?;
    Ok(())
}
