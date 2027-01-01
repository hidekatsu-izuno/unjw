//! Marshal the primitive coordinates obtained from TreeUI callbacks.
use unjw_swing::{Rectangle, tree_view::ui::legs::Lines};
#[allow(clippy::too_many_arguments)]
pub(crate) fn segment(
    mode: i32,
    ltr: i32,
    cx: i32,
    cy: i32,
    cw: i32,
    ch: i32,
    x: i32,
    y: i32,
    width_or_last: i32,
    height_or_first: i32,
    indent: i32,
    buffer: i32,
) -> (i32, i32, i32) {
    let lines = Lines {
        clip: Rectangle::new(cx, cy, cw, ch),
        left_to_right: ltr != 0,
        right_indent: indent,
        buffer,
    };
    let result = if mode == 0 {
        lines.horizontal(Rectangle::new(x, y, width_or_last, height_or_first))
    } else {
        lines.vertical(x, y, width_or_last, (mode == 2).then_some(height_or_first))
    };
    result
        .map(|line| (line.axis, line.start, line.end))
        .unwrap_or((0, 0, -1))
}
