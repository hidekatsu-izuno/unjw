//! Text view geometry in document offsets. AWT supplies metrics and drawing.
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
