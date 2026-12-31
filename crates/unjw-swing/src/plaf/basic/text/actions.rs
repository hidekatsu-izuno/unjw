use super::*;
use crate::text::{BadLocation, view::WordBreaks};
use std::ops::Range;

pub trait EditableControl: TextControl {
    fn navigable(&self, _offset: usize) -> bool {
        true
    }
    fn control_mut(&mut self) -> &mut JTextComponent;
    fn edit_document_range(
        &mut self,
        range: Range<usize>,
        text: &[u16],
    ) -> Result<bool, BadLocation> {
        let doc = &mut self.control_mut().document;
        if range.start > range.end || range.end > doc.text().len() {
            return Err(BadLocation(range.end));
        }
        doc.remove(range.start, range.len())?;
        doc.insert(range.start, text)?;
        Ok(!range.is_empty() || !text.is_empty())
    }
    fn delete(&mut self, range: Range<usize>) -> Result<bool, BadLocation> {
        self.control_mut()
            .select(range.start as i32, range.end as i32);
        self.replace(&[])
    }
    fn replace(&mut self, text: &[u16]) -> Result<bool, BadLocation> {
        self.control_mut().replace_selection(text).map(|_| true)
    }
    fn allow_copy(&self) -> bool {
        true
    }
    fn accept(&mut self) -> bool {
        false
    }
}
impl EditableControl for JTextComponent {
    fn control_mut(&mut self) -> &mut JTextComponent {
        self
    }
}
impl EditableControl for JTextArea {
    fn control_mut(&mut self) -> &mut JTextComponent {
        &mut self.text
    }
}
impl EditableControl for JTextField {
    fn control_mut(&mut self) -> &mut JTextComponent {
        &mut self.text
    }
    fn accept(&mut self) -> bool {
        self.post_action_event();
        true
    }
}
impl EditableControl for JPasswordField {
    fn control_mut(&mut self) -> &mut JTextComponent {
        &mut self.field.text
    }
    fn allow_copy(&self) -> bool {
        self.cut_copy_allowed
    }
    fn accept(&mut self) -> bool {
        self.field.accept()
    }
}
impl<T> EditableControl for JFormattedTextField<T> {
    fn edit_document_range(
        &mut self,
        range: Range<usize>,
        text: &[u16],
    ) -> Result<bool, BadLocation> {
        if range.start > range.end || range.end > self.field.text.text().len() {
            return Err(BadLocation(range.end));
        }
        Ok(self.replace_range(range, text))
    }
    fn navigable(&self, offset: usize) -> bool {
        JFormattedTextField::navigable(self, offset)
    }
    fn delete(&mut self, range: Range<usize>) -> Result<bool, BadLocation> {
        Ok(self.delete_range(range))
    }
    fn replace(&mut self, text: &[u16]) -> Result<bool, BadLocation> {
        Ok(self.replace_selection(text))
    }
    fn control_mut(&mut self) -> &mut JTextComponent {
        &mut self.field.text
    }
    fn accept(&mut self) -> bool {
        self.commit_edit().is_ok() && self.field.accept()
    }
}
impl EditableControl for JEditorPane {
    fn edit_document_range(
        &mut self,
        range: Range<usize>,
        text: &[u16],
    ) -> Result<bool, BadLocation> {
        self.edit_range(range, text)?;
        Ok(true)
    }
    fn control_mut(&mut self) -> &mut JTextComponent {
        &mut self.text
    }
    fn replace(&mut self, text: &[u16]) -> Result<bool, BadLocation> {
        self.replace_selection(text).map(|_| true)
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum TextActionResult {
    Applied,
    Copy(Vec<u16>),
    Unavailable,
}
fn paragraph(text: &[u16], pos: usize) -> Range<usize> {
    let start = text[..pos]
        .iter()
        .rposition(|&c| c == 10)
        .map_or(0, |i| i + 1);
    let end = text[pos..]
        .iter()
        .position(|&c| c == 10)
        .map_or(text.len(), |i| pos + i);
    start..end
}

impl BasicTextUI<'_> {
    fn visual_line<T: TextControl>(&self, c: &T, pos: usize) -> Range<usize> {
        self.with_view(c, |view, _| {
            let lines = view.lines();
            let i = lines
                .partition_point(|line| line.start <= pos)
                .saturating_sub(1);
            lines[i].clone()
        })
    }
    /// Text input and paste data are supplied by the event/clipboard host.
    pub fn perform_action<T: EditableControl>(
        &self,
        c: &mut T,
        name: &str,
        input: &[u16],
        visible: Rectangle,
    ) -> Result<TextActionResult, BadLocation> {
        use TextActionResult::*;
        let control = c.control();
        if !control.enabled || control.component.disabled {
            return Ok(Unavailable);
        }
        let text = control.text();
        let pos = (control.caret.dot() as usize).min(text.len());
        let selected = control.selection_start()..control.selection_end();
        let editable = control.editable;
        let para = paragraph(text, pos);
        let mut result = Applied;
        match name {
            "notify-field-accept" => {
                if !c.accept() {
                    return Ok(Unavailable);
                }
            }
            "select-all" => c.control_mut().select_all(),
            "unselect" => c.control_mut().set_caret_position(pos as i32)?,
            "toggle-componentOrientation" => {
                let component = &mut c.control_mut().component;
                component.right_to_left = !component.right_to_left;
                component.revalidate()
            }
            "copy-to-clipboard" | "cut-to-clipboard" => {
                let cut = name == "cut-to-clipboard";
                if !c.allow_copy() || selected.is_empty() || (cut && !editable) {
                    return Ok(Unavailable);
                }
                result = Copy(text[selected].to_vec());
                if cut {
                    if !c.replace(&[])? {
                        return Ok(Unavailable);
                    }
                }
            }
            "default-typed"
            | "insert-content"
            | "paste-from-clipboard"
            | "insert-break"
            | "insert-tab" => {
                if !editable {
                    return Ok(Unavailable);
                }
                let data: &[u16] = match name {
                    "insert-break" => &[10],
                    "insert-tab" => &[9],
                    "default-typed" if input.first().is_none_or(|&ch| ch < 32 || ch == 127) => {
                        return Ok(Unavailable);
                    }
                    _ => input,
                };
                if !c.replace(data)? {
                    return Ok(Unavailable);
                }
            }
            "delete-next" | "delete-previous" | "delete-next-word" | "delete-previous-word" => {
                if !editable {
                    return Ok(Unavailable);
                }
                let backward = name.starts_with("delete-previous");
                let range = if name.ends_with("-word") {
                    let start = selected.start;
                    let line = paragraph(text, start);
                    let words = WordBreaks::new(&text[line.clone()]);
                    let local = start - line.start;
                    if backward {
                        let previous = words.previous(local).map_or_else(
                            || {
                                if local == 0 {
                                    start.saturating_sub(1)
                                } else {
                                    line.start
                                }
                            },
                            |i| line.start + i,
                        );
                        previous..start
                    } else {
                        let next = words.next(local).map_or_else(
                            || {
                                if start == line.end {
                                    (start + 1).min(text.len())
                                } else {
                                    line.end
                                }
                            },
                            |i| line.start + i,
                        );
                        start..next
                    }
                } else if selected.is_empty() {
                    let Some((other, _)) = self.next_visual_position_from(
                        c,
                        pos,
                        Bias::Forward,
                        if backward { 7 } else { 3 },
                    ) else {
                        return Ok(Unavailable);
                    };
                    pos.min(other)..pos.max(other)
                } else {
                    selected
                };
                if range.is_empty() {
                    return Ok(Unavailable);
                }
                if !c.delete(range)? {
                    return Ok(Unavailable);
                }
            }
            "select-line" | "select-paragraph" | "select-word" => {
                let range = match name {
                    "select-line" => self.visual_line(c, pos),
                    "select-paragraph" => para.start..(para.end + 1).min(text.len()),
                    _ => WordBreaks::new(text).span(pos),
                };
                c.control_mut().select(range.start as i32, range.end as i32);
            }
            _ => {
                let extend = name.starts_with("selection-");
                let movement = name
                    .strip_prefix("selection-")
                    .or_else(|| name.strip_prefix("caret-"))
                    .unwrap_or(name);
                let next = match movement {
                    "begin" => 0,
                    "end" => text.len(),
                    "begin-paragraph" => para.start,
                    "end-paragraph" => (para.end + 1).min(text.len()),
                    "begin-line" => self.visual_line(c, pos).start,
                    "end-line" => self.visual_line(c, pos).end,
                    "begin-word" => WordBreaks::new(text).span(pos).start,
                    "end-word" => WordBreaks::new(text).span(pos).end,
                    "next-word" => {
                        let next = WordBreaks::new(text).next(pos).unwrap_or(text.len());
                        if pos != para.end {
                            next.min(para.end)
                        } else {
                            next
                        }
                    }
                    "previous-word" => {
                        let prev = WordBreaks::new(text).previous(pos).unwrap_or(0);
                        if pos != para.start {
                            prev.max(para.start)
                        } else {
                            prev.max(pos.saturating_sub(1))
                        }
                    }
                    "forward" | "backward" | "up" | "down" => {
                        let direction = match movement {
                            "up" => 1,
                            "forward" => 3,
                            "down" => 5,
                            _ => 7,
                        };
                        let next = |at: i32, bias, dir| {
                            let (target, bias) = self.next_visual_position_from(
                                c,
                                usize::try_from(at).ok()?,
                                bias,
                                dir,
                            )?;
                            Some((target as i32, bias))
                        };
                        let target = match &control.navigation_filter {
                            Some(filter) => filter.next_visual_position(
                                pos as i32,
                                Bias::Forward,
                                direction,
                                &next,
                            ),
                            None if matches!(direction, 3 | 7) => {
                                let mut at = pos;
                                loop {
                                    let Some((i, b)) = next(at as i32, Bias::Forward, direction)
                                    else {
                                        break None;
                                    };
                                    at = i as usize;
                                    if at == text.len() {
                                        while at > 0 && !c.navigable(at - 1) {
                                            at -= 1
                                        }
                                        break Some((at as i32, Bias::Forward));
                                    }
                                    if c.navigable(at) {
                                        break Some((i, b));
                                    }
                                    if at == 0 {
                                        while at < text.len() && !c.navigable(at) {
                                            at += 1
                                        }
                                        break Some((at as i32, Bias::Forward));
                                    }
                                }
                            }
                            None => next(pos as i32, Bias::Forward, direction),
                        };
                        let Some((i, _)) =
                            target.filter(|&(i, _)| (0..=text.len() as i32).contains(&i))
                        else {
                            return Ok(Unavailable);
                        };
                        i as usize
                    }
                    "page-up" | "page-down" | "page-left" | "page-right" => {
                        let Some(b) = self.model_to_view(c, pos, Bias::Forward) else {
                            return Ok(Unavailable);
                        };
                        let mut p = Point { x: b.x, y: b.y };
                        match movement {
                            "page-up" => p.y = p.y.saturating_sub(visible.height),
                            "page-down" => p.y = p.y.saturating_add(visible.height),
                            "page-left" => p.x = p.x.saturating_sub(visible.width),
                            _ => p.x = p.x.saturating_add(visible.width),
                        }
                        let Some((i, _)) = self.view_to_model(c, p) else {
                            return Ok(Unavailable);
                        };
                        i
                    }
                    _ => return Ok(Unavailable),
                };
                if extend {
                    c.control_mut().move_caret_position(next as i32)?
                } else {
                    c.control_mut().set_caret_position(next as i32)?
                }
            }
        }
        c.control().component.repaint();
        Ok(result)
    }
}

/// Left-button caret gestures. A drag recognizer can consume the press and
/// leave the release unconsumed when no drag actually started.
#[derive(Default)]
pub struct CaretMouseHandler {
    deferred: bool,
    selected_word: Option<Point>,
}
#[derive(Default, Clone, Copy)]
pub struct CaretMouseEvent {
    pub at: Point,
    pub clicks: u32,
    pub shift: bool,
    pub popup: bool,
    pub consumed: bool,
}
impl CaretMouseHandler {
    fn adjust<T: EditableControl>(
        ui: &BasicTextUI<'_>,
        c: &mut T,
        e: CaretMouseEvent,
    ) -> Result<(), BadLocation> {
        if let Some((pos, _)) = ui.view_to_model(c, e.at) {
            if e.shift {
                c.control_mut().move_caret_position(pos as i32)?
            } else if !e.popup {
                c.control_mut().set_caret_position(pos as i32)?
            }
        }
        if !c.control().component.request_focus_disabled && !c.control().is_focus_owner() {
            c.control_mut().focus_gained()
        }
        c.control().component.repaint();
        Ok(())
    }
    pub fn press<T: EditableControl>(
        &mut self,
        ui: &BasicTextUI<'_>,
        c: &mut T,
        e: CaretMouseEvent,
    ) -> Result<(), BadLocation> {
        self.deferred = false;
        self.selected_word = None;
        if !c.control().enabled || c.control().component.disabled {
            return Ok(());
        }
        if e.consumed {
            self.deferred = true;
            return Ok(());
        }
        Self::adjust(ui, c, e)?;
        if e.clicks == 2 {
            ui.perform_action(c, "select-word", &[], Rectangle::default())?;
            self.selected_word = Some(e.at);
        }
        Ok(())
    }
    pub fn release<T: EditableControl>(
        &mut self,
        ui: &BasicTextUI<'_>,
        c: &mut T,
        e: CaretMouseEvent,
    ) -> Result<(), BadLocation> {
        if std::mem::take(&mut self.deferred)
            && !e.consumed
            && c.control().enabled
            && !c.control().component.disabled
        {
            Self::adjust(ui, c, e)?
        }
        Ok(())
    }
    pub fn click<T: EditableControl>(
        &mut self,
        ui: &BasicTextUI<'_>,
        c: &mut T,
        e: CaretMouseEvent,
    ) -> Result<(), BadLocation> {
        let selected = self.selected_word.take();
        if !e.consumed {
            let action = match e.clicks {
                2 if selected != Some(e.at) => "select-word",
                3 => "select-line",
                _ => return Ok(()),
            };
            ui.perform_action(c, action, &[], Rectangle::default())?;
        }
        Ok(())
    }
    pub fn drag<T: EditableControl>(
        &mut self,
        ui: &BasicTextUI<'_>,
        c: &mut T,
        e: CaretMouseEvent,
    ) -> Result<(), BadLocation> {
        if !e.consumed && c.control().enabled && !c.control().component.disabled {
            if let Some((pos, _)) = ui.view_to_model(c, e.at) {
                c.control_mut().move_caret_position(pos as i32)?;
                c.control().component.repaint();
            }
        }
        Ok(())
    }
}
