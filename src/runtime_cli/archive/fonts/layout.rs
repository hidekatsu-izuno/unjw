//! Immutable results for TextLayout. Level indices address UTF-16 units.
use crate::runtime_cli::archive::object::RootedGcExt as _;
use super::*;
mod baseline;
use baseline::Basis;
mod decoration;
mod hit;
mod selection;
mod visual;
use decoration::Purpose;
fn decorated(flags: i32) -> bool {
    use abi::font_features::*;
    flags
        & (HAS_FOREGROUND
            | HAS_BACKGROUND
            | STRIKE
            | (7 << UNDERLINE_SHIFT)
            | (7 << IM_UNDERLINE_SHIFT))
        != 0
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Spacing {
    Fixed,
    Whitespace,
    Intercharacter,
}

impl Spacing {
    fn of(unit: u16) -> Self {
        if super::super::string_text::whitespace(unit) {
            Self::Whitespace
        } else if matches!(unit,0x4e00..=0x9fff|0xac00..=0xd7af|0xf900..=0xfaff) {
            Self::Intercharacter
        } else {
            Self::Fixed
        }
    }
}

#[derive(Clone)]
struct Layout {
    // Logical UTF-16 text after numeric shaping, shared by justified copies.
    text: Arc<[u16]>,
    basis: Basis,
    path: Vec<baseline::Segment>,
    plain_source: Option<Box<Style>>,
    fractional: i32,
    plain_features: i32,
    plain_size: f32,
    plain_lines: [f32; 4],
    plain_shift: f32,
    plain_transform: Option<(f32, affine::Matrix)>,
    styles: Vec<Style>,
    glyphs: Vec<Glyph>,
    spacing: Vec<Spacing>,
    justified: bool,
    justify_ratio: f32,
    justify_limit: usize,
    visible_edge: Option<usize>,
    base: u8,
    levels: Vec<u8>,
    order: Option<VisualOrder>,
    metrics: [f32; 8],
    baseline: usize,
    offsets: [f32; 3],
    edges: Vec<[f32; 2]>,
    caret_stops: Vec<bool>,
}

// Keep both permutations for mixed text. Plain LTR layouts use the
// identity mapping and need no extra storage.
#[derive(Clone)]
struct VisualOrder {
    logical: Vec<usize>,
    visual: Vec<usize>,
}

impl VisualOrder {
    fn new(levels: &[u8]) -> Option<Self> {
        if levels.iter().all(|level| level & 1 == 0) {
            return None;
        }
        let levels = levels
            .iter()
            .map(|&n| unicode_bidi::Level::new(n).unwrap())
            .collect::<Vec<_>>();
        let logical = unicode_bidi::BidiInfo::reorder_visual(&levels);
        let mut visual = vec![0; logical.len()];
        for (i, &offset) in logical.iter().enumerate() {
            visual[offset] = i;
        }
        Some(Self { logical, visual })
    }
}

impl Layout {
    // TextLayout indexes justification records by visual glyph ordinal
    // within each directional style run. Shaping clusters are UTF-16 offsets
    // and can skip units for ligatures, combining marks and surrogate pairs.
    fn directional_runs(&self) -> Vec<(std::ops::Range<usize>, std::ops::Range<usize>)> {
        let mut runs = Vec::new();
        let mut first = 0;
        while let Some(g) = self.glyphs.get(first) {
            let k = g.cluster as usize;
            let style = self.styles.partition_point(|s| s.end <= k);
            let min = if style == 0 {
                0
            } else {
                self.styles[style - 1].end
            };
            let max = self.styles.get(style).map_or(self.edges.len(), |s| s.end);
            let mut start = k;
            let mut end = k + 1;
            while start > min && self.levels[start - 1] == self.levels[k] {
                start -= 1;
            }
            while end < max && self.levels[end] == self.levels[k] {
                end += 1;
            }
            let chars = start..end;
            let mut last = first + 1;
            while last < self.glyphs.len() && chars.contains(&(self.glyphs[last].cluster as usize))
            {
                last += 1;
            }
            runs.push((first..last, chars));
            first = last;
        }
        runs
    }

    fn line_break_index(&self, start: i32, mut width: f32) -> i32 {
        const EPSILON: f32 = 0.005;
        let mut i = start as usize;
        while i < self.edges.len() {
            let run = self.styles.partition_point(|s| s.end <= i);
            let Some(style) = self.styles.get(run).or(self.plain_source.as_deref()) else {
                break;
            };
            let limit = style.end.min(self.edges.len());
            if let Some(graphic) = style.graphic {
                // GraphicComponent reports a count relative to the run origin,
                // even when measurement starts partway through the run.
                let first = if run == 0 {
                    0
                } else {
                    self.styles[run - 1].end
                };
                let count = ((width / graphic.advance) as i32).min((limit - i) as i32);
                if count < (limit - first) as i32 {
                    return (first as i32).wrapping_add(count);
                }
                width -= graphic.advance * count as f32;
                i = limit;
                continue;
            }

            // A line can omit its last positive tracking gap. Charge the
            // full advance if measurement continues into another run.
            let level = self.levels[i];
            let mut available = width + style.break_tracking.max(0.);
            if available < -EPSILON || available.is_nan() {
                return i as i32 - 1;
            }
            // Glyph positions include transformed tracking, whereas line
            // fitting uses the font's integer point size before transforms.
            let gap = style.tracking * style.strike.axes().0;
            let mut used = 0.;
            while i < limit && self.levels[i] == level {
                let [a, b] = self.edges[i];
                let mut advance = if level & 1 == 0 { b - a } else { a - b };
                if advance != 0. {
                    advance += style.break_tracking - gap;
                }
                available -= advance;
                if available < -EPSILON {
                    return i as i32;
                }
                used += advance;
                i += 1;
            }
            width -= used;
        }
        i as i32
    }

    fn justify(&mut self, width: f32) {
        let limit = self.justify_limit;
        if limit == 0 || self.justify_ratio == 0. {
            return;
        }
        let used: f32 = self.edges[..limit].iter().map(|[a, b]| (b - a).abs()).sum();
        let delta = (width - used) * self.justify_ratio;
        if delta == 0. {
            return;
        }
        // Whitespace takes priority. Only interior sides contribute to the
        // weight, so outer margins and trailing whitespace stay unchanged.
        let runs = self.directional_runs();
        let mut indices = vec![None; self.glyphs.len()];
        let mut first = indices.len();
        let mut last = 0;
        for (glyphs, chars) in &runs {
            let rtl = self.levels[chars.start] & 1 != 0;
            // Java clips the visual glyph range by the number of included
            // UTF-16 units, counting from the right for a reversed run.
            let count = glyphs.len().min(limit.saturating_sub(chars.start));
            // GraphicComponent has no justification records. Its placeholder
            // glyphs move with preceding runs but never define an outer edge.
            if count != 0 && self.glyphs[glyphs.start].id != -1 {
                let start = if rtl {
                    glyphs.end - count
                } else {
                    glyphs.start
                };
                first = first.min(start);
                last = last.max(start + count - 1);
            }
            for (ordinal, i) in glyphs.clone().take(chars.len()).enumerate() {
                indices[i] = Some(if rtl {
                    chars.end - 1 - ordinal
                } else {
                    chars.start + ordinal
                });
            }
        }
        if first >= last {
            return;
        }
        let mut slots = vec![(Spacing::Fixed, 0.); self.glyphs.len()];
        let mut priority = Spacing::Intercharacter;
        for i in first..=last {
            let Some(k) = indices[i] else { continue };
            if self.glyphs[i].id == -1 || self.edges[k][0] == self.edges[k][1] {
                continue;
            }
            let kind = self.spacing[k];
            if kind == Spacing::Fixed {
                continue;
            }
            if kind == Spacing::Whitespace {
                priority = kind;
            }
            let size = if self.styles.is_empty() {
                self.plain_size
            } else {
                self.styles[self.styles.partition_point(|s| s.end <= k)].size
            };
            slots[i] = (kind, size);
        }
        let total: f32 = slots
            .iter()
            .enumerate()
            .filter(|(_, (kind, _))| *kind == priority)
            .map(|(i, (_, size))| size * (usize::from(i != first) + usize::from(i != last)) as f32)
            .sum();
        if total == 0. {
            return;
        }
        // The whitespace allowance is on the right only. Once exhausted,
        // both interior sides absorb the remainder by font size. A leading
        // space has only one interior side, so its share changes at the limit.
        let mut right_limit = 0.;
        let mut unit = delta / total;
        if priority == Spacing::Whitespace {
            let allowance = if delta > 0. { 1. } else { -0.25 };
            let capacity: f32 = slots[first..last]
                .iter()
                .filter(|(kind, _)| *kind == priority)
                .map(|(_, size)| allowance * size)
                .sum();
            if delta.abs() >= capacity.abs() {
                right_limit = allowance;
                unit = (delta - capacity) / total;
            }
        }
        let boundary = self.visible_edge.map(|k| {
            let side = usize::from((self.levels[k] ^ self.base) & 1 == 0);
            (k, side, self.edges[k][side])
        });
        let mut offset = 0.;
        for (glyphs, chars) in runs {
            // Extra character records retain their position in this run but
            // still move with the advance of preceding runs.
            let rtl = self.levels[chars.start] & 1 != 0;
            let remaining = chars.len().saturating_sub(glyphs.len());
            let extra = if rtl {
                chars.start..chars.start + remaining
            } else {
                chars.end - remaining..chars.end
            };
            for edge in &mut self.edges[extra] {
                edge[0] += offset;
                edge[1] += offset;
            }
            for i in glyphs {
                let g = &mut self.glyphs[i];
                let (kind, size) = slots[i];
                let weight = if kind == priority { size } else { 0. };
                let before = if i == first { 0. } else { unit * weight };
                let after = if i == last {
                    0.
                } else {
                    (unit + right_limit) * weight
                };
                if kind == Spacing::Intercharacter {
                    offset += before;
                }
                g.x += offset;
                let Some(k) = indices[i] else { continue };
                let left = usize::from(rtl);
                self.edges[k][left] += offset;
                if kind == Spacing::Whitespace {
                    g.advance += before + after;
                    offset += before + after;
                }
                self.edges[k][1 - left] += offset;
                if kind == Spacing::Intercharacter {
                    offset += after;
                }
            }
        }
        self.metrics[0] += offset;
        // Trailing spaces may move independently from the visible text.
        self.metrics[4] += match boundary {
            Some((k, side, old)) if self.base == 0 => self.edges[k][side] - old,
            Some((k, side, old)) => offset - (self.edges[k][side] - old),
            None => offset,
        };
    }

    // Caret endpoints follow the hit run's natural height. At the two
    // paragraph boundaries use the full line metrics.
    fn caret_vertical(&self, code: i32, op: i32) -> f32 {
        let i = (code >> 1) as usize;
        let (top, bottom, offset) = if i >= self.edges.len() || self.styles.is_empty() {
            (-self.metrics[1], self.metrics[2], 0.)
        } else {
            let style = &self.styles[self.styles.partition_point(|s| s.end <= i)];
            if let Some(g) = style.graphic {
                let top = g.offset - g.ascent;
                let bottom = g.offset + g.descent;
                match g.alignment {
                    -1 => (top, bottom + 2., g.offset),
                    -2 => (top - 2., bottom, g.offset),
                    _ => (top, bottom, g.offset),
                }
            } else {
                let [a, d, _] = style.strike.lines(style.size);
                (-a, d, 0.)
            }
        };
        match op {
            11 => top,
            12 => bottom,
            _ => offset,
        }
    }

    fn caret_x(&self, code: i32, x: f32, bottom: bool) -> f32 {
        let i = (code >> 1) as usize;
        if i >= self.edges.len() {
            return x;
        }
        let (angle, shift) = if self.styles.is_empty() {
            (
                self.plain_transform
                    .map_or(0., |(_, matrix)| strike::slope(matrix)),
                self.plain_shift,
            )
        } else {
            let style = &self.styles[self.styles.partition_point(|s| s.end <= i)];
            if style.graphic.is_some() {
                return x;
            }
            (strike::slope(style.strike.matrix), style.strike.shift)
        };
        if angle == 0. {
            return x;
        }
        let y = self.caret_vertical(code, if bottom { 12 } else { 11 });
        x + angle * shift - angle * y
    }

    fn navigate(&self, code: i32, op: i32) -> i32 {
        let n = self.edges.len();
        let logical = |i: usize| self.order.as_ref().map_or(i, |order| order.logical[i]);
        let rtl = |i: usize| self.levels[i] & 1 != 0;
        let left = if self.base == 0 { -1 } else { 2 * n as i32 };
        let right = if self.base == 0 { 2 * n as i32 } else { -1 };
        let edge = |i: usize, end: bool| {
            let offset = logical(i);
            2 * offset as i32 + i32::from(end != rtl(offset))
        };
        // A caret lies between two visual neighbors. Equal pixel positions
        // do not establish adjacency for combining marks or surrogate pairs.
        if code < -1 || code > 2 * n as i32 {
            return i32::MIN;
        }
        let mut caret = self.visual_caret(code);
        if op == 5 {
            let before = if caret == 0 {
                left
            } else {
                edge(caret - 1, true)
            };
            let after = if caret == n {
                right
            } else {
                edge(caret, false)
            };
            return if before == code { after } else { before };
        }
        loop {
            caret = match op {
                3 if caret > 0 => caret - 1,
                4 if caret < n => caret + 1,
                _ => return i32::MIN,
            };
            if caret == 0 {
                return left;
            }
            if caret == n {
                return right;
            }
            let next = logical(caret);
            let previous = logical(caret - 1);
            let cluster = if rtl(next) { previous } else { next };
            if self.caret_stops[cluster] || (rtl(next) && !rtl(previous)) {
                return edge(caret, false);
            }
        }
    }
}

// Font.getLineMetrics has no shaped glyphs, runs or paragraph state.
// Slots 0..=11 share TextMeasure's layout indices. The final two values
// retain the superscript shift and italic angle used by CoreMetrics.
struct LineMetrics([f32; 14]);

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    baseline::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::FontLineMetrics.name(),
        |mut c: Caller<'_, T>, h: Handle, size: f32| {
            let (font, glyph_size) = Strike::load(&c, &h, size)?;
            let [ascent, descent, leading] = font.lines(glyph_size);
            let [strike, strike_size, underline, underline_size] = font.decorations(size);
            let [roman, center, hanging] = font_offsets(ascent, descent);
            ExternRef::new(
                &mut c,
                LineMetrics([
                    ascent + descent + leading,
                    ascent,
                    descent,
                    leading,
                    strike,
                    strike_size,
                    underline,
                    underline_size,
                    0.,
                    roman,
                    center,
                    hanging,
                    font.shift,
                    strike::slope(font.matrix),
                ]),
            )
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextLayout.name(),
        |c: Caller<'_, T>, h: Handle, text: GuestArray, size: f32, fractional: i32| {
            plain_layout(c, h, text, size, fractional, 0.)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextLayoutTracked.name(),
        plain_layout::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::TextLine.name(), paragraph_line::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextStyled.name(),
        |mut c: Caller<'_, T>,
         text: GuestArray,
         attrs: GuestArray,
         ends: GuestArray,
         fractional: i32| styled(&mut c, text, attrs, ends, fractional),
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextBackground.name(),
        |mut c: Caller<'_, T>, h: Handle, index: i32, x: f32, y: f32| -> Result<Handle> {
            let layout = get::<Layout, _>(&c, &h)?;
            let run = (index & i32::MAX) as usize;
            wasmtime::ensure!(run < layout.styles.len().max(1), "invalid background run");
            let mut path = clip::path::Path {
                tight: true,
                rule: 1,
                commands: vec![],
            };
            layout.decorate(&mut path, run, [x, y], Purpose::Background);
            if index < 0 && layout.path.is_empty() {
                // Java2D normalizes non-antialiased rectangle edges to the
                // nearest quarter-offset pixel before filling the span.
                for segment in &mut path.commands {
                    for axis in &mut segment.points[0] {
                        *axis = (*axis + 0.25).floor();
                    }
                }
            }
            ExternRef::new(&mut c, std::sync::Mutex::new(path))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextDecoration.name(),
        |mut c: Caller<'_, T>, h: Handle, index: i32, x: f32, y: f32| -> Result<Option<Handle>> {
            let layout = get::<Layout, _>(&c, &h)?;
            // -1 is the plain draw call. GraphicAttribute outlines use
            // -2 - run to request unsnapped decoration geometry.
            let (run, purpose) = if index < -1 {
                ((-2 - index) as usize, Purpose::Outline)
            } else {
                (index.max(0) as usize, Purpose::Draw)
            };
            wasmtime::ensure!(run < layout.styles.len().max(1), "invalid decoration run");
            let mut path = clip::path::Path {
                tight: true,
                rule: 1,
                commands: vec![],
            };
            layout.decorate(&mut path, run, [x, y], purpose);
            if path.commands.is_empty() {
                return Ok(None);
            }
            Ok(Some(ExternRef::new(&mut c, std::sync::Mutex::new(path))?))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextStyleRun.name(),
        |mut c: Caller<'_, T>, h: Handle, index: i32| {
            let layout = get::<Layout, _>(&c, &h)?;
            let style = layout
                .styles
                .get(index as usize)
                .context("invalid run index")?;
            let glyphs = style
                .indices
                .iter()
                .map(|&i| layout.placed(layout.glyphs[i]))
                .collect();
            let run = vector::placed(
                &style.strike.face,
                glyphs,
                (layout.metrics[0], 0.),
                style.size,
                0,
                style.basis.rotate(style.strike.matrix),
            );
            ExternRef::new(&mut c, run)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextRun.name(),
        |mut c: Caller<'_, T>, h: Handle, font: Handle, size: f32| {
            let layout = get::<Layout, _>(&c, &h)?;
            let face = get::<Arc<Face>, _>(&c, &font)?;
            let run = if let Some((size, matrix)) = layout.plain_transform {
                let mut run = vector::placed(
                    face,
                    layout.glyphs.iter().map(|&g| layout.placed(g)).collect(),
                    (layout.metrics[0], 0.),
                    size,
                    0,
                    layout.basis.rotate(matrix),
                );
                // A single rotation can be applied to the canvas. Keep the
                // baseline positions before projection so pixel ties match
                // drawString with the same Graphics2D transform.
                if matrix == pixels::IDENTITY && layout.basis.is_rotation() {
                    run.get_mut().unwrap().font_space = Some(layout.glyphs.clone());
                }
                run
            } else {
                vector::new(face, layout.glyphs.clone(), layout.metrics[0], size, 0)
            };
            ExternRef::new(&mut c, run)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextJustify.name(),
        |mut c: Caller<'_, T>, h: Handle, width: f32| {
            let mut layout = get::<Layout, _>(&c, &h)?.clone();
            layout.justify(width);
            layout.rebuild_path();
            layout.justified = true;
            ExternRef::new(&mut c, layout)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextPixels.name(),
        |c: Caller<'_, T>,
         h: Handle,
         face: Handle,
         size: f32,
         x: f32,
         y: f32,
         aa: i32,
         fm: i32,
         a: f64,
         b: f64,
         m: f64,
         d: f64,
         e: f64,
         f: f64|
         -> Result<pixels::Rect> {
            let layout = get::<Layout, _>(&c, &h)?;
            let face = get::<Arc<Face>, _>(&c, &face)?;
            // TextLine applies only the fractional origin to each component
            // and adds the integral translation to the finished rectangle.
            let (ix, iy) = (x.floor(), y.floor());
            let complex = layout.needs_raster_bounds();
            let mut ink = if complex {
                pixels::Pixels::new(pixels::IDENTITY, 0, 0)
            } else {
                pixels::Pixels::new([a, b, m, d, e, f], aa, fm)
            };
            let extra = layout.geometry(
                face,
                size,
                3,
                0..layout.edges.len() as i32,
                [x - ix, y - iy],
                Some(&mut ink),
            );
            ink.extras(&extra);
            let (left, top, width, height) = ink.finish(true);
            Ok((
                left.wrapping_add(ix as i32),
                top.wrapping_add(iy as i32),
                width,
                height,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextGeometry.name(),
        |mut c: Caller<'_, T>,
         h: Handle,
         face: Handle,
         size: f32,
         op: i32,
         start: i32,
         end: i32,
         x: f32,
         y: f32| {
            let layout = get::<Layout, _>(&c, &h)?;
            let face = get::<Arc<Face>, _>(&c, &face)?;
            let shape = layout.geometry(face, size, op, start..end, [x, y], None);
            ExternRef::new(&mut c, std::sync::Mutex::new(shape))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextVisualRanges.name(),
        |mut c: Caller<'_, T>, h: Handle, first: i32, last: i32, template: GuestArray| {
            let ranges = get::<Layout, _>(&c, &h)?.ranges(first, last);
            super::super::http::array(&mut c, &template, &ranges)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextHighlight.name(),
        |mut c: Caller<'_, T>,
         h: Handle,
         first: i32,
         last: i32,
         visual: i32,
         bounded: i32,
         x: f64,
         y: f64,
         right: f64,
         bottom: f64| {
            let shape = get::<Layout, _>(&c, &h)?.highlight(
                visual != 0,
                first,
                last,
                (bounded != 0).then_some([x, y, right, bottom]),
            );
            ExternRef::new(&mut c, std::sync::Mutex::new(shape))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextHitTest.name(),
        |c: Caller<'_, T>,
         h: Handle,
         x: f32,
         y: f32,
         bounded: i32,
         left: f64,
         right: f64|
         -> Result<i32> {
            let layout = get::<Layout, _>(&c, &h)?;
            let ([x, y], _) = layout.to_path(x as f64, y as f64);
            Ok(layout.hit_test(x as f32, y as f32, (bounded != 0).then_some([left, right])))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextCaret.name(),
        |c: Caller<'_, T>, h: Handle, op: i32, index: i32, value: f32| -> Result<i32> {
            let layout = get::<Layout, _>(&c, &h)?;
            let edges = &layout.edges;
            let n = edges.len() as i32;
            let advance = layout.metrics[0];
            // Even codes are leading edges, odd codes are trailing edges.
            let position = |code: i32| {
                if code < 0 {
                    if layout.base == 0 { 0. } else { advance }
                } else if code >= 2 * n {
                    if layout.base == 0 { advance } else { 0. }
                } else {
                    edges[code as usize / 2][(code & 1) as usize]
                }
            };
            let x = position(index);
            Ok(match op {
                0 => x.to_bits() as i32,
                20..=23 => {
                    let bottom = op >= 22;
                    let p = layout.to_point(
                        layout.caret_x(index, x, bottom) as f64,
                        layout.caret_vertical(index, if bottom { 12 } else { 11 }) as f64,
                        false,
                    );
                    (p[(op & 1) as usize] as f32).to_bits() as i32
                }
                18 | 19 => {
                    let rtl = layout
                        .levels
                        .get((index >> 1) as usize)
                        .copied()
                        .unwrap_or(layout.base)
                        & 1
                        != 0;
                    let p = layout.to_point(
                        x as f64,
                        layout.caret_vertical(index, 13) as f64,
                        rtl != (index & 1 != 0),
                    );
                    (p[(op - 18) as usize] as f32).to_bits() as i32
                }
                6 => i32::from(layout.justified),
                24 => i32::from(layout.needs_raster_bounds()),
                // Between separated glyphs the caret bisects the gap. Its
                // endpoints still identify the side belonging to this hit.
                11..=13 => layout.caret_vertical(index, op).to_bits() as i32,
                14 | 15 => layout.caret_x(index, x, op == 15).to_bits() as i32,
                10 | 16 | 17 => {
                    let other = layout.navigate(index, 5);
                    let end = |code: i32| {
                        if op == 10 {
                            position(code)
                        } else {
                            layout.caret_x(code, position(code), op == 17)
                        }
                    };
                    let outside = |code| code < 0 || code >= 2 * n;
                    let value = if other == i32::MIN || outside(other) {
                        end(index)
                    } else if outside(index) {
                        end(other)
                    } else {
                        (end(index) + end(other)) * 0.5
                    };
                    value.to_bits() as i32
                }
                // Graphic callbacks use the left edge even in an RTL run.
                8 => edges
                    .get(index as usize)
                    .map_or(0, |e| e[0].min(e[1]).to_bits() as i32),
                9 => layout
                    .styles
                    .get(index as usize)
                    .and_then(|s| s.graphic)
                    .map_or(0, |g| g.offset.to_bits() as i32),
                7 => {
                    let mut end = index;
                    while layout.spacing.get(end as usize) == Some(&Spacing::Whitespace) {
                        end += 1;
                    }
                    end
                }
                1 => layout.line_break_index(index, value),
                _ => layout.navigate(index, op),
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextLevel.name(),
        |c: Caller<'_, T>, h: Handle, index: i32| -> Result<i32> {
            let l = get::<Layout, _>(&c, &h)?;
            Ok(if index == -1 || index == l.levels.len() as i32 {
                l.base as i32
            } else {
                l.levels.get(index as usize).map_or(-1, |&n| n as i32)
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::TextMeasure.name(),
        |c: Caller<'_, T>, h: Handle, index: i32| -> Result<f32> {
            if let Some(line) = super::super::host_ref_opt::<LineMetrics, _>(&c, &h)? {
                return line
                    .0
                    .get(index as usize)
                    .copied()
                    .context("invalid line metric");
            }
            let l = get::<Layout, _>(&c, &h)?;
            Ok(match index {
                8 => l.baseline as f32,
                9..=11 => l.offsets[(index - 9) as usize],
                _ => *l
                    .metrics
                    .get(index as usize)
                    .context("invalid text metric")?,
            })
        },
    )?;
    Ok(())
}

impl Layout {
    // Color, decorations, replacement callbacks and rotated baselines can
    // all change the set of visible pixels independently of glyph metrics.
    fn needs_raster_bounds(&self) -> bool {
        !self.path.is_empty()
            || decorated(self.plain_features)
            || self
                .styles
                .iter()
                .any(|s| s.graphic.is_some() || decorated(s.features))
    }

    fn geometry(
        &self,
        face: &Face,
        size: f32,
        op: i32,
        range: std::ops::Range<i32>,
        [x, y]: [f32; 2],
        mut pixels: Option<&mut pixels::Pixels>,
    ) -> clip::path::Path {
        use clip::path::{Path, Segment};
        let mut path = Path {
            tight: true,
            rule: 1,
            commands: Vec::new(),
        };
        let from = range.start.min(range.end);
        let to = range.end.max(range.start);
        if op == 1 {
            self.black_boxes(face, from.max(0) as usize..to.max(0) as usize, &mut path);
            return path;
        }
        if op == 2 {
            self.visual_bounds(face, &mut path);
            return path;
        }
        if op == 4 {
            for &[a, b] in self
                .edges
                .iter()
                .skip(from as usize)
                .take((to - from) as usize)
            {
                if a == b {
                    continue;
                }
                let left = a.min(b) as f64;
                let right = a.max(b) as f64;
                let top = x as f64;
                let bottom = (x + y) as f64;
                for (kind, point) in [
                    (0, [left, top]),
                    (1, [right, top]),
                    (1, [right, bottom]),
                    (1, [left, bottom]),
                    (4, [0.; 2]),
                ] {
                    path.commands.push(Segment {
                        kind,
                        points: [point, [0.; 2], [0.; 2]],
                    });
                }
            }
            return path;
        }
        // Decorations and glyphs form a single area within each style run.
        // Keep undecorated Beziers intact and avoid joining neighboring runs.
        let mut decorated_runs = Vec::new();
        if op == 5 {
            for run in 0..self.styles.len().max(1) {
                let mut lines = path.clone();
                if !self.styles.get(run).is_some_and(|s| s.graphic.is_some()) {
                    self.decorate(&mut lines, run, [x, y], Purpose::Outline);
                }
                decorated_runs.push((!lines.commands.is_empty()).then(|| (path.clone(), lines)));
            }
        }
        for g in &self.glyphs {
            if !(from..to).contains(&g.cluster) {
                continue;
            }
            let mut graphic = None;
            let g = self.placed(*g);
            let mut transform = self.plain_transform.map(|(s, m)| (s, self.basis.rotate(m)));
            let run = self.styles.partition_point(|s| s.end <= g.cluster as usize);
            let (face, size) = if self.styles.is_empty() {
                (face, self.plain_transform.map_or(size, |t| t.0))
            } else {
                let style = &self.styles[run];
                graphic = style.graphic;
                if graphic.is_none() {
                    transform = Some((style.size, style.basis.rotate(style.strike.matrix)));
                }
                (style.strike.face.as_ref(), style.size)
            };
            if graphic.is_none()
                && let Some(ink) = pixels.as_deref_mut()
            {
                let mut matrix = transform.map_or(pixels::IDENTITY, |(_, m)| m);
                // Placement already includes font translation.
                matrix[4] = 0.;
                matrix[5] = 0.;
                ink.glyph(face, size, g.id, matrix, g.x + x, g.y + y);
                continue;
            }
            let p = |u: f32, v: f32| {
                if let Some((_, [a, b, c, d, _, _])) = transform {
                    [
                        a * u as f64 + c * v as f64 + (g.x + x) as f64,
                        b * u as f64 + d * v as f64 + (g.y + y) as f64,
                    ]
                } else {
                    [(u + g.x + x) as f64, (v + g.y + y) as f64]
                }
            };
            if op == 5 {
                // The guest appends the actual GraphicAttribute outline.
                if graphic.is_some() {
                    continue;
                }
                if let Some(outline) = face.outline(g.id as u32, size) {
                    let ink = decorated_runs[run]
                        .as_mut()
                        .map_or(&mut path, |(ink, _)| ink);
                    vector::append_outline(ink, &outline, p);
                }
            } else {
                let [left, top, w, h] = if let Some(graphic) = graphic {
                    graphic.bounds
                } else {
                    let (_, _, left, top, w, h) = face.strike_metrics(g.id as u32, size, true);
                    [left, top, w, h]
                };
                if w <= 0. || h <= 0. {
                    continue;
                }
                for (kind, point) in [
                    (0, p(left, top)),
                    (1, p(left + w, top)),
                    (1, p(left + w, top + h)),
                    (1, p(left, top + h)),
                    (4, [0.; 2]),
                ] {
                    path.commands.push(Segment {
                        kind,
                        points: [point, [0.; 2], [0.; 2]],
                    });
                }
            }
        }
        let purpose = match op {
            5 => {
                for (mut ink, lines) in decorated_runs.into_iter().flatten() {
                    path2d::union_outline(&mut ink, &lines);
                    path.commands.append(&mut ink.commands);
                }
                return path;
            }
            3 => Purpose::Pixels,
            _ => return path,
        };
        for run in 0..self.styles.len().max(1) {
            self.decorate(&mut path, run, [x, y], purpose);
        }
        path
    }
}

#[derive(Clone, Copy)]
struct Graphic {
    advance: f32,
    ascent: f32,
    descent: f32,
    alignment: i32,
    offset: f32,
    bounds: [f32; 4],
}

#[derive(Clone)]
struct Style {
    basis: Basis,
    tracking: f32,
    break_tracking: f32,
    features: i32,
    graphic: Option<Graphic>,
    end: usize,
    strike: Strike,
    point_size: f32,
    size: f32,
    indices: Vec<usize>,
}

impl Style {
    // The two tilted run edges are straight lines. Their largest horizontal
    // overlap occurs at one end of the shared vertical interval.
    fn separation(&self, next: &Self) -> f32 {
        let slope = |run: &Style| {
            if run.graphic.is_some() {
                0.
            } else {
                strike::slope(run.strike.matrix)
            }
        };
        let difference = slope(self) - slope(next);
        if difference == 0. {
            return 0.;
        }
        let limits = |run: &Style| {
            if let Some(g) = run.graphic {
                (g.ascent - g.offset, g.descent + g.offset)
            } else {
                let [up, down, _] = run.strike.lines(run.size);
                (up, down)
            }
        };
        let (up, down) = limits(self);
        let (next_up, next_down) = limits(next);
        (difference * up.min(next_up)).max(-difference * down.min(next_down))
    }
}

fn font_offsets(ascent: f32, descent: f32) -> [f32; 3] {
    [0., (descent * 0.5 - ascent) * 0.5, -ascent]
}

// Paragraph offsets use the original font's signed line metrics. Removing
// the baseline rotation or clamping a superscript's descent changes them.
fn paragraph_offsets(strike: &Strike, point_size: f32) -> [f32; 3] {
    let (font, size) = strike.clone().scaled(point_size);
    let [a, d, _] = font.lines(size);
    font_offsets(a, d)
}

fn styled<T>(
    c: &mut Caller<'_, T>,
    text: GuestArray,
    attrs: GuestArray,
    ends: GuestArray,
    fractional: i32,
) -> Result<Handle> {
    use crate::runtime_cli::archive::object::Payload as _;
    use unicode_bidi::utf16::BidiInfo;
    let text = super::super::http::units(c, &text)?;
    let mut styles = Vec::new();
    let mut paragraph_metrics = None;
    let mut previous = 0;
    let count = ends.len(&*c)?;
    const STRIDE: u32 = 5;
    wasmtime::ensure!(
        count != 0 && count.checked_mul(STRIDE) == Some(attrs.len(&*c)?),
        "invalid run attributes"
    );
    let mut direction = None;
    let mut embeddings = vec![0u8; text.len()];
    let mut ratio = 1.;
    for i in 0..count {
        let end = ends.get(&mut *c, i)?.i32().context("run limit")? as usize;
        wasmtime::ensure!(previous < end && end <= text.len(), "invalid text run");
        let font = attrs
            .get(&mut *c, STRIDE * i)?
            .anyref()
            .flatten()
            .context("run font")?
            .rooted_struct(&mut *c)?
            .context("font instance")?;
        let size = font.payload_field(&mut *c, 2)?.f32().context("font size")?;
        let field = font.payload_field(&mut *c, 3)?;
        let handle = field
            .externref()
            .flatten()
            .context("font face")?
            .to_rooted(&mut *c)?;
        let face = get::<Arc<Face>, _>(c, &handle)?.clone();
        let mut matrix = [0.; 6];
        let options = attrs
            .get(&mut *c, STRIDE * i + 4)?
            .anyref()
            .flatten()
            .context("layout options")?
            .rooted_array(&mut *c)?
            .context("layout options array")?;
        let mut read = |slot| options.get(&mut *c, slot)?.i32().context("layout option");
        if i == 0 {
            direction = match read(0)? {
                0 => Some(unicode_bidi::Level::ltr()),
                1 => Some(unicode_bidi::Level::rtl()),
                _ => None,
            };
            ratio = f32::from_bits(read(2)? as u32).clamp(0., 1.);
        }
        let features = read(3)?;
        let tracking = f32::from_bits(read(4)? as u32);
        for (i, v) in matrix.iter_mut().enumerate() {
            let slot = 5 + 2 * i as u32;
            *v = f64::from_bits(read(slot)? as u32 as u64 | ((read(slot + 1)? as u64) << 32));
        }
        let script = read(17)?;
        let level = read(1)?;
        if (-61..=61).contains(&level) {
            embeddings[previous..end].fill(level as u8);
        }
        let graphic = if let Some(data) = attrs.get(&mut *c, STRIDE * i + 3)?.anyref().flatten() {
            let values = data.rooted_array(&mut *c)?.context("graphic metrics")?;
            let mut read = |n| values.get(&mut *c, n)?.f32().context("graphic metric");
            Some(Graphic {
                advance: read(0)?,
                ascent: read(1)?,
                descent: read(2)?,
                alignment: read(3)? as i32,
                offset: 0.,
                bounds: [read(4)?, read(5)?, read(6)?, read(7)?],
            })
        } else {
            None
        };
        let point_size = size;
        let mut strike = Strike::new(face, matrix, script);
        if graphic.is_none() && paragraph_metrics.is_none() {
            paragraph_metrics = Some((0, paragraph_offsets(&strike, point_size)));
        }
        let basis = Basis::extract(&mut strike);
        let (strike, size) = strike.scaled(size);
        styles.push(Style {
            basis,
            tracking: tracking_delta(tracking, size),
            break_tracking: tracking_delta(tracking, point_size.round()),
            features,
            graphic,
            end,
            strike,
            point_size,
            size,
            indices: Vec::new(),
        });
        previous = end;
    }
    wasmtime::ensure!(
        previous == text.len() && previous > 0,
        "incomplete text runs"
    );
    // Resolve direction for the paragraph before intersecting visual runs
    // with logical style boundaries. Clusters remain UTF-16 paragraph offsets.
    let mut bidi = BidiInfo::new(&text, direction);
    let base = bidi.paragraphs.first().map_or(0, |p| p.level.number());
    let mut levels: Vec<_> = bidi.levels.iter().map(|level| level.number()).collect();
    if embeddings.iter().any(|&v| v != 0) {
        super::super::string_text::bidi::apply_embeddings(&text, base, &embeddings, &mut levels);
        for (slot, &n) in bidi.levels.iter_mut().zip(&levels) {
            *slot = unicode_bidi::Level::new(n)
                .ok()
                .context("invalid bidi level")?;
        }
    }
    let layout = make_styled(
        &text,
        0,
        styles,
        fractional,
        ratio,
        bidi,
        base,
        levels,
        paragraph_metrics,
    )?;
    ExternRef::new(c, layout)
}

fn make_styled(
    paragraph: &[u16],
    offset: usize,
    mut styles: Vec<Style>,
    fractional: i32,
    ratio: f32,
    bidi: unicode_bidi::utf16::BidiInfo<'_>,
    base: u8,
    mut levels: Vec<u8>,
    paragraph_metrics: Option<(usize, [f32; 3])>,
) -> Result<Layout> {
    let mut glyphs = Vec::new();
    let mut x = 0.;
    for para in &bidi.paragraphs {
        if para.range.is_empty() {
            continue;
        }
        let (para_levels, ranges) = bidi.visual_runs(para, para.range.clone());
        // Apply L1 resets to caret levels as well as visual shaping.
        for i in para.range.clone() {
            levels[i] = para_levels[i].number();
        }
        for range in ranges {
            let rtl = para_levels[range.start].is_rtl();
            let first = styles.partition_point(|s| s.end <= range.start);
            let last = styles.partition_point(|s| s.end < range.end);
            for n in first..=last {
                let index = if rtl { last - (n - first) } else { n };
                let start = if index == first {
                    range.start
                } else {
                    styles[index - 1].end
                };
                let style = &mut styles[index];
                let end = range.end.min(style.end);
                if let Some(graphic) = style.graphic {
                    for i in start..end {
                        let cluster = if rtl { end - 1 - (i - start) } else { i };
                        style.indices.push(glyphs.len());
                        glyphs.push(Glyph {
                            id: -1,
                            cluster: cluster as i32,
                            x,
                            y: 0.,
                            advance: graphic.advance,
                        });
                        x += graphic.advance;
                    }
                    continue;
                }
                let mut run = style.strike.face.shape(
                    paragraph,
                    offset + start..offset + end,
                    style.size,
                    rtl,
                    style.features & abi::font_features::SPACE_FOR_IGNORABLES == 0,
                    style.features,
                );
                let width = position(
                    &mut run,
                    &style.strike,
                    style.size,
                    style.tracking,
                    fractional,
                );
                let [a, b, c, d, dx, dy] = style.strike.matrix;
                let (sx, _) = style.strike.axes();
                for mut glyph in run {
                    glyph.cluster += start as i32;
                    let u = if sx == 0. { 0. } else { (glyph.x / sx) as f64 };
                    let v = glyph.y as f64;
                    glyph.x = x + (a * u + c * v + dx) as f32;
                    glyph.y = (b * u + d * v + dy) as f32;
                    style.indices.push(glyphs.len());
                    glyphs.push(glyph);
                }
                x += width;
            }
        }
    }
    // The first text font establishes the paragraph baselines, even
    // when the paragraph starts with inline graphics.
    let (baseline, offsets) = if let Some(metrics) = paragraph_metrics {
        metrics
    } else {
        let g = styles[0].graphic.context("missing first graphic")?;
        let b = g.alignment.clamp(0, 2) as usize;
        let raw = [0., -g.ascent * 0.5, -g.ascent];
        (b, raw.map(|v| v - raw[b]))
    };
    let mut metrics = [0f32; 3];
    let mut aligned_height = 0f32;
    let mut aligned_leading = 0f32;
    for style in &styles {
        let [a, d, l] = if let Some(g) = style.graphic {
            if g.alignment < 0 {
                aligned_height = aligned_height.max(g.ascent + g.descent);
                aligned_leading = aligned_leading.max(g.ascent + g.descent + 2.);
                continue;
            }
            let dy = offsets[g.alignment.min(2) as usize];
            [g.ascent - dy, g.descent + dy, 2.]
        } else {
            style.strike.lines(style.size)
        };
        metrics[0] = metrics[0].max(a);
        metrics[1] = metrics[1].max(d);
        metrics[2] = metrics[2].max(d + l);
    }
    metrics[1] = metrics[1].max(aligned_height - metrics[0]);
    metrics[2] = metrics[2].max(aligned_leading - metrics[0]) - metrics[1];
    for style in &mut styles {
        if let Some(g) = &mut style.graphic {
            g.offset = match g.alignment {
                -1 => g.ascent - metrics[0],
                -2 => metrics[1] - g.descent,
                _ => offsets[g.alignment.clamp(0, 2) as usize],
            };
            for &i in &style.indices {
                glyphs[i].y = g.offset;
            }
        }
    }
    let mut layout = assemble(
        bidi.text,
        glyphs,
        base,
        levels,
        fractional,
        metrics,
        (baseline, offsets),
        None,
        styles,
    );
    layout.rebuild_path();
    layout.justify_ratio = ratio;
    Ok(layout)
}

fn assemble(
    text: &[u16],
    mut glyphs: Vec<Glyph>,
    base: u8,
    levels: Vec<u8>,
    fractional: i32,
    [ascent, descent, leading]: [f32; 3],
    (baseline, offsets): (usize, [f32; 3]),
    plain: Option<(&Strike, f32, f32)>,
    styles: Vec<Style>,
) -> Layout {
    let mut edges = vec![[0.; 2]; text.len()];
    let mut advance = 0.;
    let mut visible = 0.;
    let mut first_visible = None;
    let mut visible_edge = None;
    let mut seen = vec![false; text.len()];

    let mut previous_style: Option<usize> = None;
    let mut run_offset = 0.;
    // The original UTF-16 units determine trailing whitespace even when
    // GraphicAttribute replaces their ink and advance.
    let spacing: Vec<_> = text.iter().copied().map(Spacing::of).collect();
    for g in &mut glyphs {
        let i = g.cluster as usize;
        if i >= text.len() {
            continue;
        }
        // Glyphs have already been reordered visually. Adjust the ink and
        // logical edges together without widening the preceding glyph.
        if styles.len() > 1 {
            let current = styles.partition_point(|s| s.end <= i);
            if let Some(prev) = previous_style
                && prev != current
            {
                let gap = styles[prev].separation(&styles[current]);
                run_offset += gap;
                advance += gap;
            }
            previous_style = Some(current);
            g.x += run_offset;
        }
        let rtl = levels[i] & 1 != 0;
        let width = g.advance;
        if !seen[i] {
            edges[i][rtl as usize] = advance;
            seen[i] = true;
        }
        // A missing Unicode space can be shaped as a normal space with a
        // synthetic advance. The next glyph follows the shaped position,
        // while Java measures this character using the actual strike.
        // Older shaping engines hide format controls with a space glyph.
        // Its strike advance still defines a caret stop, while the shaped
        // advance (and therefore the next glyph's position) remains zero.
        let hidden_space = width == 0. && g.id != -1 && g.id != 0xffff && {
            let face = plain.map_or_else(
                || &styles[styles.partition_point(|s| s.end <= i)].strike.face,
                |(strike, _, _)| &strike.face,
            );
            g.id as u32 == face.glyph(0x20)
        };
        let char_width = if hidden_space
            || (g.id != -1 && spacing[i] == Spacing::Whitespace && text[i] > 0x20)
        {
            let (strike, size, delta) = plain.unwrap_or_else(|| {
                let style = &styles[styles.partition_point(|s| s.end <= i)];
                (&style.strike, style.size, style.tracking)
            });
            let nominal = strike.face.advance(g.id as u32, size);
            let (sx, _) = strike.axes();
            let advance = strike
                .face
                .advances(size, fractional & 1 != 0)
                .adjust(g.id, nominal);
            strike::project(advance, sx, fractional & 1 != 0) + delta * sx
        } else {
            width
        };
        edges[i][(!rtl) as usize] = advance + char_width;
        advance += width;
        // Visible advance uses Character.isSpaceChar. Justification uses
        // Character.isWhitespace, which excludes nonbreaking spaces.
        if !matches!(
            text[i],
            0x20 | 0xa0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000
        ) {
            visible = advance;
            if base == 0 || first_visible.is_none() {
                visible_edge = Some(i);
            }
            first_visible.get_or_insert(edges[i][rtl as usize]);
        }
    }
    if base & 1 != 0 {
        visible = advance - first_visible.unwrap_or(advance);
    }
    // Only the final visual run contributes italic padding to the line.
    // Keep the character edges at their original baseline positions.
    if let Some(last) = glyphs.last() {
        let run = plain.map(|(strike, size, _)| (strike, size)).or_else(|| {
            let style = styles.get(styles.partition_point(|s| s.end <= last.cluster as usize))?;
            style
                .graphic
                .is_none()
                .then_some((&style.strike, style.size))
        });
        if let Some((strike, size)) = run {
            let angle = strike::slope(strike.matrix);
            if angle != 0. {
                let [up, down, _] = strike.lines(size);
                let padding = angle * (strike.shift + if angle > 0. { up } else { -down });
                if visible == advance {
                    visible += padding;
                }
                advance += padding;
            }
        }
    }
    for i in 1..text.len() {
        if !seen[i] {
            edges[i] = [edges[i - 1][1]; 2];
        }
    }
    // A cluster can cover multiple UTF-16 indices. Keep explicit control
    // characters and run boundaries addressable even at zero advance.
    for (i, stop) in seen.iter_mut().enumerate() {
        *stop = edges[i][0] != edges[i][1]
            || i == 0
            || levels[i] != levels[i - 1]
            || matches!(text[i], 9 | 10 | 13);
    }
    for style in &styles {
        if let Some(stop) = seen.get_mut(style.end) {
            *stop = true;
        }
    }
    let justify_limit = spacing
        .iter()
        .rposition(|&s| s != Spacing::Whitespace)
        .map_or(0, |i| i + 1);
    Layout {
        text: Arc::from(text),
        basis: Basis::FLAT,
        path: vec![],
        caret_stops: seen,
        plain_source: None,
        fractional,
        plain_features: 0,
        plain_size: plain.map_or(0., |(_, size, _)| size),
        plain_lines: [0.; 4],
        plain_shift: 0.,
        plain_transform: None,
        styles,
        spacing,
        glyphs,
        justified: false,
        justify_ratio: 1.,
        justify_limit,
        visible_edge: visible_edge.filter(|_| visible != advance),
        base,
        order: VisualOrder::new(&levels),
        levels,
        edges,
        baseline,
        offsets,
        metrics: [advance, ascent, descent, leading, visible, 0., 0., 0.],
    }
}

// A line inherits the paragraph direction even when it contains only a
// run of the opposite direction. Keep the line's own clipped style runs.
fn paragraph_line<T>(
    mut c: Caller<'_, T>,
    parent: Handle,
    h: Handle,
    text: GuestArray,
    start: i32,
) -> Result<Handle> {
    use unicode_bidi::{Level, utf16::BidiInfo};
    let paragraph = get::<Layout, _>(&c, &parent)?;
    let line = get::<Layout, _>(&c, &h)?;
    let start = usize::try_from(start).ok().context("negative line start")?;
    let slice = paragraph
        .levels
        .get(start..)
        .and_then(|s| s.get(..line.levels.len()))
        .context("line outside paragraph")?;
    let base = paragraph.base;
    let metrics = (paragraph.baseline, paragraph.offsets);
    let ratio = paragraph.justify_ratio;
    let end = start + slice.len();
    wasmtime::ensure!(
        !slice.is_empty() && text.len(&c)? as usize == slice.len(),
        "invalid line text"
    );
    let text = &paragraph.text[start..end];
    // Non-ASCII neighbours can change the contextual form of a glyph
    // even when the line's embedding levels and metrics are unchanged.
    let joining = [start, end].into_iter().any(|i| {
        i > 0
            && i < paragraph.text.len()
            && (paragraph.text[i - 1] > 127 || paragraph.text[i] > 127)
    });
    let same = !joining
        && base == line.base
        && metrics == (line.baseline, line.offsets)
        && ratio == line.justify_ratio;
    if same && slice == line.levels && slice.iter().all(|&n| n == base) {
        return Ok(h);
    }
    let mut levels = slice.to_vec();
    super::super::string_text::bidi::line_levels(text, &mut levels, base);
    if same && levels == line.levels {
        return Ok(h);
    }
    let mut bidi = BidiInfo::new(
        text,
        Some(if base == 0 {
            Level::ltr()
        } else {
            Level::rtl()
        }),
    );
    for (slot, &n) in bidi.levels.iter_mut().zip(&levels) {
        *slot = Level::new(n).ok().context("invalid line level")?;
    }
    let mut result = if let Some(source) = &line.plain_source {
        let glyphs = source.strike.face.layout_resolved(
            &paragraph.text,
            start,
            source.size,
            source.features,
            &bidi,
        );
        make_plain(text, source.clone(), glyphs, base, levels, metrics)
    } else {
        let mut styles = line.styles.clone();
        for style in &mut styles {
            style.indices.clear();
        }
        make_styled(
            &paragraph.text,
            start,
            styles,
            line.fractional,
            ratio,
            bidi,
            base,
            levels,
            Some(metrics),
        )?
    };
    result.justify_ratio = ratio;
    ExternRef::new(&mut c, result)
}

fn plain_layout<T>(
    mut c: Caller<'_, T>,
    h: Handle,
    text: GuestArray,
    size: f32,
    fractional: i32,
    tracking: f32,
) -> Result<Handle> {
    let text = super::super::http::units(&mut c, &text)?;
    let point_size = size;
    let mut strike = Strike::unscaled(&c, &h)?;
    let offsets = paragraph_offsets(&strike, point_size);
    let basis = Basis::extract(&mut strike);
    let (strike, size) = strike.scaled(size);
    let (glyphs, base, levels) = strike.face.layout_with_features(&text, size, fractional);
    let source = Box::new(Style {
        basis,
        tracking: tracking_delta(tracking, size),
        break_tracking: tracking_delta(tracking, point_size.round()),
        features: fractional,
        graphic: None,
        end: text.len(),
        strike,
        point_size,
        size,
        indices: Vec::new(),
    });
    ExternRef::new(
        &mut c,
        make_plain(&text, source, glyphs, base, levels, (0, offsets)),
    )
}

fn make_plain(
    text: &[u16],
    source: Box<Style>,
    mut glyphs: Vec<Glyph>,
    base: u8,
    levels: Vec<u8>,
    paragraph_metrics: (usize, [f32; 3]),
) -> Layout {
    let Style {
        basis,
        tracking: delta,
        features: fractional,
        ref strike,
        point_size,
        size,
        ..
    } = *source;
    let face = &strike.face;
    let (sx, sy) = strike.axes();
    position(&mut glyphs, strike, size, delta, fractional);
    let [up, down, lead] = face.line_metrics(size);
    let mut layout = assemble(
        text,
        glyphs,
        base,
        levels,
        fractional,
        [
            (up * sy - strike.shift).max(0.),
            (down * sy + strike.shift).max(0.),
            lead * sy,
        ],
        paragraph_metrics,
        Some((strike, size, delta)),
        vec![],
    );
    // Keep caret distances on the baseline. Move the ink into user
    // coordinates only after all cluster edges have been calculated.
    layout.basis = basis;
    layout.rebuild_path();
    if basis != Basis::FLAT || size != point_size || strike.matrix != [1., 0., 0., 1., 0., 0.] {
        let [a, b, c, d, x, y] = strike.matrix;
        for glyph in &mut layout.glyphs {
            let u = if sx == 0. { 0. } else { (glyph.x / sx) as f64 };
            let v = glyph.y as f64;
            glyph.x = (a * u + c * v + x) as f32;
            glyph.y = (b * u + d * v + y) as f32;
        }
        layout.plain_shift = strike.shift;
        layout.plain_transform = Some((size, strike.matrix));
    }
    layout.plain_features = fractional;
    layout.plain_lines = strike.decorations(point_size);
    layout.plain_source = Some(source);
    layout
}

// Resolve offsets and advances before assembling a paragraph. Both single
// and mixed-font layouts must round at the same stage of shaping.
fn position(glyphs: &mut [Glyph], strike: &Strike, size: f32, delta: f32, fractional: i32) -> f32 {
    let face = &strike.face;
    let (sx, _) = strike.axes();
    let mut advances = face.advances(size, fractional & 1 != 0);
    let mut pen = 0.;
    let mut baseline = 0.;
    for g in glyphs {
        let raw = g.advance;
        g.x = baseline + (g.x - pen) * sx;
        g.advance =
            strike::project(advances.adjust(g.id, raw), sx, fractional & 1 != 0) + delta * sx;
        pen += raw;
        baseline += g.advance;
    }
    baseline
}
