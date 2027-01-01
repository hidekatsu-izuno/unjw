use super::*;
use unjw_swing::text::view::table::{Cell, Grid};
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;

#[allow(clippy::too_many_arguments)]
pub(super) fn grid<T: 'static>(
    mut c: Caller<'_, T>,
    table: Obj,
    axis: i32,
    count: Option<Func>,
    row: Option<Func>,
    child: Option<Func>,
    span: Option<Func>,
    min: Option<Func>,
    pref: Option<Func>,
    prepare: Option<Func>,
    column: Option<Func>,
    locate: Option<Func>,
) -> Result<(i32, i32, i32)> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing text table callback"));
    let count = cb(count)?.typed::<Obj, i32>(&c)?;
    let row = cb(row)?.typed::<(Obj, i32), Obj>(&c)?;
    let child = cb(child)?.typed::<(Obj, i32), Obj>(&c)?;
    let span = cb(span)?.typed::<(Obj, i32), i32>(&c)?;
    let min = cb(min)?.typed::<(Obj, i32), f32>(&c)?;
    let pref = cb(pref)?.typed::<(Obj, i32), f32>(&c)?;
    let prepare = cb(prepare)?.typed::<(Obj, i32), ()>(&c)?;
    let column = cb(column)?.typed::<(Obj, i32, i32, i32), ()>(&c)?;
    let locate = cb(locate)?.typed::<(Obj, i32, i32, i32, i32), ()>(&c)?;
    let mut grid = Grid::default();
    let mut y = 0;
    for i in 0..count.call(&mut c, table)? {
        let r = row.call(&mut c, (table, i))?;
        if r.is_none() {
            continue;
        }
        let mut x = 0;
        for j in 0..count.call(&mut c, r)? {
            let value = child.call(&mut c, (r, j))?;
            let cell = Cell {
                rows: span.call(&mut c, (value, 1))?.max(1) as usize,
                columns: span.call(&mut c, (value, 0))?.max(1) as usize,
                min: min.call(&mut c, (value, axis))? as i32,
                pref: pref.call(&mut c, (value, axis))? as i32,
            };
            let col = grid
                .place(y, x, cell)
                .ok_or_else(|| wasmtime::Error::msg("text table column limit"))?;
            x = col + cell.columns;
            locate.call(&mut c, (r, j, col as i32, x as i32, i))?;
        }
        y += 1;
    }
    let total = grid.finish();
    prepare.call(&mut c, (table, grid.columns.len() as i32))?;
    for (i, req) in grid.columns.iter().enumerate() {
        column.call(&mut c, (table, i as i32, req.minimum, req.preferred))?;
    }
    Ok(total)
}
