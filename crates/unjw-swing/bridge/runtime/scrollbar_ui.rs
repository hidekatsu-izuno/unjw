//! Scroll bar coordinates stay in Rust. Bindings apply them to the real AWT
//! children, including overridden arrow buttons and thumb hooks.
use super::*;
use unjw_swing::{
    Rectangle,
    scrollbar_ui::{Geometry, drag_value},
};
pub(super) fn apply<T: 'static>(mut c: Caller<'_, T>, a: Rooted<ArrayRef>) -> Result<()> {
    let mut input = [0; 18];
    for (i, x) in input.iter_mut().enumerate() {
        *x = a.get(&mut c, i as u32)?.unwrap_i32();
    }
    let [
        x,
        y,
        w,
        h,
        vertical,
        rtl,
        square,
        dec,
        inc,
        dec_gap,
        inc_gap,
        small,
        large,
        full,
        min,
        max,
        value,
        extent,
    ] = input;
    let layout = Geometry {
        area: Rectangle::new(x, y, w, h),
        vertical: vertical != 0,
        rtl: rtl != 0,
        square: square != 0,
        buttons: [dec, inc],
        gaps: [dec_gap, inc_gap],
        limits: [small, large],
        show_full: full != 0,
        min,
        max,
        value,
        extent,
    }
    .layout();
    for (i, r) in [
        layout.decrement,
        layout.increment,
        layout.track,
        layout.thumb,
    ]
    .iter()
    .enumerate()
    {
        for (j, n) in [r.x, r.y, r.width, r.height].into_iter().enumerate() {
            a.set(&mut c, (4 * i + j) as u32, Val::I32(n))?;
        }
    }
    Ok(())
}
pub(super) fn drag(
    min: i32,
    max: i32,
    extent: i32,
    travel: i32,
    relative: i32,
    reverse: i32,
) -> i32 {
    drag_value(min, max, extent, travel, relative, reverse != 0)
}
