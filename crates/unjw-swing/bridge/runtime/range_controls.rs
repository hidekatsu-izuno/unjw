//! Keep both ends of the change relay rooted during guest model changes.
use super::super::object::{Payload, RootedGcExt};
use super::*;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::SwingAdjustment.name(), adjustment::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingRangeModel.name(), replace::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingProgressFraction.name(),
        fraction::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingRangeInitial.name(),
        unjw_swing::controls::range_initial,
    )?;
    Ok(())
}
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing range model callback"))
}
#[allow(clippy::too_many_arguments)]
fn replace<T: 'static>(
    mut caller: Caller<'_, T>,
    widget: Object,
    old: Object,
    new: Object,
    listener: Object,
    bar: i32,
    model_slot: i32,
    listener_slot: i32,
    remove: Option<Func>,
    create: Option<Func>,
    add: Option<Func>,
    extent: Option<Func>,
) -> Result<()> {
    let target = widget
        .ok_or_else(|| wasmtime::Error::msg("missing range widget"))?
        .unwrap_rooted_struct(&mut caller)?;
    if old.is_some() {
        callback(remove)?
            .typed::<(Object, Object), ()>(&caller)?
            .call(&mut caller, (old, listener))?;
    }
    let assign = |caller: &mut Caller<'_, T>, slot: i32, value: Object| {
        target.set_payload_field(
            caller,
            slot as usize,
            Val::AnyRef(value.map(|v| v.to_anyref().into())),
        )
    };
    if bar != 0 {
        assign(&mut caller, listener_slot, None)?;
    }
    assign(&mut caller, model_slot, new)?;
    if new.is_some() {
        let relay = if bar != 0 {
            let relay = callback(create)?
                .typed::<Object, Object>(&caller)?
                .call(&mut caller, widget)?;
            assign(&mut caller, listener_slot, relay)?;
            relay
        } else {
            listener
        };
        callback(add)?
            .typed::<(Object, Object), ()>(&caller)?
            .call(&mut caller, (new, relay))?;
        if bar != 0 {
            callback(extent)?
                .typed::<(Object, i32), ()>(&caller)?
                .call(&mut caller, (new, 0))?;
        }
    }
    Ok(())
}
fn fraction<T: 'static>(
    mut caller: Caller<'_, T>,
    model: Object,
    max: Option<Func>,
    min: Option<Func>,
    value: Option<Func>,
) -> Result<f64> {
    let min = callback(min)?.typed::<Object, i32>(&caller)?;
    let max = callback(max)?
        .typed::<Object, i32>(&caller)?
        .call(&mut caller, model)?;
    let low = min.call(&mut caller, model)?;
    let current = callback(value)?
        .typed::<Object, i32>(&caller)?
        .call(&mut caller, model)?;
    Ok(unjw_swing::controls::progress_fraction(
        max,
        low,
        current,
        min.call(&mut caller, model)?,
    ))
}

/// EventListenerList.getListeners already returns a reverse-order snapshot.
fn adjustment<T: 'static>(
    mut caller: Caller<'_, T>,
    snapshot: Rooted<ArrayRef>,
    event: Object,
    notify: Option<Func>,
) -> Result<()> {
    let notify = callback(notify)?.typed::<(Object, Object), ()>(&caller)?;
    for index in 0..snapshot.len(&caller)? {
        let listener = snapshot
            .get(&mut caller, index)?
            .anyref()
            .flatten()
            .ok_or_else(|| wasmtime::Error::msg("missing AdjustmentListener"))?
            .rooted_eqref(&mut caller)?;
        notify.call(&mut caller, (listener, event))?;
    }
    Ok(())
}
