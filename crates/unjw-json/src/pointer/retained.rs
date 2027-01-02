//! Traverse the native pointer path while carrying the currently visible Java references.

use unjw_host_wasmtime::object::RootedGcExt as _;
use unjw::wasm::archive_runtime::{Import, MODULE, document as doc, json_pointer as abi};
use wasmtime::{Caller, EqRef, ExternRef, Linker, Result, Rooted, StructRef, Val, error::Context};

use super::super::{GuestArray, Handle, Json, data, retained, stored};
use super::{Outcome, Pointer, Slot};
use unjw_host_wasmtime::{
    array,
    object::{Payload, PayloadAllocator},
};

type ResultParts = (
    i32,
    Option<Handle>,
    Option<Rooted<EqRef>>,
    Option<GuestArray>,
);

#[derive(Clone)]
pub(crate) struct View {
    pub native: Json,
    pub cells: Option<GuestArray>,
}

impl View {
    pub fn alias<T>(&self, caller: &mut Caller<'_, T>) -> Result<Option<Rooted<EqRef>>> {
        retained::original(caller, &self.native, self.cells.as_ref())
    }

    pub fn child(&self, native: Json) -> Self {
        let cells = if matches!(native, Json::Retained(..)) {
            self.cells
        } else {
            None
        };
        Self { native, cells }
    }

    pub fn container<T>(self, caller: &mut Caller<'_, T>) -> Result<Self> {
        if matches!(self.native.kind(), doc::ARRAY | doc::OBJECT)
            && let Some(original) = self.alias(caller)?
        {
            let wrapper = original
                .rooted_struct(&mut *caller)?
                .context("retained JSON container")?;
            let native = wrapper.payload_field(&mut *caller, 0)?;
            let native = native
                .externref()
                .flatten()
                .context("retained JSON document")?
                .to_rooted(&mut *caller)?;
            let native = stored(&*caller, &native)?.clone();
            let refs = wrapper.payload_field(&mut *caller, 1)?;
            let refs = refs.anyref().context("retained JSON references")?;
            let cells = refs
                .map(|refs| {
                    refs.rooted_array(&mut *caller)?
                        .context("retained JSON reference array")
                })
                .transpose()?;
            Ok(Self { native, cells })
        } else {
            Ok(self)
        }
    }

    fn replace<T>(
        self,
        caller: &mut Caller<'_, T>,
        native: Json,
        incoming: Option<GuestArray>,
    ) -> Result<Self> {
        let cells = retained::project_document(caller, &native, self.cells, incoming)?;
        Ok(Self { native, cells })
    }
}

pub(crate) struct Templates {
    object: PayloadAllocator,
    list: PayloadAllocator,
    cell: PayloadAllocator,
    refs: GuestArray,
}

impl Templates {
    pub fn new<T>(caller: &mut Caller<'_, T>, refs: GuestArray) -> Result<Self> {
        let mut template = |index| Self::allocator(caller, &refs, index);
        Ok(Self {
            object: template(0)?,
            list: template(1)?,
            cell: template(2)?,
            refs,
        })
    }

    pub fn allocator<T>(
        caller: &mut Caller<'_, T>,
        refs: &GuestArray,
        index: u32,
    ) -> Result<PayloadAllocator> {
        let value = refs.get(&mut *caller, index)?;
        let value = value.anyref().flatten().context("missing JSON template")?;
        let value = value
            .rooted_struct(&mut *caller)?
            .context("invalid JSON template")?;
        let ty = value.ty(&*caller)?;
        Ok(PayloadAllocator::new(&mut *caller, ty))
    }

