//! Map a point to a leading or trailing UTF-16 hit. For a slanted run the
//! dividing line between the two halves of a character depends on height.
use super::*;

#[derive(Clone, Copy)]
struct Metrics {
    ascent: f32,
    descent: f32,
    slope: f32,
    shift: f32,
}
impl Layout {
    fn hit_metrics(&self, run: usize) -> Metrics {
        if self.styles.is_empty() {
            return Metrics {
                ascent: self.metrics[1],
                descent: self.metrics[2],
                slope: self.plain_transform.map_or(0., |(_, m)| strike::slope(m)),
                shift: self.plain_shift,
            };
        }
        let style = &self.styles[run];
        if let Some(g) = style.graphic {
            Metrics {
                ascent: g.ascent,
                descent: g.descent,
                slope: 0.,
                shift: g.offset,
            }
        } else {
            let [ascent, descent, _] = style.strike.lines(style.size);
            Metrics {
                ascent,
                descent,
                slope: strike::slope(style.strike.matrix),
                shift: style.strike.shift,
            }
        }
    }

    pub(super) fn hit_test(&self, x: f32, y: f32, bounds: Option<[f64; 2]>) -> i32 {
        let n = self.edges.len();
        if n == 0 {
            return i32::MIN;
        }
        let outside = |left: bool| {
            if left == (self.base == 0) {
                0
            } else {
                2 * n as i32 - 1
            }
        };
        if let Some([min, max]) = bounds {
            if f64::from(x) < min {
                return outside(true);
            }
            if f64::from(x) >= max {
                return outside(false);
            }
        }

        let mut run = 0;
        let mut metrics = self.hit_metrics(run);
        let mut min = f32::INFINITY;
        let mut max = f32::NEG_INFINITY;
        let mut best = f32::INFINITY;
        let mut index = 0;
        let mut leading = true;
        for (i, &[a, b]) in self.edges.iter().enumerate() {
            if !self.styles.is_empty() && i == self.styles[run].end {
                run += 1;
                metrics = self.hit_metrics(run);
            }
            let Metrics {
                ascent,
                descent,
                slope,
                shift,
            } = metrics;
            if bounds.is_none() {
                let upper = slope * (shift + ascent);
                let lower = slope * (shift - descent);
                min = min.min(a.min(b) + upper.min(lower));
                max = max.max(a.max(b) + upper.max(lower));
            }
            if !self.caret_stops[i] {
                continue;
            }
            let cy = (descent - ascent) * 0.5;
            let cx = (a + b) * 0.5 + (shift - cy) * slope;
            let dx = cx - x;
            let dy = cy - y;
            // Weight horizontal separation more heavily. Keep the first
            // logical character in a tie, including at bidi boundaries.
            let distance = 4. * dx * dx + dy * dy;
            if distance < best {
                best = distance;
                index = i;
                leading = (x < cx + dy * slope) == (self.levels[i] & 1 == 0);
            }
        }
        if bounds.is_none() {
            if x < min {
                return outside(true);
            }
            if x >= max {
                return outside(false);
            }
        }
        if leading {
            return 2 * index as i32;
        }
        let mut end = index + 1;
        while end < n && !self.caret_stops[end] {
            end += 1;
        }
        2 * end as i32 - 1
    }
}
