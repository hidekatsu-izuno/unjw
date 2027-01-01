//! Text view geometry in document offsets. AWT supplies metrics and drawing.
pub mod flow;
pub mod operations;
pub mod table;
use super::{BadLocation, components::JTextField, content::Position};
use crate::{
    Rectangle as Rect,
    border::Graphics,
    controls::Alignment,
    panes::{Dimension, Point},
    plaf::Bias,
};
use std::ops::Range;
pub trait TabExpander {
    fn next_tab_stop(&self, x: i32, offset: usize) -> i32;
}
pub trait Metrics {
    fn width(&self, units: &[u16]) -> i32;
    fn height(&self) -> i32;
    fn ascent(&self) -> i32;
}
pub struct Utilities;
impl Utilities {
    pub fn tabbed_text_width(
        units: &[u16],
        m: &dyn Metrics,
        x: i32,
        tabs: Option<&dyn TabExpander>,
        offset: usize,
    ) -> i32 {
        let mut pos = x;
        let mut start = 0;
        for (i, &u) in units.iter().enumerate() {
            if matches!(u, 9 | 10) {
                pos += m.width(&units[start..i]);
                if u == 9 {
                    pos = tabs.map_or_else(
                        || pos + m.width(&[32]),
                        |t| t.next_tab_stop(pos, offset + i),
                    )
                }
                start = i + 1;
            }
        }
        pos + m.width(&units[start..]) - x
    }
    pub fn tabbed_text_offset(
        units: &[u16],
        m: &dyn Metrics,
        x0: i32,
        target: i32,
        tabs: Option<&dyn TabExpander>,
        offset: usize,
        round: bool,
    ) -> usize {
        if target <= x0 {
            return 0;
        }
        let width = |end| Self::tabbed_text_width(&units[..end], m, x0, tabs, offset);
        let limit = target - x0;
        let mut lo = 0;
        let mut hi = units.len();
        while lo < hi {
            let mid = lo + (hi - lo).div_ceil(2);
            if width(mid) <= limit {
                lo = mid
            } else {
                hi = mid - 1
            }
        }
        if round && lo < units.len() && limit - width(lo) >= width(lo + 1) - limit {
            lo + 1
        } else {
            lo
        }
    }
    pub fn break_location(
        units: &[u16],
        m: &dyn Metrics,
        x: i32,
        limit: i32,
        tabs: &dyn TabExpander,
        offset: usize,
    ) -> usize {
        let end = Self::tabbed_text_offset(units, m, x, limit, Some(tabs), offset, false);
        if end == units.len() {
            return end;
        }
        units[..end]
            .iter()
            .rposition(|&u| {
                char::from_u32(u.into())
                    .is_some_and(|c| c.is_whitespace() || matches!(c, '。' | '、' | '！' | '？'))
            })
            .map_or(end, |i| i + 1)
    }
}
pub trait View {
    fn preferred_size(&self) -> Dimension;
    fn model_to_view(&self, pos: usize, r: Rect, bias: Bias) -> Result<Rect, BadLocation>;
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias);
    fn paint(
        &self,
        g: &mut dyn Graphics,
        r: Rect,
        selection: Range<usize>,
        color: u32,
        selected_color: u32,
    );
}
pub struct PlainView<'a> {
    units: &'a [u16],
    metrics: &'a dyn Metrics,
    tab_pixels: i32,
    lines: Vec<Range<usize>>,
}
impl<'a> PlainView<'a> {
    pub fn new(units: &'a [u16], metrics: &'a dyn Metrics, tab_size: i32) -> Self {
        let mut lines = vec![];
        let mut start = 0;
        for (i, &u) in units.iter().enumerate() {
            if u == 10 {
                lines.push(start..i);
                start = i + 1
            }
        }
        lines.push(start..units.len());
        Self {
            units,
            metrics,
            tab_pixels: metrics.width(&[109]) * tab_size,
            lines,
        }
    }
    pub fn lines(&self) -> &[Range<usize>] {
        &self.lines
    }
    fn width(&self, range: Range<usize>) -> i32 {
        Utilities::tabbed_text_width(
            &self.units[range.clone()],
            self.metrics,
            0,
            Some(self),
            range.start,
        )
    }
    fn height(&self) -> i32 {
        self.metrics.height().max(1)
    }
    pub fn line_to_rect(&self, r: Rect, index: usize) -> Option<Rect> {
        self.lines.get(index)?;
        Some(Rect::new(
            r.x,
            r.y + index as i32 * self.height(),
            r.width,
            self.height(),
        ))
    }
}
impl TabExpander for PlainView<'_> {
    fn next_tab_stop(&self, x: i32, _: usize) -> i32 {
        if self.tab_pixels <= 0 {
            x
        } else {
            (x / self.tab_pixels + 1) * self.tab_pixels
        }
    }
}
impl View for PlainView<'_> {
    fn preferred_size(&self) -> Dimension {
        Dimension::new(
            self.lines
                .iter()
                .map(|r| self.width(r.clone()))
                .max()
                .unwrap_or(0),
            self.height() * self.lines.len() as i32,
        )
    }
    fn model_to_view(&self, pos: usize, r: Rect, bias: Bias) -> Result<Rect, BadLocation> {
        if pos > self.units.len() {
            return Err(BadLocation(pos));
        }
        let mut i = self.lines.partition_point(|line| line.start <= pos) - 1;
        if bias == Bias::Backward && i > 0 && self.lines[i - 1].end == pos {
            i -= 1
        }
        let x = self.width(self.lines[i].start..pos);
        Ok(Rect::new(
            r.x + x,
            r.y + i as i32 * self.height(),
            1,
            self.height(),
        ))
    }
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias) {
        if p.y < r.y {
            return (0, Bias::Forward);
        }
        let i = ((p.y - r.y) / self.height()) as usize;
        let Some(line) = self.lines.get(i) else {
            return (self.units.len(), Bias::Forward);
        };
        let count = Utilities::tabbed_text_offset(
            &self.units[line.clone()],
            self.metrics,
            0,
            p.x - r.x,
            Some(self),
            line.start,
            true,
        );
        let pos = line.start + count;
        let bias = if self.lines.get(i + 1).is_some_and(|next| pos == next.start) {
            Bias::Backward
        } else {
            Bias::Forward
        };
        (pos, bias)
    }
    fn paint(
        &self,
        g: &mut dyn Graphics,
        r: Rect,
        selection: Range<usize>,
        color: u32,
        selected_color: u32,
    ) {
        for (index, line) in self.lines.iter().enumerate() {
            let bounds = self.line_to_rect(r, index).unwrap();
            if bounds.y >= r.y + r.height {
                break;
            }
            let mut i = line.start;
            while i < line.end {
                if self.units[i] == 9 {
                    i += 1;
                    continue;
                }
                let selected = selection.contains(&i);
                let mut end = i + 1;
                while end < line.end && self.units[end] != 9 && selection.contains(&end) == selected
                {
                    end += 1
                }
                let x = self.width(line.start..i);
                let width = self.width(line.start..end) - x;
                g.label(
                    &String::from_utf16_lossy(&self.units[i..end]),
                    if selected { selected_color } else { color },
                    Rect::new(bounds.x + x, bounds.y, width, bounds.height),
                );
                i = end;
            }
        }
    }
}
pub struct WrappedPlainView<'a>(pub PlainView<'a>);
impl<'a> WrappedPlainView<'a> {
    pub fn new(
        units: &'a [u16],
        metrics: &'a dyn Metrics,
        tab_size: i32,
        width: i32,
        words: bool,
    ) -> Self {
        let mut view = PlainView::new(units, metrics, tab_size);
        for line in std::mem::take(&mut view.lines) {
            let mut start = line.start;
            while start < line.end {
                let rest = &units[start..line.end];
                let count = if words {
                    Utilities::break_location(rest, metrics, 0, width, &view, start)
                } else {
                    Utilities::tabbed_text_offset(
                        rest,
                        metrics,
                        0,
                        width,
                        Some(&view),
                        start,
                        false,
                    )
                };
                let mut end = start + count.max(1);
                if end < line.end
                    && (0xd800..=0xdbff).contains(&units[end - 1])
                    && (0xdc00..=0xdfff).contains(&units[end])
                {
                    if end == start + 1 { end += 1 } else { end -= 1 }
                }
                view.lines.push(start..end);
                start = end
            }
            if line.is_empty() {
                view.lines.push(line)
            }
        }
        Self(view)
    }
}
impl<'a> std::ops::Deref for WrappedPlainView<'a> {
    type Target = PlainView<'a>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
pub struct FieldView;
impl FieldView {
    pub fn adjust_allocation(
        field: &mut JTextField,
        mut r: Rect,
        preferred: Dimension,
        ltr: bool,
    ) -> Rect {
        use Alignment::*;
        r.y += (r.height - preferred.height) / 2;
        r.height = preferred.height;
        let mut state = field.visibility.state();
        state.max = preferred.width.max(r.width);
        state.extent = r.width.max(0);
        state.value = state.value.min(state.max - state.extent);
        state.adjusting = false;
        field.visibility.set_range_properties(state);
        let slop = r.width - preferred.width;
        if slop > 0 {
            match (field.horizontal_alignment, ltr) {
                (Center, _) => {
                    r.x += slop / 2;
                    r.width -= slop
                }
                (Right, _) | (Leading, false) | (Trailing, true) => {
                    r.x += slop;
                    r.width -= slop
                }
                _ => (),
            }
        } else {
            r.width = preferred.width;
            r.x -= field.scroll_offset()
        }
        r
    }
}
pub struct PasswordView {
    pub echo: u16,
    pub count: usize,
}
impl PasswordView {
    pub fn echo_text(&self) -> Vec<u16> {
        vec![self.echo; self.count]
    }
    pub fn model_to_x(&self, pos: usize, m: &dyn Metrics) -> i32 {
        pos as i32 * m.width(&[self.echo])
    }
    pub fn x_to_model(&self, x: i32, m: &dyn Metrics) -> usize {
        let width = m.width(&[self.echo]);
        if width == 0 {
            self.count
        } else {
            ((x / width).max(0) as usize).min(self.count)
        }
    }
}
pub struct Highlight {
    id: usize,
    start: Position,
    end: Position,
    pub color: Option<u32>,
    pub layered: bool,
}
impl Highlight {
    pub fn range(&self) -> Range<usize> {
        self.start.offset()..self.end.offset()
    }
}
pub struct DefaultHighlighter {
    pub draws_layered_highlights: bool,
    next: usize,
    items: Vec<Highlight>,
    damage: Vec<Range<usize>>,
}
impl Default for DefaultHighlighter {
    fn default() -> Self {
        Self {
            draws_layered_highlights: true,
            next: 0,
            items: vec![],
            damage: vec![],
        }
    }
}
impl DefaultHighlighter {
    pub fn highlights(&self) -> &[Highlight] {
        &self.items
    }
    pub fn take_damage(&mut self) -> Vec<Range<usize>> {
        std::mem::take(&mut self.damage)
    }
    pub fn add_highlight(
        &mut self,
        start: Position,
        end: Position,
        color: Option<u32>,
    ) -> Result<usize, BadLocation> {
        if end.offset() < start.offset() {
            return Err(BadLocation(end.offset()));
        }
        let id = self.next;
        self.next += 1;
        self.damage.push(start.offset()..end.offset());
        self.items.push(Highlight {
            id,
            start,
            end,
            color,
            layered: self.draws_layered_highlights,
        });
        Ok(id)
    }
    pub fn remove_highlight(&mut self, id: usize) -> bool {
        let Some(i) = self.items.iter().position(|h| h.id == id) else {
            return false;
        };
        self.damage.push(self.items.remove(i).range());
        true
    }
    pub fn remove_all_highlights(&mut self) {
        self.damage.extend(self.items.drain(..).map(|h| h.range()))
    }
    pub fn change_highlight(
        &mut self,
        id: usize,
        start: Position,
        end: Position,
    ) -> Result<bool, BadLocation> {
        if end.offset() < start.offset() {
            return Err(BadLocation(end.offset()));
        }
        let Some(h) = self.items.iter_mut().find(|h| h.id == id) else {
            return Ok(false);
        };
        let before = h.range();
        let after = start.offset()..end.offset();
        if !h.layered && before.start == after.start {
            self.damage
                .push(before.end.min(after.end)..before.end.max(after.end))
        } else if !h.layered && before.end == after.end {
            self.damage
                .push(before.start.min(after.start)..before.start.max(after.start))
        } else {
            self.damage.extend([before, after])
        }
        h.start = start;
        h.end = end;
        Ok(true)
    }
    pub fn paint(
        &self,
        g: &mut dyn Graphics,
        view: &dyn View,
        bounds: Rect,
        default_color: u32,
        layer: Option<Range<usize>>,
    ) {
        for i in 0..self.items.len() {
            let item = &self.items[if layer.is_some() {
                self.items.len() - i - 1
            } else {
                i
            }];
            if item.layered != layer.is_some() {
                continue;
            }
            let mut r = item.range();
            if let Some(clip) = &layer {
                r.start = r.start.max(clip.start);
                r.end = r.end.min(clip.end)
            }
            if r.is_empty() {
                continue;
            }
            let (Ok(a), Ok(b)) = (
                view.model_to_view(r.start, bounds, Bias::Forward),
                view.model_to_view(r.end, bounds, Bias::Backward),
            ) else {
                continue;
            };
            let color = item.color.unwrap_or(default_color);
            let mut fill = |area: Rect| {
                let area = bounds.intersection(area);
                if area.width > 0 && area.height > 0 {
                    g.fill(color, area)
                }
            };
            if a.y == b.y {
                fill(Rect::new(
                    a.x.min(b.x),
                    a.y,
                    (b.x - a.x).abs().max(1),
                    a.height,
                ))
            } else {
                fill(Rect::new(a.x, a.y, bounds.x + bounds.width - a.x, a.height));
                fill(Rect::new(
                    bounds.x,
                    a.y + a.height,
                    bounds.width,
                    b.y - a.y - a.height,
                ));
                fill(Rect::new(bounds.x, b.y, b.x - bounds.x, b.height))
            }
        }
    }
}

pub trait ViewFactory<'a> {
    fn create(&self, element: &super::document::DocumentElement) -> Box<dyn View + 'a>;
}
pub struct ChildView<'a> {
    pub range: Range<usize>,
    pub view: Box<dyn View + 'a>,
    pub horizontal: crate::SizeRequirements,
    pub vertical: crate::SizeRequirements,
}
impl<'a> ChildView<'a> {
    pub fn new(range: Range<usize>, view: Box<dyn View + 'a>) -> Self {
        let s = view.preferred_size();
        let fixed = |n| crate::SizeRequirements::new(n, n, n, 0.5);
        Self {
            range,
            view,
            horizontal: fixed(s.width),
            vertical: fixed(s.height),
        }
    }
}
#[derive(Default)]
pub struct CompositeView<'a> {
    pub children: Vec<ChildView<'a>>,
    pub insets: crate::border::Insets,
}
impl<'a> CompositeView<'a> {
    pub fn load_children(&mut self, e: &super::document::DocumentElement, f: &dyn ViewFactory<'a>) {
        self.children = e
            .children
            .iter()
            .map(|child| ChildView::new(child.range.clone(), f.create(child)))
            .collect()
    }
    pub fn replace(&mut self, r: Range<usize>, children: Vec<ChildView<'a>>) {
        self.children.splice(r, children);
    }
    pub fn view_index(&self, pos: usize, bias: Bias) -> Option<usize> {
        let at = if bias == Bias::Backward {
            pos.checked_sub(1)?
        } else {
            pos
        };
        let index = self.children.partition_point(|c| c.range.end <= at);
        self.children
            .get(index)
            .filter(|c| c.range.contains(&at))
            .map(|_| index)
            // BiDi rows are stored in visual order.
            .or_else(|| self.children.iter().position(|c| c.range.contains(&at)))
    }
    pub fn inside_allocation(&self, r: Rect) -> Rect {
        let i = self.insets;
        Rect::new(
            r.x + i.left,
            r.y + i.top,
            (r.width - i.left - i.right).max(0),
            (r.height - i.top - i.bottom).max(0),
        )
    }
}
pub struct BoxView<'a> {
    pub composite: CompositeView<'a>,
    pub vertical: bool,
}
impl<'a> BoxView<'a> {
    pub fn new(vertical: bool) -> Self {
        Self {
            composite: Default::default(),
            vertical,
        }
    }
    pub fn requirements(&self, vertical: bool) -> crate::SizeRequirements {
        use crate::SizeRequirements as S;
        let sizes: Vec<_> = self
            .composite
            .children
            .iter()
            .map(|c| if vertical { c.vertical } else { c.horizontal })
            .collect();
        let mut req = if vertical == self.vertical {
            S::tiled(&sizes)
        } else {
            let mut minor = S::new(0, 0, i32::MAX, 0.5);
            for s in sizes {
                minor.minimum = minor.minimum.max(s.minimum);
                minor.preferred = minor.preferred.max(s.preferred)
            }
            minor
        };
        let i = self.composite.insets;
        let inset = if vertical {
            i.top + i.bottom
        } else {
            i.left + i.right
        };
        req.minimum = req.minimum.saturating_add(inset);
        req.preferred = req.preferred.saturating_add(inset);
        req.maximum = req.maximum.saturating_add(inset);
        req
    }
    pub fn allocations(&self, r: Rect) -> Vec<Rect> {
        let inside = self.composite.inside_allocation(r);
        let (major, minor) = if self.vertical {
            (inside.height, inside.width)
        } else {
            (inside.width, inside.height)
        };
        let req: Vec<_> = self
            .composite
            .children
            .iter()
            .map(|c| {
                if self.vertical {
                    c.vertical
                } else {
                    c.horizontal
                }
            })
            .collect();
        let target = major as i64 - req.iter().map(|s| s.preferred as i64).sum::<i64>();
        let flex = |s: &crate::SizeRequirements| {
            if target >= 0 {
                s.maximum - s.preferred
            } else {
                s.preferred - s.minimum
            }
        };
        let total: i64 = req.iter().map(|s| i64::from(flex(s))).sum();
        let factor = (target as f32 / total.max(1) as f32).clamp(-1., 1.);
        let mut pos = 0i32;
        self.composite
            .children
            .iter()
            .zip(req)
            .map(|(child, s)| {
                let span = s
                    .preferred
                    .saturating_add((factor * flex(&s) as f32 + 0.5).floor() as i32);
                let other = if self.vertical {
                    child.horizontal
                } else {
                    child.vertical
                };
                let width = minor.min(other.maximum).max(other.minimum);
                let offset = ((minor - width).max(0) as f32 * other.alignment) as i32;
                let result = if self.vertical {
                    Rect::new(inside.x + offset, inside.y + pos, width, span)
                } else {
                    Rect::new(inside.x + pos, inside.y + offset, span, width)
                };
                pos = pos.saturating_add(span);
                result
            })
            .collect()
    }
}
impl View for BoxView<'_> {
    fn preferred_size(&self) -> Dimension {
        Dimension::new(
            self.requirements(false).preferred,
            self.requirements(true).preferred,
        )
    }
    fn model_to_view(&self, pos: usize, r: Rect, bias: Bias) -> Result<Rect, BadLocation> {
        let i = self
            .composite
            .view_index(pos, bias)
            .ok_or(BadLocation(pos))?;
        let c = &self.composite.children[i];
        c.view
            .model_to_view(pos - c.range.start, self.allocations(r)[i], bias)
    }
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias) {
        let allocations = self.allocations(r);
        if allocations.is_empty() {
            return (0, Bias::Forward);
        }
        let i = allocations
            .partition_point(|r| {
                if self.vertical {
                    p.y >= r.y + r.height
                } else {
                    p.x >= r.x + r.width
                }
            })
            .min(allocations.len() - 1);
        let c = &self.composite.children[i];
        let (pos, bias) = c.view.view_to_model(p, allocations[i]);
        ((pos + c.range.start).min(c.range.end), bias)
    }
    fn paint(
        &self,
        g: &mut dyn Graphics,
        r: Rect,
        selection: Range<usize>,
        color: u32,
        selected_color: u32,
    ) {
        for (child, bounds) in self.composite.children.iter().zip(self.allocations(r)) {
            let local = |i: usize| i.saturating_sub(child.range.start).min(child.range.len());
            child.view.paint(
                g,
                bounds,
                local(selection.start)..local(selection.end),
                color,
                selected_color,
            )
        }
    }
}

