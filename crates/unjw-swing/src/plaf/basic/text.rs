//! Basic text UI shares layout for measurement, painting and caret navigation.
use super::*;
use crate::text::{
    components::{JPasswordField, JTextArea, JTextComponent, JTextField},
    formatter::JFormattedTextField,
    view::{Metrics, PlainView, View, WrappedPlainView},
};
use std::{borrow::Cow, cell::RefCell};
pub trait TextControl: Component {
    fn control(&self) -> &JTextComponent;
    fn display_text(&self) -> Cow<'_, [u16]> {
        Cow::Borrowed(self.control().text())
    }
    fn tab_size(&self) -> i32 {
        8
    }
    fn wrapping(&self) -> Option<bool> {
        None
    }
    fn area(&self) -> Option<&JTextArea> {
        None
    }
    fn field(&self) -> Option<&JTextField> {
        None
    }
}
impl Component for JTextComponent {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
impl TextControl for JTextComponent {
    fn control(&self) -> &JTextComponent {
        self
    }
}
impl Component for JTextArea {
    fn size(&self) -> Dimension {
        self.text.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.text.opaque_background()
    }
}
impl TextControl for JTextArea {
    fn area(&self) -> Option<&JTextArea> {
        Some(self)
    }
    fn control(&self) -> &JTextComponent {
        &self.text
    }
    fn tab_size(&self) -> i32 {
        self.tab_size
    }
    fn wrapping(&self) -> Option<bool> {
        self.line_wrap.then_some(self.wrap_style_word)
    }
}
impl Component for JTextField {
    fn size(&self) -> Dimension {
        self.text.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.text.opaque_background()
    }
}
impl TextControl for JTextField {
    fn control(&self) -> &JTextComponent {
        &self.text
    }
    fn field(&self) -> Option<&JTextField> {
        Some(self)
    }
}
impl Component for JPasswordField {
    fn size(&self) -> Dimension {
        self.field.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.field.opaque_background()
    }
}
impl TextControl for JPasswordField {
    fn control(&self) -> &JTextComponent {
        &self.field.text
    }
    fn field(&self) -> Option<&JTextField> {
        Some(&self.field)
    }
    fn display_text(&self) -> Cow<'_, [u16]> {
        if self.echo_char_is_set() {
            Cow::Owned(vec![self.echo_char; self.control().text().len()])
        } else {
            Cow::Borrowed(self.control().text())
        }
    }
}
impl<T> Component for JFormattedTextField<T> {
    fn size(&self) -> Dimension {
        self.field.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.field.opaque_background()
    }
}
impl<T> TextControl for JFormattedTextField<T> {
    fn control(&self) -> &JTextComponent {
        &self.field.text
    }
    fn field(&self) -> Option<&JTextField> {
        Some(&self.field)
    }
}
pub struct BasicTextUI<'a> {
    pub metrics: &'a dyn Metrics,
    pub editor_kit_handle: usize,
    pub root_view_handle: usize,
    pub selection_color: u32,
    pub selected_text_color: u32,
    pub text_color: u32,
    pub disabled_color: u32,
    pub caret_color: u32,
    pub damage: RefCell<Vec<Rectangle>>,
}
pub type BasicTextAreaUI<'a> = BasicTextUI<'a>;
pub type BasicTextFieldUI<'a> = BasicTextUI<'a>;
pub type BasicPasswordFieldUI<'a> = BasicTextUI<'a>;
pub type BasicFormattedTextFieldUI<'a> = BasicTextUI<'a>;
impl<'a> BasicTextUI<'a> {
    pub fn new(
        metrics: &'a dyn Metrics,
        editor_kit_handle: usize,
        root_view_handle: usize,
    ) -> Self {
        Self {
            metrics,
            editor_kit_handle,
            root_view_handle,
            selection_color: 0xffb8cfe5,
            selected_text_color: 0xff000000,
            text_color: 0xff000000,
            disabled_color: 0xff999999,
            caret_color: 0xff000000,
            damage: Default::default(),
        }
    }
    pub fn layout_field(&self, field: &mut JTextField) -> Rectangle {
        let ltr = !field.text.component.right_to_left;
        let mut r = compute_interior_area(&field.text.component);
        r.width = (r.width - 1).max(0);
        let preferred =
            PlainView::new(field.text.text(), self.metrics, field.tab_size()).preferred_size();
        crate::text::view::FieldView::adjust_allocation(field, r, preferred, ltr)
    }
    fn with_view<T: TextControl, R>(
        &self,
        c: &T,
        f: impl FnOnce(&PlainView<'_>, Rectangle) -> R,
    ) -> R {
        let component = &c.control().component;
        let mut r = compute_interior_area(component);
        r.width = (r.width - 1).max(0);
        let units = c.display_text();
        let view = if let Some(words) = c.wrapping() {
            WrappedPlainView::new(&units, self.metrics, c.tab_size(), r.width, words).0
        } else {
            PlainView::new(&units, self.metrics, c.tab_size())
        };
        if let Some(field) = c.field() {
            let preferred = view.preferred_size();
            let extra = r.width - preferred.width;
            r.y += (r.height - preferred.height) / 2;
            r.height = preferred.height;
            if extra <= 0 {
                r.x -= field.scroll_offset();
                r.width = preferred.width
            } else {
                use Alignment::*;
                match (field.horizontal_alignment, component.right_to_left) {
                    (Leading, true) | (Trailing, false) | (Right, _) => r.x += extra,
                    (Center, _) => r.x += extra / 2,
                    _ => (),
                }
            }
        }
        f(&view, r)
    }
}
impl<T: TextControl> ComponentUI<T> for BasicTextUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &T) {
        let control = c.control();
        let caret = &control.caret;
        let selection = if caret.selection_visible {
            caret.selection()
        } else {
            0..0
        };
        self.with_view(c, |view, r| {
            control
                .highlighter
                .paint(g, view, r, self.selection_color, None);
            control.highlighter.paint(
                g,
                view,
                r,
                self.selection_color,
                Some(0..control.text().len()),
            );
            if !selection.is_empty() {
                for (i, line) in view.lines().iter().enumerate() {
                    if selection.end <= line.start || selection.start > line.end {
                        continue;
                    }
                    let mut rect = view.line_to_rect(r, i).unwrap();
                    let start = selection.start.max(line.start);
                    let end = selection.end.min(line.end);
                    let left = view.model_to_view(start, r, Bias::Forward).unwrap().x;
                    let right = if selection.end > line.end {
                        r.x + r.width
                    } else {
                        view.model_to_view(end, r, Bias::Backward).unwrap().x
                    };
                    rect.x = left;
                    rect.width = (right - left).max(0);
                    if rect.width > 0 {
                        g.fill(self.selection_color, rect)
                    }
                }
            }
            let color = if control.enabled {
                control.component.foreground.unwrap_or(self.text_color)
            } else {
                self.disabled_color
            };
            view.paint(g, r, selection, color, self.selected_text_color);
            if caret.is_visible() {
                if let Ok(cursor) = view.model_to_view(caret.dot() as usize, r, Bias::Forward) {
                    g.fill(
                        self.caret_color,
                        caret.paint_bounds(&control.component, cursor),
                    )
                }
            }
        })
    }
    fn preferred_size(&self, c: &T) -> Option<Dimension> {
        self.with_view(c, |view, _| {
            let mut d = view.preferred_size();
            d.width += 1;
            if let Some(field) = c.field() {
                if field.columns > 0 {
                    d.width = self.metrics.width(&[109]) * field.columns as i32
                }
            }
            let size = include_insets(d, c.control().component.insets());
            Some(if let Some(area) = c.area() {
                area.viewport(
                    size,
                    Dimension::default(),
                    Dimension::new(self.metrics.width(&[109]), self.metrics.height()),
                )
                .preferred_size()
            } else {
                size
            })
        })
    }
    fn baseline(&self, c: &T, size: Dimension) -> Option<i32> {
        let i = c.control().component.insets();
        Some(
            i.top
                + self.metrics.ascent()
                + if c.field().is_some() {
                    (size.height - i.top - i.bottom - self.metrics.height()) / 2
                } else {
                    0
                },
        )
    }
}
impl<T: TextControl> TextUI<T> for BasicTextUI<'_> {
    fn model_to_view(&self, c: &T, pos: usize, bias: Bias) -> Option<Rectangle> {
        self.with_view(c, |view, r| view.model_to_view(pos, r, bias).ok())
    }
    fn view_to_model(&self, c: &T, p: Point) -> Option<(usize, Bias)> {
        Some(self.with_view(c, |view, r| view.view_to_model(p, r)))
    }
    fn next_visual_position_from(
        &self,
        c: &T,
        pos: usize,
        bias: Bias,
        direction: i32,
    ) -> Option<(usize, Bias)> {
        let cursor = self.model_to_view(c, pos, bias)?;
        let units = c.control().text();
        match direction {
            1 | 5 => self.view_to_model(
                c,
                Point {
                    x: cursor.x,
                    y: cursor.y + if direction == 1 { -1 } else { cursor.height },
                },
            ),
            3 if pos < units.len() => {
                let pair = (0xd800..=0xdbff).contains(&units[pos])
                    && units
                        .get(pos + 1)
                        .is_some_and(|u| (0xdc00..=0xdfff).contains(u));
                Some((pos + 1 + usize::from(pair), Bias::Forward))
            }
            7 if pos > 0 => {
                let pair = pos >= 2
                    && (0xdc00..=0xdfff).contains(&units[pos - 1])
                    && (0xd800..=0xdbff).contains(&units[pos - 2]);
                Some((pos - 1 - usize::from(pair), Bias::Forward))
            }
            _ => None,
        }
    }
    fn damage_range(&self, c: &mut T, start: usize, end: usize, a: Bias, b: Bias) {
        if let (Some(p), Some(q)) = (
            self.model_to_view(c, start, a),
            self.model_to_view(c, end, b),
        ) {
            let mut dirty = p.union(q);
            if p.y != q.y {
                dirty.x = 0;
                dirty.width = c.size().width
            }
            self.damage.borrow_mut().push(dirty)
        }
    }
    fn editor_kit(&self, _: &T) -> usize {
        self.editor_kit_handle
    }
    fn root_view(&self, _: &T) -> usize {
        self.root_view_handle
    }
    fn tooltip_text(&self, c: &T, _: Point) -> Option<String> {
        c.control().component.tooltip.clone()
    }
}
use crate::text::editor::JEditorPane;
impl Component for JEditorPane {
    fn size(&self) -> Dimension {
        self.text.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.text.opaque_background()
    }
}
impl TextControl for JEditorPane {
    fn control(&self) -> &JTextComponent {
        &self.text
    }
}
pub type BasicEditorPaneUI<'a> = BasicTextUI<'a>;

