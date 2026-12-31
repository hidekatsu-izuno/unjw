use super::{
    ColorType, PaintPart, Region, SynthComponent, SynthConstants as S, SynthContext, SynthPainter,
    SynthStyle, SynthUI,
};
use crate::{
    controls::{JProgressBar, JScrollBar, JSeparator, JSlider, Orientation},
    defaults::Value,
    plaf::{basic::*, *},
    utilities::compute_interior_area,
};
pub struct RangeUI<'a, B> {
    pub base: B,
    pub style: &'a SynthStyle,
    pub track_style: &'a SynthStyle,
    pub thumb_style: &'a SynthStyle,
    pub painter: &'a dyn SynthPainter,
    pub focused: bool,
    pub over_thumb: bool,
    pub pressed: bool,
}
impl<'a, B> RangeUI<'a, B> {
    pub fn new(base: B, style: &'a SynthStyle, painter: &'a dyn SynthPainter) -> Self {
        Self {
            base,
            style,
            track_style: style,
            thumb_style: style,
            painter,
            focused: false,
            over_thumb: false,
            pressed: false,
        }
    }
    fn region_context<'b>(
        &'b self,
        c: &'b impl SynthComponent,
        region: Region,
        style: &'b SynthStyle,
        thumb: bool,
    ) -> SynthContext<'b> {
        let mut state = c.synth_state();
        if thumb && state != S::DISABLED {
            if self.pressed {
                state = S::PRESSED
            } else if self.over_thumb {
                state = S::MOUSE_OVER
            }
        }
        if self.focused {
            state |= S::FOCUSED
        }
        SynthContext {
            component: c.component(),
            style,
            state,
            region,
        }
    }
    fn subregions(
        &self,
        g: &mut dyn Graphics,
        c: &impl SynthComponent,
        track: Rectangle,
        thumb: Rectangle,
    ) {
        for (suffix, style, b, is_thumb) in [
            ("Track", self.track_style, track, false),
            ("Thumb", self.thumb_style, thumb, true),
        ] {
            if b.width <= 0 || b.height <= 0 {
                continue;
            }
            let region = Region::new(&format!("{}{suffix}", c.region().name));
            let context = self.region_context(c, region, style, is_thumb);
            self.painter.paint(&context, PaintPart::Background, g, b);
            self.painter.paint(&context, PaintPart::Border, g, b)
        }
    }
    fn paint_control(
        &self,
        g: &mut dyn Graphics,
        c: &impl SynthComponent,
        content: impl FnOnce(&mut dyn Graphics, &SynthContext<'_>, Rectangle),
    ) {
        let s = c.size();
        let r = Rectangle::new(0, 0, s.width, s.height);
        let ctx = self.region_context(c, c.region(), self.style, false);
        if ctx.style.opaque {
            if let Some(bg) = ctx.color(ColorType::Background) {
                g.fill(bg, r)
            }
        }
        self.painter.paint(&ctx, PaintPart::Background, g, r);
        content(g, &ctx, r);
        self.painter.paint(&ctx, PaintPart::Border, g, r);
    }
}
impl<C: SynthComponent, B> SynthUI<C> for RangeUI<'_, B>
where
    Self: ComponentUI<C>,
{
    fn context<'a>(&'a self, c: &'a C) -> SynthContext<'a> {
        self.region_context(c, c.region(), self.style, false)
    }
    fn paint_border(&self, c: &C, g: &mut dyn Graphics, r: Rectangle) {
        self.painter
            .paint(&self.context(c), PaintPart::Border, g, r)
    }
}
pub type SynthScrollBarUI<'a> = RangeUI<'a, BasicScrollBarUI>;
impl ComponentUI<JScrollBar> for SynthScrollBarUI<'_> {
    fn preferred_size(&self, c: &JScrollBar) -> Option<Dimension> {
        self.base.preferred_size(c)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JScrollBar) {
        self.paint_control(g, c, |g, _, _| {
            let l = self.base.layout(c);
            self.subregions(g, c, l.track, l.thumb)
        })
    }
}
impl ScrollBarUI<JScrollBar> for SynthScrollBarUI<'_> {}
pub type SynthSliderUI<'a> = RangeUI<'a, BasicSliderUI>;
impl ComponentUI<JSlider> for SynthSliderUI<'_> {
    fn preferred_size(&self, c: &JSlider) -> Option<Dimension> {
        self.base.preferred_size(c)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JSlider) {
        self.paint_control(g, c, |g, ctx, _| {
            let track = if c.paint_track {
                self.base.track
            } else {
                Rectangle::default()
            };
            let thumb = self.base.thumb(c);
            self.subregions(g, c, track, thumb);
            self.base.paint_ticks_and_labels(g, c);
            if self.style.get_boolean(ctx.state, "Slider.paintValue", true) {
                let color = ctx.color(ColorType::TextForeground).unwrap_or(0xff000000);
                g.label(
                    &c.value().to_string(),
                    color,
                    Rectangle::new(thumb.x, 0, thumb.width, thumb.y.max(0)),
                )
            }
        })
    }
}
impl SliderUI<JSlider> for SynthSliderUI<'_> {}
pub type SynthSeparatorUI<'a> = RangeUI<'a, BasicSeparatorUI>;
impl ComponentUI<JSeparator> for SynthSeparatorUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JSeparator) {
        self.paint_control(g, c, |g, ctx, r| {
            self.painter.paint(ctx, PaintPart::Foreground, g, r)
        })
    }
    fn preferred_size(&self, c: &JSeparator) -> Option<Dimension> {
        let t = self
            .style
            .get_int(c.synth_state(), "Separator.thickness", 2);
        let i = c.component.insets();
        Some(if c.orientation == Orientation::Vertical {
            Dimension::new(i.left + i.right + t, i.top + i.bottom)
        } else {
            Dimension::new(i.left + i.right, i.top + i.bottom + t)
        })
    }
}
impl SeparatorUI<JSeparator> for SynthSeparatorUI<'_> {}
pub type SynthProgressBarUI<'a> = RangeUI<'a, BasicProgressBarUI>;
impl SynthProgressBarUI<'_> {
    pub fn foreground_area(&self, c: &JProgressBar) -> Rectangle {
        let state = c.synth_state();
        let pad = self.style.get_int(state, "ProgressBar.progressPadding", 0);
        let glow = self.style.get_int(state, "ProgressBar.glowWidth", 0);
        if c.indeterminate
            && !self
                .style
                .get_boolean(state, "ProgressBar.tileWhenIndeterminate", false)
        {
            return self.base.filled_area(c).inset(pad, pad, pad, pad);
        }
        let mut r = compute_interior_area(&c.component).inset(pad, pad, pad, pad);
        if c.indeterminate {
            return r;
        }
        let pct = c.percent_complete();
        if pct == 0. {
            return Rectangle::default();
        }
        if c.orientation == Orientation::Horizontal {
            let w = (pct * f64::from(r.width)) as i32;
            if c.component.right_to_left {
                r.x += r.width - w - glow
            }
            r.width = w
        } else {
            let h = (pct * f64::from(r.height)) as i32;
            r.y += r.height - h;
            if !c.component.right_to_left {
                r.y -= glow
            }
            r.height = h
        }
        r
    }
}
impl ComponentUI<JProgressBar> for SynthProgressBarUI<'_> {
    fn preferred_size(&self, c: &JProgressBar) -> Option<Dimension> {
        let key = if c.orientation == Orientation::Horizontal {
            "ProgressBar.horizontalSize"
        } else {
            "ProgressBar.verticalSize"
        };
        if let Some(Value::Dimension(size)) = self.style.get(c.synth_state(), key) {
            let i = c.component.insets();
            return Some(Dimension::new(
                size.width + i.left + i.right,
                size.height + i.top + i.bottom,
            ));
        }
        self.base.preferred_size(c)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JProgressBar) {
        self.paint_control(g, c, |g, ctx, r| {
            let area = self.foreground_area(c);
            let tile = c.indeterminate && self.style.get_boolean(
                ctx.state, "ProgressBar.tileWhenIndeterminate", false);
            if tile {
                let width=self.style.get_int(ctx.state,"ProgressBar.tileWidth",15).max(1);
                let frames=self.base.frames.max(1);
                let fraction=(self.base.frame%frames) as f64 / frames as f64;
                let delta=(fraction*f64::from(width)) as i32;
                let horizontal=c.orientation==Orientation::Horizontal;
                let (start,end)=if horizontal{(delta-width,area.width)}else{(-delta,area.height)};
                for pos in (start..end).step_by(width as usize) {
                    let dest=if horizontal {
                        Rectangle::new(area.x+pos,area.y,width,area.height)
                    }else{
                        Rectangle::new(area.x,area.y+pos,area.width,width)
                    };
                    self.painter.paint(ctx,PaintPart::Foreground,g,dest.intersection(area));
                }
            } else {
                let small=matches!(ctx.get("ProgressBar.minBarSize"),Some(Value::Dimension(min)) if area.width<min.width || area.height<min.height);
                if !small {
                    self.painter.paint(ctx,PaintPart::Foreground,g,area)
                }
            }
            if c.string_painted {
                let fg=ctx.color(ColorType::TextForeground).unwrap_or(0xff000000);
                g.label(&c.string(),fg,r)
            }
        })
    }
}
impl ProgressBarUI<JProgressBar> for SynthProgressBarUI<'_> {}
