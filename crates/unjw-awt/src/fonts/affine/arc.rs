//! Arc2D uses positive counterclockwise angles in a y-down frame.
use unjw::wasm::archive_runtime::arc::*;

fn normalized(a: f64) -> f64 {
    let r = a % 360.0;
    if r > 180.0 {
        r - 360.0
    } else if r <= -180.0 {
        r + 360.0
    } else {
        r
    }
}
fn covers(start: f64, extent: f64, angle: f64) -> bool {
    let delta = normalized(angle) - normalized(start);
    let delta = if extent < 0.0 { -delta } else { delta };
    let offset = if delta < 0.0 { delta + 360.0 } else { delta };
    extent.abs() >= 360.0 || (offset >= 0.0 && offset < extent.abs())
}
fn contains(kind: i32, start: f64, extent: f64, x: f64, y: f64) -> bool {
    if x * x + y * y >= 0.25 {
        return false;
    }
    if extent.abs() >= 360.0 {
        return true;
    }
    let inside = covers(start, extent, -y.atan2(x).to_degrees());
    if kind == 2 || (inside && extent.abs() >= 180.0) || (!inside && extent.abs() <= 180.0) {
        return inside;
    }
    // A chord clips away the portion on the same side as the centre
    // for a minor arc and retains that portion for a major arc.
    let a = (-start).to_radians();
    let (y1, x1) = a.sin_cos();
    let (y2, x2) = (a + (-extent).to_radians()).sin_cos();
    let side = |u: f64, v: f64| (u - x1) * (y2 - y1) - (v - y1) * (x2 - x1);
    inside != (side(0.0, 0.0) * side(2.0 * x, 2.0 * y) >= 0.0)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn evaluate(
    op: i32,
    kind: i32,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    start: f64,
    extent: f64,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
) -> (f64, f64, f64, f64) {
    // TANGENT passes a point through the two angle arguments.
    if op == TANGENT {
        return tangent((x, y), (w, h), (start, extent), a);
    }
    // Reduce before adding the extent so a large start cannot absorb it.
    let start = start % 360.0;
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;
    let flag = |value: bool| (if value { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0);
    match op {
        CONTAINS | INTERSECTS => flag(region(
            op == CONTAINS,
            kind,
            [x, y, w, h],
            start,
            extent,
            [a, b, c, d],
        )),
        START | END => {
            let angle = if op == START { start } else { start + extent };
            let (sy, sx) = (-angle).to_radians().sin_cos();
            (x + (sx * 0.5 + 0.5) * w, y + (sy * 0.5 + 0.5) * h, 0.0, 0.0)
        }
        ANGLE => flag(covers(start, extent, a)),
        POINT => flag(
            w > 0.0
                && h > 0.0
                && contains(kind, start, extent, (a - x) / w - 0.5, (b - y) / h - 0.5),
        ),
        SET_START => (
            -(w * (b - cy)).atan2(h * (a - cx)).to_degrees(),
            0.0,
            0.0,
            0.0,
        ),
        SET_ANGLES => {
            let first = (w * (cy - b)).atan2(h * (a - cx));
            let mut span = (w * (cy - d)).atan2(h * (c - cx)) - first;
            if span <= 0.0 {
                span += std::f64::consts::TAU;
            }
            (first.to_degrees(), span.to_degrees(), 0.0, 0.0)
        }
        BOUNDS => {
            if w <= 0.0 || h <= 0.0 {
                return (x, y, w, h);
            }
            let edge: f64 = if kind == 2 { 0.0 } else { 1.0 };
            let (mut l, mut t, mut r, mut bottom) = (edge, edge, -edge, -edge);
            for angle in [90.0, 180.0, 270.0, 360.0]
                .into_iter()
                .filter(|&v| covers(start, extent, v))
                .chain([start, start + extent])
            {
                let (v, u) = (-angle).to_radians().sin_cos();
                l = l.min(u);
                t = t.min(v);
                r = r.max(u);
                bottom = bottom.max(v);
            }
            (
                x + (l * 0.5 + 0.5) * w,
                y + (t * 0.5 + 0.5) * h,
                (r - l) * 0.5 * w,
                (bottom - t) * 0.5 * h,
            )
        }
        _ => unreachable!(),
    }
}

fn tangent(
    first: (f64, f64),
    corner: (f64, f64),
    last: (f64, f64),
    radius: f64,
) -> (f64, f64, f64, f64) {
    use std::f64::consts::{FRAC_PI_2, PI, TAU};
    let (x, y) = corner;
    let from = (first.1 - y).atan2(first.0 - x);
    let mut to = (last.1 - y).atan2(last.0 - x);
    // Choose the internal bisector even when the rays straddle the negative x axis.
    if to - from > PI {
        to -= TAU;
    } else if to - from < -PI {
        to += TAU;
    }
    let bisector = (from + to) * 0.5;
    let distance = radius / (to - bisector).abs().sin();
    let normal = if from < to { FRAC_PI_2 } else { -FRAC_PI_2 };
    let start = (normal - from).to_degrees();
    let sweep = (-to - normal).to_degrees() - start;
    (
        x + distance * bisector.cos(),
        y + distance * bisector.sin(),
        start,
        sweep + if sweep < 0.0 { 360.0 } else { -360.0 },
    )
}

// Intersect the parameter intervals for each axis, including boundary contact.
fn crosses([x, y, w, h]: [f64; 4], from: (f64, f64), to: (f64, f64)) -> bool {
    if w <= 0.0 || h <= 0.0 {
        return false;
    }
    let (mut enter, mut exit) = (0.0_f64, 1.0_f64);
    for (lo, hi, a, b) in [(x, x + w, from.0, to.0), (y, y + h, from.1, to.1)] {
        if a == b {
            if a < lo || a > hi {
                return false;
            }
        } else {
            let first = (lo - a) / (b - a);
            let last = (hi - a) / (b - a);
            enter = enter.max(first.min(last));
            exit = exit.min(first.max(last));
        }
    }
    enter <= exit
}

fn region(
    enclose: bool,
    kind: i32,
    [x, y, w, h]: [f64; 4],
    start: f64,
    extent: f64,
    rect: [f64; 4],
) -> bool {
    let [left, top, width, height] = rect;
    let (right, bottom) = (left + width, top + height);
    if w <= 0.0 || h <= 0.0 {
        return false;
    }
    let corners = [(left, top), (right, top), (left, bottom), (right, bottom)];
    let inside = |(u, v)| contains(kind, start, extent, (u - x) / w - 0.5, (v - y) / h - 0.5);
    let (cx, cy) = (x + w * 0.5, y + h * 0.5);
    if enclose {
        if !corners.into_iter().all(inside) {
            return false;
        }
        // A rectangle spanning the missing wedge can have all four corners inside.
        if kind != 2 || extent.abs() <= 180.0 {
            return true;
        }
        let theta = (-start).to_radians();
        return [theta, theta + (-extent).to_radians()]
            .into_iter()
            .all(|angle| {
                !crosses(
                    rect,
                    (cx, cy),
                    (cx + angle.cos() * w * 0.5, cy + angle.sin() * h * 0.5),
                )
            });
    }
    if width <= 0.0
        || height <= 0.0
        || extent == 0.0
        || left >= x + w
        || right <= x
        || top >= y + h
        || bottom <= y
    {
        return false;
    }
    let endpoint = |angle: f64| {
        let (sin, cos) = (-angle).to_radians().sin_cos();
        (x + (cos * 0.5 + 0.5) * w, y + (sin * 0.5 + 0.5) * h)
    };
    let first = endpoint(start);
    let last = endpoint(start + extent);
    // Check the four extrema beyond the endpoints and the centre.
    let xs = [cx, first.0, last.0];
    let ys = [cy, first.1, last.1];
    if (top..=bottom).contains(&cy)
        && ((xs.iter().all(|&u| u < right) && covers(start, extent, 0.0))
            || (xs.iter().all(|&u| u > left) && covers(start, extent, 180.0)))
    {
        return true;
    }
    if (left..=right).contains(&cx)
        && ((ys.iter().all(|&v| v > top) && covers(start, extent, 90.0))
            || (ys.iter().all(|&v| v < bottom) && covers(start, extent, 270.0)))
    {
        return true;
    }
    let cut = if kind == 2 || extent.abs() > 180.0 {
        crosses(rect, (cx, cy), first) || crosses(rect, (cx, cy), last)
    } else {
        crosses(rect, first, last)
    };
    cut || corners.into_iter().any(inside)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn segment(
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    start: f64,
    extent: f64,
    kind: i32,
    index: i32,
) -> (i32, f64, f64, f64, f64, f64, f64) {
    use std::f64::consts::FRAC_PI_2;
    let (rx, ry) = (width * 0.5, height * 0.5);
    let (cx, cy) = (x + rx, y + ry);
    let full = extent.abs() >= 360.0;
    let mut count = if full {
        4
    } else {
        (extent.abs() / 90.0).ceil() as i32
    };
    let step = if full {
        FRAC_PI_2.copysign(-extent)
    } else {
        (-extent / count as f64).to_radians()
    };
    let half = step * 0.5;
    let k = if full {
        0.5522847498307933_f64.copysign(step)
    } else {
        (4.0 / 3.0) * half.sin() / (1.0 + half.cos())
    };
    if k == 0.0 {
        count = 0;
    }
    let single = |tag, x, y| (tag, x, y, 0.0, 0.0, 0.0, 0.0);
    if rx < 0.0 || ry < 0.0 || index > count + kind {
        return single(-1, 0.0, 0.0);
    }
    let first = (-start % 360.0).to_radians();
    if index == 0 {
        return single(0, cx + rx * first.cos(), cy + ry * first.sin());
    }
    if index > count {
        return if index == count + kind {
            single(4, 0.0, 0.0)
        } else {
            single(1, cx, cy)
        };
    }
    let angle = first + step * (index - 1) as f64;
    let (s, c) = angle.sin_cos();
    let (t, d) = (angle + step).sin_cos();
    (
        3,
        cx + rx * (c - k * s),
        cy + ry * (s + k * c),
        cx + rx * (d + k * t),
        cy + ry * (t - k * d),
        cx + rx * d,
        cy + ry * t,
    )
}
