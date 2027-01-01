//! Split a range only at element boundaries. A single large paragraph
//! stays together even when it exceeds the requested zone size.
use super::super::object::RootedGcExt;
use super::*;
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;
#[allow(clippy::too_many_arguments)]
pub(super) fn split<T: 'static>(
    mut c: Caller<'_, T>,
    owner: Obj,
    elem: Obj,
    mut start: i32,
    end: i32,
    limit: i32,
    index: Option<Func>,
    child: Option<Func>,
    minimum: Option<Func>,
    maximum: Option<Func>,
    alloc: Option<Func>,
    create: Option<Func>,
) -> Result<Obj> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing zone view callback"));
    let index = cb(index)?.typed::<(Obj, i32), i32>(&c)?;
    let child = cb(child)?.typed::<(Obj, i32), Obj>(&c)?;
    let minimum = cb(minimum)?.typed::<Obj, i32>(&c)?;
    let maximum = cb(maximum)?.typed::<Obj, i32>(&c)?;
    let alloc = cb(alloc)?.typed::<(Obj, i32), Obj>(&c)?;
    let create = cb(create)?.typed::<(Obj, i32, i32), Obj>(&c)?;
    let mut ranges = vec![];
    while start < end {
        let target = start.saturating_add(limit.max(0) / 2);
        let i = index.call(&mut c, (elem, target))?;
        let e = child.call(&mut c, (elem, i))?;
        let lo = minimum.call(&mut c, e)?;
        let hi = maximum.call(&mut c, e)?;
        let next = if hi.saturating_sub(start) > limit && lo > start {
            lo
        } else {
            hi
        };
        let stop = if next > start { next.min(end) } else { end };
        ranges.push((start, stop));
        start = stop;
    }
    let result = alloc.call(&mut c, (owner, ranges.len() as i32))?;
    let array = result
        .ok_or_else(|| wasmtime::Error::msg("zone allocation"))?
        .unwrap_rooted_array(&mut c)?;
    for (i, (lo, hi)) in ranges.into_iter().enumerate() {
        let zone = create.call(&mut c, (owner, lo, hi))?;
        array.set(
            &mut c,
            i as u32,
            wasmtime::Val::AnyRef(zone.map(|e| e.to_anyref().into())),
        )?;
    }
    Ok(result)
}
