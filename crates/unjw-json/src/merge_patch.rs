//! RFC 7396 merging and ordered JSON-P merge diffs.

mod retained;

use std::sync::Arc;

use indexmap::{IndexMap, map::IntoIter};
use unjw::wasm::archive_runtime::{Import, MODULE, document as doc};
use sonic_rs::Value;
use wasmtime::{Caller, ExternRef, Linker, Result};

use super::{Handle, Json, comparison, stored};

struct Apply {
    name: Option<String>,
    changes: IntoIter<String, Json>,
    result: IndexMap<String, Json>,
}

impl Apply {
    fn new(name: Option<String>, target: Option<&Json>, patch: &Json) -> Self {
        Self {
            name,
            changes: patch.object_members().into_iter(),
            result: target.map(Json::object_members).unwrap_or_default(),
        }
    }
}

fn apply(target: &Json, patch: &Json) -> Json {
    let mut pending = vec![Apply::new(None, Some(target), patch)];
    loop {
        let frame = pending.last_mut().expect("initial merge patch");
        if let Some((name, value)) = frame.changes.next() {
            match value.kind() {
                doc::NULL => {
                    frame.result.shift_remove(&name);
                }
                doc::OBJECT => {
                    let existing = frame.result.get(&name);
                    let nested = Apply::new(Some(name), existing, &value);
                    pending.push(nested);
                }
                _ => {
                    frame.result.insert(name, value);
                }
            }
        } else {
            let frame = pending.pop().expect("completed merge patch");
            let result = Json::Object(Arc::new(frame.result));
            let Some(parent) = pending.last_mut() else {
                return result;
            };
            parent
                .result
                .insert(frame.name.expect("nested member name"), result);
        }
    }
}

struct Diff {
    name: Option<String>,
    source: IntoIter<String, Json>,
    target: IndexMap<String, Option<Json>>,
    result: IndexMap<String, Json>,
}

impl Diff {
    fn new(name: Option<String>, source: &Json, target: &Json) -> Self {
        Self {
            name,
            source: source.object_members().into_iter(),
            target: target
                .object_members()
                .into_iter()
                .map(|(key, value)| (key, Some(value)))
                .collect(),
            result: IndexMap::new(),
        }
    }
}

fn diff(source: &Json, target: &Json) -> Json {
    let mut pending = vec![Diff::new(None, source, target)];
    loop {
        let frame = pending.last_mut().expect("initial merge diff");
        if let Some((name, before)) = frame.source.next() {
            let Some(after) = frame.target.get_mut(&name).and_then(Option::take) else {
                frame.result.insert(name, Json::Parsed(Value::new_null()));
                continue;
            };
            if before.kind() == doc::OBJECT && after.kind() == doc::OBJECT {
                pending.push(Diff::new(Some(name), &before, &after));
            } else if !comparison::equal(&before, &after, false) {
                frame.result.insert(name, after);
            }
        } else {
            let mut frame = pending.pop().expect("completed merge diff");
            frame.result.extend(
                frame
                    .target
                    .into_iter()
                    .filter_map(|(key, value)| value.map(|value| (key, value))),
            );
            let Some(parent) = pending.last_mut() else {
                return Json::Object(Arc::new(frame.result));
            };
            if !frame.result.is_empty() {
                parent.result.insert(
                    frame.name.expect("nested member name"),
                    Json::Object(Arc::new(frame.result)),
                );
            }
        }
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    retained::link(linker)?;
    linker.func_wrap(
        MODULE,
        Import::JsonMerge.name(),
        |mut caller: Caller<'_, T>, left: Handle, right: Handle, differences: i32| {
            let left = stored(&caller, &left)?;
            let right = stored(&caller, &right)?;
            let value = if differences == 0 {
                apply(left, right)
            } else {
                diff(left, right)
            };
            ExternRef::new(&mut caller, unjw_host_wasmtime::document(value))
        },
    )?;
    Ok(())
}
