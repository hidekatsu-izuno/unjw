use super::*;
use crate::{
    border::Border,
    plaf::basic::{
        BasicComboPopup, BasicInternalFrameTitlePane, BasicSplitPaneDivider, DefaultMenuLayout,
    },
};

pub struct SynthBorder<'a> {
    pub context: SynthContext<'a>,
    pub painter: &'a dyn SynthPainter,
    pub margin: Insets,
}
impl Border for SynthBorder<'_> {
    fn insets(&self) -> Insets {
        self.context.style.insets + self.margin
    }
    fn paint(&self, g: &mut dyn Graphics, r: Rectangle) {
        self.painter.paint(&self.context, PaintPart::Border, g, r)
    }
}
pub struct SynthDefaultLookup;
impl SynthDefaultLookup {
    pub fn get(
        ctx: &SynthContext<'_>,
        defaults: &mut crate::defaults::UIDefaults,
        key: &str,
    ) -> Option<Value> {
        ctx.get(key).cloned().or_else(|| defaults.get(key))
    }
}
pub struct SynthComboPopup;
impl SynthComboPopup {
    pub fn compute_popup_bounds(
        rect: Rectangle,
        screen: Rectangle,
        border: Insets,
        popup: Insets,
    ) -> Rectangle {
        BasicComboPopup::compute_popup_bounds(popup.interior(rect), screen, border)
    }
}
pub struct SynthArrowButton {
    pub button: AbstractButton,
    pub direction: i32,
}
impl SynthArrowButton {
    pub fn new(direction: i32) -> Self {
        let mut button = AbstractButton::new(None, false, false);
        button.focus_painted = false;
        let mut arrow = Self { button, direction };
        arrow.set_direction(direction);
        arrow
    }
    pub fn set_direction(&mut self, direction: i32) {
        self.direction = direction;
        self.button
            .label
            .component
            .put_client_property("__arrow_direction__".into(), Some(direction))
    }
    pub fn preferred_size(
        &self,
        style: &SynthStyle,
        state: u32,
        parent_variant: Option<&str>,
        combo: bool,
    ) -> Dimension {
        let size = style.get_int(state, "ArrowButton.size", 16);
        let mut d = Dimension::new(size, size);
        if self.button.label.component.name.as_deref() == Some("ScrollBar.button") {
            if let Some(Value::Dimension(s)) = style.get(state, "ScrollBar.buttonSize") {
                d = *s
            }
        }
        let k = if combo {
            1.
        } else {
            match parent_variant {
                Some("large") => 1.15,
                Some("small") => 0.857,
                Some("mini") => 0.714,
                _ => 1.,
            }
        };
        Dimension::new(
            (f64::from(d.width) * k) as i32,
            (f64::from(d.height) * k) as i32,
        )
    }
    pub fn paint(&self, ui: &SynthButtonUI<'_>, g: &mut dyn Graphics) {
        let c = &self.button.label.component;
        let ctx = SynthContext {
            component: c,
            region: Region::new("ArrowButton"),
            style: ui.base.style,
            state: ui.state(&self.button),
        };
        let r = Rectangle::new(0, 0, c.bounds.width, c.bounds.height);
        for part in [
            PaintPart::Background,
            PaintPart::Foreground,
            PaintPart::Border,
        ] {
            ui.base.painter.paint(&ctx, part, g, r)
        }
    }
}
pub type SynthMenuLayout = DefaultMenuLayout;
pub type SynthCheckBoxMenuItemUI<'a> = SynthMenuItemUI<'a>;
pub type SynthRadioButtonMenuItemUI<'a> = SynthMenuItemUI<'a>;
pub type SynthInternalFrameTitlePane<'a> = SynthDelegate<'a, BasicInternalFrameTitlePane<'a>>;
pub struct SynthSplitPaneDivider<'a> {
    pub base: BasicSplitPaneDivider,
    pub painter: &'a dyn SynthPainter,
}
impl SynthSplitPaneDivider<'_> {
    pub fn paint(&self, ctx: &SynthContext<'_>, g: &mut dyn Graphics, r: Rectangle) {
        let sub = SynthContext {
            component: ctx.component,
            region: Region::new("SplitPaneDivider"),
            style: ctx.style,
            state: ctx.state,
        };
        self.painter.paint(&sub, PaintPart::Background, g, r);
        self.painter.paint(&sub, PaintPart::Foreground, g, r)
    }
}
#[derive(Default)]
pub struct SynthMenuItemLayoutHelper {
    pub check_width: i32,
    pub icon_width: i32,
    pub text_width: i32,
    pub max_acc_or_arrow_width: i32,
    pub height: i32,
}
impl SynthMenuItemLayoutHelper {
    pub fn measure(
        &mut self,
        check: Dimension,
        icon: Dimension,
        text: Dimension,
        accelerator: Dimension,
        arrow: Dimension,
    ) {
        self.check_width = self.check_width.max(check.width);
        self.icon_width = self.icon_width.max(icon.width);
        self.text_width = self.text_width.max(text.width);
        self.max_acc_or_arrow_width = self
            .max_acc_or_arrow_width
            .max(arrow.width)
            .max(accelerator.width);
        for d in [check, icon, text, accelerator, arrow] {
            self.height = self.height.max(d.height)
        }
    }
    pub fn layout(&self, r: Rectangle, gap: i32, rtl: bool) -> [Rectangle; 4] {
        let mut x = r.x;
        let mut slots = [Rectangle::default(); 4];
        for (i, w) in [
            self.check_width,
            self.icon_width,
            self.text_width,
            self.max_acc_or_arrow_width,
        ]
        .into_iter()
        .enumerate()
        {
            if i == 3 {
                x = r.x + r.width - w
            }
            slots[i] = Rectangle::new(
                if rtl {
                    r.x + r.width - (x - r.x) - w
                } else {
                    x
                },
                r.y,
                w,
                r.height,
            );
            if w != 0 {
                x += w + gap
            }
        }
        slots
    }
}
pub type SynthToggleButtonUI<'a> = SynthButtonUI<'a>;
pub struct SynthChoiceUI<'a, const CHECK: bool> {
    pub button: SynthButtonUI<'a>,
    pub icon: &'a dyn SynthIcon,
}
pub type SynthCheckBoxUI<'a> = SynthChoiceUI<'a, true>;
pub type SynthRadioButtonUI<'a> = SynthChoiceUI<'a, false>;
impl<const CHECK: bool> SynthChoiceUI<'_, CHECK> {
    fn context<'a>(&'a self, c: &'a AbstractButton) -> SynthContext<'a> {
        SynthContext {
            component: &c.label.component,
            region: Region::new(if CHECK { "CheckBox" } else { "RadioButton" }),
            style: self.button.base.style,
            state: self.button.state(c),
        }
    }
}
impl<const CHECK: bool> ComponentUI<AbstractButton> for SynthChoiceUI<'_, CHECK> {
    fn paint(&self, g: &mut dyn Graphics, c: &AbstractButton) {
        let ctx = self.context(c);
        let s = ctx.component.bounds;
        let r = Rectangle::new(0, 0, s.width, s.height);
        let metrics = self.button.base.metrics;
        if c.content_area_filled {
            self.button
                .base
                .painter
                .paint(&ctx, PaintPart::Background, g, r)
        }
        if let Some(icon) = c.state_icon(crate::controls::ButtonIconStyle::Synth) {
            SynthGraphicsUtils::paint_with_icon(&ctx, g, metrics, &c.label, 0, Some(icon));
            return;
        }
        let l = crate::utilities::layout_with_icon_size(
            &c.label,
            metrics,
            ctx.style.insets.interior(r),
            Some(self.icon.icon_size(&ctx)),
        );
        self.icon.paint_icon(&ctx, g, l.icon_bounds);
        let color = ctx
            .color(ColorType::TextForeground)
            .or_else(|| ctx.color(ColorType::Foreground))
            .unwrap_or(0xff000000);
        l.paint_text(
            g,
            metrics,
            c.label.displayed_mnemonic_index,
            color,
            l.text_bounds,
        )
    }
    fn preferred_size(&self, c: &AbstractButton) -> Option<Dimension> {
        if c.label.icon.is_some() {
            return self.button.preferred_size(c);
        }
        let ctx = self.context(c);
        let l = crate::utilities::layout_with_icon_size(
            &c.label,
            self.button.base.metrics,
            Rectangle::new(0, 0, 32767, 32767),
            Some(self.icon.icon_size(&ctx)),
        );
        let i = ctx.style.insets;
        Some(Dimension::new(
            l.bounds.width + i.left + i.right,
            l.bounds.height + i.top + i.bottom,
        ))
    }
}
impl<const CHECK: bool> ButtonUI<AbstractButton> for SynthChoiceUI<'_, CHECK> {}