use crate::text::{
    editor::JTextPane,
    style::{AttributeSet, StyleConstants as SC, Value},
    view::GlyphView,
};
impl Component for JTextPane {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
pub struct BasicTextPaneUI<'a>(pub BasicTextUI<'a>);
impl BasicTextPaneUI<'_> {
    fn with_document<T>(
        &self,
        c: &JTextPane,
        f: impl FnOnce(&[u16], &PlainView<'_>, Rectangle) -> T,
    ) -> T {
        let mut r = compute_interior_area(&c.component);
        r.width = (r.width - 1).max(0);
        let text = c
            .document
            .get_text(0..c.document.length())
            .expect("document length");
        let view = WrappedPlainView::new(
            &text,
            self.0.metrics,
            8,
            if r.width == 0 { i32::MAX } else { r.width },
            true,
        );
        f(&text, &view, r)
    }
}
impl ComponentUI<JTextPane> for BasicTextPaneUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JTextPane) {
        let selected = if c.caret.selection_visible {
            c.caret.selection()
        } else {
            0..0
        };
        self.with_document(c, |text, view, r| {
            let mut first_run = 0;
            for (i, line) in view.lines().iter().enumerate() {
                let row = view.line_to_rect(r, i).unwrap();
                if row.y >= r.y + r.height {
                    break;
                }
                let x = |pos, bias| view.model_to_view(pos, r, bias).map_or(row.x, |p| p.x);
                while first_run < c.document.runs().len()
                    && c.document.runs()[first_run].range.end <= line.start
                {
                    first_run += 1
                }
                for run in &c.document.runs()[first_run..] {
                    if run.range.start >= line.end {
                        break;
                    }
                    let start = run.range.start.max(line.start);
                    let end = run.range.end.min(line.end);
                    if start >= end {
                        continue;
                    }
                    let attrs = &run.attributes;
                    let left = x(start, Bias::Forward);
                    let right = x(end, Bias::Backward);
                    let bounds = Rectangle::new(left, row.y, right - left, row.height);
                    let mut glyph = GlyphView::new(&text[start..end], self.0.metrics);
                    glyph.offset = start;
                    glyph.tabs = Some(view);
                    glyph.set_properties_from_attributes(attrs);
                    if let Some(bg) = glyph.background.take() {
                        g.fill(bg, bounds)
                    }
                    let lo = selected.start.max(start);
                    let hi = selected.end.min(end);
                    if lo < hi {
                        let a = x(lo, Bias::Forward);
                        let b = x(hi, Bias::Backward);
                        g.fill(
                            self.0.selection_color,
                            Rectangle::new(a, row.y, b - a, row.height),
                        )
                    }
                    if let Some(Value::Object(id)) = attrs
                        .get_attribute(&SC::Icon)
                        .or_else(|| attrs.get_attribute(&SC::Component))
                    {
                        g.image(id, bounds, None);
                        continue;
                    }
                    let color = if c.component.disabled {
                        self.0.disabled_color
                    } else if attrs.get_attribute(&SC::Foreground).is_some() {
                        attrs.color(SC::Foreground)
                    } else {
                        c.component.foreground.unwrap_or(0xff000000)
                    };
                    glyph.paint(
                        g,
                        bounds,
                        selected.start.saturating_sub(start)..selected.end.saturating_sub(start),
                        color,
                        self.0.selected_text_color,
                    );
                }
            }
            if c.caret.is_visible() {
                if let Ok(caret) = view.model_to_view(c.caret.dot() as usize, r, Bias::Forward) {
                    g.fill(
                        self.0.caret_color,
                        c.caret.paint_bounds(&c.component, caret),
                    )
                }
            }
        })
    }
    fn preferred_size(&self, c: &JTextPane) -> Option<Dimension> {
        self.with_document(c, |_, v, _| {
            let mut s = v.preferred_size();
            s.width += 1;
            Some(include_insets(s, c.component.insets()))
        })
    }
}
impl TextUI<JTextPane> for BasicTextPaneUI<'_> {
    fn model_to_view(&self, c: &JTextPane, pos: usize, bias: Bias) -> Option<Rectangle> {
        self.with_document(c, |_, v, r| v.model_to_view(pos, r, bias).ok())
    }
    fn view_to_model(&self, c: &JTextPane, p: Point) -> Option<(usize, Bias)> {
        self.with_document(c, |_, v, r| Some(v.view_to_model(p, r)))
    }
    fn next_visual_position_from(
        &self,
        c: &JTextPane,
        pos: usize,
        bias: Bias,
        direction: i32,
    ) -> Option<(usize, Bias)> {
        let caret = self.model_to_view(c, pos, bias)?;
        match direction {
            1 | 5 => self.view_to_model(
                c,
                Point {
                    x: caret.x,
                    y: caret.y + if direction == 1 { -1 } else { caret.height },
                },
            ),
            3 if pos < c.document.length() => {
                let u = c
                    .document
                    .get_text(pos..(pos + 2).min(c.document.length()))
                    .ok()?;
                Some((
                    pos + if matches!(&u[..], [0xd800..=0xdbff, 0xdc00..=0xdfff]) {
                        2
                    } else {
                        1
                    },
                    Bias::Forward,
                ))
            }
            7 if pos > 0 => {
                let u = c.document.get_text(pos.saturating_sub(2)..pos).ok()?;
                Some((
                    pos - if matches!(&u[..], [0xd800..=0xdbff, 0xdc00..=0xdfff]) {
                        2
                    } else {
                        1
                    },
                    Bias::Forward,
                ))
            }
            _ => None,
        }
    }
    fn damage_range(&self, c: &mut JTextPane, start: usize, end: usize, a: Bias, b: Bias) {
        if let (Some(p), Some(q)) = (
            self.model_to_view(c, start, a),
            self.model_to_view(c, end, b),
        ) {
            let mut dirty = p.union(q);
            if p.y != q.y {
                dirty.x = 0;
                dirty.width = c.size().width
            }
            self.0.damage.borrow_mut().push(dirty)
        }
    }
    fn editor_kit(&self, _: &JTextPane) -> usize {
        self.0.editor_kit_handle
    }
    fn root_view(&self, _: &JTextPane) -> usize {
        self.0.root_view_handle
    }
    fn tooltip_text(&self, c: &JTextPane, p: Point) -> Option<String> {
        self.view_to_model(c, p)?;
        c.component.tooltip.clone()
    }
}
mod actions;
pub use actions::*;
