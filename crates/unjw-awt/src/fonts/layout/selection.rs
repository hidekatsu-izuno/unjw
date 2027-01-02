//! Selections refer to visual caret indices. Mapping through pixel positions
//! loses logical offsets at coincident carets, especially in UTF-16 clusters.
use super::*;
use clip::path::{Path, Segment};

type Side = ([f64; 2], Option<[f64; 2]>, [f64; 2]);

impl Layout {
    pub(super) fn visual_caret(&self, code: i32) -> usize {
        let n = self.edges.len();
        if code < 0 {
            return if self.base == 0 { 0 } else { n };
        }
        let i = code as usize / 2;
        if i >= n {
            return if self.base == 0 { n } else { 0 };
        }
        let v = self.order.as_ref().map_or(i, |o| o.visual[i]);
        v + usize::from((code & 1) as u8 != self.levels[i] & 1)
    }

    pub(super) fn ranges(&self, a: i32, b: i32) -> Vec<wasmtime::Val> {
        let (a, b) = (self.visual_caret(a), self.visual_caret(b));
        let selected = a.min(b)..a.max(b);
        let mut result = Vec::new();
        let mut inside = false;
        for i in 0..self.edges.len() {
            let visual = self.order.as_ref().map_or(i, |o| o.visual[i]);
            let include = selected.contains(&visual);
            if include != inside {
                result.push(wasmtime::Val::I32(i as i32));
                inside = include;
            }
        }
        if inside {
            result.push(wasmtime::Val::I32(self.edges.len() as i32));
        }
        result
    }

    // A shared caret bisects the space between the two run boundaries.
    fn caret_ends(&self, caret: usize) -> [f64; 2] {
        let edge = |v: usize, right: bool| {
            let i = self.order.as_ref().map_or(v, |o| o.logical[v]);
            let side = usize::from(right != (self.levels[i] & 1 != 0));
            let code = (i * 2 + side) as i32;
            [false, true].map(|bottom| self.caret_x(code, self.edges[i][side], bottom) as f64)
        };
        if caret == 0 {
            return edge(0, false);
        }
        if caret == self.edges.len() {
            return edge(caret - 1, true);
        }
        let before = edge(caret - 1, true);
        let after = edge(caret, false);
        [(before[0] + after[0]) * 0.5, (before[1] + after[1]) * 0.5]
    }

    pub(super) fn highlight(&self, visual: bool, a: i32, b: i32, rect: Option<[f64; 4]>) -> Path {
        let mut path = Path {
            tight: true,
            rule: 0,
            commands: Vec::new(),
        };
        let n = self.edges.len();
        if n == 0 {
            return path;
        }
        let [left, top, right, bottom] = rect.unwrap_or_else(|| {
            let mut left = f64::INFINITY;
            let mut right = f64::NEG_INFINITY;
            for (i, &edges) in self.edges.iter().enumerate() {
                for (side, x) in edges.into_iter().enumerate() {
                    for end in [false, true] {
                        let value = self.caret_x((2 * i + side) as i32, x, end) as f64;
                        left = left.min(value);
                        right = right.max(value);
                    }
                }
            }
            [left, -self.metrics[1] as f64, right, self.metrics[2] as f64]
        });
        if right < left || bottom < top {
            return path;
        }
        // The direction of the segment matters to PathIterator. Traverse
        // each caret from the lesser x, starting at the bottom for ties.
        let caret = |index| {
            let [hi, lo] = self.caret_ends(index);
            let slope = (((hi as f32 - lo as f32) as f64 / (bottom - top)) as f32) as f64;
            let intercept = (lo + slope * bottom) as f32 as f64;
            let (y0, y1) = if slope >= 0. {
                (bottom, top)
            } else {
                (top, bottom)
            };
            let mut x0 = intercept - y0 * slope;
            let mut x1 = intercept - y1 * slope;
            let mut bend = None;
            // Horizontal TextLayout clips one side at a time. At the
            // opposite edge the entire caret can collapse onto the border.
            if x0 < left {
                if slope > 0. && x1 > left {
                    bend = Some([left, y1 + (x1 - left) / slope]);
                    x1 = x1.min(right);
                } else {
                    x1 = left;
                }
                x0 = left;
            } else if x1 > right {
                if slope < 0. && x0 < right {
                    bend = Some([right, y0 + (x0 - right) / slope]);
                } else {
                    x0 = right;
                }
                x1 = right;
            }
            ([x0, y0], bend, [x1, y1])
        };
        let border = |x| ([x, bottom], None, [x, top]);
        let mut strip = |(a, ab, b): Side, (c, cd, d): Side| {
            for (i, point) in [Some(a), ab, Some(b), Some(d), cd, Some(c)]
                .into_iter()
                .flatten()
                .enumerate()
            {
                path.commands.push(Segment {
                    kind: if i == 0 { 0 } else { 1 },
                    points: [point.map(|v| v as f32 as f64), [0.; 2], [0.; 2]],
                });
            }
            path.commands.push(Segment {
                kind: 4,
                points: [[0.; 2]; 3],
            });
        };
        let (extend_left, extend_right) = if visual {
            let (first, last) = (self.visual_caret(a), self.visual_caret(b));
            strip(caret(first.min(last)), caret(first.max(last)));
            (first.min(last) == 0, first.max(last) == n)
        } else {
            let start = a.min(b) as usize;
            let end = a.max(b) as usize;
            if end > n {
                return path;
            }
            let mut i = start;
            if start == end {
                let edge = caret(self.visual_caret(2 * a));
                strip(edge, edge);
            }
            while i < end {
                let begin = i;
                i += 1;
                while i < end && self.levels[i] & 1 == self.levels[begin] & 1 {
                    i += 1;
                }
                let first = self.visual_caret(2 * begin as i32);
                let last = self.visual_caret(2 * i as i32 - 1);
                strip(caret(first.min(last)), caret(first.max(last)));
            }
            let edges = (start == 0 && start != end, end == n && start != end);
            if self.base == 0 {
                edges
            } else {
                (edges.1, edges.0)
            }
        };
        // End extensions are appended only for nonempty integer bounds.
        let nonempty = |edge: Side, x: f64| {
            let x = x as f32;
            let lo = (edge.0[0] as f32).min(x);
            let hi = (edge.2[0] as f32).max(x);
            lo.floor() < hi.ceil() && (top as f32).floor() < (bottom as f32).ceil()
        };
        if extend_left && nonempty(caret(0), left) {
            strip(border(left), caret(0));
        }
        if extend_right && nonempty(caret(n), right) {
            strip(caret(n), border(right));
        }
        self.map_polygons(&mut path, 0, [0.; 2]);
        path
    }
}
