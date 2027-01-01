//! Obtain current column widths through the application's column model.
pub(super) mod paint;
use super::*;
use unjw_swing::table_view::header::Geometry;
use wasmtime::{EqRef, Func};

type Object = Option<Rooted<EqRef>>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing table header callback"))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn geometry<T: 'static>(
    mut c: Caller<'_, T>,
    model: Object,
    point: i32,
    value: i32,
    width: i32,
    height: i32,
    rtl_width: i32,
    ltr: i32,
    left: i32,
    right: i32,
    count: Option<Func>,
    column: Option<Func>,
    column_width: Option<Func>,
    index_at: Option<Func>,
) -> Result<(i32, i32, i32, i32)> {
    let header = Geometry {
        width,
        height,
        rtl_width,
        left_to_right: ltr != 0,
        left,
        right,
    };
    if point != 0 {
        let index_at = callback(index_at)?.typed::<(Object, i32), i32>(&c)?;
        let index = index_at.call(&mut c, (model, header.model_x(value)))?;
        return Ok((index, 0, 0, 0));
    }
    let count = if value < 0 {
        0
    } else {
        callback(count)?
            .typed::<Object, i32>(&c)?
            .call(&mut c, model)?
    };
    let column = callback(column)?.typed::<(Object, i32), Object>(&c)?;
    let width = callback(column_width)?.typed::<Object, i32>(&c)?;
    let r = header.rect(value, count, |index| {
        let target = column.call(&mut c, (model, index))?;
        width.call(&mut c, target)
    })?;
    Ok((r.x, r.y, r.width, r.height))
}