#[derive(Clone, Copy)]
pub struct GlyphView<'a> {
    pub units: &'a [u16],
    pub metrics: &'a dyn Metrics,
    pub tabs: Option<&'a dyn TabExpander>,
    pub offset: usize,
    pub background: Option<u32>,
    pub underline: bool,
    pub strike_through: bool,
    pub superscript: bool,
    pub subscript: bool,
}
impl<'a> GlyphView<'a> {
    pub fn new(units: &'a [u16], metrics: &'a dyn Metrics) -> Self {
        Self {
            units,
            metrics,
            tabs: None,
            offset: 0,
            background: None,
            underline: false,
            strike_through: false,
            superscript: false,
            subscript: false,
        }
    }
    pub fn fragment(&self, range: Range<usize>) -> Result<Self, BadLocation> {
        let start = range.start;
        let units = self.units.get(range).ok_or(BadLocation(start))?;
        Ok(Self {
            units,
            offset: self.offset + start,
            ..*self
        })
    }
    pub fn span(&self, x: i32) -> i32 {
        Utilities::tabbed_text_width(self.units, self.metrics, x, self.tabs, self.offset)
    }
    pub fn break_position(&self, x: i32, width: i32) -> usize {
        let mut end = Utilities::tabbed_text_offset(
            self.units,
            self.metrics,
            x,
            x.saturating_add(width),
            self.tabs,
            self.offset,
            false,
        );
        if end == self.units.len() {
            return end;
        }
        if let Some(i) = self.units[..end]
            .iter()
            .rposition(|&u| matches!(u, 9 | 10 | 32 | 45 | 0x3000 | 0x3001 | 0x3002))
        {
            return i + 1;
        }
        if end > 0
            && matches!(self.units[end], 0xdc00..=0xdfff)
            && matches!(self.units[end - 1], 0xd800..=0xdbff)
        {
            end -= 1
        }
        end
    }
    fn prefix(&self, x: i32, end: usize) -> i32 {
        Utilities::tabbed_text_width(&self.units[..end], self.metrics, x, self.tabs, self.offset)
    }
}
impl View for GlyphView<'_> {
    fn preferred_size(&self) -> Dimension {
        Dimension::new(
            self.span(0),
            self.metrics.height()
                + if self.superscript {
                    self.metrics.height() / 3
                } else {
                    0
                },
        )
    }
    fn model_to_view(&self, pos: usize, r: Rect, _: Bias) -> Result<Rect, BadLocation> {
        if pos > self.units.len() {
            return Err(BadLocation(pos));
        }
        Ok(Rect::new(r.x + self.prefix(r.x, pos), r.y, 0, r.height))
    }
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias) {
        let pos = Utilities::tabbed_text_offset(
            self.units,
            self.metrics,
            r.x,
            p.x,
            self.tabs,
            self.offset,
            true,
        );
        (
            pos,
            if pos == self.units.len() {
                Bias::Backward
            } else {
                Bias::Forward
            },
        )
    }
    fn paint(
        &self,
        g: &mut dyn Graphics,
        r: Rect,
        selection: Range<usize>,
        color: u32,
        selected_color: u32,
    ) {
        if let Some(bg) = self.background {
            g.fill(bg, r)
        }
        let mut from = 0;
        let y = r.y
            + (i32::from(self.subscript) - i32::from(self.superscript)) * self.metrics.height() / 3;
        while from < self.units.len() {
            if matches!(self.units[from], 9 | 10 | 13) {
                from += 1;
                continue;
            }
            let selected = selection.contains(&from);
            let mut end = from + 1;
            while end < self.units.len()
                && !matches!(self.units[end], 9 | 10 | 13)
                && selection.contains(&end) == selected
            {
                end += 1
            }
            let ink = if selected { selected_color } else { color };
            let x = r.x + self.prefix(r.x, from);
            let right = r.x + self.prefix(r.x, end);
            g.label(
                &String::from_utf16_lossy(&self.units[from..end]),
                ink,
                Rect::new(x, y, right - x, r.height),
            );
            if self.underline {
                let base = y + self.metrics.ascent() + 1;
                g.line(ink, x, base, right, base)
            }
            if self.strike_through {
                let base = y + self.metrics.ascent() * 2 / 3;
                g.line(ink, x, base, right, base)
            }
            from = end;
        }
    }
}
pub type LabelView<'a> = GlyphView<'a>;
pub struct FlowView<'a> {
    pub rows: BoxView<'a>,
    pub layout_span: i32,
    pub first_line_indent: i32,
    pub line_spacing: f32,
}
impl<'a> FlowView<'a> {
    pub fn new(width: i32) -> Self {
        Self {
            rows: BoxView::new(true),
            layout_span: width,
            first_line_indent: 0,
            line_spacing: 0.,
        }
    }
    pub fn flow_start(&self, row: usize) -> i32 {
        if row == 0 { self.first_line_indent } else { 0 }
    }
    pub fn flow_span(&self, row: usize) -> i32 {
        self.layout_span.saturating_sub(self.flow_start(row)).max(0)
    }
    pub fn layout(&mut self, glyph: GlyphView<'a>) {
        self.rows.composite.children.clear();
        let mut start = 0;
        while start < glyph.units.len() {
            let row = self.rows.composite.children.len();
            let rest = &glyph.units[start..];
            let max = rest
                .iter()
                .position(|&u| u == 10)
                .map_or(rest.len(), |i| i + 1);
            let mut view = glyph.fragment(start..start + max).unwrap();
            let indent = self.flow_start(row);
            let mut len = view.break_position(indent, self.flow_span(row));
            if len == 0 {
                len = if rest.len() > 1
                    && matches!(rest[0], 0xd800..=0xdbff)
                    && matches!(rest[1], 0xdc00..=0xdfff)
                {
                    2
                } else {
                    1
                }
            }
            view.units = &rest[..len];
            let mut line = BoxView::new(false);
            line.composite.insets.left = indent;
            line.composite.insets.bottom =
                (self.line_spacing * view.metrics.height() as f32) as i32;
            line.composite
                .children
                .push(ChildView::new(0..len, Box::new(view)));
            let mut child = ChildView::new(start..start + len, Box::new(line));
            child.horizontal.alignment = 0.;
            child.horizontal.maximum = i32::MAX;
            self.rows.composite.children.push(child);
            start += len
        }
    }
}

