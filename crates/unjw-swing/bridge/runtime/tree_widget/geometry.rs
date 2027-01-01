use super::super::super::object::Payload;
use super::*;
use unjw_swing::tree_view::geometry::{Layout, Query, editor_geometry};
pub(in super::super) fn geometry(
    op: i32,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    f: i32,
) -> (i32, i32) {
    editor_geometry(op, a, b, c, d, e, f)
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn bounds<T: 'static>(
    mut c: Caller<'_, T>,
    tree: Object,
    index: i32,
    x: i32,
    y: i32,
    count: i32,
    height: i32,
    width: i32,
    root: i32,
    handles: i32,
    rtl: i32,
    top: i32,
    leading: i32,
    w_slot: i32,
    h_slot: i32,
    path: Option<Func>,
    length: Option<Func>,
    measure: Option<Func>,
) -> Result<(i32, i32, i32, i32, i32)> {
    let path = callback(path)?.typed::<(Object, i32), Object>(&c)?;
    let length = callback(length)?.typed::<Object, i32>(&c)?;
    let measure = callback(measure)?.typed::<(Object, Object, i32), Object>(&c)?;
    let layout = Layout {
        count,
        height,
        width,
        root_visible: root != 0,
        handles: handles != 0,
        rtl: rtl != 0,
        top,
        leading,
    };
    let query = match index {
        -1 => Query::Closest,
        -2 => Query::Hit,
        i => Query::Row(i),
    };
    let found = layout.locate(query, x, y, |row| -> Result<_> {
        let p = path.call(&mut c, (tree, row))?;
        let depth = length.call(&mut c, p)? - 1;
        let Some(dim) = measure.call(&mut c, (tree, p, row))? else {
            return Ok((depth, 0, 0));
        };
        let dim = dim.unwrap_rooted_struct(&mut c)?;
        let w = dim.payload_field(&mut c, w_slot as usize)?.unwrap_i32();
        let h = dim.payload_field(&mut c, h_slot as usize)?.unwrap_i32();
        Ok((depth, w, h))
    })?;
    Ok(found.map_or((-1, 0, 0, 0, 0), |b| (b.row, b.x, b.y, b.width, b.height)))
}
