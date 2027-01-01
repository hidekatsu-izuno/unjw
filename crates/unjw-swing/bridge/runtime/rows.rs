//! Java models and comparator instances stay in the active Wasmtime store.
//! Keep temporary values rooted for one comparison only.
use super::*;
use unjw_swing::{MergeCursor, RowComparisons, table_view::SortOrder};
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing row sorter callback"))
}
#[allow(clippy::too_many_arguments)]
pub(super) fn sort<T: 'static>(
    mut c: Caller<'_, T>,
    sorter: Object,
    wrapper: Object,
    keys: Object,
    entry: Object,
    sample: Rooted<ArrayRef>,
    row_count: i32,
    column_count: i32,
    size: Option<Func>,
    key_at: Option<Func>,
    column: Option<Func>,
    order: Option<Func>,
    use_text: Option<Func>,
    comparator: Option<Func>,
    include: Option<Func>,
    text: Option<Func>,
    raw: Option<Func>,
    compare: Option<Func>,
) -> Result<(Object, Object)> {
    if row_count < 0 || column_count < 0 {
        wasmtime::bail!("negative Swing table dimensions");
    }
    let size = callback(size)?.typed::<Object, i32>(&c)?;
    let key_at = callback(key_at)?.typed::<(Object, i32), Object>(&c)?;
    let column = callback(column)?.typed::<Object, i32>(&c)?;
    let order = callback(order)?.typed::<(Object, Object), i32>(&c)?;
    let use_text = callback(use_text)?.typed::<(Object, i32), i32>(&c)?;
    let comparator = callback(comparator)?.typed::<(Object, i32), Object>(&c)?;
    let include = callback(include)?.typed::<(Object, i32), i32>(&c)?;
    let text = callback(text)?.typed::<(Object, i32, i32), Object>(&c)?;
    let raw = callback(raw)?.typed::<(Object, i32, i32), Object>(&c)?;
    let compare = callback(compare)?.typed::<(Object, Object, Object), i32>(&c)?;
    let key_count = size.call(&mut c, keys)?;
    let policy = RowComparisons::prepare(
        &mut c,
        column_count,
        key_count,
        |c, i| Ok::<_, wasmtime::Error>(use_text.call(c, (sorter, i))? != 0),
        |c, i| {
            let key = key_at.call(&mut *c, (keys, i))?;
            let index = column.call(&mut *c, key)?;
            let direction = match order.call(&mut *c, (sorter, key))? {
                0 => SortOrder::Ascending,
                1 => SortOrder::Descending,
                _ => SortOrder::Unsorted,
            };
            Ok((index, direction))
        },
        |c, i| comparator.call(&mut *c, (sorter, i)),
    )?;
    if entry.is_none() && policy.is_unsorted() {
        return Ok((None, None));
    }

    // Use the inverse array for the initial inclusion pass. It is reused as
    // merge scratch and finally populated with the inverse mapping.
    let ty = sample.ty(&c)?;
    let pre = ArrayRefPre::new(&mut c, ty);
    let inverse = ArrayRef::new(&mut c, &pre, &Val::I32(0), row_count as u32)?;
    let mut n = 0u32;
    for row in 0..row_count {
        if entry.is_none() || include.call(&mut c, (entry, row))? != 0 {
            inverse.set(&mut c, n, Val::I32(row))?;
            n += 1;
        }
    }
    let view = ArrayRef::new(&mut c, &pre, &Val::I32(0), n)?;
    for i in 0..n {
        let value = inverse.get(&mut c, i)?;
        view.set(&mut c, i, value)?;
    }
    let mut cursor = MergeCursor::default();
    let mut result = 0;
    loop {
        let mut rows = GuestRows {
            caller: &mut c,
            arrays: [view, inverse],
            lengths: [n as usize, row_count as usize],
        };
        let Some((a, b)) = cursor.advance(&mut rows, result)? else {
            break;
        };
        let scope = std::cell::RefCell::new(wasmtime::RootScope::new(&mut c));
        result = policy.compare(
            a,
            b,
            |i, as_text| {
                let get = if as_text { &text } else { &raw };
                let mut scope = scope.borrow_mut();
                let x = get.call(&mut *scope, (wrapper, a, i))?;
                let y = get.call(&mut *scope, (wrapper, b, i))?;
                Ok::<_, wasmtime::Error>((x, y))
            },
            |cmp, x, y| compare.call(&mut *scope.borrow_mut(), (*cmp, Some(x), Some(y))),
        )?;
    }
    Ok((Some(view.to_eqref()), Some(inverse.to_eqref())))
}
