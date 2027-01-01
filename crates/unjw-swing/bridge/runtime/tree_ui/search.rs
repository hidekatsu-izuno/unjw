use super::super::super::http::{char_array, units};
use super::*;
use unjw_swing::tree_view::ui::search;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing tree search callback"))
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn find<T: 'static>(
    mut c: Caller<'_, T>,
    tree: Object,
    prefix: Object,
    start: i32,
    count: i32,
    forward: i32,
    path: Option<Func>,
    text: Option<Func>,
    upper: Option<Func>,
    starts: Option<Func>,
) -> Result<Object> {
    let path = callback(path)?.typed::<(Object, i32), Object>(&c)?;
    let text = callback(text)?.typed::<(Object, Object, i32), Object>(&c)?;
    let upper = callback(upper)?.typed::<Object, Object>(&c)?;
    let starts = callback(starts)?.typed::<(Object, Object), i32>(&c)?;
    let prefix = upper.call(&mut c, prefix)?;
    search::find(count, start, forward != 0, |i| {
        let p = path.call(&mut c, (tree, i))?;
        let s = text.call(&mut c, (tree, p, i))?;
        let s = upper.call(&mut c, s)?;
        Ok(if starts.call(&mut c, (s, prefix))? != 0 {
            p
        } else {
            None
        })
    })
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn prefix<T: 'static>(
    mut c: Caller<'_, T>,
    typed: Object,
    prefix: Object,
    chars: Rooted<ArrayRef>,
    key: i32,
    elapsed: i64,
    threshold: i64,
    lead: i32,
    count: i32,
    to_chars: Option<Func>,
    from_chars: Option<Func>,
) -> Result<(Object, Object, i32, i32)> {
    let to = callback(to_chars)?.typed::<Object, Object>(&c)?;
    let from = callback(from_chars)?.typed::<Object, Object>(&c)?;
    let mut read = |s: Object| -> Result<Vec<u16>> {
        if s.is_none() {
            return Ok(vec![]);
        }
        let arr = to
            .call(&mut c, s)?
            .ok_or_else(|| wasmtime::Error::msg("missing tree prefix"))?
            .unwrap_rooted_array(&mut c)?;
        units(&mut c, &arr)
    };
    let search = search::advance(
        read(typed)?,
        read(prefix)?,
        key as u16,
        elapsed,
        threshold,
        lead,
        count,
    );
    let mut string = |s: Vec<u16>| -> Result<Object> {
        let a = char_array(&mut c, &chars, s.into_iter())?;
        from.call(&mut c, Some(a.to_eqref()))
    };
    Ok((
        string(search.typed)?,
        string(search.prefix)?,
        search.start,
        i32::from(search.retry),
    ))
}
