//! Shared physical font and vector geometry. Text offsets are Java UTF-16
//! indices; positions are in user space with the baseline at y = 0.
use harfrust::{Buffer, ClusterLevel, Direction, Feature, Script, ShapeOptions, ShaperFont, Tag};
use icu_segmenter::{GraphemeClusterSegmenter, LineSegmenter};
use skrifa::{DrawMemory, Font, GlyphId, PathSink, ScalerFont, font::name::NameId};
use std::ops::Range;
use unicode_bidi::utf16::BidiInfo;

#[derive(Clone)]
pub(super) struct Face(Font);

#[derive(Debug, Clone, Copy)]
pub(super) struct Glyph {
    pub(super) id: i32,
    pub(super) cluster: i32,
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) advance: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Shaping {
    Java8,
    Java11,
    Java25,
}

// HarfRust reads up to five Unicode scalars on each side of a run.
pub(super) const CONTEXT_UNITS: usize = 10;

impl Face {
    pub(super) fn new(data: Vec<u8>) -> Option<Self> {
        Self::new_with_format(data, 0)
    }

    pub(super) fn collection(data: Vec<u8>) -> Option<Vec<std::sync::Arc<Self>>> {
        use skrifa::font::{Format, Source};
        let Format::Sfnt(count) = Format::new(&data)? else {
            return None;
        };
        // Bound the number of parsed faces even if the directory aliases one offset.
        if !(1..=4096).contains(&count) {
            return None;
        }
        let source = Source::from(data);
        (0..count)
            .map(|index| {
                let font = Font::new(source.clone(), index)?;
                (font.num_glyphs() > 0 && font.units_per_em() > 0)
                    .then(|| std::sync::Arc::new(Self(font)))
            })
            .collect()
    }

    pub(super) fn new_with_format(data: Vec<u8>, format: i32) -> Option<Self> {
        use skrifa::font::Kind;
        let font = Font::new(data, 0)?;
        // TRUETYPE_FONT also covers OpenType/CFF inside an SFNT container.
        match (format, font.kind()) {
            (0, Kind::Sfnt(..)) | (1, Kind::Type1(_)) => {}
            _ => return None,
        }
        (font.num_glyphs() > 0 && font.units_per_em() > 0).then_some(Self(font))
    }

    pub(super) fn metadata(&self, postscript: bool) -> String {
        let id = if postscript {
            NameId::POSTSCRIPT_NAME
        } else {
            NameId::FAMILY_NAME
        };
        self.0
            .names()
            .get(id)
            .and_then(|names| names.english_or_first())
            .map(|entry| entry.name().to_string())
            .unwrap_or_else(|| self.name())
    }

    pub(super) fn name(&self) -> String {
        let names = self.0.names();
        [NameId::FULL_NAME, NameId::FAMILY_NAME]
            .into_iter()
            .find_map(|id| Some(names.get(id)?.english_or_first()?.name().to_string()))
            .unwrap_or_default()
    }

    pub(super) fn glyph(&self, codepoint: u32) -> u32 {
        // OpenJDK 25 maps default-ignorable characters to an invisible
        // glyph even when the physical font has a cmap entry for them.
        if matches!(codepoint,
            9 | 10 | 13 | 0xad | 0x34f | 0x61c | 0x17b4..=0x17b5 |
            0x180b..=0x180e | 0x200b..=0x200f | 0x202a..=0x202e |
            0x2060..=0x206f | 0xfe00..=0xfe0f | 0xfeff | 0xfff0..=0xfff8 |
            0x1d173..=0x1d17a | 0xe0000..=0xe0fff
        ) {
            return 0xffff;
        }
        self.cmap_glyph(codepoint)
    }

    fn cmap_glyph(&self, codepoint: u32) -> u32 {
        self.0
            .charmap()
            .map_unicode(codepoint)
            .unwrap_or_default()
            .to_u32()
    }

    pub(super) fn direct_glyph(&self, codepoint: u32, prefer_cmap: bool) -> u32 {
        // Earlier CMap implementations consulted the font for format
        // controls first, substituting the invisible glyph only if absent.
        if !prefer_cmap || matches!(codepoint, 9 | 10 | 13) {
            return self.glyph(codepoint);
        }
        let glyph = self.cmap_glyph(codepoint);
        if glyph == 0 && matches!(codepoint, 0x200c..=0x200f | 0x2028..=0x202e | 0x206a..=0x206f) {
            return 0xffff;
        }
        glyph
    }