use super::style::{
    AttributeSet, SimpleAttributeSet, StyleConstants as SC, TabSet, TabStop, Value,
};
impl GlyphView<'_> {
    pub fn set_properties_from_attributes(&mut self, a: &SimpleAttributeSet) {
        self.background = match a.get_attribute(&SC::Background) {
            Some(Value::Color(c)) => Some(c),
            _ => None,
        };
        self.underline = a.flag(SC::Underline);
        self.strike_through = a.flag(SC::StrikeThrough);
        self.superscript = a.flag(SC::Superscript);
        self.subscript = a.flag(SC::Subscript)
    }
}
pub struct ParagraphView<'a> {
    pub units: &'a [u16],
    pub metrics: &'a dyn Metrics,
    pub attributes: SimpleAttributeSet,
    pub tab_base: i32,
    pub tabs: Option<TabSet>,
    pub justification: i32,
}
impl<'a> ParagraphView<'a> {
    pub fn new(units: &'a [u16], metrics: &'a dyn Metrics, attributes: SimpleAttributeSet) -> Self {
        let tabs = match attributes.get_attribute(&SC::TabSet) {
            Some(Value::Tabs(t)) => Some(t),
            _ => None,
        };
        let justification = attributes.integer(SC::Alignment);
        Self {
            units,
            metrics,
            attributes,
            tab_base: 0,
            tabs,
            justification,
        }
    }
    pub fn layout(&self, width: i32) -> FlowView<'_> {
        let a = &self.attributes;
        let mut view = GlyphView::new(self.units, self.metrics);
        view.set_properties_from_attributes(a);
        view.tabs = Some(self);
        let left = a.spacing(SC::LeftIndent) as i32;
        let right = a.spacing(SC::RightIndent) as i32;
        let mut flow = FlowView::new((width - left - right).max(0));
        flow.first_line_indent = a.spacing(SC::FirstLineIndent) as i32;
        flow.line_spacing = a.spacing(SC::LineSpacing);
        flow.rows.composite.insets = crate::border::Insets {
            left,
            right,
            top: a.spacing(SC::SpaceAbove) as i32,
            bottom: a.spacing(SC::SpaceBelow) as i32,
        };
        flow.layout(view);
        for c in &mut flow.rows.composite.children {
            c.horizontal.alignment = match self.justification {
                1 => 0.5,
                2 => 1.,
                _ => 0.,
            };
            c.horizontal.maximum = c.horizontal.preferred;
        }
        flow
    }
}
impl TabExpander for ParagraphView<'_> {
    fn next_tab_stop(&self, x: i32, offset: usize) -> i32 {
        if self.justification != 0 {
            return x + 10;
        }
        let from = x - self.tab_base;
        let Some(tabs) = &self.tabs else {
            return self.tab_base + (from / 72 + 1) * 72;
        };
        let Some(tab) = tabs.tab_after(from as f32 + 0.01) else {
            return x + 5;
        };
        let end = self.tab_base + tab.position as i32;
        if !matches!(
            tab.alignment,
            TabStop::ALIGN_RIGHT | TabStop::ALIGN_DECIMAL | TabStop::ALIGN_CENTER
        ) {
            return end;
        }
        let units = self
            .units
            .get(offset.saturating_add(1)..)
            .unwrap_or_default();
        let stop = units
            .iter()
            .position(|&u| u == 9 || (u == 46 && tab.alignment == TabStop::ALIGN_DECIMAL))
            .unwrap_or(units.len());
        let width = self.metrics.width(&units[..stop]);
        x.max(
            end - if tab.alignment == TabStop::ALIGN_CENTER {
                width / 2
            } else {
                width
            },
        )
    }
}
pub trait TabableView {
    fn tabbed_span(&self, x: i32, tabs: &dyn TabExpander) -> i32;
    fn partial_span(&self, range: Range<usize>) -> Result<i32, BadLocation>;
}
impl TabableView for GlyphView<'_> {
    fn tabbed_span(&self, x: i32, tabs: &dyn TabExpander) -> i32 {
        Utilities::tabbed_text_width(self.units, self.metrics, x, Some(tabs), self.offset)
    }
    fn partial_span(&self, range: Range<usize>) -> Result<i32, BadLocation> {
        Ok(self.fragment(range)?.span(0))
    }
}
pub struct IconView {
    pub icon: usize,
    pub size: Dimension,
}
impl View for IconView {
    fn preferred_size(&self) -> Dimension {
        self.size
    }
    fn model_to_view(&self, pos: usize, r: Rect, _: Bias) -> Result<Rect, BadLocation> {
        if pos > 1 {
            return Err(BadLocation(pos));
        }
        Ok(Rect::new(r.x + pos as i32 * r.width, r.y, 0, r.height))
    }
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias) {
        if p.x < r.x + r.width / 2 {
            (0, Bias::Forward)
        } else {
            (1, Bias::Backward)
        }
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect, _: Range<usize>, _: u32, _: u32) {
        g.tile(
            self.icon,
            Rect::new(r.x, r.y, self.size.width, self.size.height),
            (r.x, r.y),
        )
    }
}

