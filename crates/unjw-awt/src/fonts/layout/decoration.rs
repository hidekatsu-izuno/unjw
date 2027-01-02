//! Decorations span contiguous visual intervals of a logical style run.
//! Recompute the intervals after justification from the current caret edges.
use super::{
    Layout,
    abi::font_features::*,
    clip::path::{Path, Segment},
};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Purpose {
    Background,
    Draw,
    Outline,
    Pixels,
}

impl Layout {
    pub(super) fn decorate(&self, path: &mut Path, run: usize, origin: [f32; 2], purpose: Purpose) {
        let first = path.commands.len();
        let (flags, range) = if self.styles.is_empty() {
            (self.plain_features, 0..self.edges.len())
        } else {
            let style = &self.styles[run];
            let start = if run == 0 {
                0
            } else {
                self.styles[run - 1].end
            };
            (style.features, start..style.end)
        };
        let background = purpose == Purpose::Background
            || (purpose == Purpose::Pixels
                && flags & HAS_BACKGROUND != 0);
        if !background && flags & (STRIKE | (7 << UNDERLINE_SHIFT) | (7 << IM_UNDERLINE_SHIFT)) == 0
        {
            return;
        }
        let metrics = if self.styles.is_empty() {
            self.plain_lines
        } else {
            let style = &self.styles[run];
            if let Some(graphic) = style.graphic {
                let thickness = graphic.ascent / 12.;
                [
                    graphic.offset - graphic.ascent / 2.,
                    thickness,
                    graphic.offset + graphic.descent / 3.,
                    thickness,
                ]
            } else {
                style.strike.decorations(style.point_size)
            }
        };
        let mut vertical = [-self.metrics[1], self.metrics[1] + self.metrics[2]];
        if background && let Some(style) = self.styles.get(run) {
            vertical = if let Some(graphic) = style.graphic {
                [
                    graphic.offset - graphic.ascent,
                    graphic.ascent + graphic.descent,
                ]
            } else {
                let [up, down, _] = style.strike.lines(style.size);
                [-up, up + down]
            };
        }
        let mut spans: Vec<_> = self.edges[range]
            .iter()
            .filter(|[a, b]| a != b)
            .map(|&[a, b]| (a.min(b), a.max(b)))
            .collect();
        spans.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut spans = spans.into_iter().peekable();
        while let Some((left, mut right)) = spans.next() {
            while let Some(&(_, end)) = spans.peek().filter(|s| s.0 <= right) {
                right = right.max(end);
                spans.next();
            }
            let mut line = Line {
                path,
                x: origin[0] + left,
                y: origin[1],
                width: right - left,
                purpose,
            };
            if background {
                line.rect(0., vertical[0], line.width, vertical[1]);
                if purpose == Purpose::Background {
                    continue;
                }
            }
            let [strike, weight, underline, thickness] = metrics;
            if flags & STRIKE != 0 {
                line.stroke(strike, weight, 0);
            }
            for shift in [UNDERLINE_SHIFT, IM_UNDERLINE_SHIFT] {
                match (flags >> shift) & 7 {
                    1 => line.stroke(underline, thickness, 0),
                    n @ 2..=6 => line.stroke(underline + 1., if n == 3 { 2. } else { 1. }, n - 1),
                    _ => {}
                }
            }
        }
        self.map_polygons(path, first, origin);
    }
}

struct Line<'a> {
    path: &'a mut Path,
    x: f32,
    y: f32,
    width: f32,
    purpose: Purpose,
}

impl Line<'_> {
    fn stroke(&mut self, center: f32, thickness: f32, style: i32) {
        let (top, height) = if self.purpose == Purpose::Outline {
            (center - thickness / 2., thickness)
        } else {
            let height = thickness.round().max(1.);
            (center.floor() - (height / 2.).floor(), height)
        };
        let dash = match style {
            3 | 4 => 1.,
            5 => 4.,
            _ => {
                let extra = if style == 1 && self.purpose != Purpose::Outline {
                    1.
                } else {
                    0.
                };
                self.rect(0., top, self.width + extra, height);
                return;
            }
        };
        // A huge font or layout width must not expand into unbounded dash paths.
        let count = (self.width / (2. * dash)).ceil() as usize;
        if count > 65536 {
            self.rect(0., top, self.width, height);
            return;
        }
        for i in 0..count {
            let x = 2. * dash * i as f32;
            self.rect(
                x,
                if style == 4 { top - 1. } else { top },
                dash.min(self.width - x),
                height,
            );
            if style == 4 && x + 1. < self.width {
                self.rect(x + 1., top, 1f32.min(self.width - x - 1.), height);
            }
        }
    }

    fn rect(&mut self, left: f32, top: f32, width: f32, height: f32) {
        let (x, y) = (self.x + left, self.y + top);
        for (kind, a, b) in [
            (0, x, y),
            (1, x + width, y),
            (1, x + width, y + height),
            (1, x, y + height),
            (4, 0., 0.),
        ] {
            self.path.commands.push(Segment {
                kind,
                points: [[a as f64, b as f64], [0.; 2], [0.; 2]],
            });
        }
    }
}
