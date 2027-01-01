use super::super::http::{char_array, units};
use super::*;
use unjw_swing::api::html_writer;
pub(super) fn line<T: 'static>(
    mut c: Caller<'_, T>,
    input: Rooted<ArrayRef>,
    start: i32,
    count: i32,
    current: i32,
    max: i32,
    wrap: i32,
) -> Result<(i32, i32, i32)> {
    let data = units(&mut c, &input)?;
    let slice = data
        .get(start as usize..start.saturating_add(count) as usize)
        .ok_or_else(|| wasmtime::Error::msg("writer line range"))?;
    Ok(html_writer::line(slice, current, max, wrap != 0))
}
pub(super) fn entities<T: 'static>(
    mut c: Caller<'_, T>,
    input: Rooted<ArrayRef>,
    start: i32,
    count: i32,
) -> Result<Rooted<ArrayRef>> {
    let data = units(&mut c, &input)?;
    let slice = data
        .get(start as usize..start.saturating_add(count) as usize)
        .ok_or_else(|| wasmtime::Error::msg("writer entity range"))?;
    char_array(&mut c, &input, html_writer::entities(slice).into_iter())
}
