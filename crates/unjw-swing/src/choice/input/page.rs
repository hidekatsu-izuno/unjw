//! Page Up/Down: move to the exposed edge first, then to the far edge of
//! a page measured from the lead cell. Skip partially visible last rows.
use super::Op::{self, *};
use crate::Rectangle;

pub(super) fn next<E>(
    lead: i32,
    direction: i32,
    apply: &mut impl FnMut(Op, i32, i32) -> Result<i32, E>,
) -> Result<i32, E> {
    macro_rules! cell {
        ($index:expr) => {{
            let i = $index;
            if i < 0 {
                return Ok(-1);
            }
            Rectangle::new(
                apply(CellX, i, 0)?,
                apply(CellY, i, 0)?,
                apply(CellWidth, i, 0)?,
                apply(CellHeight, i, 0)?,
            )
        }};
    }
    let active = if lead < 0 {
        Rectangle::default()
    } else {
        cell!(lead)
    };
    let mut view = Rectangle::new(
        apply(VisibleX, 0, 0)?,
        apply(VisibleY, 0, 0)?,
        apply(VisibleWidth, 0, 0)?,
        apply(VisibleHeight, 0, 0)?,
    );
    let bottom = |r: Rectangle| r.y.wrapping_add(r.height);
    let right = |r: Rectangle| r.x.wrapping_add(r.width);
    if apply(Layout, 0, 0)? == 1 && apply(VisibleRows, 0, 0)? <= 0 {
        let left = (direction < 0) ^ (apply(RightToLeft, 0, 0)? != 0);
        let side = |r: Rectangle, prev: bool| if prev { r.x.wrapping_sub(1) } else { right(r) };
        view.x = if left {
            right(active).wrapping_sub(view.width)
        } else {
            active.x
        };
        let mut i = apply(Location, side(view, left), active.y)?;
        let mut r = cell!(i);
        let overlap = view.intersection(r);
        if overlap.width > 0 && overlap.height > 0 {
            i = apply(Location, side(r, left), active.y)?;
            r = cell!(i);
        }
        if r.y != active.y {
            i = apply(Location, side(r, !left), active.y)?;
        }
        return Ok(i);
    }
    if direction < 0 {
        let mut i = apply(Location, active.x, view.y)?;
        if lead <= i {
            view.y = bottom(active).wrapping_sub(view.height);
            i = apply(Location, active.x, view.y)?;
            let mut r = cell!(i);
            if r.y < view.y {
                i = apply(Location, active.x, bottom(r))?;
                r = cell!(i);
            }
            if r.y >= active.y {
                i = apply(Location, active.x, active.y.wrapping_sub(1))?;
            }
        }
        Ok(i)
    } else {
        for pass in 0..2 {
            if pass == 1 {
                view.y = active.y;
            }
            let mut i = apply(Location, active.x, bottom(view).wrapping_sub(1))?;
            let mut r = cell!(i);
            if bottom(r) > bottom(view) {
                i = apply(Location, active.x, r.y.wrapping_sub(1))?;
                r = cell!(i);
            }
            if pass == 0 && lead >= i {
                continue;
            }
            if pass == 1 && r.y <= active.y {
                i = apply(Location, active.x, bottom(active))?;
            }
            return Ok(i);
        }
        Ok(-1)
    }
}
