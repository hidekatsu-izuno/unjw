//! Slider and scroll bar delegates share orientation-aware track geometry.
use super::*;
fn slice(track: Rectangle, horizontal: bool, offset: i32, size: i32) -> Rectangle {
    if horizontal {
        Rectangle::new(track.x + offset, track.y, size, track.height)
    } else {
        Rectangle::new(track.x, track.y + offset, track.width, size)
    }
}
fn axis(r: Rectangle, horizontal: bool) -> (i32, i32) {
    if horizontal {
        (r.x, r.width)
    } else {
        (r.y, r.height)
    }
}
pub struct BasicSliderUI {
    pub track: Rectangle,
    pub thumb_size: Dimension,
    pub thumb_color: u32,
    pub shadow: u32,
    pub highlight: u32,
}
impl Default for BasicSliderUI {
    fn default() -> Self {
        Self {
            track: Rectangle::default(),
            thumb_size: Dimension::new(11, 20),
            thumb_color: 0xffeeeeee,
            shadow: 0xff808080,
            highlight: 0xffffffff,
        }
    }
}
impl BasicSliderUI {
    pub fn tick_positions(&self, c: &JSlider, step: i32) -> Vec<i32> {
        if step <= 0 {
            return vec![];
        }
        let state = c.model.state();
        let n = (state.max as i64 - state.min as i64) / i64::from(step) + 1;
        let position = |i: i64| {
            self.position_for_value(c, (i64::from(state.min) + i * i64::from(step)) as i32)
        };
        let mut i = 0;
        let mut out = vec![];
        while i < n {
            let pos = position(i);
            out.push(pos);
            i += 1;
            // Many ticks can occupy the same pixel, particularly on a full-width integer model.
            if i < n && position(i) == pos {
                let mut end = n;
                while i < end {
                    let mid = i + (end - i) / 2;
                    if position(mid) == pos {
                        i = mid + 1
                    } else {
                        end = mid
                    }
                }
            }
        }
        out
    }
    pub fn paint_ticks_and_labels(&self, g: &mut dyn Graphics, c: &JSlider) {
        let r = self.track;
        let horizontal = c.orientation == Orientation::Horizontal;
        let color = c.component.foreground.unwrap_or(0xff000000);
        if c.paint_ticks {
            for (step, n) in [(c.minor_tick_spacing, 4), (c.major_tick_spacing, 8)] {
                if step <= 0 {
                    continue;
                }
                for pos in self.tick_positions(c, step) {
                    if horizontal {
                        g.line(color, pos, r.y + r.height, pos, r.y + r.height + n - 1)
                    } else if c.component.right_to_left {
                        g.line(color, r.x - n, pos, r.x - 1, pos)
                    } else {
                        g.line(color, r.x + r.width, pos, r.x + r.width + n - 1, pos)
                    }
                }
            }
        }
        if c.paint_labels {
            for (&value, label) in &c.labels {
                let pos = self.position_for_value(c, value);
                let bounds = if horizontal {
                    Rectangle::new(pos - 16, r.y + r.height + 8, 32, 16)
                } else {
                    Rectangle::new(
                        if c.component.right_to_left {
                            r.x - 40
                        } else {
                            r.x + r.width + 8
                        },
                        pos - 8,
                        32,
                        16,
                    )
                };
                g.label(label, color, bounds)
            }
        }
    }

