use super::*;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing view callback"))
}
pub(super) fn example<T: 'static>(
    mut c: Caller<'_, T>,
    chars: Rooted<ArrayRef>,
    string: Option<Func>,
    node: Option<Func>,
    add: Option<Func>,
) -> Result<Object> {
    let string = callback(string)?.typed::<Object, Object>(&c)?;
    let node = callback(node)?.typed::<Object, Object>(&c)?;
    let add = callback(add)?.typed::<(Object, Object), ()>(&c)?;
    unjw_swing::tree_view::example_tree(|parent, name| {
        let units = super::super::http::char_array(&mut c, &chars, name.encode_utf16())?;
        let text = string.call(&mut c, Some(units.to_eqref()))?;
        let child = node.call(&mut c, text)?;
        if let Some(parent) = parent {
            add.call(&mut c, (parent, child))?;
        }
        Ok(child)
    })
}
#[allow(clippy::too_many_arguments)]
pub(super) fn columns<T: 'static>(
    c: Caller<'_, T>,
    model: Object,
    columns: Object,
    size: Option<Func>,
    at: Option<Func>,
    remove: Option<Func>,
    count: Option<Func>,
    name: Option<Func>,
    new: Option<Func>,
    header: Option<Func>,
    add: Option<Func>,
) -> Result<()> {
    let size = callback(size)?.typed::<Object, i32>(&c)?;
    let at = callback(at)?.typed::<(Object, i32), Object>(&c)?;
    let remove = callback(remove)?.typed::<(Object, Object), ()>(&c)?;
    let count = callback(count)?.typed::<Object, i32>(&c)?;
    let name = callback(name)?.typed::<(Object, i32), Object>(&c)?;
    let new = callback(new)?.typed::<i32, Object>(&c)?;
    let header = callback(header)?.typed::<(Object, Object), ()>(&c)?;
    let add = callback(add)?.typed::<(Object, Object), ()>(&c)?;
    let c = std::cell::RefCell::new(c);
    unjw_swing::table_view::rebuild_columns(
        || {
            let mut c = c.borrow_mut();
            if size.call(&mut *c, columns)? == 0 {
                return Ok(false);
            }
            let column = at.call(&mut *c, (columns, 0))?;
            remove.call(&mut *c, (columns, column))?;
            Ok(true)
        },
        || count.call(&mut *c.borrow_mut(), model),
        |index| {
            let mut c = c.borrow_mut();
            let column = new.call(&mut *c, index)?;
            let title = name.call(&mut *c, (model, index))?;
            header.call(&mut *c, (column, title))?;
            add.call(&mut *c, (columns, column))
        },
    )
}
