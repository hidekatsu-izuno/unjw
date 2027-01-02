//! TextLayout.getBounds combines visual rectangles in baseline coordinates.
//! Rotate each component's complete rectangle only after adding decorations.
use super::*;
use abi::font_features::*;
use clip::path::{Path, Segment as Command};

struct Bounds {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Bounds {
    fn empty() -> Self {
        Self {
            left: f64::INFINITY,
            right: f64::NEG_INFINITY,
            top: f64::INFINITY,
            bottom: f64::NEG_INFINITY,
        }
    }

    fn include(&mut self, x: f64, y: f64) {
        self.left = self.left.min(x);
        self.right = self.right.max(x);
        self.top = self.top.min(y);
        self.bottom = self.bottom.max(y);
    }

    fn include_glyph(&mut self, font: &Face, size: f32, matrix: affine::Matrix, glyph: &Glyph) {
        // The stored position includes the font translation. A shear
        // changes the outline extrema, so transform the actual glyph.
        let [a, b, c, d, _, _] = matrix;
        if let Some([x, y, w, h]) = vector::glyph_ink(font, size, glyph.id as u32, [a, b, c, d]) {
            let left = glyph.x + x;
            let top = glyph.y + y;
            self.include(left as f64, top as f64);
            self.include((left + w) as f64, (top + h) as f64);
        }
    }

    fn append_rect(&self, path: &mut Path) {
        if self.left >= self.right || self.top >= self.bottom {
            return;
        }
        // GeneralPath.append(Rectangle2D) includes the explicit return edge.
        let points = self.corners();
        for (i, point) in points.into_iter().chain([points[0]]).enumerate() {
            path.commands.push(Command {
                kind: if i == 0 { 0 } else { 1 },
                points: [point.map(|v| v as f32 as f64), [0.; 2], [0.; 2]],
            });
        }
        path.commands.push(Command {
            kind: 4,
            points: [[0.; 2]; 3],
        });
    }

    fn corners(&self) -> [[f64; 2]; 4] {
        [
            [self.left, self.top],
            [self.right, self.top],
            [self.right, self.bottom],
            [self.left, self.bottom],
        ]
    }
}

impl Layout {
    // getBlackBoxBounds emits one rectangle per logical UTF-16 unit.
    // Ligatures, surrogate pairs and combining marks share cluster ink.
    pub(super) fn black_boxes(&self, face: &Face, range: std::ops::Range<usize>, path: &mut Path) {
        if range.is_empty() {
            return;
        }
        let mut runs = self.directional_runs();
        runs.sort_unstable_by_key(|(_, chars)| chars.start);
        for (indices, chars) in runs {
            if chars.end <= range.start || chars.start >= range.end {
                continue;
            }
            let run = self.styles.partition_point(|s| s.end <= chars.start);
            let style = self.styles.get(run);
            let glyphs = &self.glyphs[indices];
            let rtl = self.levels[chars.start] & 1 != 0;
            let first = if rtl { chars.end - 1 } else { chars.start };
            let [a, b] = self.edges[first];
            let origin = a.min(b) as f64;
            if let Some(graphic) = style.and_then(|s| s.graphic) {
                let [x, y, w, h] = graphic.bounds;
                for i in chars.start.max(range.start)..chars.end.min(range.end) {
                    let left = origin + (x + graphic.advance * (i - chars.start) as f32) as f64;
                    let top = (y + graphic.offset) as f64;
                    Bounds {
                        left,
                        top,
                        right: left + w as f64,
                        bottom: top + h as f64,
                    }
                    .append_rect(path);
                }
                continue;
            }
            let (font, size, matrix) = if let Some(s) = style {
                (&*s.strike.face, s.size, s.strike.matrix)
            } else {
                (
                    face,
                    self.plain_size,
                    self.plain_transform.map_or(pixels::IDENTITY, |(_, m)| m),
                )
            };
            let glyph_at = |i: usize| &glyphs[if rtl { glyphs.len() - 1 - i } else { i }];
            let mut index = 0;
            let mut start = chars.start;
            while index < glyphs.len() && start < range.end {
                let base = glyph_at(index);
                let mut bounds = Bounds::empty();
                bounds.include_glyph(font, size, matrix, base);
                index += 1;
                let mut end = chars.end;
                while index < glyphs.len() {
                    let next = glyph_at(index);
                    // A mark may have a distinct character index even though
                    // its strike advance is zero. Tracking does not change this.
                    if next.cluster > base.cluster && font.advance(next.id as u32, size) != 0. {
                        end = next.cluster as usize;
                        break;
                    }
                    bounds.include_glyph(font, size, matrix, next);
                    index += 1;
                }
                for i in start..end.min(range.end) {
                    // OpenJDK converts the previous right and bottom to
                    // extents again for each continuation after the first.
                    // The coordinates for that conversion are run-relative.
                    if i > start + 1 {
                        bounds.right -= bounds.left - origin;
                        bounds.bottom -= bounds.top;
                    }
                    if i >= range.start {
                        bounds.append_rect(path);
                    }
                }
                start = end;
            }
        }
        self.map_polygons(path, 0, [0.; 2]);
    }