    pub(super) fn count(&self) -> i32 {
        self.0.num_glyphs() as i32
    }

    pub(super) fn advance(&self, glyph: u32, size: f32) -> f32 {
        if matches!(glyph, 0xfffe | 0xffff) {
            return 0.;
        }
        self.0.glyph_metrics().h_advance(GlyphId::new(glyph)) * size / self.0.units_per_em() as f32
    }

    /// StandardGlyphVector uses the strike advance, independent of any
    /// positioning adjustments made by the shaper.
    pub(super) fn strike_metrics(
        &self,
        glyph: u32,
        size: f32,
        fractional: bool,
    ) -> (f32, f32, f32, f32, f32, f32) {
        if glyph >= self.0.num_glyphs() as u32 {
            // Invisible continuation glyphs have neither ink nor advance.
            return (0., 0., 0., 0., 0., 0.);
        }
        let advance = self.advance(glyph, size);
        let advance = self
            .advances(size, fractional)
            .adjust(glyph as i32, advance);
        let Some(ink) = self.0.glyph_metrics().extents(GlyphId::new(glyph)) else {
            return (advance, -0., 0., 0., 0., 0.);
        };
        // Convert font coordinates to Java's downward y axis. Quantize
        // each edge independently to the 26.6 outline grid.
        let scale = size * 64. / self.0.units_per_em() as f32;
        let edge = |v: f32| (v * scale).round() / 64.;
        let x = edge(ink.x_bearing);
        let y = edge(-ink.y_bearing);
        let right = edge(ink.x_bearing + ink.width);
        let bottom = edge(ink.height - ink.y_bearing);
        (advance, -0., x, y, right - x, bottom - y)
    }

    /// The caller supplies the direction for Font.layoutGlyphVector.
    pub(super) fn shape(
        &self,
        text: &[u16],
        range: Range<usize>,
        size: f32,
        rtl: bool,
        hidden_glyph: bool,
        flags: i32,
    ) -> Vec<Glyph> {
        let profile = if hidden_glyph {
            Shaping::Java25
        } else {
            Shaping::Java11
        };
        self.shape_runs(text, range.start, size, [(range, rtl)], profile, flags)
    }

    /// Java 8's layout engine kept a zero-width glyph for the low surrogate.
    /// Its position in visual order precedes the base glyph in RTL runs.
    pub(super) fn shape_legacy(
        &self,
        text: &[u16],
        range: Range<usize>,
        size: f32,
        rtl: bool,
        flags: i32,
    ) -> Vec<Glyph> {
        let glyphs = self.shape_runs(
            text,
            range.start,
            size,
            [(range.clone(), rtl)],
            Shaping::Java8,
            flags,
        );
        let text = &text[range];
        if !text.iter().any(|c| (0xd800..=0xdbff).contains(c)) {
            return glyphs;
        }
        let mut result = Vec::with_capacity(text.len());
        let mut previous = None;
        let mut pen = 0.;
        for g in glyphs {
            let i = g.cluster as usize;
            if previous != Some(i)
                && matches!(text.get(i..i + 2), Some([0xd800..=0xdbff, 0xdc00..=0xdfff]))
            {
                let invisible = Glyph {
                    id: 0xffff,
                    cluster: g.cluster + 1,
                    x: if rtl { pen } else { pen + g.advance },
                    y: 0.,
                    advance: 0.,
                };
                result.extend(if rtl { [invisible, g] } else { [g, invisible] });
            } else {
                result.push(g);
            }
            pen += g.advance;
            previous = Some(i);
        }
        result
    }

    // OpenType style positions increase upwards. AWT measures downwards
    // from the baseline and uses em-relative defaults for invalid entries.
    pub(super) fn decorations(&self, size: f32) -> [f32; 4] {
        let metrics = self.0.style_metrics().scaled_f32(1.0);
        let mut values = [-0.4, 0.05, 0.1, 0.05];
        for (offset, decoration) in [(0, metrics.strike_through()), (2, metrics.underline())] {
            if let Some(line) = decoration {
                if line.position.abs() <= 2.0 {
                    values[offset] = -line.position;
                }
                if line.thickness >= 0.0 {
                    values[offset + 1] = line.thickness;
                }
            }
        }
        values.map(|value| value * size)
    }

    pub(super) fn line_metrics(&self, size: f32) -> [f32; 3] {
        self.0
            .metrics()
            .scaled_f32(size)
            .h_line()
            .map_or([0.; 3], |line| {
                [line.ascender, -line.descender, line.line_gap]
            })
    }

