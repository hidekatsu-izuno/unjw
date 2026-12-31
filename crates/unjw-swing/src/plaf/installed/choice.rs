use super::*;
use crate::{choice::JComboBox, utilities::compute_interior_area};
use SynthConstants as S;
use basic::BasicComboBoxUI;

#[derive(Default, Clone, Copy)]
pub struct ComboContext {
    pub focused: bool,
    pub rollover: bool,
    pub pressed: bool,
}
struct NimbusCombo<'a> {
    base: BasicComboBoxUI<'a>,
    painter: &'a SynthPainterImpl<'static>,
    options: ComboContext,
}
impl<T: PartialEq + ToString> ComponentUI<JComboBox<T>> for NimbusCombo<'_> {
    fn preferred_size(&self, c: &JComboBox<T>) -> Option<Dimension> {
        self.base.preferred_size(c)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JComboBox<T>) {
        let component = &c.component;
        let mut synth = if component.disabled {
            S::DISABLED
        } else {
            S::ENABLED
        };
        if !component.disabled {
            if self.options.focused {
                synth |= S::FOCUSED
            }
            if self.options.pressed || c.is_popup_visible() {
                synth |= S::PRESSED
            } else if self.options.rollover {
                synth |= S::MOUSE_OVER
            }
        }
        let state = State {
            synth,
            editable: c.editable,
            ..self.painter.state
        };
        let mut paint = |region, property, rect| {
            self.painter
                .paint_region(component, region, property, &state, g, rect)
        };
        let size = c.size();
        paint(
            "ComboBox",
            "backgroundPainter",
            Rectangle::new(0, 0, size.width, size.height),
        );
        let mut value = compute_interior_area(component);
        let mut arrow = value;
        arrow.width = value.width.min(value.height).max(0);
        value.width -= arrow.width;
        if component.right_to_left {
            value.x += arrow.width
        } else {
            arrow.x += value.width
        }
        let button = "ComboBox:\"ComboBox.arrowButton\"";
        if c.editable {
            paint(
                "ComboBox:\"ComboBox.textField\"",
                "backgroundPainter",
                value,
            );
            paint(button, "backgroundPainter", arrow);
        }
        paint(button, "foregroundPainter", arrow);
        self.base.paint(g, c)
    }
}
impl<T: PartialEq + ToString> ComboBoxUI<JComboBox<T>> for NimbusCombo<'_> {
    fn set_popup_visible(&self, c: &mut JComboBox<T>, visible: bool) {
        c.set_popup_visible(visible)
    }
    fn is_popup_visible(&self, c: &JComboBox<T>) -> bool {
        c.is_popup_visible()
    }
    fn is_focus_traversable(&self, c: &JComboBox<T>) -> bool {
        !c.editable
    }
}
impl InstalledUI {
    pub fn with_combo_box<T: ToString + PartialEq, R>(
        &self,
        c: &JComboBox<T>,
        metrics: &dyn FontMetrics,
        options: ComboContext,
        use_ui: impl FnOnce(&dyn ComboBoxUI<JComboBox<T>>) -> R,
    ) -> R {
        let mut base = BasicComboBoxUI {
            metrics,
            padding: Default::default(),
        };
        match self {
            Self::Metal(theme) => {
                let mut button = MetalComboBoxButton::new(*theme);
                button.focused = options.focused;
                button.state.pressed = options.pressed || c.is_popup_visible();
                button.state.armed = button.state.pressed;
                button.state.rollover = options.rollover;
                use_ui(&MetalComboBoxUI { base, button })
            }
            Self::Nimbus(painter) => {
                let style = NimbusStyle::for_component(
                    "ComboBox",
                    &c.component,
                    &mut painter.defaults.borrow_mut(),
                );
                if let Some(Value::Insets(padding)) = style.get(0, "padding") {
                    base.padding = *padding
                }
                use_ui(&NimbusCombo {
                    base,
                    painter,
                    options,
                })
            }
        }
    }
}