pub trait Highlighter {
    fn highlights(&self) -> &[Highlight];
    fn add_highlight(
        &mut self,
        start: Position,
        end: Position,
        color: Option<u32>,
    ) -> Result<usize, BadLocation>;
    fn change_highlight(
        &mut self,
        id: usize,
        start: Position,
        end: Position,
    ) -> Result<bool, BadLocation>;
    fn remove_highlight(&mut self, id: usize) -> bool;
    fn remove_all_highlights(&mut self);
    fn paint_highlights(
        &self,
        g: &mut dyn Graphics,
        view: &dyn View,
        bounds: Rect,
        default_color: u32,
    );
}
pub trait LayeredHighlighter: Highlighter {
    fn paint_layered_highlights(
        &self,
        g: &mut dyn Graphics,
        view: &dyn View,
        bounds: Rect,
        default_color: u32,
        layer: Range<usize>,
    );
}
impl Highlighter for DefaultHighlighter {
    fn highlights(&self) -> &[Highlight] {
        self.highlights()
    }
    fn add_highlight(
        &mut self,
        start: Position,
        end: Position,
        color: Option<u32>,
    ) -> Result<usize, BadLocation> {
        self.add_highlight(start, end, color)
    }
    fn change_highlight(
        &mut self,
        id: usize,
        start: Position,
        end: Position,
    ) -> Result<bool, BadLocation> {
        self.change_highlight(id, start, end)
    }
    fn remove_highlight(&mut self, id: usize) -> bool {
        self.remove_highlight(id)
    }
    fn remove_all_highlights(&mut self) {
        self.remove_all_highlights()
    }
    fn paint_highlights(
        &self,
        g: &mut dyn Graphics,
        view: &dyn View,
        bounds: Rect,
        default_color: u32,
    ) {
        self.paint(g, view, bounds, default_color, None)
    }
}
impl LayeredHighlighter for DefaultHighlighter {
    fn paint_layered_highlights(
        &self,
        g: &mut dyn Graphics,
        view: &dyn View,
        bounds: Rect,
        default_color: u32,
        layer: Range<usize>,
    ) {
        self.paint(g, view, bounds, default_color, Some(layer))
    }
}