    /// Layout for a whole line with direction determined from its text.
    pub(super) fn layout(&self, text: &[u16], size: f32) -> (Vec<Glyph>, u8, Vec<u8>) {
        self.layout_with_features(text, size, 0)
    }

    pub(super) fn layout_with_features(
        &self,
        text: &[u16],
        size: f32,
        flags: i32,
    ) -> (Vec<Glyph>, u8, Vec<u8>) {
        let bidi = BidiInfo::new(text, None);
        let base = bidi.paragraphs.first().map_or(0, |p| p.level.number());
        let levels = bidi.levels.iter().map(|level| level.number()).collect();
        (
            self.layout_resolved(text, 0, size, flags, &bidi),
            base,
            levels,
        )
    }

    pub(super) fn layout_resolved(
        &self,
        text: &[u16],
        offset: usize,
        size: f32,
        flags: i32,
        bidi: &BidiInfo<'_>,
    ) -> Vec<Glyph> {
        let mut runs = Vec::new();
        for para in &bidi.paragraphs {
            if !para.range.is_empty() {
                let (levels, ranges) = bidi.visual_runs(para, para.range.clone());
                for range in ranges {
                    let rtl = levels[range.start].is_rtl();
                    runs.push((offset + range.start..offset + range.end, rtl));
                }
            }
        }
        let profile = if flags & super::abi::font_features::SPACE_FOR_IGNORABLES != 0 {
            Shaping::Java11
        } else {
            Shaping::Java25
        };
        self.shape_runs(text, offset, size, runs, profile, flags)
    }

    fn shape_runs(
        &self,
        text: &[u16],
        origin: usize,
        size: f32,
        runs: impl IntoIterator<Item = (Range<usize>, bool)>,
        profile: Shaping,
        flags: i32,
    ) -> Vec<Glyph> {
        let font = ShaperFont::new(&self.0);
        let scale = size / self.0.units_per_em() as f32;
        // Java enables optional ligatures and kerning through TextAttribute.
        // Keep required script features, e.g. Arabic joining, enabled.
        use super::abi::font_features::*;
        let features = [
            Feature::new(Tag::new(b"kern"), u32::from(flags & KERNING != 0), ..),
            Feature::new(Tag::new(b"liga"), u32::from(flags & LIGATURES != 0), ..),
        ];
        let mut glyphs = Vec::new();
        let mut position = 0.0;
        let mut buf = Buffer::new();
        // A combining mark that survives shaping retains its own Java index.
        buf.set_cluster_level(ClusterLevel::MonotoneCharacters);
        if profile == Shaping::Java8 {
            // Legacy layout retained invisible characters as font-specific glyphs.
            buf.set_flags(harfrust::BufferFlags::PRESERVE_DEFAULT_IGNORABLES);
        }
        if profile == Shaping::Java25 {
            buf.set_invisible_glyph(Some(GlyphId::new(0xffff)));
        }
        // Preserve the base glyph for unsupported variation sequences.
        // Distinguish the selector from all other invisible glyphs.
        if profile != Shaping::Java8 {
            buf.set_not_found_variation_selector_glyph(Some(u32::MAX));
        }
        let mut scripts = Vec::new();
        for (run, rtl) in runs {
            scripts.clear();
            script_runs(text, run, &mut scripts);
            if rtl {
                scripts.reverse();
            }
            for (span, script) in scripts.drain(..) {
                buf.clear();
                buf.push_utf16(&text[span.clone()], span.start as u32);
                // Keep contextual forms across run boundaries without allowing
                // the neighbouring characters to produce glyphs in this run.
                if span.start > 0 {
                    let before = &text[span.start.saturating_sub(CONTEXT_UNITS)..span.start];
                    buf.set_pre_context(&String::from_utf16_lossy(before));
                }
                if span.end < text.len() {
                    let after = &text[span.end..text.len().min(span.end + CONTEXT_UNITS)];
                    buf.set_post_context(&String::from_utf16_lossy(after));
                }
                buf.set_direction(if rtl {
                    Direction::RightToLeft
                } else {
                    Direction::LeftToRight
                });
                buf.set_script(script);
                buf.guess_segment_properties();
                if harfrust::shape(&font, &mut buf, ShapeOptions::new().features(&features))
                    .is_err()
                {
                    return Vec::new();
                }
                for (info, pos) in buf.glyph_infos().iter().zip(buf.glyph_positions()) {
                    if info.glyph_id == u32::MAX {
                        continue;
                    }
                    let mut advance = pos.x_advance as f32 * scale;
                    let mut id = info.glyph_id as i32;
                    if matches!(text.get(info.cluster as usize), Some(9 | 10 | 13)) {
                        id = 0xffff;
                        advance = 0.;
                    } else if profile == Shaping::Java8 {
                        match text.get(info.cluster as usize) {
                            Some(0x200c | 0x200d) => {
                                id = 1;
                                advance = 0.;
                            }
                            Some(0x200e | 0x200f | 0x202a..=0x202e) => {
                                id = 0xffff;
                                advance = 0.;
                            }
                            _ => {}
                        }
                    }
                    glyphs.push(Glyph {
                        id,
                        cluster: (info.cluster as usize - origin) as i32,
                        x: position + pos.x_offset as f32 * scale,
                        y: -(pos.y_offset as f32) * scale,
                        advance,
                    });
                    position += advance;
                }
            }
        }
        glyphs
    }

