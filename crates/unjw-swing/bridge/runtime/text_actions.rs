use super::super::http::units;
use super::*;
pub(super) fn range<T: 'static>(
    mut c: Caller<'_, T>,
    chars: Rooted<ArrayRef>,
    index: i32,
    dot: i32,
    mark: i32,
) -> Result<(i32, i32)> {
    let text = units(&mut c, &chars)?;
    Ok(unjw_swing::api::text_actions::edit::range(
        &text, index, dot, mark,
    ))
}
