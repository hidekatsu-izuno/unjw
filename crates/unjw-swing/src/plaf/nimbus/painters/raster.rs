//! Scan conversion for Synth graphics targets that expose only AWT fillRect.
use super::*;
pub struct Raster<'a> {
    pub target: &'a mut dyn Graphics,
    pub bounds: Rectangle,
    pub mirror: bool,
    pub rotate: bool,
}
impl Paint<'_> {
    fn sample(self, x: f32, y: f32) -> u32 {
        let (stops, t) = match self {
            Paint::Solid(color) => return color,
            Paint::Linear {
                from: [u, v],
                to: [s, t],
                stops,
            } => {
                let (a, b) = (s - u, t - v);
                (
                    stops,
                    ((x - u) * a + (y - v) * b) / (a * a + b * b).max(f32::MIN_POSITIVE),
                )
            }
            Paint::Radial {
                center: [u, v],
                radius,
                stops,
            } => (stops, (x - u).hypot(y - v) / radius.max(f32::MIN_POSITIVE)),
        };
        let i = stops.partition_point(|&(at, _)| at <= t);
        if i == 0 {
            return stops[0].1;
        }
        let (start, a) = stops[i - 1];
        if let Some(&(end, b)) = stops.get(i) {
            derive_argb(a, b, (t - start) / (end - start))
        } else {
            a
        }
    }
}
impl Raster<'_> {
    pub fn new(target: &mut dyn Graphics, bounds: Rectangle) -> Raster<'_> {
        Raster {
            target,
            bounds,
            mirror: false,
            rotate: false,
        }
    }
    pub fn size(&self) -> Dimension {
        let r = self.bounds;
        if self.rotate {
            Dimension::new(r.height, r.width)
        } else {
            Dimension::new(r.width, r.height)
        }
    }
    fn run(&mut self, x: i32, y: i32, len: i32, color: u32) {
        if color >> 24 == 0 || len <= 0 {
            return;
        }
        let r = self.bounds;
        let x = if self.mirror {
            self.size().width - x - len
        } else {
            x
        };
        let area = if self.rotate {
            Rectangle::new(r.x + r.width - y - 1, r.y + x, 1, len)
        } else {
            Rectangle::new(r.x + x, r.y + y, len, 1)
        };
        self.target.fill(color, area)
    }
    fn span(&mut self, y: i32, left: f32, right: f32, paint: Paint<'_>) {
        let mut start = pixel(left).max(0);
        let end = pixel(right).min(self.size().width);
        if start >= end {
            return;
        }
        let row = y as f32 + 0.5;
        let mut color = paint.sample(start as f32 + 0.5, row);
        if !matches!(paint, Paint::Solid(_))
            && !matches!(paint,Paint::Linear{from:[a,_],to:[b,_],..} if a==b)
        {
            for x in start + 1..end {
                let next = paint.sample(x as f32 + 0.5, row);
                if next != color {
                    self.run(start, y, x - start, color);
                    start = x;
                    color = next
                }
            }
        }
        self.run(start, y, end - start, color)
    }
    fn rounded(&mut self, [x, y, w, h]: [f32; 4], rx: f32, ry: f32, paint: Paint<'_>) {
        if w <= 0. || h <= 0. {
            return;
        }
        for j in pixel(y).max(0)..pixel(y + h).min(self.size().height) {
            let d = j as f32 + 0.5 - y;
            let offset = if ry > 0. {
                let v = (1. - d.min(h - d) / ry).clamp(0., 1.);
                rx * (1. - (1. - v * v).sqrt())
            } else {
                0.
            };
            self.span(j, x + offset, x + w - offset, paint)
        }
    }
}
fn pixel(x: f32) -> i32 {
    (x - 0.5).ceil() as i32
}
type Point = [f32; 2];
fn mid(a: Point, b: Point) -> Point {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}
fn flatten(edges: &mut Vec<(Point, Point)>, [a, b, c, d]: [Point; 4], depth: u8) {
    let flat = (0..2).all(|i| {
        (3. * b[i] - 2. * a[i] - d[i])
            .abs()
            .max((3. * c[i] - a[i] - 2. * d[i]).abs())
            < 0.5
    });
    if flat || depth == 0 {
        edges.push((a, d));
        return;
    }
    let (p, q, r) = (mid(a, b), mid(b, c), mid(c, d));
    let (u, v) = (mid(p, q), mid(q, r));
    let m = mid(u, v);
    flatten(edges, [a, p, u, m], depth - 1);
    flatten(edges, [m, v, r, d], depth - 1)
}
impl Graphics2D for Raster<'_> {
    fn rectangle(&mut self, r: [f32; 4], arc: f32, paint: Paint<'_>) {
        self.rounded(
            r,
            arc.abs().min(r[2]) * 0.5,
            arc.abs().min(r[3]) * 0.5,
            paint,
        )
    }
    fn ellipse(&mut self, r: [f32; 4], paint: Paint<'_>) {
        self.rounded(r, r[2] * 0.5, r[3] * 0.5, paint)
    }
    fn path(&mut self, segments: &[Segment], paint: Paint<'_>) {
        let mut edges = Vec::new();
        let mut first = [0.; 2];
        let mut cursor = first;
        for &s in segments {
            match s {
                Segment::Move(p) => {
                    if first != cursor {
                        edges.push((cursor, first))
                    }
                    first = p;
                    cursor = p
                }
                Segment::Close => {
                    edges.push((cursor, first));
                    cursor = first
                }
                Segment::Line(p) => {
                    edges.push((cursor, p));
                    cursor = p
                }
                Segment::Curve([b, c, d]) => {
                    flatten(&mut edges, [cursor, b, c, d], 12);
                    cursor = d
                }
            }
        }
        if cursor != first {
            edges.push((cursor, first))
        }
        edges.retain(|(a, b)| a[1] != b[1]);
        let mut crossings = vec![];
        let top = edges
            .iter()
            .map(|(a, b)| pixel(a[1].min(b[1])))
            .min()
            .unwrap_or(0)
            .max(0);
        let bottom = edges
            .iter()
            .map(|(a, b)| pixel(a[1].max(b[1])))
            .max()
            .unwrap_or(0)
            .min(self.size().height);
        for y in top..bottom {
            let row = y as f32 + 0.5;
            crossings.clear();
            for &([x1, y1], [x2, y2]) in &edges {
                if (y1 <= row) != (y2 <= row) {
                    crossings.push((
                        x1 + (row - y1) * (x2 - x1) / (y2 - y1),
                        if y2 > y1 { 1 } else { -1 },
                    ))
                }
            }
            crossings.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            let mut winding = 0;
            let mut left = 0.;
            for &(x, delta) in &crossings {
                if winding == 0 {
                    left = x
                }
                winding += delta;
                if winding == 0 {
                    self.span(y, left, x, paint)
                }
            }
        }
    }
}
