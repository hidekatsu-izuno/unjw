use super::super::super::http::{char_array, units};
use super::super::*;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
pub(in super::super) fn text<T: 'static>(
    mut c: Caller<'_, T>,
    ui: Object,
    parent: Object,
    chars: Rooted<ArrayRef>,
    max: i32,
    wrap: i32,
    emit: Option<Func>,
) -> Result<()> {
    let emit = emit
        .ok_or_else(|| wasmtime::Error::msg("missing option pane label callback"))?
        .typed::<(Object, Object, Object, i32, i32), ()>(&c)?;
    let data = units(&mut c, &chars)?;
    unjw_swing::api::option_pane::messages::lines(&data, max, wrap != 0, |kind, line| {
        let out = char_array(&mut c, &chars, line.iter().copied())?;
        emit.call(&mut c, (ui, parent, Some(out.to_eqref()), kind as i32, max))
    })
}