    pub fn wrapper<T>(&self, caller: &mut Caller<'_, T>, view: &View) -> Result<Rooted<StructRef>> {
        let kind = view.native.kind();
        let handle = ExternRef::new(&mut *caller, unjw_host_wasmtime::document(view.native.clone()))?;
        let layout = if kind == doc::OBJECT {
            &self.object
        } else {
            &self.list
        };
        PayloadAllocator::allocate(
            &mut *caller,
            layout,
            &[
                Val::ExternRef(Some(handle.into())),
                Val::AnyRef(view.cells.map(|cells| cells.to_anyref()).map(Into::into)),
            ],
        )
    }

    pub fn reference<T>(
        &self,
        caller: &mut Caller<'_, T>,
        kind: i32,
        original: Rooted<EqRef>,
    ) -> Result<View> {
        let native = retained::marker(kind)?;
        let handle = ExternRef::new(&mut *caller, unjw_host_wasmtime::document(native.clone()))?;
        let cell = PayloadAllocator::allocate(
            &mut *caller,
            &self.cell,
            &[
                Val::ExternRef(Some(handle.into())),
                Val::AnyRef(Some(original.to_anyref().into())),
                Val::ExternRef(None),
            ],
        )?;
        let cells = array(caller, &self.refs, &[Val::AnyRef(Some(cell.to_anyref().into()))])?;
        Ok(View {
            native,
            cells: Some(cells),
        })
    }

    // Keep an existing alias, or create a wrapper for a newly edited container.
    pub fn embed<T>(&self, caller: &mut Caller<'_, T>, view: View) -> Result<View> {
        if view.cells.is_none() || matches!(view.native, Json::Retained(..)) {
            return Ok(view);
        }
        let original = self.wrapper(caller, &view)?.to_eqref();
        self.reference(caller, view.native.kind(), original)
    }
}

fn outcome<T>(caller: &mut Caller<'_, T>, result: Option<Outcome>) -> Result<ResultParts> {
    Ok(match result {
        Some(Outcome::Target) => (abi::TARGET, None, None, None),
        Some(Outcome::Replacement) => (abi::REPLACEMENT, None, None, None),
        Some(Outcome::Contains(found)) => (i32::from(found), None, None, None),
        Some(Outcome::Value(value)) => result_view(
            caller,
            View {
                native: value,
                cells: None,
            },
        )?,
        None => (abi::ERROR, None, None, None),
    })
}

fn result_view<T>(caller: &mut Caller<'_, T>, view: View) -> Result<ResultParts> {
    let kind = view.native.kind();
    let handle = ExternRef::new(caller, unjw_host_wasmtime::document(view.native))?;
    Ok((kind, Some(handle), None, view.cells))
}

type Ancestors<'a> = Vec<(View, Slot<'a>)>;

fn walk<'a, T>(
    caller: &mut Caller<'_, T>,
    pointer: &'a Pointer,
    mut current: View,
    editing: bool,
) -> Result<Option<(View, Slot<'a>, Ancestors<'a>)>> {
    let Some((last, ancestors)) = pointer.0.split_last() else {
        return Ok(None);
    };
    current = current.container(caller)?;
    let mut chain = Vec::new();
    for token in ancestors {
        let Some(slot) = Slot::new(&current.native, token) else {
            return Ok(None);
        };
        let Some(child) = slot.get(&current.native) else {
            return Ok(None);
        };
        let next = current.child(child).container(caller)?;
        if editing {
            chain.push((current, slot));
        }
        current = next;
    }
    let Some(slot) = Slot::new(&current.native, last) else {
        return Ok(None);
    };
    Ok(Some((current, slot, chain)))
}

pub(crate) fn select<T>(
    caller: &mut Caller<'_, T>,
    pointer: &Pointer,
    source: View,
) -> Result<Option<View>> {
    if pointer.0.is_empty() {
        return Ok(Some(source));
    }
    let Some((current, slot, _)) = walk(caller, pointer, source, false)? else {
        return Ok(None);
    };
    Ok(slot.get(&current.native).map(|value| current.child(value)))
}

