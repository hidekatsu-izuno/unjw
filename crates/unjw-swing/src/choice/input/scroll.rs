//! Match the direction-sensitive view adjustment before changing selection.
use super::Op::{self, *};
use crate::Rectangle;
pub fn target<E>(
    index: i32,
    direction: i32,
    mut apply: impl FnMut(Op, i32, i32) -> Result<i32, E>,
) -> Result<Option<Rectangle>, E> {
    macro_rules! cell {
        ($i:expr) => {{
            let i = $i;
            if i < 0 {
                return Ok(None);
            }
            Rectangle::new(
                apply(CellX, i, 0)?,
                apply(CellY, i, 0)?,
                apply(CellWidth, i, 0)?,
                apply(CellHeight, i, 0)?,
            )
        }};
    }
    let mut r = cell!(index);
    let view = Rectangle::new(
        apply(VisibleX, 0, 0)?,
        apply(VisibleY, 0, 0)?,
        apply(VisibleWidth, 0, 0)?,
        apply(VisibleHeight, 0, 0)?,
    );
    if view.contains(r) {
        return Ok(None);
    }
    let bottom = |r: Rectangle| r.y.wrapping_add(r.height);
    let right = |r: Rectangle| r.x.wrapping_add(r.width);
    if apply(Layout, 0, 0)? == 1 && apply(VisibleRows, 0, 0)? <= 0 {
        if apply(RightToLeft, 0, 0)? == 0 {
            if direction > 0 {
                let x = right(r).wrapping_sub(view.width).max(0);
                let mut start = cell!(apply(Location, x, r.y)?);
                if start.x < x && start.x < r.x {
                    start = cell!(apply(Location, right(start), start.y)?);
                }
                r = start;
            }
            r.width = view.width;
        } else if direction > 0 {
            let x = r.x.wrapping_add(view.width);
            let mut end = cell!(apply(Location, x, r.y)?);
            if right(end) > x && end.x > r.x {
                end.width = 0;
            }
            r.x = right(end).wrapping_sub(view.width).max(0);
            r.width = view.width;
        } else {
            r.x = r.x.wrapping_add(r.width.wrapping_sub(view.width).max(0));
            r.width = r.width.min(view.width);
        }
    } else if direction > 0 && (r.y < view.y || bottom(r) > bottom(view)) {
        let y = bottom(r).wrapping_sub(view.height).max(0);
        let mut start = cell!(apply(Location, r.x, y)?);
        if start.y < y && start.y < r.y {
            start = cell!(apply(Location, start.x, bottom(start))?);
        }
        r = start;
        r.height = view.height;
    } else {
        r.height = r.height.min(view.height);
    }
    Ok(Some(r))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_first_row_is_skipped() {
        let clip = target::<()>(4, 1, |op, a, b| {
            Ok(match op {
                CellY => a * 12,
                CellHeight => 12,
                VisibleHeight => 28,
                CellWidth | VisibleWidth => 60,
                Location => b / 12,
                _ => 0,
            })
        })
        .unwrap();
        assert_eq!(clip, Some(Rectangle::new(0, 36, 60, 28)));
    }
}
