//! The model, listeners and installed editor are guest objects. Call the
//! application's model through SpinnerModel, including during replacement.
use super::super::super::object::{Payload, RootedGcExt};
use super::*;
use wasmtime::StructRef;
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::SwingWidgetModel.name(), model::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingWidgetEditor.name(), editor::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingWidgetCommit.name(), commit::<T>)?;
    Ok(())
}
fn field<T: 'static>(
    caller: &mut Caller<'_, T>,
    target: Rooted<StructRef>,
    index: i32,
    value: Object,
) -> Result<()> {
    target.set_payload_field(
        caller,
        index as usize,
        Val::AnyRef(value.map(|v| v.to_anyref().into())),
    )
}
#[allow(clippy::too_many_arguments)]
fn model<T: 'static>(
    mut caller: Caller<'_, T>,
    widget: Object,
    old: Object,
    new: Object,
    relay: Object,
    explicit: i32,
    model_slot: i32,
    custom_slot: i32,
    equals: Option<Func>,
    remove: Option<Func>,
    add: Option<Func>,
    create: Option<Func>,
    install: Option<Func>,
) -> Result<()> {
    let target = widget
        .ok_or_else(|| wasmtime::Error::msg("missing spinner"))?
        .unwrap_rooted_struct(&mut caller)?;
    if old.is_some()
        && callback(equals)?
            .typed::<(Object, Object), i32>(&caller)?
            .call(&mut caller, (new, old))?
            != 0
    {
        return Ok(());
    }
    field(&mut caller, target, model_slot, new)?;
    if relay.is_some() {
        if old.is_some() {
            callback(remove)?
                .typed::<(Object, Object), ()>(&caller)?
                .call(&mut caller, (old, relay))?;
        }
        callback(add)?
            .typed::<(Object, Object), ()>(&caller)?
            .call(&mut caller, (new, relay))?;
    }
    if explicit == 0 {
        let editor = callback(create)?
            .typed::<(Object, Object), Object>(&caller)?
            .call(&mut caller, (widget, new))?;
        callback(install)?
            .typed::<(Object, Object), ()>(&caller)?
            .call(&mut caller, (widget, editor))?;
        target.set_payload_field(&mut caller, custom_slot as usize, Val::I32(0))?;
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn editor<T: 'static>(
    mut caller: Caller<'_, T>,
    widget: Object,
    old: Object,
    new: Object,
    standard: i32,
    editor_slot: i32,
    custom_slot: i32,
    equals: Option<Func>,
    dismiss: Option<Func>,
    remove: Option<Func>,
    add: Option<Func>,
) -> Result<()> {
    let target = widget
        .ok_or_else(|| wasmtime::Error::msg("missing spinner"))?
        .unwrap_rooted_struct(&mut caller)?;
    if old.is_some()
        && callback(equals)?
            .typed::<(Object, Object), i32>(&caller)?
            .call(&mut caller, (new, old))?
            != 0
    {
        return Ok(());
    }
    field(&mut caller, target, editor_slot, new)?;
    if standard != 0 {
        callback(dismiss)?
            .typed::<(Object, Object), ()>(&caller)?
            .call(&mut caller, (old, widget))?;
    }
    target.set_payload_field(&mut caller, custom_slot as usize, Val::I32(1))?;
    if old.is_some() {
        callback(remove)?
            .typed::<(Object, Object), ()>(&caller)?
            .call(&mut caller, (widget, old))?;
    }
    callback(add)?
        .typed::<(Object, Object), Object>(&caller)?
        .call(&mut caller, (widget, new))?;
    Ok(())
}
fn commit<T: 'static>(
    mut caller: Caller<'_, T>,
    widget: Object,
    input: Object,
    commit: Option<Func>,
    get: Option<Func>,
    set: Option<Func>,
) -> Result<()> {
    callback(commit)?
        .typed::<Object, ()>(&caller)?
        .call(&mut caller, input)?;
    if widget.is_some() {
        let value = callback(get)?
            .typed::<Object, Object>(&caller)?
            .call(&mut caller, input)?;
        callback(set)?
            .typed::<(Object, Object), ()>(&caller)?
            .call(&mut caller, (widget, value))?;
    }
    Ok(())
}
