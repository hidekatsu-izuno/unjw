//! Calendar is supplied by the running VM so changes of time zone and
//! calendar locale are observed when asking for the next or previous date.
use super::*;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::SwingSpinnerDate.name(), step::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingSpinnerCalendarField.name(),
        |field: i32| i32::from(unjw_swing::spinner::valid_calendar_field(field)),
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn step<T: 'static>(
    mut caller: Caller<'_, T>,
    value: Object,
    start: Object,
    end: Object,
    field: i32,
    direction: i32,
    instance: Option<Func>,
    read: Option<Func>,
    write: Option<Func>,
    add: Option<Func>,
    compare: Option<Func>,
) -> Result<Object> {
    let create = callback(instance)?.typed::<(), Object>(&caller)?;
    let read = callback(read)?.typed::<Object, Object>(&caller)?;
    let write = callback(write)?.typed::<(Object, Object), ()>(&caller)?;
    let add = callback(add)?.typed::<(Object, i32, i32), ()>(&caller)?;
    let compare = callback(compare)?.typed::<(Object, Object), i32>(&caller)?;
    let temporary = create.call(&mut caller, ())?;
    let original = read.call(&mut caller, value)?;
    write.call(&mut caller, (temporary, original))?;
    add.call(&mut caller, (temporary, field, direction))?;
    let date = read.call(&mut caller, temporary)?;
    let forward = direction > 0;
    let limit = if forward { end } else { start };
    if let Some(bound) = limit {
        let ordering = compare.call(&mut caller, (Some(bound), date))?;
        if !unjw_swing::spinner::date_in_direction(ordering, forward) {
            return Ok(None);
        }
    }
    Ok(date)
}
