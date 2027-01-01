//! Selection rules shared by native tables and Java model callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interval {
    Set,
    Add,
    Remove,
}

pub fn interval(toggle: bool, extend: bool, selected: bool, anchor_selected: bool) -> Interval {
    if !toggle {
        Interval::Set
    } else if (extend && anchor_selected) || (!extend && !selected) {
        Interval::Add
    } else {
        Interval::Remove
    }
}

pub fn select_axes(rows: i32, columns: i32, row_allowed: bool, column_allowed: bool) -> [bool; 2] {
    [
        rows > 0 && (columns > 0 || row_allowed),
        columns > 0 && (rows > 0 || column_allowed),
    ]
}

pub fn adjusted(index: i32, count: i32) -> i32 {
    if index < count { index } else { -1 }
}

pub fn cell_selected<E>(
    rows: bool,
    columns: bool,
    row: impl FnOnce() -> Result<bool, E>,
    column: impl FnOnce() -> Result<bool, E>,
) -> Result<bool, E> {
    Ok((rows || columns) && (!rows || row()?) && (!columns || column()?))
}

pub fn change<E>(
    target: [i32; 2],
    counts: [i32; 2],
    mut anchors: [i32; 2],
    toggle: bool,
    extend: bool,
    mut selected: impl FnMut([i32; 2]) -> Result<bool, E>,
    mut update: impl FnMut(usize, Interval, i32, i32) -> Result<(), E>,
) -> Result<(), E> {
    let mut valid = true;
    for i in 0..2 {
        anchors[i] = adjusted(anchors[i], counts[i]);
        if anchors[i] == -1 {
            valid = false;
            if counts[i] > 0 {
                anchors[i] = 0;
            }
        }
    }
    let op = interval(
        toggle,
        extend,
        selected(target)?,
        valid && selected(anchors)?,
    );
    // Both axes use the original selection, even when the first update
    // invokes an application listener that changes the other axis.
    for i in [1, 0] {
        update(
            i,
            op,
            if extend { anchors[i] } else { target[i] },
            target[i],
        )?;
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub enum Rows {
    Structure,
    All,
    Insert(i32, i32),
    Delete(i32, i32),
    Update,
}
pub fn rows_changed(first: i32, last: i32, kind: i32, count: i32) -> Rows {
    if first == -1 {
        return Rows::Structure;
    }
    let start = first.max(0);
    let end = if last < 0 {
        count.wrapping_sub(1)
    } else {
        last
    };
    match kind {
        1 => Rows::Insert(start, end.wrapping_sub(start).wrapping_add(1)),
        -1 => Rows::Delete(start, end),
        _ if last == i32::MAX => Rows::All,
        _ => Rows::Update,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extend_with_missing_anchor_never_uses_first_cell_selection() {
        let mut calls = vec![];
        change(
            [3, 2],
            [4, 3],
            [-1, 4],
            true,
            true,
            |p| {
                assert_eq!(p, [3, 2]);
                Ok::<_, ()>(true)
            },
            |axis, op, a, b| {
                calls.push((axis, op, a, b));
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(
            calls,
            [(1, Interval::Remove, 0, 2), (0, Interval::Remove, 0, 3)]
        );
    }
    #[test]
    fn partial_tables_select_the_enabled_axis_only() {
        assert_eq!(select_axes(3, 0, true, false), [true, false]);
        assert_eq!(select_axes(0, 2, true, false), [false, false]);
        assert_eq!(select_axes(0, 2, false, true), [false, true]);
        assert_eq!(select_axes(3, 2, false, false), [true, true]);
    }
    #[test]
    fn structure_and_data_events_have_different_effects() {
        assert_eq!(rows_changed(-1, 0, 0, 4), Rows::Structure);
        assert_eq!(rows_changed(0, i32::MAX, 0, 4), Rows::All);
        assert_eq!(rows_changed(2, -1, 1, 6), Rows::Insert(2, 4));
        assert_eq!(rows_changed(2, 3, -1, 4), Rows::Delete(2, 3));
        assert_eq!(rows_changed(0, 5, 0, 6), Rows::Update);
    }
}

/// A printed table suppresses both selection highlighting and keyboard focus.
/// Query the focus owner only for the cell at the intersection of both leads.
pub fn renderer_state<E>(
    printing: bool,
    selected: impl FnOnce() -> Result<bool, E>,
    lead: impl FnOnce() -> Result<bool, E>,
    focus: impl FnOnce() -> Result<bool, E>,
) -> Result<(bool, bool), E> {
    if printing {
        return Ok((false, false));
    }
    Ok((selected()?, lead()? && focus()?))
}
