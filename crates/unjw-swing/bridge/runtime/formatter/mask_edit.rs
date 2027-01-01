use super::super::super::http::{char_array, units};
use super::*;
use unjw_swing::text::formatter::{AbstractFormatter, MaskFormatter};

#[allow(clippy::too_many_arguments)]
pub(super) fn apply<T: 'static>(
    mut caller: Caller<'_, T>,
    current: Rooted<ArrayRef>,
    input: Rooted<ArrayRef>,
    mask: Option<Rooted<ArrayRef>>,
    valid: Option<Rooted<ArrayRef>>,
    invalid: Option<Rooted<ArrayRef>>,
    placeholder: Option<Rooted<ArrayRef>>,
    fill: i32,
    flags: i32,
    offset: i32,
    count: i32,
) -> Result<(Rooted<ArrayRef>, i32)> {
    let text = units(&mut caller, &current)?;
    let input = units(&mut caller, &input)?;
    let mut read =
        |value: Option<Rooted<ArrayRef>>| value.map(|array| units(&mut caller, &array)).transpose();
    let mut formatter = MaskFormatter::new(&read(mask)?.unwrap_or_default());
    formatter.valid_characters = read(valid)?;
    formatter.invalid_characters = read(invalid)?;
    formatter.placeholder = read(placeholder)?.unwrap_or_default();
    formatter.placeholder_character = fill as u16;
    formatter.base.overwrite_mode = flags & 1 != 0;
    let start = if flags & 2 != 0 && count == 1 && input.is_empty() {
        formatter.backspace_offset(offset.max(0) as usize)
    } else {
        offset.max(0) as usize
    };
    let end = start.saturating_add(count.max(0) as usize);
    match formatter.filter_edit(&text, start..end, &input) {
        Ok(edit) => Ok((
            char_array(&mut caller, &current, edit.text)?,
            edit.caret as i32,
        )),
        Err(_) => Ok((current, -1)),
    }
}
