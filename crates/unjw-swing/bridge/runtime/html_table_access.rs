//! Resolve cells against the current document on each query. The sparse grid
//! holds one handle per cell, independent of its row and column spans.
use super::super::{http::units, object::RootedGcExt};
use super::*;
use unjw_swing::text::html::AccessibleTable;
use wasmtime::{EqRef, Func, Val};
type Obj = Option<Rooted<EqRef>>;
#[allow(clippy::too_many_arguments)]
pub(super) fn query<T: 'static>(
    mut c: Caller<'_, T>,
    table: Obj,
    rowspan: Obj,
    colspan: Obj,
    out: Rooted<ArrayRef>,
    row: i32,
    col: i32,
    mode: i32,
    count: Option<Func>,
    get: Option<Func>,
    name: Option<Func>,
    chars: Option<Func>,
    attrs: Option<Func>,
    number: Option<Func>,
) -> Result<Obj> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing table callback"));
    let count = cb(count)?.typed::<Obj, i32>(&c)?;
    let get = cb(get)?.typed::<(Obj, i32), Obj>(&c)?;
    let name = cb(name)?.typed::<Obj, Obj>(&c)?;
    let chars = cb(chars)?.typed::<Obj, Obj>(&c)?;
    let attrs = cb(attrs)?.typed::<Obj, Obj>(&c)?;
    let number = cb(number)?.typed::<(Obj, Obj, i32), i32>(&c)?;
    let tag = |c: &mut Caller<'_, T>, obj| -> Result<String> {
        let text = name.call(&mut *c, obj)?;
        let Some(raw) = chars.call(&mut *c, text)? else {
            return Ok(String::new());
        };
        let a = raw.unwrap_rooted_array(&mut *c)?;
        Ok(String::from_utf16_lossy(&units(&mut *c, &a)?))
    };
    let mut grid = AccessibleTable::default();
    let mut nodes = vec![];
    let mut caption = None;
    let mut explicit_rows = 0;
    for i in 0..count.call(&mut c, table)? {
        let tr = get.call(&mut c, (table, i))?;
        match tag(&mut c, tr)?.as_str() {
            "caption" => {
                caption = tr;
                continue;
            }
            "tr" => {}
            _ => continue,
        }
        let mut column = 0;
        for j in 0..count.call(&mut c, tr)? {
            let cell = get.call(&mut c, (tr, j))?;
            let label = tag(&mut c, cell)?;
            if !matches!(label.as_str(), "th" | "td") {
                continue;
            }
            let a = attrs.call(&mut c, cell)?;
            let height = number.call(&mut c, (a, rowspan, 1))?.max(1) as usize;
            let width = number.call(&mut c, (a, colspan, 1))?.max(1) as usize;
            column = grid
                .place(
                    nodes.len(),
                    explicit_rows,
                    column,
                    height,
                    width,
                    label == "th",
                )
                .ok_or_else(|| wasmtime::Error::msg("table span overflow"))?;
            grid.rows = grid.rows.max(explicit_rows + height);
            nodes.push(cell);
        }
        explicit_rows += 1;
        grid.rows = grid.rows.max(explicit_rows);
    }
    let cell = if mode == 1 {
        grid.cells
            .iter()
            .filter(|cell| cell.header && cell.rows.start == row as usize)
            .nth(col as usize)
    } else {
        grid.at(row as usize, col as usize)
    };
    let mut data = [
        grid.rows,
        grid.columns,
        0,
        0,
        grid.cells.iter().any(|cell| cell.header) as usize,
        0,
        0,
    ];
    let mut obj = if mode == 2 { caption } else { None };
    if let Some(cell) = cell {
        if mode == 1 {
            data[2] = cell.rows.len();
            data[3] = cell.rows.len();
        } else {
            data[2] = cell.rows.end - row as usize;
            data[3] = cell.columns.end - col as usize;
        }
        data[5] = cell.header as usize;
        if mode != 2 {
            obj = nodes[cell.node];
        }
    }
    if mode == 3 && obj.is_some() {
        // TableCellElementInfo exposes its last accessible descendant.
        let mut stack = vec![obj];
        obj = None;
        while let Some(node) = stack.pop() {
            match tag(&mut c, node)?.as_str() {
                "content" => {
                    obj = node;
                    break;
                }
                "img" => {
                    data[6] = 1;
                    obj = node;
                    break;
                }
                "table" => {
                    data[6] = 2;
                    obj = node;
                    break;
                }
                _ => {
                    for i in 0..count.call(&mut c, node)? {
                        stack.push(get.call(&mut c, (node, i))?);
                    }
                }
            }
        }
    }
    for (i, value) in data.into_iter().enumerate() {
        out.set(
            &mut c,
            i as u32,
            Val::I32(value.min(i32::MAX as usize) as i32),
        )?;
    }
    Ok(obj)
}
