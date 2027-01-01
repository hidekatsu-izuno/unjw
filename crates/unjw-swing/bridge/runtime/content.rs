use super::super::http::{char_array_from_slice, units};
use super::*;
use unjw_swing::text::content::guest;

#[allow(clippy::too_many_arguments)]
pub(super) fn change<T: 'static>(
    mut caller: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    start: i32,
    end: i32,
    offset: i32,
    remove: i32,
    insert: Rooted<ArrayRef>,
    kind: i32,
) -> Result<(Rooted<ArrayRef>, i32, i32)> {
    let data = units(&mut caller, &array)?;
    let capacity = data.len();
    let incoming = units(&mut caller, &insert)?;
    let Some((data, start, end)) = guest::change(
        data,
        start as usize,
        end as usize,
        offset as usize,
        remove as usize,
        &incoming,
        kind,
    ) else {
        return Ok((array, -1, -1));
    };
    let result = if capacity == data.len() {
        array.copy_i16_range_from_slice(&mut caller, 0, &data)?;
        array
    } else {
        let next = char_array_from_slice(&mut caller, &array, &data)?;
        if kind != guest::FLAT {
            array.copy_i16_range_from_slice(&mut caller, 0, &vec![0; capacity])?;
        }
        next
    };
    Ok((result, start as i32, end as i32))
}
