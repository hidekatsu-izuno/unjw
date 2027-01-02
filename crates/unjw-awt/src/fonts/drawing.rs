//! Headless Graphics2D coverage. Compositing, paint color and destination
//! clipping belong to the Java image model, independently of rasterization.
use super::affine::Matrix;
use super::engine::{Face, Glyph, PathElement};
use skia_rs::prelude::{Canvas, Color, Paint, PathBuilder, Point, Rect, Style, Surface};

pub(super) fn mask(
    width: i32,
    height: i32,
    transform: Option<Matrix>,
    antialias: bool,
    draw: impl FnOnce(&mut Canvas<'_>, &mut Paint),
) -> Option<Vec<u8>> {
    // The Skia raster backend allocates four bytes per pixel. Bound temporary
    // memory before allocating, including for untrusted archive dimensions.
    if width <= 0 || height <= 0 || width.checked_mul(height)? > 64 * 1024 * 1024 {
        return None;
    }
    let mut surface = Surface::new_raster_n32_premul(width, height)?;
    let mut paint = Paint::default();
    paint
        .set_color32(Color::WHITE)
        .set_anti_alias(antialias)
        .set_stroke_width(0.);
    {
        let mut canvas = surface.canvas();
        if let Some(matrix) = transform {
            let [a, b, c, d, e, f] = matrix.map(|v| v as f32);
            if ![a, b, c, d, e, f].into_iter().all(f32::is_finite) || a * d == b * c {
                return Some(vec![0; (width * height) as usize]);
            }
            canvas.set_matrix(&skia_rs::prelude::Matrix {
                values: [a, c, e, b, d, f, 0., 0., 1.],
            });
            paint.set_stroke_width(1.);
        }
        draw(&mut canvas, &mut paint);
    }

    let stride = surface.row_bytes();
    let mut pixels = surface.into_pixels();
    // Compact alpha in place to avoid a second image-sized allocation.
    let mut dst = 0;
    for row in 0..height as usize {
        for col in 0..width as usize {
            pixels[dst] = pixels[row * stride + col * 4 + 3];
            dst += 1;
        }
    }
    pixels.truncate(dst);
    Some(pixels)
}

// Match the integer stepping in desktop/image/line.rs. Clip the major axis
// before iterating and round ties toward the endpoint even for negative slopes.
pub(super) fn polygon_edge(
    pixels: &mut [u8],
    width: i32,
    height: i32,
    (x, y): (i32, i32),
    (u, v): (i32, i32),
) {
    let steep = y.abs_diff(v) > x.abs_diff(u);
    let (a, b, end, other, limit) = if steep {
        (y, x, v, u, height)
    } else {
        (x, y, u, v, width)
    };
    let major = u64::from(a.abs_diff(end));
    let minor = u64::from(b.abs_diff(other));
    let sign = if other < b { -1 } else { 1 };
    for pos in a.min(end).max(0)..=a.max(end).min(limit - 1) {
        let step = u64::from(pos.abs_diff(a));
        let offset = (step * minor + major / 2) / major.max(1);
        let across = (i64::from(b) + sign * offset as i64) as i32;
        let (col, row) = if steep { (across, pos) } else { (pos, across) };
        if (0..width).contains(&col) && (0..height).contains(&row) {
            pixels[(row * width + col) as usize] = 255;
        }
    }
}

pub(super) fn line(canvas: &mut Canvas<'_>, paint: &Paint, x: i32, y: i32, w: i32, h: i32) {
    // Skia's hairline spans are half-open, while Java includes both
    // endpoints. Place samples at pixel centers and fill both caps.
    let mut a = Point::new(x as f32 + 0.5, y as f32 + 0.5);
    let mut b = Point::new(w as f32 + 0.5, h as f32 + 0.5);
    // For exact half-pixel ties Java rounds toward the end of the
    // line, whereas Skia always rounds toward the larger coordinate.
    if w.abs_diff(x) > h.abs_diff(y) && h < y {
        a.y = a.y.next_down();
        b.y = b.y.next_down();
    } else if h.abs_diff(y) > w.abs_diff(x) && w < x {
        a.x = a.x.next_down();
        b.x = b.x.next_down();
    }
    canvas.draw_line(a, b, paint);
    for p in [a, b] {
        canvas.draw_rect(&Rect::from_xywh(p.x - 0.5, p.y - 0.5, 1., 1.), paint);
    }
}

const MAX_OVAL_DIAMETER: i32 = 512;

// The untransformed Java hairline grid is centered on integer pixel indices.
// Quantize offsets before reflecting them, so a tie at half a pixel cannot
// move both sides of an ellipse in the same direction.
pub(super) fn ellipse_outline(
    canvas: &mut Canvas<'_>,
    paint: &Paint,
    shape: &super::clip::Clip,
    dx: i32,
    dy: i32,
) -> bool {
    let Some(([x, y], [rx, ry])) = shape.ellipse_axes() else {
        return false;
    };
    // As for drawOval, retain Skia's clipped path for large quadrants.
    if 2. * rx.max(ry) > f64::from(MAX_OVAL_DIAMETER) {
        return false;
    }
    let (cx, cy) = (x + f64::from(dx), y + f64::from(dy));
    let diagonal = rx.hypot(ry);
    // Switch from columns to rows at the point of unit slope.
    for (u, v, swap) in [(rx, ry, false), (ry, rx, true)] {
        for i in 0..=(u * u / diagonal).floor() as i32 {
            let t = f64::from(i) / u;
            let j = (v * (1. - t * t).max(0.).sqrt()).round();
            let (a, b) = if swap { (j, f64::from(i)) } else { (f64::from(i), j) };
            for px in [cx - a, cx + a] {
                for py in [cy - b, cy + b] {
                    canvas.draw_rect(&Rect::from_xywh(px as f32, py as f32, 1., 1.), paint);
                }
            }
        }
    }
    true
}

// The Java2D outline represents each quadrant with a cubic. Snap the
// segment's intersections with the pixel grid before drawing the hairline.
fn outline_oval(canvas: &mut Canvas<'_>, paint: &Paint, x: i32, y: i32, w: i32, h: i32) {
    fn snap(a: [f64; 2], b: [f64; 2]) -> [i32; 2] {
        let mut t = 1.;
        if a[0].fract() != 0. && a[1].fract() != 0. {
            for axis in 0..2 {
                let v = a[axis];
                let delta = b[axis] - v;
                if delta != 0. {
                    let edge = if delta > 0. { v.ceil() } else { v.floor() };
                    t = f64::min(t, (edge - v) / delta);
                }
            }
        } else {
            t = 0.;
        }
        std::array::from_fn(|i| {
            (a[i] + (t * (b[i] - a[i]) * 1024.).trunc() / 1024. + 0.5).floor() as i32
        })
    }
    let rx = w as f64 / 2.;
    let ry = h as f64 / 2.;
    let cx = x as f64 + rx;
    let cy = y as f64 + ry;
    // Cubic control distance as a fraction of the radius.
    let k = 4. * (std::f64::consts::SQRT_2 - 1.) / 3.;
    let mut a = [cx + rx, cy];
    for quadrant in 0..4 {
        let point = |c: f64, s: f64| {
            let (dx, dy) = match quadrant {
                0 => (c, s),
                1 => (-s, c),
                2 => (-c, -s),
                _ => (s, -c),
            };
            [(cx + rx * dx) as f32, (cy + ry * dy) as f32]
        };
        let (p, q, r, end) = (point(1., 0.), point(1., k), point(k, 1.), point(0., 1.));
        // Evaluate the cubic at eighths. Java2D's ProcessPath uses seven
        // fractional bits for the cubic term and a 1/1024 pixel grid. Its
        // first difference rounds half the quadratic coefficient down.
        let samples = |axis: usize| {
            let (p, q, r, end) = (p[axis], q[axis], r[axis], end[axis]);
            let cubic = ((-p + 3. * q - 3. * r + end) * 128.) as i64;
            let twice_quad = ((3. * p - 6. * q + 3. * r) * 2048.) as i64;
            let linear = ((-3. * p + 3. * q) * 8192.) as i64;
            move |n: i64| {
                // Use sixteenths of the parameter range so a step can
                // be halved without losing the cubic's fixed-point bits.
                let delta = cubic * n * n * n
                    + twice_quad * n * (n - 2)
                    + 4 * ((twice_quad >> 1) + linear) * n;
                f64::from(p) + delta as f64 / 524288.
            }
        };
        let (xs, ys) = (samples(0), samples(1));
        let at = |i| [xs(i), ys(i)];
        let mut i = 0;
        let mut fine = false;
        while i < 16 {
            // Refine where the second difference exceeds four pixels.
            // Resume coarse sampling only at aligned, subpixel steps.
            if i % 2 == 0 {
                fine = if fine {
                    (0..2).any(|axis| (at(i + 1)[axis] - at(i)[axis]).abs() > 0.5)
                } else {
                    (0..2).any(|axis| {
                        (at(i)[axis] - 2. * at(i + 2)[axis] + at(i + 4)[axis]).abs() > 4.
                    })
                };
            }
            i += if fine { 1 } else { 2 };
            let b = if i == 16 {
                end.map(f64::from)
            } else {
                at(i).map(|v| (v * 1024.).floor() / 1024.)
            };
            if a.map(f64::floor) != b.map(f64::floor) || a == b {
                let [x, y] = snap(a, b);
                let [x2, y2] = snap(b, a);
                // These short segments are bounded by the quadrant. Use
                // integer interpolation for exact ties in either direction.
                let dx = x2 - x;
                let dy = y2 - y;
                let length = dx.abs().max(dy.abs());
                for step in 0..=length {
                    let offset =
                        |d: i32| d.signum() * ((2 * d.abs() * step + length) / (2 * length.max(1)));
                    canvas.draw_rect(
                        &Rect::from_xywh((x + offset(dx)) as f32, (y + offset(dy)) as f32, 1., 1.),
                        paint,
                    );
                }
            }
            a = b;
        }
    }
}

pub(super) fn shape(
    width: i32,
    height: i32,
    transform: Option<Matrix>,
    antialias: bool,
    op: i32,
    [x, y, w, h]: [i32; 4],
) -> Option<Vec<u8>> {
    if !(0..=4).contains(&op) {
        return None;
    }
    // Rasterize the default thin pen in device space when reducing
    // scale. A subpixel stroke can otherwise miss every sample.
    if !antialias
        && matches!(op, 1 | 2)
        && let Some([sx, 0., 0., sy, tx, ty]) = transform
        && sx > 0.
        && sx <= 1.
        && sy > 0.
        && sy <= 1.
        && (sx < 1. || sy < 1.)
        && tx.is_finite()
        && ty.is_finite()
    {
        let x0 = f64::from(x);
        let y0 = f64::from(y);
        let x1 = f64::from(w) + if op == 2 { x0 } else { 0. };
        let y1 = f64::from(h) + if op == 2 { y0 } else { 0. };
        let [left, right] = [x0, x1].map(|v| (v * sx + tx).floor() as i32);
        let [top, bottom] = [y0, y1].map(|v| (v * sy + ty).floor() as i32);
        return mask(width, height, None, false, |canvas, paint| {
            if op == 1 {
                line(canvas, paint, left, top, right, bottom);
            } else if w >= 0 && h >= 0 {
                line(canvas, paint, left, top, right, top);
                line(canvas, paint, left, bottom, right, bottom);
                line(canvas, paint, left, top, left, bottom);
                line(canvas, paint, right, top, right, bottom);
            }
        });
    }
    mask(width, height, transform, antialias, |canvas, paint| {
        if op == 1 {
            if transform.is_some() {
                paint.set_style(Style::Stroke);
                canvas.draw_line(
                    Point::new(x as f32, y as f32),
                    Point::new(w as f32, h as f32),
                    paint,
                );
            } else {
                line(canvas, paint, x, y, w, h);
            }
            return;
        }
        if w < 0 || h < 0 || ((op == 0 || op == 3) && (w == 0 || h == 0)) {
            return;
        }
        // SmallPrimitives (JDK-8047070): there is no interior row between
        // the two sides of a one-pixel outline. Include both endpoints.
        if !antialias && transform.is_none() && op >= 3 {
            let edge = i32::from(op == 4);
            if w.min(h) <= 2 - edge {
                canvas.draw_rect(
                    &Rect::from_xywh(x as f32, y as f32, w as f32 + edge as f32, h as f32 + edge as f32),
                    paint,
                );
                return;
            }
        }
        // Large ovals require adaptive subdivision. Use Skia's native
        // clipped conic path once a quadrant exceeds 256 pixels.
        if !antialias && transform.is_none() && op == 4 && w > 0 && h > 0 && w.max(h) <= MAX_OVAL_DIAMETER {
            outline_oval(canvas, paint, x, y, w, h);
            return;
        }
        if op == 2 || op == 4 {
            paint.set_style(Style::Stroke);
        }
        let rect = Rect::from_xywh(x as f32, y as f32, w as f32, h as f32);
        if op < 3 {
            canvas.draw_rect(&rect, paint);
        } else if transform.is_some() {
            canvas.draw_oval(&rect, paint);
        } else {
            // Sample the ellipse on the JDK integer grid. A filled span
            // includes its left endpoint and excludes its right endpoint.
            let edge = |v: f32| {
                if op == 3 {
                    (v + 0.5).next_down()
                } else {
                    v + 0.5
                }
            };
            let oval = Rect::new(
                edge(rect.left),
                rect.top + 0.5,
                edge(rect.right),
                rect.bottom + 0.5,
            );
            canvas.draw_oval(&oval, paint);
        }
    })
}

pub(super) fn glyphs(
    width: i32,
    height: i32,
    transform: Option<Matrix>,
    antialias: bool,
    face: &Face,
    size: f32,
    run: &[Glyph],
    x: f32,
    y: f32,
) -> Option<Vec<u8>> {
    if !size.is_finite() || !x.is_finite() || !y.is_finite() {
        return None;
    }
    mask(width, height, transform, antialias, |canvas, paint| {
        for glyph in run {
            if glyph.id < 0 || glyph.id >= face.count() {
                continue;
            }
            let (ox, oy) = (x + glyph.x, y + glyph.y);
            if !ox.is_finite() || !oy.is_finite() {
                continue;
            }
            let Some(outline) = face.outline(glyph.id as u32, size) else {
                continue;
            };
            let mut path = PathBuilder::new();
            for command in outline {
                match command {
                    PathElement::Move(x, y) => path.move_to(ox + x, oy + y),
                    PathElement::Line(x, y) => path.line_to(ox + x, oy + y),
                    PathElement::Quad(cx, cy, x, y) => {
                        path.quad_to(ox + cx, oy + cy, ox + x, oy + y)
                    }
                    PathElement::Cubic(ax, ay, bx, by, x, y) => {
                        path.cubic_to(ox + ax, oy + ay, ox + bx, oy + by, ox + x, oy + y)
                    }
                    PathElement::Close => path.close(),
                };
            }
            canvas.draw_path(&path.build(), paint);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(op: i32, coordinates: [i32; 4]) -> Vec<String> {
        let mask = shape(9, 7, None, false, op, coordinates).unwrap();
        assert_eq!(mask.len(), 63);
        mask.as_chunks::<9>()
            .0
            .iter()
            .map(|row| {
                row.iter()
                    .map(|v| match v {
                        0 => '.',
                        255 => '#',
                        _ => panic!("expected binary mask"),
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn rectangles_and_lines_use_java_endpoints() {
        assert_eq!(rows(0, [1, 1, 6, 4])[1], ".######..");
        let outline = rows(2, [1, 1, 6, 4]);
        assert_eq!(outline[1], ".#######.");
        assert_eq!(outline[2], ".#.....#.");
        assert_eq!(outline[5], ".#######.");
        assert_eq!(rows(1, [1, 1, 7, 4])[1], ".#.......");
        assert_eq!(rows(1, [7, 4, 1, 1])[1], ".##......");
        assert_eq!(rows(1, [3, 3, 3, 3])[3], "...#.....");
    }

    #[test]
    fn oval_coverage() {
        assert_eq!(rows(4, [1, 1, 6, 4])[2], ".##...##.");
        let filled = rows(3, [1, 1, 6, 4]);
        assert_eq!(filled[1], ".........");
        assert_eq!(filled[2], "..#####..");
        assert_eq!(filled[3], ".######..");
        assert_eq!(rows(4, [1, 1, 7, 5])[2], "..#....#.");
    }

    #[test]
    fn validates_dimensions_and_clips_to_surface() {
        assert!(shape(i32::MAX, i32::MAX, None, false, 0, [0; 4]).is_none());
        assert!(shape(-2, 2, None, false, 0, [0; 4]).is_none());
        assert!(
            shape(3, 1, None, false, 0, [0, 0, -1, 1])
                .unwrap()
                .iter()
                .all(|v| *v == 0)
        );
        assert_eq!(
            shape(3, 1, None, false, 0, [-1, 0, 3, 1]).unwrap(),
            [255, 255, 0]
        );
    }

    #[test]
    fn draws_glyph_outlines_with_baseline_and_counter() {
        let Ok(data) = std::fs::read("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf") else {
            return;
        };
        let face = Face::new(data).unwrap();
        let size = 24.;
        let (run, _, _) = face.layout(&[b'O' as u16], size);
        let pixels = glyphs(32, 32, None, false, &face, size, &run, 2., 24.).unwrap();
        let row = &pixels[16 * 32..17 * 32];
        assert!(row.iter().any(|v| *v != 0));
        assert_eq!(row[11], 0);
        assert!(pixels[25 * 32..].iter().all(|v| *v == 0));
    }
}
