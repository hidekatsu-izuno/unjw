use super::super::{http::units, object::RootedGcExt};
use super::*;
use unicode_bidi::{Level, utf16::ParagraphBidiInfo};
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;
/// Compute logical runs in UTF-16 units. Swing appends a paragraph separator
/// after the last visible character, including in an empty document.
pub(super) fn bidi<T: 'static>(
    mut c: Caller<'_, T>,
    doc: Obj,
    text: Rooted<ArrayRef>,
    direction: Option<Func>,
    array: Option<Func>,
    run: Option<Func>,
) -> Result<Obj> {
    let cb =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing bidi element callback"));
    let direction = cb(direction)?.typed::<(Obj, i32), i32>(&c)?;
    let array = cb(array)?.typed::<(Obj, i32), Obj>(&c)?;
    let run = cb(run)?.typed::<(Obj, i32, i32, i32), Obj>(&c)?;
    let mut data = units(&mut c, &text)?;
    data.push(10);
    let mut spans: Vec<(i32, i32, i32)> = Vec::new();
    let mut start = 0;
    for para in data.split_inclusive(|&v| v == 10) {
        let base = match direction.call(&mut c, (doc, start))? {
            0 => Some(Level::ltr()),
            1 => Some(Level::rtl()),
            _ => None,
        };
        let bidi = ParagraphBidiInfo::new(para, base);
        let levels = bidi.reordered_levels(0..para.len());
        for level in levels {
            let value = level.number() as i32;
            if let Some((_, end, previous)) = spans.last_mut()
                && *previous == value
            {
                *end += 1;
            } else {
                spans.push((start, start + 1, value));
            }
            start += 1;
        }
    }
    let result = array.call(&mut c, (doc, spans.len() as i32))?;
    let items = result
        .ok_or_else(|| wasmtime::Error::msg("missing bidi run array"))?
        .unwrap_rooted_array(&mut c)?;
    for (i, (from, to, level)) in spans.into_iter().enumerate() {
        let value = run.call(&mut c, (doc, from, to, level))?;
        items.set(
            &mut c,
            i as u32,
            wasmtime::Val::AnyRef(value.map(|v| v.to_anyref().into())),
        )?;
    }
    Ok(result)
}
