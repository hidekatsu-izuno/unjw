use super::super::*;
use unjw_swing::api::option_pane::layout::ButtonAreaLayout;
use wasmtime::Val;
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn layout<T: 'static>(
    mut c: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    width: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    sync: i32,
    padding: i32,
    centers: i32,
    flags: i32,
) -> Result<(i32, i32)> {
    let n = array.len(&c)? / 4;
    let mut sizes = Vec::with_capacity(n as usize);
    for i in 0..n {
        sizes.push([
            0,
            0,
            array.get(&mut c, 4 * i + 2)?.unwrap_i32(),
            array.get(&mut c, 4 * i + 3)?.unwrap_i32(),
        ]);
    }
    let policy = ButtonAreaLayout {
        sync: sync != 0,
        padding,
        centers: centers != 0,
        orientation: flags >> 2,
        reverse: flags & 2 != 0,
    };
    let size = policy.arrange(
        &mut sizes,
        width,
        [left, top, right, bottom],
        flags & 1 != 0,
    );
    for (i, cell) in sizes.into_iter().enumerate() {
        for (j, v) in cell.into_iter().enumerate() {
            array.set(&mut c, (4 * i + j) as u32, Val::I32(v))?;
        }
    }
    Ok(size)
}