    pub fn draw_inverted(c: &JSlider) -> bool {
        c.inverted ^ (c.orientation == Orientation::Horizontal && c.component.right_to_left)
    }
    pub fn position_for_value(&self, c: &JSlider, value: i32) -> i32 {
        let horizontal = c.orientation == Orientation::Horizontal;
        let (start, len) = axis(self.track, horizontal);
        if len <= 0 {
            return start;
        }
        let state = c.model.state();
        let inverted = Self::draw_inverted(c);
        let range = state.max as f64 - state.min as f64;
        let distance = if !horizontal && !inverted {
            state.max as f64 - value as f64
        } else {
            value as f64 - state.min as f64
        };
        let pixels = (distance * len as f64 / range + 0.5).floor() as i32;
        let pos = if horizontal && inverted {
            (len - 1).saturating_sub(pixels)
        } else {
            pixels
        };
        start.saturating_add(pos.clamp(0, len - 1))
    }
    pub fn value_for_position(&self, c: &JSlider, pixel: i32) -> i32 {
        let horizontal = c.orientation == Orientation::Horizontal;
        let (start, len) = axis(self.track, horizontal);
        let reversed = Self::draw_inverted(c) ^ !horizontal;
        let r = c.model.state();
        let distance = pixel.saturating_sub(start);
        if distance <= 0 {
            return if reversed { r.max } else { r.min };
        }
        if distance >= len - 1 {
            return if reversed { r.min } else { r.max };
        }
        let delta = ((r.max as f64 - r.min as f64) * distance as f64 / len as f64).round() as i64;
        if reversed {
            (r.max as i64 - delta) as i32
        } else {
            (r.min as i64 + delta) as i32
        }
    }
    pub fn snap(c: &mut JSlider, last_value: i32) {
        let spacing = if c.minor_tick_spacing > 0 {
            c.minor_tick_spacing
        } else {
            c.major_tick_spacing
        };
        if !c.snap_to_ticks || spacing <= 0 {
            return;
        }
        let r = c.model.state();
        let units = (r.value as f64 - r.min as f64) / spacing as f64;
        let mut tick = units.round();
        if units.fract() == 0.5 && r.value < last_value {
            tick -= 1.
        }
        c.set_value((r.min as f64 + tick * spacing as f64) as i32)
    }
    pub fn thumb(&self, c: &JSlider) -> Rectangle {
        let position = self.position_for_value(c, c.value());
        let (w, h) = (self.thumb_size.width, self.thumb_size.height);
        if c.orientation == Orientation::Horizontal {
            Rectangle::new(position - w / 2, self.track.y, w, h)
        } else {
            Rectangle::new(self.track.x, position - h / 2, h, w)
        }
    }
    pub fn drag(&self, c: &mut JSlider, position: i32, adjusting: bool) {
        let last = c.value();
        c.model.set_adjusting(adjusting);
        c.set_value(self.value_for_position(c, position));
        if !adjusting {
            Self::snap(c, last)
        }
    }
}
impl ComponentUI<JSlider> for BasicSliderUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JSlider) {
        let r = self.track;
        let horizontal = c.orientation == Orientation::Horizontal;
        let color = c.component.foreground.unwrap_or(0xff000000);
        if c.paint_track {
            for (i, paint) in [(0, self.shadow), (1, color), (2, self.highlight)] {
                if horizontal {
                    let y = r.y + r.height / 2 + i - 1;
                    g.line(paint, r.x, y, r.x + r.width - 1, y)
                } else {
                    let x = r.x + r.width / 2 + i - 1;
                    g.line(paint, x, r.y, x, r.y + r.height - 1)
                }
            }
        }
        self.paint_ticks_and_labels(g, c);
        let thumb = self.thumb(c);
        g.fill(self.thumb_color, thumb);
        BasicGraphicsUtils::draw_etched_rect(
            g,
            thumb,
            [self.highlight, self.thumb_color, self.shadow, color],
        )
    }
    fn preferred_size(&self, c: &JSlider) -> Option<Dimension> {
        let minor = self.thumb_size.height
            + if c.paint_ticks { 8 } else { 0 }
            + if c.paint_labels { 16 } else { 0 };
        Some(include_insets(
            if c.orientation == Orientation::Horizontal {
                Dimension::new(200, minor)
            } else {
                Dimension::new(minor, 200)
            },
            c.component.insets(),
        ))
    }
}
impl SliderUI<JSlider> for BasicSliderUI {}
pub struct BasicScrollBarUI {
    pub button_size: i32,
    pub minimum_thumb: i32,
    pub maximum_thumb: i32,
    pub show_full_thumb: bool,
    pub thumb_color: u32,
    pub track_color: u32,
}
impl Default for BasicScrollBarUI {
    fn default() -> Self {
        Self {
            button_size: 16,
            minimum_thumb: 8,
            maximum_thumb: 4096,
            show_full_thumb: false,
            thumb_color: 0xffb8cfe5,
            track_color: 0xffeeeeee,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct ScrollBarLayout {
    pub decrement: Rectangle,
    pub increment: Rectangle,
    pub track: Rectangle,
    pub thumb: Rectangle,
}
impl BasicScrollBarUI {
    pub fn layout(&self, c: &JScrollBar) -> ScrollBarLayout {
        let r = compute_interior_area(&c.component);
        let h = c.orientation == Orientation::Horizontal;
        let reverse = h && c.component.right_to_left;
        let len = axis(r, h).1.max(0);
        let button = self.button_size.clamp(0, len / 2);
        let first = slice(r, h, 0, button);
        let last = slice(r, h, len - button, button);
        let n = len - 2 * button;
        let track = slice(r, h, button, n);
        let state = c.model.state();
        let range = state.max as f64 - state.min as f64;
        let extent = state.extent as f64;
        let span = ((extent * n as f64 / range) as i32)
            .max(self.minimum_thumb)
            .min(self.maximum_thumb);
        let thumb = if extent >= range || span >= n {
            if self.show_full_thumb {
                track
            } else {
                Default::default()
            }
        } else {
            let ratio = (state.value as f64 - state.min as f64) / (range - extent);
            let offset =
                ((if reverse { 1. - ratio } else { ratio }) * (n - span) as f64).round() as i32;
            slice(track, h, offset, span)
        };
        let (decrement, increment) = if reverse {
            (last, first)
        } else {
            (first, last)
        };
        ScrollBarLayout {
            decrement,
            increment,
            track,
            thumb,
        }
    }
    pub fn drag(&self, c: &mut JScrollBar, start: i32) {
        let layout = self.layout(c);
        let h = c.orientation == Orientation::Horizontal;
        let (origin, len) = axis(layout.track, h);
        let span = axis(layout.thumb, h).1;
        if span <= 0 || len <= span {
            return;
        }
        let ratio = (start.saturating_sub(origin) as f64 / (len - span) as f64).clamp(0., 1.);
        let r = c.model.state();
        let v = r.min as f64
            + (if h && c.component.right_to_left {
                1. - ratio
            } else {
                ratio
            }) * (r.max as f64 - r.min as f64 - r.extent as f64);
        c.set_value((v + 0.5).floor() as i32)
    }
    pub fn scroll(c: &mut JScrollBar, forward: bool, block: bool) {
        let delta = if block {
            c.block_increment
        } else {
            c.unit_increment
        };
        c.set_value(if forward {
            c.value().saturating_add(delta)
        } else {
            c.value().saturating_sub(delta)
        })
    }
}
impl ComponentUI<JScrollBar> for BasicScrollBarUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JScrollBar) {
        let layout = self.layout(c);
        g.fill(self.track_color, layout.track);
        if !c.component.disabled && layout.thumb.width > 0 && layout.thumb.height > 0 {
            g.fill(self.thumb_color, layout.thumb);
            g.stroke(0xff7a8a99, layout.thumb, 1., 0)
        }
    }
    fn preferred_size(&self, c: &JScrollBar) -> Option<Dimension> {
        Some(if c.orientation == Orientation::Horizontal {
            Dimension::new(48, self.button_size)
        } else {
            Dimension::new(self.button_size, 48)
        })
    }
}
impl ScrollBarUI<JScrollBar> for BasicScrollBarUI {}

#[derive(Clone, Copy)]
enum RangeAction {
    Increment { positive: bool, block: bool },
    Limit { maximum: bool },
}
impl RangeAction {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "positiveUnitIncrement"
            | "negativeUnitIncrement"
            | "positiveBlockIncrement"
            | "negativeBlockIncrement" => Self::Increment {
                positive: name.starts_with("positive"),
                block: name.contains("Block"),
            },
            "minScroll" | "maxScroll" => Self::Limit {
                maximum: name == "maxScroll",
            },
            _ => return None,
        })
    }
}
impl BasicSliderUI {
    pub fn scroll(c: &mut JSlider, forward: bool, block: bool) {
        let range = c.model.state();
        let tick = if c.minor_tick_spacing > 0 {
            c.minor_tick_spacing
        } else {
            c.major_tick_spacing.max(0)
        };
        let step = if block {
            let mut step = range.max.wrapping_sub(range.min) / 10;
            if step == 0 {
                step = 1
            }
            if c.snap_to_ticks {
                step.max(tick)
            } else if tick > 0 {
                tick
            } else {
                step
            }
        } else if c.snap_to_ticks {
            tick
        } else {
            1
        };
        c.set_value(
            range
                .value
                .wrapping_add(if forward { step } else { step.wrapping_neg() }),
        );
        Self::snap(c, range.value)
    }
    pub fn perform_action(&self, c: &mut JSlider, name: &str) -> bool {
        if c.component.disabled {
            return false;
        }
        match RangeAction::parse(name) {
            Some(RangeAction::Increment { positive, block }) => {
                Self::scroll(c, positive ^ c.inverted, block)
            }
            Some(RangeAction::Limit { maximum }) => {
                let r = c.model.state();
                c.set_value(if maximum ^ c.inverted { r.max } else { r.min });
                Self::snap(c, r.value)
            }
            None => return false,
        }
        true
    }
}
impl BasicScrollBarUI {
    pub fn perform_action(&self, c: &mut JScrollBar, name: &str) -> bool {
        if c.component.disabled {
            return false;
        }
        match RangeAction::parse(name) {
            Some(RangeAction::Increment { positive, block }) => Self::scroll(c, positive, block),
            Some(RangeAction::Limit { maximum }) => {
                let r = c.model.state();
                c.set_value(if maximum { r.max } else { r.min })
            }
            None => return false,
        }
        true
    }
}

