use unjw_swing::{
    Rectangle,
    panes::{Dimension, JViewport, Point, ViewportLayout},
};

#[allow(clippy::too_many_arguments)]
pub(super) fn layout(
    x: i32,
    y: i32,
    vw: i32,
    vh: i32,
    ew: i32,
    eh: i32,
    w: i32,
    h: i32,
    scrollable: i32,
    track_x: i32,
    track_y: i32,
    ltr: i32,
) -> (i32, i32, i32, i32) {
    let tracks = (scrollable != 0).then_some((track_x != 0, track_y != 0));
    let (p, size) = ViewportLayout::geometry(
        Point { x, y },
        Dimension::new(vw, vh),
        Dimension::new(ew, eh),
        Dimension::new(w, h),
        tracks,
        ltr != 0,
    );
    (p.x, p.y, size.width, size.height)
}
#[allow(clippy::too_many_arguments)]
pub(super) fn visible(
    x: i32,
    y: i32,
    vw: i32,
    vh: i32,
    ew: i32,
    eh: i32,
    w: i32,
    h: i32,
    rx: i32,
    ry: i32,
    rw: i32,
    rh: i32,
    valid: i32,
    ltr: i32,
) -> (i32, i32) {
    let p = JViewport::visible_position(
        Point { x, y },
        Dimension::new(vw, vh),
        Dimension::new(ew, eh),
        Dimension::new(w, h),
        Rectangle::new(rx, ry, rw, rh),
        valid != 0,
        ltr != 0,
    );
    (p.x, p.y)
}
#[allow(clippy::type_complexity)]
pub(super) fn blit(
    w: i32,
    h: i32,
    dx: i32,
    dy: i32,
) -> (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) {
    if let Some((from, to, r)) = JViewport::blit(Dimension::new(w, h), dx, dy) {
        (
            1,
            from.x,
            from.y,
            to.x,
            to.y,
            from.width,
            from.height,
            r.x,
            r.y,
            r.width,
            r.height,
        )
    } else {
        (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
    }
}
