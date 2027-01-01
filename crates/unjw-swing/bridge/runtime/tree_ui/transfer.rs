use super::super::super::http::{char_array, units};
use super::*;
pub(in super::super) fn transfer<T: 'static>(
    mut c: Caller<'_, T>,
    tree: Object,
    chars: Rooted<ArrayRef>,
    paths: Rooted<ArrayRef>,
    row: Option<Func>,
    label: Option<Func>,
    to_chars: Option<Func>,
) -> Result<(Object, Object)> {
    let f =
        |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing tree transfer callback"));
    let row = f(row)?.typed::<(Object, Object), i32>(&c)?;
    let label = f(label)?.typed::<(Object, Object, i32), Object>(&c)?;
    let to_chars = f(to_chars)?.typed::<Object, Object>(&c)?;
    let mut order = vec![];
    for i in 0..paths.len(&c)? {
        if let Some(item) = paths.get(&mut c, i)?.anyref().flatten() {
            let p = item.rooted_eqref(&mut c)?;
            order.push((row.call(&mut c, (tree, p))?, p));
        }
    }
    let Some(text) =
        unjw_swing::tree_view::ui::transfer::text(order, |p, r| -> Result<Vec<u16>> {
            let Some(s) = label.call(&mut c, (tree, p, r))? else {
                return Ok("null".encode_utf16().collect());
            };
            let a = to_chars
                .call(&mut c, Some(s))?
                .ok_or_else(|| wasmtime::Error::msg("missing tree text"))?
                .unwrap_rooted_array(&mut c)?;
            units(&mut c, &a)
        })?
    else {
        return Ok((None, None));
    };
    let plain = char_array(&mut c, &chars, text.plain.into_iter())?;
    let html = char_array(&mut c, &chars, text.html.into_iter())?;
    Ok((Some(plain.to_eqref()), Some(html.to_eqref())))
}