/// A single UI gesture owns the repeat timer until mouse release.
#[derive(Default)]
pub struct RangeGesture {
    thumb_offset: Option<i32>,
    repeat: Option<Repeat>,
}
struct Repeat {
    positive: bool,
    block: bool,
    target: Option<i32>,
    deadline: u64,
}
impl Repeat {
    fn past_target(&self, thumb: (i32, i32), reversed: bool) -> bool {
        self.target.is_some_and(|p| {
            if self.positive ^ reversed {
                p < thumb.0.saturating_add(thumb.1)
            } else {
                p >= thumb.0
            }
        })
    }
}
fn hit(r: Rectangle, p: Point) -> bool {
    r.contains(Rectangle::new(p.x, p.y, 1, 1))
}
fn coordinate(p: Point, horizontal: bool) -> i32 {
    if horizontal { p.x } else { p.y }
}
impl RangeGesture {
    pub fn deadline(&self) -> Option<u64> {
        self.repeat.as_ref().map(|r| r.deadline)
    }
    pub fn press_slider(
        &mut self,
        ui: &BasicSliderUI,
        c: &mut JSlider,
        p: Point,
        now: u64,
        block: bool,
    ) -> bool {
        if c.component.disabled {
            return false;
        }
        *self = Self::default();
        let h = c.orientation == Orientation::Horizontal;
        let thumb = ui.thumb(c);
        let pos = coordinate(p, h);
        let (start, len) = axis(thumb, h);
        if hit(thumb, p) {
            self.thumb_offset = Some(pos - start - len / 2);
        } else {
            c.model.set_adjusting(true);
            let positive = (pos > start + len / 2) ^ (BasicSliderUI::draw_inverted(c) ^ !h);
            self.repeat = Some(Repeat {
                positive,
                block,
                target: Some(pos),
                deadline: now,
            });
            self.tick_slider(ui, c, now);
            if let Some(r) = &mut self.repeat {
                r.deadline = now.saturating_add(300)
            }
        }
        true
    }
    pub fn tick_slider(&mut self, ui: &BasicSliderUI, c: &mut JSlider, now: u64) -> bool {
        let Some(r) = self.repeat.as_mut() else {
            return false;
        };
        if now < r.deadline {
            return false;
        }
        let h = c.orientation == Orientation::Horizontal;
        let reversed = BasicSliderUI::draw_inverted(c) ^ !h;
        if c.component.disabled || r.past_target(axis(ui.thumb(c), h), reversed) {
            self.repeat = None;
            return false;
        }
        let old = c.value();
        BasicSliderUI::scroll(c, r.positive, r.block);
        r.deadline = now.saturating_add(100);
        if old == c.value() || r.past_target(axis(ui.thumb(c), h), reversed) {
            self.repeat = None
        }
        old != c.value()
    }
    pub fn drag_slider(&mut self, ui: &BasicSliderUI, c: &mut JSlider, p: Point) {
        if c.component.disabled {
            return;
        }
        let pos = coordinate(p, c.orientation == Orientation::Horizontal);
        if let Some(offset) = self.thumb_offset {
            ui.drag(c, pos - offset, true)
        } else if let Some(r) = &mut self.repeat {
            r.target = Some(pos)
        }
    }
    pub fn release_slider(&mut self, c: &mut JSlider) {
        *self = Self::default();
        c.model.set_adjusting(false);
        BasicSliderUI::snap(c, c.value())
    }
    pub fn press_scroll_bar(
        &mut self,
        ui: &BasicScrollBarUI,
        c: &mut JScrollBar,
        p: Point,
        now: u64,
        absolute: bool,
    ) -> bool {
        if c.component.disabled {
            return false;
        }
        *self = Self::default();
        let layout = ui.layout(c);
        let h = c.orientation == Orientation::Horizontal;
        let pos = coordinate(p, h);
        let (start, span) = axis(layout.thumb, h);
        let mut repeat = Repeat {
            positive: false,
            block: false,
            target: None,
            deadline: now,
        };
        if hit(layout.increment, p) {
            repeat.positive = true
        } else if !hit(layout.decrement, p) {
            if !hit(layout.track, p) || span <= 0 {
                return false;
            }
            c.model.set_adjusting(true);
            if hit(layout.thumb, p) {
                self.thumb_offset = Some(pos - start);
                return true;
            }
            if absolute {
                self.thumb_offset = Some(span / 2);
                ui.drag(c, pos - span / 2);
                return true;
            }
            repeat.positive = (pos >= start + span) ^ (h && c.component.right_to_left);
            repeat.block = true;
            repeat.target = Some(pos)
        }
        self.repeat = Some(repeat);
        self.tick_scroll_bar(ui, c, now);
        if let Some(r) = &mut self.repeat {
            r.deadline = now.saturating_add(300)
        }
        true
    }
    pub fn tick_scroll_bar(&mut self, ui: &BasicScrollBarUI, c: &mut JScrollBar, now: u64) -> bool {
        let Some(r) = self.repeat.as_mut() else {
            return false;
        };
        if now < r.deadline {
            return false;
        }
        let h = c.orientation == Orientation::Horizontal;
        let reversed = h && c.component.right_to_left;
        if c.component.disabled || r.past_target(axis(ui.layout(c).thumb, h), reversed) {
            self.repeat = None;
            return false;
        }
        let old = c.value();
        BasicScrollBarUI::scroll(c, r.positive, r.block);
        r.deadline = now.saturating_add(60);
        if old == c.value() || r.past_target(axis(ui.layout(c).thumb, h), reversed) {
            self.repeat = None
        }
        old != c.value()
    }
    pub fn drag_scroll_bar(&mut self, ui: &BasicScrollBarUI, c: &mut JScrollBar, p: Point) {
        if c.component.disabled {
            return;
        }
        let pos = coordinate(p, c.orientation == Orientation::Horizontal);
        if let Some(offset) = self.thumb_offset {
            ui.drag(c, pos - offset)
        } else if let Some(r) = &mut self.repeat
            && r.block
        {
            r.target = Some(pos)
        }
    }
    pub fn release_scroll_bar(&mut self, c: &mut JScrollBar) {
        *self = Self::default();
        c.model.set_adjusting(false)
    }
}
