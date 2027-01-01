use unjw_swing::{
    border::Insets,
    panes::Dimension,
    plaf::nimbus::{AbstractRegionPainter, PaintContext},
};

/// Each stretched axis can be prepared independently. Reuse the same horizontal
/// mapping for both coordinates by passing the relevant pair of edge insets.
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn coordinate(
    canvas: i32,
    start: i32,
    end: i32,
    target: i32,
    inverted: i32,
    scale: f32,
    x: f32,
    anchor: f32,
) -> f32 {
    let ctx = PaintContext {
        canvas: Dimension::new(canvas, 0),
        stretching_insets: Insets {
            left: start,
            right: end,
            ..Insets::default()
        },
        inverted: inverted != 0,
    };
    AbstractRegionPainter::prepare(&ctx, Dimension::new(target, 0), scale)
        .decode_anchor_x(x, anchor)
        .unwrap_or(f32::NAN)
}
