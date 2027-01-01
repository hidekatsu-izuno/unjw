use super::*;
use unjw_swing::text::view::operations;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
fn required(v: Option<Func>) -> Result<Func> {
    v.ok_or_else(|| wasmtime::Error::msg("missing text view callback"))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn forward<T: 'static>(
    mut c: Caller<'_, T>,
    view: Object,
    event: Object,
    allocation: Object,
    factory: Object,
    first: i32,
    last: i32,
    start: i32,
    count: i32,
    child: Option<Func>,
    bounds: Option<Func>,
    update: Option<Func>,
) -> Result<()> {
    let child = required(child)?.typed::<(Object, i32), Object>(&c)?;
    let bounds = required(bounds)?.typed::<(Object, i32, Object), Object>(&c)?;
    let update = required(update)?.typed::<(Object, Object, Object, Object, Object), ()>(&c)?;
    for i in operations::affected(first, last, start..start.saturating_add(count)) {
        let v = child.call(&mut c, (view, i))?;
        if v.is_some() {
            let a = bounds.call(&mut c, (view, i, allocation))?;
            update.call(&mut c, (view, v, event, a, factory))?;
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn vertical<T: 'static>(
    mut c: Caller<'_, T>,
    target: Object,
    offset: i32,
    length: i32,
    above: i32,
    magic: i32,
    x: i32,
    model: Option<Func>,
    get_x: Option<Func>,
    get_y: Option<Func>,
) -> Result<i32> {
    let model = required(model)?.typed::<(Object, i32), Object>(&c)?;
    let get_x = required(get_x)?.typed::<Object, f64>(&c)?;
    let get_y = required(get_y)?.typed::<Object, f64>(&c)?;
    operations::vertical(offset, length, above != 0, (magic != 0).then_some(x), |i| {
        let bounds = model.call(&mut c, (target, i))?;
        if bounds.is_none() {
            return Ok(None);
        }
        Ok(Some((
            get_x.call(&mut c, bounds)? as i32,
            get_y.call(&mut c, bounds)? as i32,
        )))
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn span<T: 'static>(
    mut c: Caller<'_, T>,
    chars: Rooted<ArrayRef>,
    metrics: Object,
    expander: Object,
    offset: i32,
    mode: i32,
    x: f32,
    width: f32,
    measure: Option<Func>,
    tab: Option<Func>,
) -> Result<(f32, i32)> {
    let text = super::super::http::units(&mut c, &chars)?;
    let measure = required(measure)?.typed::<(Object, Object, i32, i32), i32>(&c)?;
    let tab = required(tab)?.typed::<(Object, f32, i32), f32>(&c)?;
    let c = std::cell::RefCell::new(c);
    let (advance, position) = operations::span(
        &text,
        offset,
        x,
        (mode != 0).then_some(width),
        mode == 2,
        |from, len| {
            measure.call(
                &mut *c.borrow_mut(),
                (metrics, Some(chars.to_eqref()), from, len),
            )
        },
        |x, i| {
            if expander.is_some() {
                tab.call(&mut *c.borrow_mut(), (expander, x, i))
            } else {
                Ok(x)
            }
        },
    )?;
    if mode == 3 {
        let fit = position.wrapping_sub(offset) as usize;
        return Ok((
            advance,
            offset.wrapping_add(operations::word_break(&text, fit) as i32),
        ));
    }
    Ok((advance, position))
}
