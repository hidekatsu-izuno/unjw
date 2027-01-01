//! BasicTableHeaderUI keyboard commands. Direction refers to the screen,
//! while the selected column and move targets use view indices.
pub const BINDINGS: [(&str, &[&str]); 8] = [
    ("toggleSortOrder", &["SPACE"]),
    ("selectColumnToLeft", &["LEFT", "KP_LEFT"]),
    ("selectColumnToRight", &["RIGHT", "KP_RIGHT"]),
    ("moveColumnLeft", &["alt LEFT", "alt KP_LEFT"]),
    ("moveColumnRight", &["alt RIGHT", "alt KP_RIGHT"]),
    ("resizeLeft", &["alt shift LEFT", "alt shift KP_LEFT"]),
    ("resizeRight", &["alt shift RIGHT", "alt shift KP_RIGHT"]),
    ("focusTable", &["ESCAPE"]),
];
pub const SELECT: i32 = 1;
pub const MOVE: i32 = 2;
pub const RESIZE: i32 = 3;
pub const SORT: i32 = 4;
pub const FOCUS: i32 = 5;

#[allow(clippy::too_many_arguments)]
pub fn action(
    op: i32,
    count: i32,
    index: i32,
    ltr: i32,
    width: i32,
    reorder: i32,
    resize: i32,
    resizable: i32,
) -> (i32, i32) {
    if count <= 0 {
        return (0, 0);
    }
    let current = index.clamp(0, count - 1);
    let right = matches!(op, 2 | 4 | 6);
    let delta = if (ltr != 0) == right { 1 } else { -1 };
    let target = (current + delta).clamp(0, count - 1);
    match op {
        0 => (SORT, current),
        1 | 2 if target != current => (SELECT, target),
        3 | 4 if target != current && reorder != 0 => (MOVE, target),
        5 | 6 if resize != 0 && resizable != 0 => (RESIZE, width.wrapping_add(delta)),
        7 => (FOCUS, current),
        _ => (0, current),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_order_controls_movement_and_width_changes() {
        let call = |op, ltr| action(op, 3, 1, ltr, 35, 1, 1, 1);
        assert_eq!(call(1, 1), (SELECT, 0));
        assert_eq!(call(1, 0), (SELECT, 2));
        assert_eq!(call(4, 0), (MOVE, 0));
        assert_eq!(call(5, 0), (RESIZE, 36));
        assert_eq!(call(5, 1), (RESIZE, 34));
        assert_eq!(action(4, 3, 1, 1, 35, 0, 1, 1), (0, 1));
        assert_eq!(action(6, 3, 1, 1, 35, 1, 1, 0), (0, 1));
        assert_eq!(action(0, 2, 4, 1, 35, 1, 1, 0), (SORT, 1));
    }
}
