use super::super::super::{
    http::{char_array, units},
    object::RootedGcExt,
};
use super::super::*;
use unjw_swing::transfer::basic::{Axis, Text};
use wasmtime::{EqRef, Func, TypedFunc};
pub(super) type Object = Option<Rooted<EqRef>>;
pub(super) fn function(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing text transfer callback"))
}
fn axis<T: 'static>(c: &mut Caller<'_, T>, count: i32, array: Object) -> Result<Axis> {
    if count >= 0 {
        return Ok(Axis::All(count));
    }
    let mut indices = vec![];
    if let Some(array) = array {
        let array = array.unwrap_rooted_array(&mut *c)?;
        for i in 0..array.len(&*c)? {
            indices.push(array.get(&mut *c, i)?.unwrap_i32());
        }
    }
    Ok(Axis::Selected(indices))
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn table<T: 'static>(
    mut c: Caller<'_, T>,
    table: Object,
    chars: Rooted<ArrayRef>,
    rows: Object,
    cols: Object,
    row_count: i32,
    col_count: i32,
    value: Option<Func>,
    string: Option<Func>,
    to_chars: Option<Func>,
) -> Result<(Object, Object)> {
    let value = function(value)?.typed::<(Object, i32, i32), Object>(&c)?;
    let string = function(string)?.typed::<Object, Object>(&c)?;
    let to_chars = function(to_chars)?.typed::<Object, Object>(&c)?;
    let rows = axis(&mut c, row_count, rows)?;
    let cols = axis(&mut c, col_count, cols)?;
    let text = Text::table(rows, cols, |r, k| -> Result<Vec<u16>> {
        let object = value.call(&mut c, (table, r, k))?;
        render(&mut c, object, &string, &to_chars)
    })?;
    output(&mut c, &chars, text)
}

pub(super) fn render<T: 'static>(
    c: &mut Caller<'_, T>,
    object: Object,
    string: &TypedFunc<Object, Object>,
    to_chars: &TypedFunc<Object, Object>,
) -> Result<Vec<u16>> {
    if object.is_none() {
        return Ok(vec![]);
    }
    let Some(s) = string.call(&mut *c, object)? else {
        return Ok("null".encode_utf16().collect());
    };
    let a = to_chars
        .call(&mut *c, Some(s))?
        .ok_or_else(|| wasmtime::Error::msg("missing transfer character array"))?
        .unwrap_rooted_array(&mut *c)?;
    units(c, &a)
}
pub(super) fn output<T: 'static>(
    c: &mut Caller<'_, T>,
    chars: &Rooted<ArrayRef>,
    text: Option<Text>,
) -> Result<(Object, Object)> {
    let Some(text) = text else {
        return Ok((None, None));
    };
    let plain = char_array(&mut *c, chars, text.plain.into_iter())?;
    let html = char_array(&mut *c, chars, text.html.into_iter())?;
    Ok((Some(plain.to_eqref()), Some(html.to_eqref())))
}