#[derive(Clone)]
pub struct WhitespaceBasedBreakIterator {
    pub text: Vec<u16>,
    breaks: Vec<usize>,
    position: usize,
}
impl Default for WhitespaceBasedBreakIterator {
    fn default() -> Self {
        Self {
            text: Vec::new(),
            breaks: vec![0],
            position: 0,
        }
    }
}
impl WhitespaceBasedBreakIterator {
    pub fn set_text(&mut self, segment: &super::components::Segment<'_>) {
        let start = segment.begin_index();
        self.position = 0;
        self.breaks.clear();
        self.breaks.push(start);
        self.text.clear();
        self.text.extend_from_slice(segment.as_slice());
        let mut whitespace = false;
        for (i, &unit) in self.text.iter().enumerate() {
            let ws = matches!(unit,9..=13|28..=32|0x1680|0x2000..=0x2006|0x2008..=0x200a|0x2028|0x2029|0x205f|0x3000);
            if whitespace && !ws {
                self.breaks.push(start + i)
            }
            whitespace = ws
        }
        if !self.text.is_empty() {
            self.breaks.push(segment.end_index())
        }
    }
    pub fn first(&mut self) -> usize {
        self.position = 0;
        self.current()
    }
    pub fn last(&mut self) -> usize {
        self.position = self.breaks.len() - 1;
        self.current()
    }
    pub fn current(&self) -> usize {
        self.breaks[self.position]
    }
    fn seek(&mut self, i: usize) -> Option<usize> {
        let offset = *self.breaks.get(i)?;
        self.position = i;
        Some(offset)
    }
    pub fn advance(&mut self, count: isize) -> Option<usize> {
        self.seek(self.position.checked_add_signed(count)?)
    }
    pub fn previous(&mut self) -> Option<usize> {
        self.advance(-1)
    }
    pub fn following(&mut self, n: usize) -> Option<usize> {
        self.seek(self.breaks.partition_point(|&v| v <= n))
    }
    pub fn preceding(&mut self, n: usize) -> Option<usize> {
        self.seek(self.breaks.partition_point(|&v| v < n).checked_sub(1)?)
    }
}