    pub(super) fn visual_bounds(&self, face: &Face, path: &mut Path) {
        for (indices, chars) in self.directional_runs() {
            let run = self.styles.partition_point(|s| s.end <= chars.start);
            let style = self.styles.get(run);
            let basis = style.map_or(self.basis, |s| s.basis);
            let flags = style.map_or(self.plain_features, |s| s.features);
            let glyphs = &self.glyphs[indices];
            let mut left = f32::INFINITY;
            let mut right = f32::NEG_INFINITY;
            for &[a, b] in &self.edges[chars] {
                left = left.min(a).min(b);
                right = right.max(a).max(b);
            }
            let mut bounds = Bounds::empty();
            let (offset, top, bottom, underline, thickness) =
                if let Some(g) = style.and_then(|s| s.graphic) {
                    let [x, y, w, h] = g.bounds;
                    bounds.include((left + x) as f64, (g.offset + y) as f64);
                    bounds.include(
                        (left + x + w + g.advance * (glyphs.len() - 1) as f32) as f64,
                        (g.offset + y + h) as f64,
                    );
                    (
                        g.offset,
                        -g.ascent,
                        g.descent,
                        g.descent / 3.,
                        g.ascent / 12.,
                    )
                } else {
                    let (font, size, matrix, shift, lines) = if let Some(s) = style {
                        (
                            &*s.strike.face,
                            s.size,
                            s.strike.matrix,
                            s.strike.shift,
                            s.strike.decorations(s.point_size),
                        )
                    } else {
                        (
                            face,
                            self.plain_size,
                            self.plain_transform.map_or(pixels::IDENTITY, |(_, m)| m),
                            self.plain_shift,
                            self.plain_lines,
                        )
                    };
                    for glyph in glyphs {
                        bounds.include_glyph(font, size, matrix, glyph);
                    }
                    // An entirely blank glyph vector contributes its origin.
                    if bounds.left > bounds.right {
                        bounds.include(left as f64, 0.);
                    }
                    let d = matrix[3];
                    let [up, down, leading] = font.line_metrics(size);
                    (
                        0.,
                        shift - up * d as f32,
                        shift + (down + leading) * d as f32,
                        lines[2],
                        lines[3],
                    )
                };
            if flags
                & (HAS_BACKGROUND | STRIKE | (7 << UNDERLINE_SHIFT) | (7 << IM_UNDERLINE_SHIFT))
                != 0
            {
                // A strike extends the horizontal span but never the lower
                // draw limit. Backgrounds use the run's unclamped line metrics.
                let (top, bottom) = if flags & HAS_BACKGROUND != 0 {
                    (top, bottom)
                } else {
                    (0., 0.)
                };
                let mut limit = bottom.max(0.);
                for shift in [UNDERLINE_SHIFT, IM_UNDERLINE_SHIFT] {
                    let extra = match (flags >> shift) & 7 {
                        1 => thickness,
                        3 => 3.,
                        2 | 4..=6 => 2.,
                        _ => continue,
                    };
                    limit = limit.max(underline + extra);
                }
                bounds.include(left as f64, (offset + top) as f64);
                bounds.include(right as f64, (offset + limit) as f64);
            }
            // Map all four corners through this run, including its far edge
            // where the next run might have a different rotation or origin.
            let [x, y] = self.to_point(left as f64, 0., false);
            let [cos, sin, ..] = basis.rotate(pixels::IDENTITY);
            for (i, [u, v]) in bounds.corners().into_iter().enumerate() {
                let u = u - left as f64;
                let point = [x + cos * u - sin * v, y + sin * u + cos * v];
                path.commands.push(Command {
                    kind: if i == 0 { 0 } else { 1 },
                    points: [point, [0.; 2], [0.; 2]],
                });
            }
        }
    }
}
