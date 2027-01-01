//! Synth uses inclusive endpoints at both ends of the track, leaving room
//! for the thumb half-width and its border.
use super::{Scale, rounded};
pub const LAYOUT: i32 = 101;
pub const X: i32 = 102;
pub const Y: i32 = 103;
pub const FROM_X: i32 = 104;
pub const FROM_Y: i32 = 105;
pub const LEN: usize = 24;
pub fn coordinate(scale: Scale, op: i32, arg: i32, start: i32, length: i32) -> i32 {
    let vertical = matches!(op, Y | FROM_Y);
    let end = start.wrapping_add(length);
    if matches!(op, FROM_X | FROM_Y) {
        let reverse = scale.inverted ^ vertical;
        if arg <= start {
            return if reverse { scale.max } else { scale.min };
        }
        if arg >= end {
            return if reverse { scale.min } else { scale.max };
        }
        let delta = rounded(
            (scale.max as f64 - scale.min as f64) / length as f64 * arg.wrapping_sub(start) as f64,
        );
        return if reverse {
            scale.max.wrapping_sub(delta)
        } else {
            scale.min.wrapping_add(delta)
        };
    }
    let offset = if vertical && !scale.inverted {
        scale.max as f64 - arg as f64
    } else {
        arg as f64 - scale.min as f64
    };
    let delta = rounded(length as f64 / (scale.max as f64 - scale.min as f64) * offset);
    let pixel = if !vertical && scale.inverted {
        end.wrapping_sub(delta)
    } else {
        start.wrapping_add(delta)
    };
    pixel.max(start).min(end)
}
pub fn layout(data: &mut [i32; LEN], vertical: bool, ltr: bool) {
    let [
        width,
        height,
        left,
        top,
        right,
        bottom,
        tl,
        tt,
        tr,
        tb,
        value_height,
        value_width,
        track,
        ticks,
        labels,
        pad,
        ..,
    ] = data.map(i64::from);
    let w = width - left - right;
    let h = height - top - bottom;
    let (content, value, track_rect, tick_rect, label_rect) = if vertical {
        let half = value_width / 2;
        let first = tl + track / 2;
        let second = track / 2 + tr + ticks + labels;
        let content_width = first.max(half) + second.max(half) + 2 + left + right;
        let start = width / 2 - content_width / 2;
        let y = top + value_height;
        let (tx, kx, lx) = if ltr {
            let x = start + (half - first).max(0) + tl;
            let tick = x + track + tr;
            (x, tick, tick + ticks + 2)
        } else {
            let x = start + (half - second).max(0);
            let tick = x + labels + 2;
            (tick + ticks + tl, tick, x)
        };
        (
            [0, 0, content_width, h],
            [0, top, value_width, value_height],
            [tx, y, track, h - value_height],
            [kx, y, ticks, h - value_height],
            [lx, y, labels, h - value_height],
        )
    } else {
        let total = value_height + track + tt + tb + ticks + labels + 4;
        let y = height / 2 - total / 2;
        let track_y = y + value_height + 2 + tt;
        let tick_y = track_y + track + tb;
        let x = left + pad;
        let len = w - 2 * pad;
        (
            [0, 0, w, total],
            [x, y, len, value_height],
            [x, track_y, len, track],
            [x, tick_y, len, ticks],
            [x, tick_y + ticks + 2, len, labels],
        )
    };
    for (out, r) in data
        .chunks_exact_mut(4)
        .zip([content, value, track_rect, tick_rect, label_rect])
    {
        out.copy_from_slice(&r.map(|v| v as i32));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inclusive_ends() {
        let s = Scale {
            min: -10,
            max: 90,
            inverted: false,
        };
        assert_eq!(coordinate(s, X, 90, 16, 160), 176);
        assert_eq!(coordinate(s, FROM_X, 175, 16, 160), 89);
        assert_eq!(coordinate(s, Y, -10, 16, 160), 176);
    }
    #[test]
    fn room_for_value_and_ticks() {
        let mut data = [0; LEN];
        data[..16].copy_from_slice(&[220, 60, 2, 2, 2, 2, 0, 1, 0, 1, 10, 21, 16, 8, 0, 0]);
        layout(&mut data, false, true);
        assert_eq!(&data[8..12], &[2, 23, 216, 16]);
        assert_eq!(&data[12..16], &[2, 40, 216, 8]);
    }
}