    // TrueType stores successive off-curve controls without their shared
    // endpoint. Transform the controls on the strike grid before computing
    // that midpoint, otherwise a rotation can shift the bounds by one unit.
    pub(super) fn quadratic_ink(
        &self,
        glyph: u32,
        size: f32,
        matrix: [f64; 4],
    ) -> Option<(f32, f32, f32, f32)> {
        use skrifa::{
            FontRef, OutlineGlyphCollection,
            font::{Kind, Source},
            instance::{LocationRef, Size},
        };
        let (Kind::Sfnt(_, index), Source::Blob(data)) = (self.0.kind(), self.0.source()) else {
            return None;
        };
        let font = FontRef::from_index(data, index).ok()?;
        let outlines = OutlineGlyphCollection::new(&font);
        let outline = outlines.get(GlyphId::new(glyph))?;
        let [a, b, c, d] = matrix.map(|v| (v * 65536.).trunc() / 65536.);
        outline
            .with_scaled_glyf_outline(Size::new(size), LocationRef::default(), None, |raw| {
                let transform = |i: usize| {
                    let p = raw.points[i];
                    let x = f64::from(p.x.to_bits());
                    let y = -f64::from(p.y.to_bits());
                    [
                        (a * x).round() + (c * y).round(),
                        (b * x).round() + (d * y).round(),
                    ]
                };
                let mut lo = [f64::INFINITY; 2];
                let mut hi = [f64::NEG_INFINITY; 2];
                let mut start = 0;
                for &last in raw.contours.iter() {
                    let end = last as usize;
                    if end < start || end >= raw.points.len() || end >= raw.flags.len() {
                        return Ok(None);
                    }
                    for i in start..=end {
                        let control = transform(i);
                        let mut include = |axis: usize, value: f64| {
                            lo[axis] = lo[axis].min(value);
                            hi[axis] = hi[axis].max(value);
                        };
                        if raw.flags[i].is_on_curve() {
                            include(0, control[0]);
                            include(1, control[1]);
                            continue;
                        }
                        let endpoint = |k: usize| {
                            let mut p = transform(k);
                            if !raw.flags[k].is_on_curve() {
                                for j in 0..2 {
                                    p[j] = ((p[j] + control[j]) * 0.5).trunc();
                                }
                            }
                            p
                        };
                        let from = endpoint(if i == start { end } else { i - 1 });
                        let to = endpoint(if i == end { start } else { i + 1 });
                        for j in 0..2 {
                            include(j, from[j]);
                            include(j, to[j]);
                            let u = from[j] - control[j];
                            let v = to[j] - control[j];
                            if u * v > 0. {
                                include(j, from[j] - (u * u / (u + v)).round());
                            }
                        }
                    }
                    start = end + 1;
                }
                if !lo[0].is_finite() {
                    return Ok(None);
                }
                Ok(Some((
                    lo[0] as f32 / 64.,
                    lo[1] as f32 / 64.,
                    (hi[0] - lo[0]) as f32 / 64.,
                    (hi[1] - lo[1]) as f32 / 64.,
                )))
            })
            .ok()
            .flatten()
    }

    /// Preserve quadratic and cubic segments so a renderer may flatten them
    /// after applying its own device transform.
    #[allow(dead_code)]
    pub(super) fn outline(&self, glyph: u32, size: f32) -> Option<Vec<PathElement>> {
        Self::scaled_outline(&self.pixel_scaler(size, None), glyph)
    }

