use super::*;
use crate::{
    colorchooser::{
        AbstractColorChooserPanel, ChooserPanel, ColorChooserComponentFactory, ColorChooserPanel,
        ColorSelectionModel, DefaultPreviewPanel, DefaultSwatchChooserPanel, DiagramComponent,
        JColorChooser,
    },
    spinner::{JSpinner, SpinnerModel},
    windows::{JOptionPane, OptionType},
};
use std::cell::RefCell;
impl<T> Component for JOptionPane<T> {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
pub struct BasicOptionPaneUI<'a> {
    pub metrics: &'a dyn FontMetrics,
    pub minimum: Dimension,
    pub yes: &'a str,
    pub no: &'a str,
    pub cancel: &'a str,
    pub ok: &'a str,
    pub max_characters: usize,
}
#[derive(Debug, PartialEq, Eq)]
pub enum InputKind {
    TextField,
    List,
    ComboBox,
}
impl BasicOptionPaneUI<'_> {
    pub fn input_kind<T: Clone + PartialEq>(&self, c: &JOptionPane<T>) -> Option<InputKind> {
        c.wants_input.then(|| match c.selection_values() {
            None => InputKind::TextField,
            Some(v) if v.len() < 20 => InputKind::ComboBox,
            _ => InputKind::List,
        })
    }
    pub fn buttons<T: ToString>(&self, c: &JOptionPane<T>) -> Vec<String> {
        if let Some(custom) = &c.options {
            return custom.iter().map(ToString::to_string).collect();
        }
        match c.option_type {
            OptionType::Default => vec![self.ok],
            OptionType::YesNo => vec![self.yes, self.no],
            OptionType::YesNoCancel => vec![self.yes, self.no, self.cancel],
            OptionType::OkCancel => vec![self.ok, self.cancel],
        }
        .into_iter()
        .map(str::to_owned)
        .collect()
    }
    pub fn lines(&self, message: &str) -> Vec<String> {
        let mut out = vec![];
        for line in message.split('\n') {
            let mut rest = line.trim_end_matches('\r');
            while rest.chars().count() > self.max_characters.max(1) {
                let i = rest
                    .char_indices()
                    .nth(self.max_characters.max(1))
                    .unwrap()
                    .0;
                let Some(at) = rest[..i]
                    .rfind(' ')
                    .or_else(|| rest[i..].find(' ').map(|j| i + j))
                else {
                    break;
                };
                out.push(rest[..at].to_string());
                rest = &rest[at + 1..]
            }
            out.push(rest.to_string())
        }
        out
    }
    pub fn button_bounds<T: ToString>(&self, c: &JOptionPane<T>) -> Vec<Rectangle> {
        let r = compute_interior_area(&c.component);
        let labels = self.buttons(c);
        let count = labels.len() as i32;
        let w = self.button_width(&labels);
        let h = self.metrics.height();
        let start = r.x + (r.width - (w + 6) * count + 6) / 2;
        (0..count)
            .map(|i| {
                let j = if c.component.right_to_left {
                    count - 1 - i
                } else {
                    i
                };
                Rectangle::new(start + j * (w + 6), r.y + r.height - h - 22, w, h + 10)
            })
            .collect()
    }
    pub fn input_bounds<T: ToString + Clone + PartialEq>(
        &self,
        c: &JOptionPane<T>,
    ) -> Option<Rectangle> {
        let kind = self.input_kind(c)?;
        let r = compute_interior_area(&c.component);
        let h = self.metrics.height();
        let icon = c.icon.map_or(0, |id| self.metrics.icon_size(id).width + 12);
        let x = r.x + 12 + if c.component.right_to_left { 0 } else { icon };
        let y = r.y + 12 + self.lines(&c.message.to_string()).len() as i32 * h;
        Some(Rectangle::new(
            x,
            y,
            (r.width - 24 - icon).max(0),
            if kind == InputKind::List {
                10 * h
            } else {
                h + 6
            },
        ))
    }
    pub fn click_input<T: ToString + Clone + PartialEq>(
        &self,
        c: &mut JOptionPane<T>,
        x: i32,
        y: i32,
        clicks: u32,
    ) -> bool {
        let Some(field) = self.input_bounds(c) else {
            return false;
        };
        if c.component.disabled || !field.contains(Rectangle::new(x, y, 1, 1)) {
            return false;
        }
        c.input_focused = true;
        if self.input_kind(c) == Some(InputKind::List) {
            let index = c.first_input_row + ((y - field.y) / self.metrics.height().max(1)) as usize;
            return if clicks == 2 {
                c.confirm_list_input(index)
            } else {
                c.select_input(index)
            };
        }
        c.component.repaint();
        true
    }
    pub fn activate_at<T: ToString + Clone + PartialEq>(
        &self,
        c: &mut JOptionPane<T>,
        x: i32,
        y: i32,
    ) -> bool {
        if c.component.disabled {
            return false;
        }
        if self.click_input(c, x, y, 1) {
            return true;
        }
        self.button_bounds(c)
            .iter()
            .position(|b| b.contains(Rectangle::new(x, y, 1, 1)))
            .is_some_and(|i| c.accept_input(i))
    }
    pub fn key_pressed<T: ToString + Clone + PartialEq>(
        &self,
        c: &mut JOptionPane<T>,
        key: i32,
    ) -> bool {
        if c.component.disabled {
            return false;
        }
        match key {
            27 => {
                c.close();
                true
            }
            10 => c
                .focused_option
                .or_else(|| c.initial_index())
                .is_some_and(|i| c.accept_input(i)),
            33..=36 | 38 | 40 if c.input_focused && c.selection_values().is_some() => {
                let count = c.selection_values().unwrap().len();
                if count == 0 {
                    return false;
                }
                let i = c.selected_input_index();
                let index = match key {
                    36 => 0,
                    35 => count - 1,
                    33 => i.unwrap_or(0).saturating_sub(9),
                    34 => i.map_or(0, |v| v + 9),
                    38 => i.unwrap_or(0).saturating_sub(1),
                    _ => i.map_or(0, |v| v + 1),
                };
                c.select_input(index.min(count - 1))
            }
            37 | 39 => {
                let n = self.buttons(c).len();
                if n == 0 {
                    return false;
                }
                let step = if (key == 39) != c.component.right_to_left {
                    1
                } else {
                    n - 1
                };
                c.focused_option = Some((c.focused_option.unwrap_or(0) + step) % n);
                c.input_focused = false;
                c.component.repaint();
                true
            }
            _ => false,
        }
    }
    fn button_width(&self, labels: &[String]) -> i32 {
        labels
            .iter()
            .map(|s| self.metrics.width(s) + 24)
            .max()
            .unwrap_or(0)
    }
}
impl<T: Clone + PartialEq + ToString> ComponentUI<JOptionPane<T>> for BasicOptionPaneUI<'_> {
    fn install_ui(&self, c: &mut JOptionPane<T>) {
        c.reset_input()
    }
    fn preferred_size(&self, c: &JOptionPane<T>) -> Option<Dimension> {
        let buttons = self.buttons(c);
        let n = buttons.len() as i32;
        let lines = self.lines(&c.message.to_string());
        let h = self.metrics.height();
        let icon = c
            .icon
            .map(|i| self.metrics.icon_size(i))
            .unwrap_or_default();
        let input = match self.input_kind(c) {
            None => 0,
            Some(InputKind::List) => h * 10,
            _ => h + 6,
        };
        let input_width = match self.input_kind(c) {
            Some(InputKind::TextField) => 20 * self.metrics.width("m") + 6,
            Some(_) => {
                c.selection_values()
                    .unwrap_or_default()
                    .iter()
                    .map(|v| self.metrics.width(&v.to_string()))
                    .max()
                    .unwrap_or(0)
                    + 24
            }
            None => 0,
        };
        let text_width = lines
            .iter()
            .map(|s| self.metrics.width(s))
            .max()
            .unwrap_or(0)
            .max(input_width)
            + icon.width
            + 12;
        let w = text_width.max((self.button_width(&buttons) + 6) * n) + 24;
        let height = (h * lines.len() as i32 + input).max(icon.height) + h + 45;
        Some(Dimension::new(
            w.max(self.minimum.width),
            height.max(self.minimum.height),
        ))
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JOptionPane<T>) {
        let r = compute_interior_area(&c.component);
        let mut x = r.x + 12;
        if let Some(i) = c.icon {
            let s = self.metrics.icon_size(i);
            let left = if c.component.right_to_left {
                r.x + r.width - s.width - 12
            } else {
                x
            };
            g.image(i, Rectangle::new(left, r.y + 12, s.width, s.height), None);
            if !c.component.right_to_left {
                x += s.width + 12
            }
        }
        let h = self.metrics.height();
        let fg = c.component.foreground.unwrap_or(0xff000000);
        for (i, line) in self.lines(&c.message.to_string()).iter().enumerate() {
            g.label(
                line,
                fg,
                Rectangle::new(
                    x,
                    r.y + 12 + i as i32 * h,
                    (r.width - 24 - c.icon.map_or(0, |id| self.metrics.icon_size(id).width + 12))
                        .max(0),
                    h,
                ),
            )
        }
        if let Some(kind) = self.input_kind(c) {
            let field = self.input_bounds(c).unwrap();
            let Rectangle { x, y, width, .. } = field;
            g.stroke(fg, field, if c.input_focused { 2. } else { 1. }, 0);
            if kind == InputKind::List {
                let values = c.selection_values().unwrap_or_default();
                let selected = c.selected_input_index();
                let start = c.first_input_row;
                for (i, item) in values.iter().skip(start).take(10).enumerate() {
                    let row = Rectangle::new(x, y + i as i32 * h, width, h);
                    if selected == Some(i + start) {
                        g.fill(0xffb8cfe5, row)
                    }
                    g.label(&item.to_string(), fg, row)
                }
            } else if let Some(input) = &c.pending_input {
                g.label(&input.to_string(), fg, field)
            }
        }
        let buttons = self.buttons(c);
        for (i, (label, b)) in buttons.iter().zip(self.button_bounds(c)).enumerate() {
            g.stroke(fg, b, if c.focused_option == Some(i) { 2. } else { 1. }, 0);
            g.label(label, fg, b)
        }
    }
}
impl<T: Clone + PartialEq + ToString> OptionPaneUI<JOptionPane<T>> for BasicOptionPaneUI<'_> {
    fn select_initial_value(&self, c: &mut JOptionPane<T>) {
        c.focused_option = c.initial_index();
        c.input_focused = c.wants_input;
    }
    fn contains_custom_components(&self, c: &JOptionPane<T>) -> bool {
        c.wants_input || !c.component.children.is_empty()
    }
}
impl<M: SpinnerModel> Component for JSpinner<M> {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
pub struct BasicSpinnerUI<'a> {
    pub metrics: &'a dyn FontMetrics,
    pub arrow_width: i32,
    pub disable_on_boundary: bool,
    pub focused: bool,
    pub rollover: Option<bool>,
    pub padding: Insets,
    installed: Option<&'a InstalledUI>,
    held: Option<bool>,
    repeat: Option<(bool, u64)>,
}
impl<'a> BasicSpinnerUI<'a> {
    pub fn new(metrics: &'a dyn FontMetrics) -> Self {
        Self {
            metrics,
            arrow_width: 16,
            disable_on_boundary: false,
            focused: false,
            rollover: None,
            padding: Insets {
                top: 2,
                bottom: 2,
                left: 3,
                right: 3,
            },
            installed: None,
            held: None,
            repeat: None,
        }
    }
    pub fn step<M: SpinnerModel>(c: &mut JSpinner<M>, forward: bool) -> bool {
        c.step_editor(forward)
    }
    fn enabled<M: SpinnerModel>(&self, c: &JSpinner<M>, forward: bool) -> bool {
        !c.component.disabled
            && (!self.disable_on_boundary
                || if forward {
                    c.next_value().is_some()
                } else {
                    c.previous_value().is_some()
                })
    }
    fn hit<M: SpinnerModel>(&self, c: &JSpinner<M>, x: i32, y: i32) -> Option<bool> {
        let [_, up, down] = self.layout(c);
        let point = Rectangle::new(x, y, 1, 1);
        if up.contains(point) {
            Some(true)
        } else if down.contains(point) {
            Some(false)
        } else {
            None
        }
    }
    pub fn press_at<M: SpinnerModel>(&mut self, c: &JSpinner<M>, x: i32, y: i32, now: u64) -> bool {
        let Some(forward) = self.hit(c, x, y).filter(|&dir| self.enabled(c, dir)) else {
            return false;
        };
        self.rollover = Some(forward);
        self.pressed(forward, now);
        true
    }
    pub fn drag_to<M: SpinnerModel>(&mut self, c: &JSpinner<M>, x: i32, y: i32, now: u64) {
        self.rollover = self.hit(c, x, y);
        if let Some(dir) = self.held {
            if self.rollover != Some(dir) || !self.enabled(c, dir) {
                self.repeat = None
            } else if self.repeat.is_none() {
                self.pressed(dir, now)
            }
        }
    }
    pub fn release_at<M: SpinnerModel>(&mut self, c: &mut JSpinner<M>, x: i32, y: i32) -> bool {
        let held = self.held;
        self.released();
        held.is_some_and(|dir| {
            self.hit(c, x, y) == Some(dir) && self.enabled(c, dir) && Self::step(c, dir)
        })
    }
    pub fn pressed(&mut self, forward: bool, now: u64) {
        self.held = Some(forward);
        self.repeat = Some((forward, now.saturating_add(300)))
    }
    pub fn released(&mut self) {
        self.held = None;
        self.repeat = None
    }
    pub fn focus_lost(&mut self) {
        self.released()
    }
    pub fn tick<M: SpinnerModel>(&mut self, c: &mut JSpinner<M>, now: u64) -> bool {
        let Some((dir, deadline)) = self.repeat else {
            return false;
        };
        if now < deadline {
            return false;
        }
        if !self.enabled(c, dir) {
            self.released();
            return false;
        }
        self.repeat = Some((dir, now.saturating_add(60)));
        Self::step(c, dir)
    }
    pub fn layout<M: SpinnerModel>(&self, c: &JSpinner<M>) -> [Rectangle; 3] {
        let mut r = compute_interior_area(&c.component);
        let w = self.arrow_width.min(r.width).max(0);
        r.width -= w;
        let x = if c.component.right_to_left {
            r.x += w;
            r.x - w
        } else {
            r.x + r.width
        };
        let h = (r.height + 1) / 2;
        [
            r,
            Rectangle::new(x, r.y, w, h),
            Rectangle::new(x, r.y + h, w, r.height - h),
        ]
    }
}
impl InstalledUI {
    pub fn spinner_ui<'a, M: SpinnerModel>(
        &'a self,
        c: &JSpinner<M>,
        metrics: &'a dyn FontMetrics,
    ) -> BasicSpinnerUI<'a> {
        use crate::defaults::Value;
        let mut ui = BasicSpinnerUI::new(metrics);
        ui.installed = Some(self);
        if let Self::Nimbus(painter) = self {
            let mut d = painter.defaults.borrow_mut();
            for name in [
                r#"Spinner:"Spinner.nextButton""#,
                r#"Spinner:"Spinner.previousButton""#,
            ] {
                let style = nimbus::NimbusStyle::for_component(name, &c.component, &mut d);
                if let Some(Value::Integer(w)) = style.get(0, "size") {
                    ui.arrow_width = ui.arrow_width.max(*w)
                }
            }
            let style = nimbus::NimbusStyle::for_component(SPINNER_FIELD, &c.component, &mut d);
            if let Some(Value::Insets(m)) = style.get(0, "contentMargins") {
                ui.padding = *m
            }
        }
        ui
    }
}
const SPINNER_FIELD: &str = r#"Spinner:Panel:"Spinner.formattedTextField""#;
impl<M: SpinnerModel> ComponentUI<JSpinner<M>> for BasicSpinnerUI<'_>
where
    M::Value: ToString,
{
    fn preferred_size(&self, c: &JSpinner<M>) -> Option<Dimension> {
        let mut d = c
            .text_editor
            .as_ref()
            .and_then(|e| e.field.text.component.preferred_size)
            .unwrap_or_else(|| {
                let columns = c.text_editor.as_ref().map_or(0, |e| e.field.columns);
                let width = if columns == 0 {
                    self.metrics.width(&c.display_text())
                } else {
                    self.metrics.width("m").saturating_mul(columns as i32)
                };
                include_insets(Dimension::new(width, self.metrics.height()), self.padding)
            });
        d.width += self.arrow_width;
        d.height += d.height % 2;
        Some(include_insets(d, c.component.insets()))
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JSpinner<M>) {
        use synth::SynthConstants as S;
        let [mut r, next, prev] = self.layout(c);
        let component = &c.component;
        let state = |enabled: bool, pressed: bool, over: bool| {
            if !enabled {
                S::DISABLED
            } else {
                S::ENABLED
                    | if self.focused { S::FOCUSED } else { 0 }
                    | if pressed {
                        S::PRESSED
                    } else if over {
                        S::MOUSE_OVER
                    } else {
                        0
                    }
            }
        };
        let theme = match self.installed {
            Some(InstalledUI::Metal(theme)) => *theme,
            _ => metal::MetalTheme::ocean(),
        };
        if c.editor.is_none() && r.width > 0 && r.height > 0 {
            let field = c.text_editor.as_ref().map(|e| &e.field);
            let enabled = !component.disabled;
            if let Some(InstalledUI::Nimbus(p)) = self.installed {
                let st = nimbus::State {
                    synth: state(enabled, false, false),
                    ..p.state
                };
                p.paint_region(component, SPINNER_FIELD, "backgroundPainter", &st, g, r);
            } else {
                g.fill(
                    field
                        .and_then(|f| f.text.component.background)
                        .unwrap_or(if enabled {
                            theme.white
                        } else {
                            theme.secondary[2]
                        }),
                    r,
                )
            }
            let fg = if enabled {
                field
                    .and_then(|f| f.text.component.foreground)
                    .or(component.foreground)
                    .unwrap_or(theme.black)
            } else {
                theme.control_disabled()
            };
            r.x += self.padding.left;
            r.width -= self.padding.left + self.padding.right;
            r.y += self.padding.top;
            r.height -= self.padding.top + self.padding.bottom;
            if r.width > 0 && r.height > 0 {
                let text = clip_string(self.metrics, &c.display_text(), r.width);
                let width = self.metrics.width(&text).min(r.width);
                let align = field.map_or(Alignment::Leading, |f| f.horizontal_alignment);
                let space = r.width - width;
                r.x += match align {
                    Alignment::Center => space / 2,
                    Alignment::Right => space,
                    Alignment::Leading if component.right_to_left => space,
                    Alignment::Trailing if !component.right_to_left => space,
                    _ => 0,
                };
                r.width = width;
                r.y += (r.height - self.metrics.height()).max(0) / 2;
                r.height = r.height.min(self.metrics.height());
                g.label(&text, fg, r)
            }
        }
        for (rect, forward, prefix) in [
            (next, true, r#"Spinner:"Spinner.nextButton""#),
            (prev, false, r#"Spinner:"Spinner.previousButton""#),
        ] {
            let enabled = self.enabled(c, forward);
            let pressed = enabled && self.repeat.is_some_and(|(dir, _)| dir == forward);
            if let Some(InstalledUI::Nimbus(p)) = self.installed {
                let st = nimbus::State {
                    synth: state(enabled, pressed, self.rollover == Some(forward)),
                    ..p.state
                };
                for property in ["backgroundPainter", "foregroundPainter"] {
                    p.paint_region(component, prefix, property, &st, g, rect);
                }
            } else {
                let arrow = BasicArrowButton::new(
                    if forward { 1 } else { 5 },
                    theme.secondary[2],
                    theme.secondary[1],
                    theme.secondary[0],
                    theme.white,
                );
                arrow.paint_at(g, rect, enabled, pressed)
            }
        }
    }
}
impl<M: SpinnerModel> SpinnerUI<JSpinner<M>> for BasicSpinnerUI<'_> where M::Value: ToString {}
impl<M: ColorSelectionModel> Component for JColorChooser<M> {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
#[derive(Default)]
pub struct BasicColorChooserUI {
    pub selected: usize,
    pub panels: std::rc::Rc<RefCell<Vec<ColorChooserPanel>>>,
    swatches: std::rc::Rc<RefCell<Option<DefaultSwatchChooserPanel>>>,
    recent_focus: std::rc::Rc<std::cell::Cell<Option<bool>>>,
    preview: RefCell<Option<DefaultPreviewPanel>>,
    preview_height: std::cell::Cell<Option<i32>>,
}
impl BasicColorChooserUI {
    fn content<M: ColorSelectionModel>(&self, c: &JColorChooser<M>) -> (Rectangle, Rectangle) {
        let mut body = compute_interior_area(&c.component);
        let height = body
            .height
            .clamp(0, self.preview_height.get().unwrap_or(54));
        body.height -= height;
        (
            body,
            Rectangle::new(body.x, body.y + body.height, body.width, height),
        )
    }
    fn swatch_bounds(body: Rectangle, rtl: bool) -> [Rectangle; 2] {
        let width = body.width.max(0);
        let recent = width.min(54);
        let main = (width - recent - 10).clamp(0, 340);
        let start = body.x + (width - main - recent - 10).max(0) / 2;
        let y = body.y + (body.height - 98).max(0) / 2;
        let x = if rtl { start + recent + 10 } else { start };
        let rx = if rtl { start } else { start + main + 10 };
        [
            Rectangle::new(x, y, main, body.height.min(98)),
            Rectangle::new(rx, y, recent, body.height.min(76)),
        ]
    }
    fn diagrams(body: Rectangle, rtl: bool) -> [DiagramComponent; 2] {
        let width = body.width.max(0);
        let strip = (width / 6).min(24);
        let main = (width - strip - 4).max(0);
        let x = if rtl { body.x + width - main } else { body.x };
        let sx = if rtl { body.x } else { body.x + width - strip };
        [
            DiagramComponent::new(true, Rectangle::new(x, body.y, main, body.height)),
            DiagramComponent::new(false, Rectangle::new(sx, body.y, strip, body.height)),
        ]
    }
    fn model_index<M: ColorSelectionModel>(&self, c: &JColorChooser<M>) -> Option<usize> {
        if !matches!(c.panels().get(self.selected), Some(ChooserPanel::Model(_))) {
            return None;
        }
        Some(
            c.panels()[..self.selected]
                .iter()
                .filter(|p| matches!(p, ChooserPanel::Model(_)))
                .count(),
        )
    }
    pub fn select_axis<M: ColorSelectionModel>(&self, c: &JColorChooser<M>, axis: usize) -> bool {
        let Some(i) = self.model_index(c) else {
            return false;
        };
        if axis > 2 || c.component.disabled {
            return false;
        }
        let mut panels = self.panels.borrow_mut();
        let Some(panel) = panels.get_mut(i) else {
            return false;
        };
        panel.panel.axis = axis;
        drop(panels);
        c.component.repaint();
        true
    }
    pub fn edit_channel<M: ColorSelectionModel>(
        &self,
        c: &mut JColorChooser<M>,
        channel: usize,
        number: i32,
    ) -> bool {
        let Some(i) = self.model_index(c) else {
            return false;
        };
        if c.component.disabled {
            return false;
        }
        {
            let mut panels = self.panels.borrow_mut();
            let Some(panel) = panels.get_mut(i) else {
                return false;
            };
            if !panel.spinners.get(channel).is_some_and(|s| s.visible) {
                return false;
            }
            panel.edit_channel(&mut c.model, channel, number);
        }
        self.selection_changed(c);
        c.component.repaint();
        true
    }
    pub fn edit_hex<M: ColorSelectionModel>(&self, c: &mut JColorChooser<M>, text: &str) -> bool {
        use crate::{colorchooser::ValueFormatter, text::formatter::AbstractFormatter};
        let Some(i) = self.model_index(c) else {
            return false;
        };
        if c.component.disabled {
            return false;
        }
        let fmt = ValueFormatter {
            length: 6,
            hex: true,
        };
        let Some(input) = fmt.replace("", 0..0, text) else {
            return false;
        };
        let Ok(rgb) = fmt.string_to_value(&input.encode_utf16().collect::<Vec<_>>()) else {
            return false;
        };
        {
            let mut panels = self.panels.borrow_mut();
            let Some(panel) = panels.get_mut(i) else {
                return false;
            };
            if c.theme
                .string(&c.locale, &panel.panel.model.key("HexCodeText"))
                .is_none()
            {
                return false;
            }
            panel.edit_hex(&mut c.model, rgb as u32);
        }
        self.selection_changed(c);
        c.component.repaint();
        true
    }
    pub fn swatch_key<M: ColorSelectionModel>(
        &self,
        c: &mut JColorChooser<M>,
        recent: bool,
        key: i32,
    ) -> bool {
        if c.component.disabled || c.panels().get(self.selected) != Some(&ChooserPanel::Swatches) {
            return false;
        }
        let color = {
            let mut state = self.swatches.borrow_mut();
            let Some(swatches) = state.as_mut() else {
                return false;
            };
            swatches.main.mirrored = c.component.right_to_left;
            swatches.recent.mirrored = c.component.right_to_left;
            let panel = if recent {
                &mut swatches.recent
            } else {
                &mut swatches.main
            };
            match key {
                37 => panel.move_selection(-1, 0),
                38 => panel.move_selection(0, -1),
                39 => panel.move_selection(1, 0),
                40 => panel.move_selection(0, 1),
                36 => panel.selected = 0,
                35 => panel.selected = panel.colors.len().saturating_sub(1),
                32 => (),
                _ => return false,
            }
            self.recent_focus.set(Some(recent));
            if key == 32 {
                swatches.selected_color(recent)
            } else {
                None
            }
        };
        if let Some(color) = color {
            c.set_color(color);
            self.selection_changed(c)
        }
        c.component.repaint();
        true
    }
    pub fn press<M: ColorSelectionModel>(&self, c: &mut JColorChooser<M>, x: i32, y: i32) -> bool {
        if c.component.disabled {
            return false;
        }
        let (body, _) = self.content(c);
        let rtl = c.component.right_to_left;
        let point = Rectangle::new(x, y, 1, 1);
        if !body.contains(point) {
            return false;
        }
        let color = match c.panels().get(self.selected) {
            Some(ChooserPanel::Swatches) => {
                let bounds = Self::swatch_bounds(body, rtl);
                let recent = bounds[1].contains(point);
                let area = bounds[usize::from(recent)];
                if !area.contains(point) {
                    return false;
                }
                let mut state = self.swatches.borrow_mut();
                let Some(swatches) = state.as_mut() else {
                    return false;
                };
                swatches.main.mirrored = rtl;
                swatches.recent.mirrored = rtl;
                let panel = if recent {
                    &mut swatches.recent
                } else {
                    &mut swatches.main
                };
                let Some(_) = panel.select_at(x - area.x, y - area.y) else {
                    return false;
                };
                self.recent_focus.set(Some(recent));
                swatches.selected_color(recent).unwrap()
            }
            Some(ChooserPanel::Model(_)) => {
                let i = self.model_index(c).unwrap();
                let mut panels = self.panels.borrow_mut();
                let Some(panel) = panels.get_mut(i) else {
                    return false;
                };
                let Some(diagram) = Self::diagrams(body, rtl)
                    .into_iter()
                    .find(|d| d.bounds.contains(point))
                else {
                    return false;
                };
                panel.update_chooser(&c.model);
                if !diagram.mouse_dragged(&mut panel.panel, x, y) {
                    return false;
                }
                panel.panel.color()
            }
            _ => return false,
        };
        c.set_color(color);
        self.selection_changed(c);
        c.component.repaint();
        true
    }
    pub fn rebuild<M: ColorSelectionModel>(&self, c: &JColorChooser<M>) {
        self.recent_focus.set(None);
        let cell = Dimension::new(10, 10);
        *self.swatches.borrow_mut() = c.panels().contains(&ChooserPanel::Swatches).then(|| {
            DefaultSwatchChooserPanel::new(
                cell,
                cell,
                c.component.background.unwrap_or(0xffeeeeee),
                !c.component.right_to_left,
            )
        });
        *self.panels.borrow_mut() = c
            .panels()
            .iter()
            .filter_map(|p| match p {
                ChooserPanel::Model(m) => Some(ColorChooserPanel::new(
                    *m,
                    c.color(),
                    p.label(c.theme, &c.locale)
                        .map(|label| label.name)
                        .unwrap_or_default(),
                )),
                _ => None,
            })
            .collect()
    }
    pub fn set_transparency_enabled<M: ColorSelectionModel>(
        &self,
        c: &mut JColorChooser<M>,
        enabled: bool,
    ) {
        let n = self.panels.borrow().len();
        for i in 0..n {
            self.panels.borrow_mut()[i]
                .set_color_transparency_selection_enabled(enabled, &mut c.model);
            // The local selection model updates every panel synchronously.
            self.selection_changed(c);
        }
        c.component.revalidate();
        c.component.repaint()
    }
    pub fn selection_changed<M: ColorSelectionModel>(&self, c: &JColorChooser<M>) {
        for panel in self.panels.borrow_mut().iter_mut() {
            panel.update_chooser(&c.model)
        }
    }
}
impl<M: ColorSelectionModel> ComponentUI<JColorChooser<M>> for BasicColorChooserUI {
    fn install_ui(&self, c: &mut JColorChooser<M>) {
        c.component.opaque = true;
        self.rebuild(c);
        use std::rc::Rc;
        let panels = Rc::downgrade(&self.panels);
        let update = Rc::new(move |color: &u32| {
            // Editing a channel already holds a borrow and synchronizes after the edit.
            if let Some(panels) = panels.upgrade()
                && let Ok(mut panels) = panels.try_borrow_mut()
            {
                for panel in panels.iter_mut() {
                    panel.update_color(*color);
                }
            }
        });
        let panels = Rc::downgrade(&self.panels);
        let swatches = Rc::downgrade(&self.swatches);
        let recent = Rc::downgrade(&self.recent_focus);
        c.bind_panels(
            update,
            Box::new(move |chooser| {
                if let (Some(panels), Some(swatches), Some(recent_focus)) =
                    (panels.upgrade(), swatches.upgrade(), recent.upgrade())
                {
                    Self {
                        panels,
                        swatches,
                        recent_focus,
                        ..Default::default()
                    }
                    .rebuild(chooser);
                }
            }),
        );
    }
    fn uninstall_ui(&self, c: &mut JColorChooser<M>) {
        c.unbind_panels();
        self.preview.borrow_mut().take();
        self.preview_height.set(None);
        self.swatches.borrow_mut().take();
        self.panels.borrow_mut().clear()
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JColorChooser<M>) {
        self.preview_height.set(None);
        let (r, preview) = self.content(c);
        if let Some(id) = c.preview_panel {
            g.image(id, preview, None)
        } else {
            g.fill(c.color(), preview)
        }
        self.paint_panel(g, c, r);
    }
}
impl BasicColorChooserUI {
    pub fn paint_with_metrics<M: ColorSelectionModel>(
        &self,
        g: &mut dyn Graphics,
        c: &JColorChooser<M>,
        metrics: &dyn FontMetrics,
    ) {
        if c.preview_panel.is_some() {
            return self.paint(g, c);
        }
        let body = {
            let mut preview = self.preview.borrow_mut();
            let panel = preview.get_or_insert_with(|| {
                ColorChooserComponentFactory::preview_panel(c.theme, &c.locale)
            });
            let size = panel.preferred_size(metrics);
            self.preview_height.set(Some(size.height.max(0)));
            let (body, mut bounds) = self.content(c);
            bounds.x += (bounds.width - size.width) / 2;
            bounds.width = size.width;
            panel.paint(
                g,
                metrics,
                bounds,
                c.color(),
                c.component.background.unwrap_or(0xffeeeeee),
                !c.component.right_to_left,
            );
            body
        };
        self.paint_panel(g, c, body);
    }
    fn paint_panel<M: ColorSelectionModel>(
        &self,
        g: &mut dyn Graphics,
        c: &JColorChooser<M>,
        r: Rectangle,
    ) {
        let rtl = c.component.right_to_left;
        match c.panels().get(self.selected) {
            Some(ChooserPanel::Model(model)) => {
                let mut panel = crate::colorchooser::ColorPanel::new(*model, c.color());
                if let Some(source) = self.panels.borrow().get(self.model_index(c).unwrap()) {
                    if source.panel.model == *model && source.panel.color() == c.color() {
                        panel.channels = source.panel.channels
                    }
                    panel.axis = source.panel.axis;
                    panel.transparency_enabled = source.panel.transparency_enabled
                }
                for mut diagram in Self::diagrams(r, rtl) {
                    let bounds = diagram.bounds;
                    if bounds.width <= 0 || bounds.height <= 0 {
                        continue;
                    }
                    diagram.enabled = !c.component.disabled;
                    for (y, line) in diagram
                        .render_with_cursor(&panel)
                        .chunks(bounds.width as usize)
                        .enumerate()
                    {
                        let mut x = 0;
                        while x < line.len() {
                            let color = line[x];
                            let start = x;
                            while x < line.len() && line[x] == color {
                                x += 1
                            }
                            g.fill(
                                color,
                                Rectangle::new(
                                    bounds.x + start as i32,
                                    bounds.y + y as i32,
                                    (x - start) as i32,
                                    1,
                                ),
                            )
                        }
                    }
                }
            }
            Some(ChooserPanel::Swatches) => {
                let [main, recent] = Self::swatch_bounds(r, rtl);
                let mut state = self.swatches.borrow_mut();
                if let Some(swatches) = state.as_mut() {
                    swatches.main.mirrored = rtl;
                    swatches.recent.mirrored = rtl;
                    swatches
                        .main
                        .paint_in(g, self.recent_focus.get() == Some(false), main);
                    swatches
                        .recent
                        .paint_in(g, self.recent_focus.get() == Some(true), recent);
                }
            }
            Some(ChooserPanel::Custom(id)) => g.image(*id, r, None),
            None => {}
        }
    }
}
impl<M: ColorSelectionModel> ColorChooserUI<JColorChooser<M>> for BasicColorChooserUI {}
