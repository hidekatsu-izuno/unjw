use super::*;
use crate::{
    graphics::Icon,
    utilities::{CompoundLabel, layout_with_icon_size},
};

pub struct MetalToggleButtonUI<'a> {
    pub label: MetalLabelUI<'a>,
    pub focused: bool,
    pub toolbar: bool,
}
impl ComponentUI<AbstractButton> for MetalToggleButtonUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &AbstractButton) {
        MetalButtonUI {
            label: MetalLabelUI {
                metrics: self.label.metrics,
                theme: self.label.theme,
            },
            focused: self.focused,
            toolbar: self.toolbar,
            toggle: true,
        }
        .paint(g, c)
    }
    fn preferred_size(&self, c: &AbstractButton) -> Option<Dimension> {
        self.label.preferred_size(&c.label)
    }
    fn baseline(&self, c: &AbstractButton, size: Dimension) -> Option<i32> {
        self.label.baseline(&c.label, size)
    }
}
impl ButtonUI<AbstractButton> for MetalToggleButtonUI<'_> {}

pub struct ChoiceButtonUI<'a, const CHECK: bool> {
    pub label: MetalLabelUI<'a>,
    pub focused: bool,
}
pub type MetalRadioButtonUI<'a> = ChoiceButtonUI<'a, false>;
pub type MetalCheckBoxUI<'a> = ChoiceButtonUI<'a, true>;
impl<const CHECK: bool> ChoiceButtonUI<'_, CHECK> {
    fn icon(&self) -> MetalIconFactory {
        if CHECK {
            MetalIconFactory::CheckBox
        } else {
            MetalIconFactory::RadioButton
        }
    }
    fn layout(&self, c: &AbstractButton, view: Rect) -> CompoundLabel {
        let size = c
            .label
            .icon
            .map(|id| self.label.metrics.icon_size(id))
            .unwrap_or_else(|| self.icon().dimensions());
        layout_with_icon_size(&c.label, self.label.metrics, view, Some(size))
    }
}
impl<const CHECK: bool> ComponentUI<AbstractButton> for ChoiceButtonUI<'_, CHECK> {
    fn paint(&self, g: &mut dyn Graphics, c: &AbstractButton) {
        let state = c.model.borrow().state();
        let label = &c.label;
        let comp = &label.component;
        let t = self.label.theme;
        let size = c.size();
        if comp.opaque {
            g.fill(
                comp.background.unwrap_or(t.secondary[2]),
                Rect::new(0, 0, size.width, size.height),
            )
        }
        let layout = self.layout(c, compute_interior_area(comp));
        let r = layout.icon_bounds;
        if let Some(id) = c.state_icon(crate::controls::ButtonIconStyle::Toggle) {
            g.tile(id, r, (r.x, r.y))
        } else {
            self.icon()
                .icon(t, state, comp.right_to_left)
                .paint_icon(None, g, r.x, r.y)
        }
        if !layout.text.is_empty() {
            let color = if state.enabled {
                comp.foreground.unwrap_or(t.black)
            } else {
                t.secondary[1]
            };
            layout.paint_text(
                g,
                self.label.metrics,
                label.displayed_mnemonic_index,
                color,
                layout.text_bounds,
            );
            if self.focused && c.focus_painted {
                MetalUtils::draw_focus_rect(g, t.primary[1], layout.text_bounds, size)
            }
        }
    }
    fn preferred_size(&self, c: &AbstractButton) -> Option<Dimension> {
        let i = c.label.component.insets();
        let bounds = self
            .layout(c, Rect::new(0, 0, i32::MAX / 2, i32::MAX / 2))
            .bounds;
        Some(Dimension::new(
            bounds.width + i.left + i.right,
            bounds.height + i.top + i.bottom,
        ))
    }
    fn baseline(&self, c: &AbstractButton, size: Dimension) -> Option<i32> {
        let view = c
            .label
            .component
            .insets()
            .interior(Rect::new(0, 0, size.width, size.height));
        let l = self.layout(c, view);
        l.baseline(self.label.metrics)
    }
}
impl<const CHECK: bool> ButtonUI<AbstractButton> for ChoiceButtonUI<'_, CHECK> {}
pub struct MetalPopupMenuSeparatorUI {
    pub theme: MetalTheme,
}
impl ComponentUI<JSeparator> for MetalPopupMenuSeparatorUI {
    fn paint(&self, g: &mut dyn Graphics, c: &JSeparator) {
        let w = c.size().width;
        let fg = c.component.foreground.unwrap_or(self.theme.primary[0]);
        let bg = c.component.background.unwrap_or(self.theme.white);
        g.line(fg, 0, 1, w, 1);
        g.line(bg, 0, 2, w, 2);
        g.line(bg, 0, 0, 0, 0);
        g.line(bg, 0, 3, 0, 3)
    }
    fn preferred_size(&self, _: &JSeparator) -> Option<Dimension> {
        Some(Dimension::new(0, 4))
    }
}
impl SeparatorUI<JSeparator> for MetalPopupMenuSeparatorUI {}
