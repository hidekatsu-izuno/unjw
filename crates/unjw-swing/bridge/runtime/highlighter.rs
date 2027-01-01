//! Painter callbacks run in insertion order for ordinary highlights, and
//! in reverse order with range clipping for layered highlights.
use super::*;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
#[allow(clippy::too_many_arguments)]
pub(super) fn paint<T: 'static>(
    mut c: Caller<'_, T>,
    items: Object,
    g: Object,
    lo: i32,
    hi: i32,
    bounds: Object,
    editor: Object,
    view: Object,
    layered: i32,
    count: Option<Func>,
    at: Option<Func>,
    query: Option<Func>,
    draw: Option<Func>,
) -> Result<()> {
    let req = |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing highlight callback"));
    let count = req(count)?.typed::<Object, i32>(&c)?;
    let at = req(at)?.typed::<(Object, i32), Object>(&c)?;
    let query = req(query)?.typed::<(Object, i32), i32>(&c)?;
    let draw = req(draw)?.typed::<(Object, Object, i32, i32, Object, Object, Object), ()>(&c)?;
    let n = count.call(&mut c, items)?;
    for index in 0..n {
        let i = if layered != 0 { n - index - 1 } else { index };
        let tag = at.call(&mut c, (items, i))?;
        if query.call(&mut c, (tag, 2))? != layered {
            continue;
        }
        let mut start = query.call(&mut c, (tag, 0))?;
        let mut end = query.call(&mut c, (tag, 1))?;
        if layered != 0 {
            if !((lo < start && hi > start) || (lo >= start && lo < end)) {
                continue;
            }
            start = start.max(lo);
            end = end.min(hi);
        }
        draw.call(&mut c, (tag, g, start, end, bounds, editor, view))?;
    }
    Ok(())
}
