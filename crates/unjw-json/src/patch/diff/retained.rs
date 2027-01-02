//! Generate patch operations without discarding the target's Java values.

use std::{cmp::Ordering, sync::Arc};

use unjw::wasm::archive_runtime::{Import, MODULE, document as doc};
use wasmtime::{
    Caller, ExternRef, Func, Linker, Result, Rooted, StructRef, TypedFunc, error::Context,
};

use super::{member, operation};
use unjw_host_wasmtime::object::{Payload, PayloadAllocator};
use crate::{
    GuestArray, Handle, Json, comparison,
    pointer::retained::{Templates, View},
    retained, stored,
};

use unjw_host_wasmtime::GuestRef;
type NumberComparison = TypedFunc<(GuestRef, GuestRef), i32>;

struct Equality {
    numbers: PayloadAllocator,
    compare: NumberComparison,
}

impl Equality {
    fn equal<T>(&self, caller: &mut Caller<'_, T>, left: &View, right: &View) -> Result<bool> {
        comparison::retained::equal(
            caller,
            left.clone(),
            right.clone(),
            false,
            &self.numbers,
            |caller, left, right| {
                self.compare
                    .call(caller, (Some(left), Some(right)))
                    .map(|same| same != 0)
            },
        )
    }
}

enum Step {
    Compare(String, View, View),
    Emit(&'static str, String, Option<View>),
}

fn generate<T>(
    caller: &mut Caller<'_, T>,
    templates: &Templates,
    equality: &Equality,
    source: View,
    target: View,
) -> Result<View> {
    let mut operations = Vec::new();
    let mut sources = Vec::new();
    let mut pending = vec![Step::Compare(String::new(), source, target)];
    while let Some(step) = pending.pop() {
        let (op, path, value) = match step {
            Step::Emit(op, path, value) => (op, path, value),
            Step::Compare(path, before, after) => {
                if equality.equal(caller, &before, &after)? {
                    continue;
                }
                match (before.native.kind(), after.native.kind()) {
                    (doc::OBJECT, doc::OBJECT) => {
                        let before = before.container(caller)?;
                        let after = after.container(caller)?;
                        pending.extend(object(&path, &before, &after).into_iter().rev());
                        continue;
                    }
                    (doc::ARRAY, doc::ARRAY) => {
                        let before = before.container(caller)?;
                        let after = after.container(caller)?;
                        pending.extend(
                            array(caller, equality, &path, &before, &after)?
                                .into_iter()
                                .rev(),
                        );
                        continue;
                    }
                    _ => ("replace", path, Some(after)),
                }
            }
        };
        let (value, cells) = match value {
            Some(value) => (Some(value.native), value.cells),
            None => (None, None),
        };
        let native = operation(op, &path, value);
        let cells = retained::project_document(caller, &native, None, cells)?;
        let entry = templates.embed(caller, View { native, cells })?;
        operations.push(entry.native);
        sources.extend(entry.cells);
    }
    let native = Json::Array(Arc::new(operations));
    let cells = retained::project_sources(caller, &native, sources)?;
    Ok(View { native, cells })
}

fn object(path: &str, before: &View, after: &View) -> Vec<Step> {
    let source = before.native.object_members();
    let target = after.native.object_members();
    let mut steps = Vec::new();
    for (name, old) in &source {
        let path = member(path, name);
        steps.push(match target.get(name) {
            Some(new) => Step::Compare(path, before.child(old.clone()), after.child(new.clone())),
            None => Step::Emit("remove", path, None),
        });
    }
    for (name, new) in target {
        if !source.contains_key(&name) {
            steps.push(Step::Emit(
                "add",
                member(path, &name),
                Some(after.child(new)),
            ));
        }
    }
    steps
}

#[derive(Clone, Copy)]
enum Alignment {
    Equal,
    Add,
    Remove,
    Compare,
}

fn items(view: &View) -> Vec<View> {
    (0..view.native.size())
        .map(|index| view.child(view.native.item(index).expect("JSON array item")))
        .collect()
}

fn array<T>(
    caller: &mut Caller<'_, T>,
    equality: &Equality,
    path: &str,
    before: &View,
    after: &View,
) -> Result<Vec<Step>> {
    let before = items(before);
    let after = items(after);
    let columns = after.len();
    let capacity = before
        .len()
        .checked_mul(columns)
        .context("JSON array diff is too large")?;
    let mut alignments = Vec::new();
    alignments
        .try_reserve_exact(capacity)
        .context("JSON array diff is too large")?;
    // Retain the alignment decisions and just two rows of subsequence lengths.
    let mut previous = vec![0usize; columns + 1];
    let mut row = vec![0usize; columns + 1];
    for old in &before {
        for (column, new) in after.iter().enumerate() {
            let left = row[column];
            let up = previous[column + 1];
            let alignment = if equality.equal(caller, old, new)? {
                row[column + 1] = previous[column] + 1;
                Alignment::Equal
            } else {
                row[column + 1] = left.max(up);
                match left.cmp(&up) {
                    Ordering::Greater => Alignment::Add,
                    Ordering::Less => Alignment::Remove,
                    Ordering::Equal => Alignment::Compare,
                }
            };
            alignments.push(alignment);
        }
        std::mem::swap(&mut previous, &mut row);
    }

    let (mut left, mut right) = (before.len(), after.len());
    let mut steps = Vec::new();
    let mut additions = Vec::new();
    // Removals and recursive comparisons run while walking backwards. Adds run
    // when unwinding that walk, once their target indices are valid.
    while left != 0 || right != 0 {
        let alignment = match (left, right) {
            (0, _) => Alignment::Add,
            (_, 0) => Alignment::Remove,
            _ => alignments[(left - 1) * columns + right - 1],
        };
        match alignment {
            Alignment::Equal => {
                left -= 1;
                right -= 1;
            }
            Alignment::Add => {
                right -= 1;
                additions.push(Step::Emit(
                    "add",
                    format!("{path}/{right}"),
                    Some(after[right].clone()),
                ));
            }
            Alignment::Remove => {
                left -= 1;
                steps.push(Step::Emit("remove", format!("{path}/{left}"), None));
            }
            Alignment::Compare => {
                left -= 1;
                right -= 1;
                steps.push(Step::Compare(
                    format!("{path}/{left}"),
                    before[left].clone(),
                    after[right].clone(),
                ));
            }
        }
    }
    steps.extend(additions.into_iter().rev());
    Ok(steps)
}

fn view<T>(
    caller: &mut Caller<'_, T>,
    templates: &Templates,
    wrapper: Rooted<StructRef>,
) -> Result<View> {
    let value = wrapper.payload_field(&mut *caller, 0)?;
    let value = value
        .externref()
        .flatten()
        .context("missing JSON diff document")?
        .to_rooted(&mut *caller)?;
    let kind = stored(&*caller, &value)?.kind();
    templates.reference(caller, kind, wrapper.to_eqref())
}

pub(in crate::patch) fn link<T: 'static>(
    linker: &mut Linker<T>,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::JsonPatchDiffRetained.name(),
        |mut caller: Caller<'_, T>,
         source: Rooted<StructRef>,
         target: Rooted<StructRef>,
         refs: GuestArray,
         compare: Option<Func>|
         -> Result<(Handle, Option<GuestArray>)> {
            let templates = Templates::new(&mut caller, refs)?;
            let equality = Equality {
                numbers: Templates::allocator(&mut caller, &refs, 3)?,
                compare: compare
                    .context("missing JSON diff comparison callback")?
                    .typed(&caller)?,
            };
            let source = view(&mut caller, &templates, source)?;
            let target = view(&mut caller, &templates, target)?;
            let result = generate(&mut caller, &templates, &equality, source, target)?;
            let handle = ExternRef::new(&mut caller, unjw_host_wasmtime::document(result.native))?;
            Ok((handle, result.cells))
        },
    )?;
    Ok(())
}
