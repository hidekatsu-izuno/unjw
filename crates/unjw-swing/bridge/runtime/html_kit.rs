use super::super::http::{char_array_from_slice, units};
use super::*;
pub(super) fn content<T: 'static>(
    mut c: Caller<'_, T>,
    input: Rooted<ArrayRef>,
    op: i32,
    state: i32,
) -> Result<(Rooted<ArrayRef>, i32)> {
    let (out, next) = unjw_swing::text::html::flow::accept(&units(&mut c, &input)?, op, state);
    Ok((char_array_from_slice(&mut c, &input, &out)?, next))
}