    pub(super) fn pixel_scaler(
        &self,
        size: f32,
        target: Option<skrifa::RasterTarget>,
    ) -> ScalerFont {
        match target {
            Some(target) => ScalerFont::hinted(
                self.0.clone(),
                size,
                skrifa::HintOptions::interpreter().with_target(target),
            ),
            None => ScalerFont::unhinted(self.0.clone(), Some(size)),
        }
    }

    pub(super) fn scaled_outline(scaler: &ScalerFont, glyph: u32) -> Option<Vec<PathElement>> {
        let mut path = Outline::default();
        scaler
            .outline(GlyphId::new(glyph))?
            .draw(DrawMemory::Scratch, &mut path)
            .ok()?;
        Some(path.0)
    }
}

fn script_runs(text: &[u16], run: Range<usize>, out: &mut Vec<(Range<usize>, Option<Script>)>) {
    let mut start = run.start;
    let mut script = None;
    let mut breaks = GraphemeClusterSegmenter::new().segment_utf16(&text[run.clone()]);
    let mut prev = run.start;
    for offset in breaks.by_ref().skip(1) {
        let end = run.start + offset;
        // Never split a grapheme at a script boundary.
        let current = char::decode_utf16(text[prev..end].iter().copied())
            .flatten()
            .map(|ch| harfrust::unicode::script(ch as u32))
            .find(|s| !matches!(*s, Script::INHERITED | Script::COMMON | Script::UNKNOWN));
        if current.is_some() && current != script {
            if script.is_some() {
                out.push((start..prev, script));
                start = prev;
            }
            script = current;
        }
        prev = end;
    }
    if start < run.end {
        out.push((start..run.end, script));
    }
}

#[allow(dead_code)]
pub(super) fn line_breaks(text: &[u16]) -> impl Iterator<Item = usize> + '_ {
    LineSegmenter::new_auto(Default::default()).segment_utf16(text)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum PathElement {
    Move(f32, f32),
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32),
    Close,
}

#[derive(Default)]
struct Outline(Vec<PathElement>);

impl PathSink for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.push(PathElement::Move(x, -y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.push(PathElement::Line(x, -y));
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.0.push(PathElement::Quad(cx, -cy, x, -y));
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.0.push(PathElement::Cubic(ax, -ay, bx, -by, x, -y));
    }
    fn close(&mut self) {
        self.0.push(PathElement::Close);
    }
}