pub struct ComponentView<'a> {
    pub minimum: Dimension,
    pub preferred: Dimension,
    pub maximum: Dimension,
    pub alignment: [f32; 2],
    pub set_bounds: Box<dyn Fn(Rect) + 'a>,
}
impl View for ComponentView<'_> {
    fn preferred_size(&self) -> Dimension {
        self.preferred
    }
    fn model_to_view(&self, pos: usize, r: Rect, bias: Bias) -> Result<Rect, BadLocation> {
        IconView {
            icon: 0,
            size: self.preferred,
        }
        .model_to_view(pos, r, bias)
    }
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias) {
        IconView {
            icon: 0,
            size: self.preferred,
        }
        .view_to_model(p, r)
    }
    fn paint(&self, _: &mut dyn Graphics, r: Rect, _: Range<usize>, _: u32, _: u32) {
        (self.set_bounds)(r)
    }
}

/// Plain glyphs use public font metrics and the same tab expansion as GlyphView.
pub type GlyphPainter1<'a> = GlyphView<'a>;

/// A single directional run measured by the host's AWT TextLayout.
/// Caret positions are in visual order and offsets are logical UTF-16 indices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextHit {
    pub x: f32,
    pub offset: usize,
    pub bias: Bias,
}
pub struct GlyphPainter2<'a> {
    pub length: usize,
    pub ascent: f32,
    pub descent: f32,
    pub leading: f32,
    pub advance: f32,
    pub left_to_right: bool,
    pub hits: Vec<TextHit>,
    pub draw: Box<dyn Fn(&mut dyn Graphics, Point, Range<usize>, u32) + 'a>,
}
impl GlyphPainter2<'_> {
    pub fn hit_test(&self, x: f32) -> Option<TextHit> {
        let index = self.hits.partition_point(|hit| hit.x < x);
        let Some(before) = index.checked_sub(1).and_then(|i| self.hits.get(i)) else {
            return self.hits.first().copied();
        };
        let Some(after) = self.hits.get(index) else {
            return Some(*before);
        };
        Some(if x - before.x < after.x - x {
            *before
        } else {
            *after
        })
    }
    fn hit_index(&self, offset: usize, bias: Bias) -> Option<usize> {
        self.hits
            .iter()
            .position(|h| h.offset == offset && h.bias == bias)
            .or_else(|| self.hits.iter().position(|h| h.offset == offset))
    }
    pub fn span(&self, range: Range<usize>) -> Option<f32> {
        if range == (0..self.length) {
            return Some(self.advance);
        }
        let start = self.hits[self.hit_index(range.start, Bias::Forward)?].x;
        let end = self.hits[self.hit_index(range.end, Bias::Backward)?].x;
        Some((start - end).abs())
    }
    pub fn next_visual_position(&self, offset: usize, bias: Bias, right: bool) -> Option<TextHit> {
        let i = self.hit_index(offset, bias)?;
        let step = if right { 1 } else { -1 };
        let mut j = i;
        loop {
            j = j.checked_add_signed(step)?;
            let hit = *self.hits.get(j)?;
            if hit.x != self.hits[i].x {
                return Some(hit);
            }
        }
    }
    pub fn bounded_position(&self, width: f32) -> Option<usize> {
        if width < 0. {
            return None;
        }
        self.hit_test(if self.left_to_right {
            width
        } else {
            self.advance - width
        })
        .map(|h| h.offset)
    }
}
impl View for GlyphPainter2<'_> {
    fn preferred_size(&self) -> Dimension {
        Dimension::new(
            self.advance.ceil() as i32,
            (self.ascent + self.descent + self.leading).ceil() as i32,
        )
    }
    fn model_to_view(&self, pos: usize, r: Rect, bias: Bias) -> Result<Rect, BadLocation> {
        let hit = self.hits[self.hit_index(pos, bias).ok_or(BadLocation(pos))?];
        Ok(Rect::new(r.x + hit.x as i32, r.y, 1, r.height))
    }
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias) {
        self.hit_test((p.x - r.x) as f32)
            .map_or((0, Bias::Forward), |h| (h.offset, h.bias))
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rect, sel: Range<usize>, fg: u32, selected: u32) {
        let point = Point {
            x: r.x,
            y: r.y + (self.ascent + self.leading) as i32,
        };
        let lo = sel.start.min(self.length);
        let hi = sel.end.min(self.length).max(lo);
        for (range, color) in [(0..lo, fg), (lo..hi, selected), (hi..self.length, fg)] {
            if !range.is_empty() {
                (self.draw)(g, point, range, color)
            }
        }
    }
}
pub struct TextLayoutStrategy;
impl TextLayoutStrategy {
    /// Reorder runs by embedding level after splitting into lines.
    pub fn visual_order(levels: &[u8]) -> Vec<usize> {
        let mut order: Vec<usize> = (0..levels.len()).collect();
        let Some(min) = levels.iter().copied().filter(|n| n % 2 == 1).min() else {
            return order;
        };
        let max = *levels.iter().max().unwrap();
        for level in (min..=max).rev() {
            let mut start = 0;
            while start < order.len() {
                if levels[order[start]] < level {
                    start += 1;
                    continue;
                }
                let mut end = start + 1;
                while end < order.len() && levels[order[end]] >= level {
                    end += 1
                }
                order[start..end].reverse();
                start = end
            }
        }
        order
    }
    pub fn run_ranges(units: &[u16], levels: &[u8]) -> Vec<Range<usize>> {
        let mut runs = vec![];
        let mut start = 0;
        while start < units.len() {
            let mut end = start + 1;
            if !matches!(units[start], 9 | 10) {
                while end < units.len()
                    && !matches!(units[end], 9 | 10)
                    && levels.get(start) == levels.get(end)
                {
                    end += 1
                }
            }
            runs.push(start..end);
            start = end
        }
        runs
    }
    pub fn layout_row<'a>(
        units: &[u16],
        levels: &[u8],
        mut shape: impl FnMut(Range<usize>, u8) -> Box<dyn View + 'a>,
    ) -> BoxView<'a> {
        let ranges = Self::run_ranges(units, levels);
        let run_levels: Vec<_> = ranges
            .iter()
            .map(|r| levels.get(r.start).copied().unwrap_or(0))
            .collect();
        let mut row = BoxView::new(false);
        for index in Self::visual_order(&run_levels) {
            let range = ranges[index].clone();
            let view = shape(range.clone(), run_levels[index]);
            row.composite.children.push(ChildView::new(range, view))
        }
        row
    }
}

