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
    table: Object,
    model: Object,
    columns: Object,
    size: Option<Func>,
    at: Option<Func>,
    remove: Option<Func>,
    count: Option<Func>,
    new: Option<Func>,
    add: Option<Func>,
) -> Result<()> {
    let size = callback(size)?.typed::<Object, i32>(&c)?;
    let at = callback(at)?.typed::<(Object, i32), Object>(&c)?;
    let remove = callback(remove)?.typed::<(Object, Object), ()>(&c)?;
    let count = callback(count)?.typed::<Object, i32>(&c)?;
    let new = callback(new)?.typed::<i32, Object>(&c)?;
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
            add.call(&mut *c, (table, column))
        },
    )
}

use unjw_swing::table_view::selection::{self, Interval, Rows};
macro_rules! typed {
    ($c:expr,$f:expr,$args:ty,$ret:ty) => {
        callback($f)?.typed::<$args, $ret>(&$c)?
    };
}
#[allow(clippy::too_many_arguments)]
pub(super) fn change<T: 'static>(
    mut c: Caller<'_, T>,
    table: Object,
    rows: Object,
    cols: Object,
    row: i32,
    col: i32,
    toggle: i32,
    extend: i32,
    file_list: i32,
    row_count: Option<Func>,
    col_count: Option<Func>,
    anchor: Option<Func>,
    selected: Option<Func>,
    set: Option<Func>,
    add: Option<Func>,
    remove: Option<Func>,
    set_anchor: Option<Func>,
) -> Result<()> {
    let anchor = typed!(c, anchor, Object, i32);
    let selected = typed!(c, selected, (Object, i32, i32), i32);
    let set = typed!(c, set, (Object, i32, i32), ());
    let add = typed!(c, add, (Object, i32, i32), ());
    let remove = typed!(c, remove, (Object, i32, i32), ());
    let set_anchor = typed!(c, set_anchor, (Object, i32), ());
    let anchors = [anchor.call(&mut c, rows)?, anchor.call(&mut c, cols)?];
    let counts = [
        typed!(c, row_count, Object, i32).call(&mut c, table)?,
        typed!(c, col_count, Object, i32).call(&mut c, table)?,
    ];
    let c = std::cell::RefCell::new(c);
    selection::change(
        [row, col],
        counts,
        anchors,
        toggle != 0,
        extend != 0,
        |[r, k]| Ok(selected.call(&mut *c.borrow_mut(), (table, r, k))? != 0),
        |axis, op, start, end| {
            let mut c = c.borrow_mut();
            let model = [rows, cols][axis];
            let edit = match op {
                Interval::Set => &set,
                Interval::Add => &add,
                Interval::Remove => &remove,
            };
            edit.call(&mut *c, (model, start, end))?;
            if file_list != 0 && extend != 0 && op == Interval::Remove {
                add.call(&mut *c, (model, end, end))?;
                set_anchor.call(&mut *c, (model, start))?;
            }
            Ok(())
        },
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn select_all<T: 'static>(
    mut c: Caller<'_, T>,
    table: Object,
    rows: Object,
    cols: Object,
    n: i32,
    m: i32,
    row_allowed: i32,
    col_allowed: i32,
    adjusting: Option<Func>,
    lead: Option<Func>,
    anchor: Option<Func>,
    row_interval: Option<Func>,
    col_interval: Option<Func>,
    selected: Option<Func>,
    add: Option<Func>,
    remove: Option<Func>,
    set_anchor: Option<Func>,
    set_lead: Option<Func>,
) -> Result<()> {
    let adjusting = typed!(c, adjusting, (Object, i32), ());
    let lead = typed!(c, lead, Object, i32);
    let anchor = typed!(c, anchor, Object, i32);
    let set_anchor = typed!(c, set_anchor, (Object, i32), ());
    for (axis, enabled) in selection::select_axes(n, m, row_allowed != 0, col_allowed != 0)
        .into_iter()
        .enumerate()
    {
        if !enabled {
            continue;
        }
        let model = [rows, cols][axis];
        let count = [n, m][axis];
        adjusting.call(&mut c, (model, 1))?;
        let old_lead = selection::adjusted(lead.call(&mut c, model)?, count);
        let old_anchor = selection::adjusted(anchor.call(&mut c, model)?, count);
        typed!(
            c,
            [row_interval, col_interval][axis],
            (Object, i32, i32),
            ()
        )
        .call(&mut c, (table, 0, count - 1))?;
        if old_lead < 0 {
            set_anchor.call(&mut c, (model, -1))?;
            typed!(c, set_lead, (Object, i32), ()).call(&mut c, (model, -1))?;
        } else {
            let marked =
                typed!(c, selected, (Object, i32), i32).call(&mut c, (model, old_lead))? != 0;
            typed!(c, if marked { add } else { remove }, (Object, i32, i32), ())
                .call(&mut c, (model, old_lead, old_lead))?;
            set_anchor.call(
                &mut c,
                (model, if old_anchor < 0 { old_lead } else { old_anchor }),
            )?;
        }
        adjusting.call(&mut c, (model, 0))?;
    }
    Ok(())
}
pub(super) fn selected<T: 'static>(
    c: Caller<'_, T>,
    table: Object,
    row: i32,
    col: i32,
    row_allowed: i32,
    col_allowed: i32,
    row_selected: Option<Func>,
    col_selected: Option<Func>,
) -> Result<i32> {
    let r = typed!(c, row_selected, (Object, i32), i32);
    let k = typed!(c, col_selected, (Object, i32), i32);
    let c = std::cell::RefCell::new(c);
    selection::cell_selected::<wasmtime::Error>(
        row_allowed != 0,
        col_allowed != 0,
        || Ok(r.call(&mut *c.borrow_mut(), (table, row))? != 0),
        || Ok(k.call(&mut *c.borrow_mut(), (table, col))? != 0),
    )
    .map(i32::from)
}
pub(super) fn owner<T: 'static>(
    mut c: Caller<'_, T>,
    table: Object,
    listeners: Object,
    shares: Option<Func>,
) -> Result<i32> {
    use super::super::object::RootedGcExt;
    let shares = typed!(c, shares, (Object, Object), i32);
    if let Some(array) = listeners {
        let array = array.unwrap_rooted_array(&mut c)?;
        for i in 0..array.len(&c)? {
            if let Some(v) = array.get(&mut c, i)?.anyref().flatten() {
                let listener = v.rooted_eqref(&mut c)?;
                if shares.call(&mut c, (table, listener))? != 0 {
                    return Ok(i32::from(Rooted::ref_eq(
                        &c,
                        &table.unwrap(),
                        &listener.unwrap(),
                    )?));
                }
            }
        }
    }
    Ok(1)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update<T: 'static>(
    mut c: Caller<'_, T>,
    table: Object,
    rows: Object,
    event: Object,
    first: Option<Func>,
    last: Option<Func>,
    kind: Option<Func>,
    count: Option<Func>,
    reset: Option<Func>,
    adjusts: Option<Func>,
    insert: Option<Func>,
    remove: Option<Func>,
    auto: Option<Func>,
    build: Option<Func>,
    repaint: Option<Func>,
    resize: Option<Func>,
) -> Result<()> {
    let start = if event.is_some() {
        typed!(c, first, Object, i32).call(&mut c, event)?
    } else {
        -1
    };
    let change = if start == -1 {
        Rows::Structure
    } else {
        let ty = typed!(c, kind, Object, i32).call(&mut c, event)?;
        let end = typed!(c, last, Object, i32).call(&mut c, event)?;
        let n = if end < 0 {
            typed!(c, count, Object, i32).call(&mut c, table)?
        } else {
            0
        };
        selection::rows_changed(start, end, ty, n)
    };
    match change {
        Rows::All | Rows::Structure => {
            typed!(c, reset, Object, ()).call(&mut c, table)?;
            if change == Rows::Structure && typed!(c, auto, Object, i32).call(&mut c, table)? != 0 {
                return typed!(c, build, Object, ()).call(&mut c, table);
            }
        }
        Rows::Insert(a, b) | Rows::Delete(a, b) => {
            if typed!(c, adjusts, Object, i32).call(&mut c, table)? != 0 {
                if matches!(change, Rows::Insert(..)) {
                    typed!(c, insert, (Object, i32, i32, i32), ()).call(&mut c, (rows, a, b, 1))?;
                } else {
                    typed!(c, remove, (Object, i32, i32), ()).call(&mut c, (rows, a, b))?;
                }
            }
        }
        Rows::Update => return typed!(c, repaint, Object, ()).call(&mut c, table),
    }
    typed!(c, resize, Object, ()).call(&mut c, table)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn prepare<T: 'static>(
    mut c: Caller<'_, T>,
    table: Object,
    renderer: Object,
    row: i32,
    col: i32,
    value: Option<Func>,
    printing: Option<Func>,
    selected: Option<Func>,
    row_model: Option<Func>,
    cols: Option<Func>,
    col_model: Option<Func>,
    lead: Option<Func>,
    focus: Option<Func>,
    render: Option<Func>,
) -> Result<Object> {
    let value = typed!(c, value, (Object, i32, i32), Object).call(&mut c, (table, row, col))?;
    let printing = typed!(c, printing, Object, i32).call(&mut c, table)? != 0;
    let selected = typed!(c, selected, (Object, i32, i32), i32);
    let lead = typed!(c, lead, Object, i32);
    let rows = typed!(c, row_model, Object, Object);
    let cols = typed!(c, cols, Object, Object);
    let col_model = typed!(c, col_model, Object, Object);
    let focus = typed!(c, focus, Object, i32);
    let render = typed!(
        c,
        render,
        (Object, Object, Object, i32, i32, i32, i32),
        Object
    );
    let c = std::cell::RefCell::new(c);
    let (s, f) = selection::renderer_state::<wasmtime::Error>(
        printing,
        || Ok(selected.call(&mut *c.borrow_mut(), (table, row, col))? != 0),
        || {
            let mut c = c.borrow_mut();
            let rows = rows.call(&mut *c, table)?;
            let r = lead.call(&mut *c, rows)?;
            let cols = cols.call(&mut *c, table)?;
            let cols = col_model.call(&mut *c, cols)?;
            let k = lead.call(&mut *c, cols)?;
            Ok(r == row && k == col)
        },
        || Ok(focus.call(&mut *c.borrow_mut(), table)? != 0),
    )?;
    render.call(
        &mut c.into_inner(),
        (renderer, table, value, s.into(), f.into(), row, col),
    )
}