// Resolve advances once per run. Hinted TrueType glyphs may move phantom
// points, so rounding the design-unit advance alone is insufficient.
pub(super) struct Advances<'a> {
    face: &'a Face,
    scaler: Option<ScalerFont>,
    size: f32,
    widths: std::collections::HashMap<u32, f32>,
}
impl Face {
    pub(super) fn advances(&self, size: f32, fractional: bool) -> Advances<'_> {
        let scaler = (!fractional && size > 0. && size.is_finite()).then(|| {
            ScalerFont::hinted(
                self.0.clone(),
                size,
                skrifa::HintOptions::interpreter().with_target(skrifa::RasterTarget::Mono),
            )
        });
        Advances {
            face: self,
            scaler,
            size,
            widths: Default::default(),
        }
    }
}
impl Advances<'_> {
    pub(super) fn adjust(&mut self, id: i32, advance: f32) -> f32 {
        let Some(scaler) = &self.scaler else {
            return (advance * 65536.).round() / 65536.;
        };
        if id < 0 || id >= self.face.count() || advance == 0. {
            return advance;
        }
        let id = id as u32;
        let nominal = self.face.advance(id, self.size);
        let width = self.widths.entry(id).or_insert_with(|| {
            scaler
                .outline(GlyphId::new(id))
                .and_then(|g| g.draw(DrawMemory::Scratch, &mut Outline::default()).ok())
                .and_then(|m| m.h_advance)
                .unwrap_or(nominal)
                .round()
        });
        *width + (advance - nominal).round()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_fonts() {
        assert!(Face::new(vec![0; 64]).is_none());
        assert!(Face::new(b"not a font".to_vec()).is_none());
    }

    #[test]
    fn boundaries_use_utf16_offsets() {
        let text: Vec<_> = "A\u{301} 😀\nאב".encode_utf16().collect();
        assert_eq!(line_breaks(&text).collect::<Vec<_>>(), [0, 3, 6, 8]);
        let mut scripts = Vec::new();
        script_runs(&text, 0..text.len(), &mut scripts);
        assert_eq!(
            scripts,
            [(0..6, Some(Script::LATIN)), (6..8, Some(Script::HEBREW))]
        );
    }

    #[test]
    fn path_converts_control_points_and_endpoints_to_y_down() {
        let mut sink = Outline::default();
        sink.move_to(0., 1.);
        sink.quad_to(2., 3., 4., 5.);
        sink.curve_to(1., 2., 3., 4., 5., 6.);
        sink.close();
        assert_eq!(
            sink.0,
            [
                PathElement::Move(0., -1.),
                PathElement::Quad(2., -3., 4., -5.),
                PathElement::Cubic(1., -2., 3., -4., 5., -6.),
                PathElement::Close,
            ]
        );
    }

    #[test]
    fn type1_outlines_keep_cubic_segments() {
        let Ok(bytes) = std::fs::read("/usr/share/fonts/X11/Type1/C059-Roman.pfb") else {
            return;
        };
        assert!(Face::new_with_format(bytes.clone(), 0).is_none());
        let face = Face::new_with_format(bytes, 1).unwrap();
        let glyph = face.glyph('S' as u32);
        assert_ne!(glyph, 0);
        let path = face.outline(glyph, 16.).unwrap();
        assert!(
            path.iter()
                .any(|item| matches!(item, PathElement::Cubic(..)))
        );
    }

    #[test]
    fn dejavu_layout_and_outline() {
        let Ok(bytes) = std::fs::read("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf") else {
            return;
        };
        assert!(Face::new_with_format(bytes.clone(), 1).is_none());
        let face = Face::new(bytes).unwrap();
        assert_eq!(face.name(), "DejaVu Sans");
        let [ascent, descent, _] = face.line_metrics(16.);
        assert!(ascent > descent && descent > 0.);
        let glyph = face.glyph('O' as u32);
        assert!(glyph > 0 && glyph < face.count() as u32);
        let path = face.outline(glyph, 16.).unwrap();
        assert!(
            path.iter()
                .any(|item| matches!(item, PathElement::Quad(_, _, _, y) if *y < 0.))
        );
        assert_eq!(
            path.iter()
                .filter(|item| **item == PathElement::Close)
                .count(),
            2
        );
        let shape = |s: &str, rtl| {
            let text = s.encode_utf16().collect::<Vec<_>>();
            face.shape(&text, 0..text.len(), 16., rtl, true, 0)
        };
        assert_eq!(shape("a\u{200d}b", false)[1].id, 65535);
        assert_eq!(shape("😀\u{fe0f}", false).len(), 1);
        let av = shape("AV", false);
        assert_eq!(av[1].x, face.advance(av[0].id as u32, 16.));
        assert_eq!(av[1].y, 0.);
        assert_eq!(shape("office", false).len(), 6);
        let supplementary = shape("A😀B", false);
        assert_eq!(
            supplementary.iter().map(|g| g.cluster).collect::<Vec<_>>(),
            [0, 1, 3]
        );
        let text: Vec<_> = "A😀B".encode_utf16().collect();
        for rtl in [false, true] {
            let legacy = face.shape_legacy(&text, 0..text.len(), 16., rtl, 0);
            assert_eq!(legacy.len(), 4);
            let placeholder = legacy[if rtl { 1 } else { 2 }];
            assert_eq!(
                (placeholder.id, placeholder.cluster, placeholder.advance),
                (65535, 2, 0.)
            );
            assert_eq!(placeholder.x, legacy[if rtl { 2 } else { 3 }].x);
        }
        assert_eq!(shape("x\u{301}", false)[1].cluster, 1);
        let arabic = shape("مرحبا", true);
        assert_eq!(
            arabic.iter().map(|g| g.cluster).collect::<Vec<_>>(),
            [4, 3, 2, 1, 0]
        );
        assert_ne!(arabic[0].id as u32, face.glyph('ا' as u32));
        assert!(arabic.iter().all(|g| g.advance > 0.));
        let (mixed, base, levels) = face.layout(&"Aאב".encode_utf16().collect::<Vec<_>>(), 16.);
        assert_eq!(base, 0);
        assert_eq!(levels, [0, 1, 1]);
        assert_eq!(
            mixed.iter().map(|g| g.cluster).collect::<Vec<_>>(),
            [0, 2, 1]
        );
    }
}