pub(crate) fn edit<T>(
    caller: &mut Caller<'_, T>,
    pointer: &Pointer,
    source: View,
    operation: i32,
    replacement: Option<View>,
    templates: Option<&Templates>,
) -> Result<Option<View>> {
    if pointer.0.is_empty() && matches!(operation, abi::ADD | abi::REPLACE) {
        return Ok(
            replacement.filter(|value| matches!(value.native.kind(), doc::ARRAY | doc::OBJECT))
        );
    }
    let Some((current, slot, chain)) = walk(caller, pointer, source, true)? else {
        return Ok(None);
    };
    let Some(edit) = super::edit_operation(operation) else {
        return Ok(None);
    };
    let (value, cells) = match replacement {
        Some(value) if value.cells.is_some() && !matches!(value.native, Json::Retained(..)) => {
            let value = templates
                .context("missing JSON templates")?
                .embed(caller, value)?;
            (Some(value.native), value.cells)
        }
        Some(value) => (Some(value.native), value.cells),
        None => (None, None),
    };
    let Some(native) = slot.edit(&current.native, edit, value) else {
        return Ok(None);
    };
    let mut updated = current.replace(caller, native, cells)?;
    for (parent, slot) in chain.into_iter().rev() {
        let child = if updated.cells.is_some() {
            templates
                .context("missing JSON templates")?
                .embed(caller, updated)?
        } else {
            updated
        };
        let Some(native) = slot.edit(&parent.native, doc::JSON_SET, Some(child.native)) else {
            return Ok(None);
        };
        updated = parent.replace(caller, native, child.cells)?;
    }
    Ok(Some(updated))
}

fn apply<T>(
    caller: &mut Caller<'_, T>,
    pointer: &Pointer,
    source: View,
    operation: i32,
    replacement: Option<Json>,
    incoming: Option<GuestArray>,
    templates: Option<GuestArray>,
) -> Result<ResultParts> {
    if pointer.0.is_empty() {
        return outcome(
            caller,
            pointer.apply(&source.native, operation, replacement.as_ref()),
        );
    }
    if operation == abi::CONTAINS {
        let found = walk(caller, pointer, source, false)?
            .map(|(current, slot, _)| Outcome::Contains(slot.get(&current.native).is_some()));
        return outcome(caller, found);
    }
    if operation == abi::GET {
        let Some(value) = select(caller, pointer, source)? else {
            return outcome(caller, None);
        };
        if let Some(original) = value.alias(caller)? {
            return Ok((value.native.kind(), None, Some(original), None));
        }
        return result_view(caller, value);
    }
    let replacement = replacement.map(|native| View {
        native,
        cells: incoming,
    });
    let templates = templates
        .map(|templates| Templates::new(caller, templates))
        .transpose()?;
    match edit(
        caller,
        pointer,
        source,
        operation,
        replacement,
        templates.as_ref(),
    )? {
        Some(view) => result_view(caller, view),
        None => outcome(caller, None),
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::JsonPointerRetainedApply.name(),
        |mut caller: Caller<'_, T>,
         pointer: Handle,
         target: Handle,
         cells: Option<GuestArray>,
         operation: i32,
         replacement: Option<Handle>,
         incoming: Option<GuestArray>,
         templates: Option<GuestArray>| {
            let pointer = data::<Pointer, _>(&caller, &pointer)?;
            let native = stored(&caller, &target)?.clone();
            let replacement = replacement
                .as_ref()
                .map(|value| stored(&caller, value).cloned())
                .transpose()?;
            if cells.is_none() && incoming.is_none() {
                let result = pointer.apply(&native, operation, replacement.as_ref());
                return outcome(&mut caller, result);
            }
            // The path is an owned native list throughout the operation. Guest
            // roots are local to this call and cannot escape into native JSON.
            let pointer = Pointer(pointer.0.clone());
            apply(
                &mut caller,
                &pointer,
                View { native, cells },
                operation,
                replacement,
                incoming,
                templates,
            )
        },
    )?;
    Ok(())
}