/// UTF-16 break offsets for editor actions. Hosts can supply the boundaries
/// from a locale-specific word BreakIterator via from_boundaries.
#[derive(Debug)]
pub struct WordBreaks {
    ends: Vec<usize>,
    words: Vec<usize>,
}
impl WordBreaks {
    pub fn from_boundaries(units: &[u16], mut ends: Vec<usize>) -> Option<Self> {
        if ends.first() != Some(&0)
            || ends.last() != Some(&units.len())
            || ends.windows(2).any(|p| p[0] >= p[1])
        {
            return None;
        }
        let words = ends
            .iter()
            .copied()
            .filter(|&i| {
                i < units.len() && !char::from_u32(units[i] as u32).is_some_and(char::is_whitespace)
            })
            .collect();
        if ends.len() == 1 {
            ends.push(0)
        }
        Some(Self { ends, words })
    }
    pub fn new(units: &[u16]) -> Self {
        let mut offset = 0;
        let mut previous = None;
        let mut ends = vec![0];
        for ch in char::decode_utf16(units.iter().copied()) {
            let ch = ch.unwrap_or(char::REPLACEMENT_CHARACTER);
            let kind = if ch == '\n' || ch == '\r' {
                3
            } else if ch.is_whitespace() {
                0
            } else if ch.is_alphanumeric() || ch == '_' {
                1
            } else if ('\u{300}'..='\u{36f}').contains(&ch) {
                previous.unwrap_or(1)
            } else {
                2
            };
            if offset > 0 && (kind >= 2 || previous != Some(kind)) {
                ends.push(offset)
            }
            offset += ch.len_utf16();
            previous = Some(kind)
        }
        if offset > 0 {
            ends.push(offset)
        }
        Self::from_boundaries(units, ends).unwrap()
    }
    pub fn span(&self, offset: usize) -> Range<usize> {
        let i = self
            .ends
            .partition_point(|&b| b <= offset)
            .saturating_sub(1)
            .min(self.ends.len() - 2);
        self.ends[i]..self.ends[i + 1]
    }
    pub fn next(&self, offset: usize) -> Option<usize> {
        self.words
            .get(self.words.partition_point(|&b| b <= offset))
            .copied()
    }
    pub fn previous(&self, offset: usize) -> Option<usize> {
        self.words
            .get(self.words.partition_point(|&b| b < offset).checked_sub(1)?)
            .copied()
    }
}
