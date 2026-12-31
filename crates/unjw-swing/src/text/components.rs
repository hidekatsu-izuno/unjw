//! Text components use UTF-16 offsets throughout, including positions
//! between surrogate code units.
use super::{BadLocation, CaretOperation, PlainDocument, update_caret};
use crate::{DefaultBoundedRangeModel, EventListenerList, controls::Alignment};
use std::ops::Range;
#[derive(Clone, Debug)]
pub struct Segment<'a> {
    array: &'a [u16],
    offset: usize,
    count: usize,
    pos: usize,
    pub partial_return: bool,
}
impl<'a> Segment<'a> {
    pub const DONE: u16 = 0xffff;
    pub fn new(array: &'a [u16], offset: usize, count: usize) -> Option<Self> {
        array.get(offset..offset.checked_add(count)?)?;
        Some(Self {
            array,
            offset,
            count,
            pos: offset,
            partial_return: false,
        })
    }
    pub fn as_slice(&self) -> &'a [u16] {
        &self.array[self.offset..self.end_index()]
    }
    pub fn first(&mut self) -> u16 {
        self.pos = self.offset;
        self.current()
    }
    pub fn last(&mut self) -> u16 {
        self.pos = self.offset + self.count.saturating_sub(1);
        self.current()
    }
    pub fn current(&self) -> u16 {
        if self.pos == self.end_index() {
            Self::DONE
        } else {
            self.array[self.pos]
        }
    }
    pub fn next_char(&mut self) -> u16 {
        if self.pos < self.end_index() {
            self.pos += 1;
        }
        self.current()
    }
    pub fn previous(&mut self) -> u16 {
        if self.pos == self.offset {
            return Self::DONE;
        }
        self.pos -= 1;
        self.current()
    }
    pub fn set_index(&mut self, i: usize) -> Result<u16, BadLocation> {
        if !(self.offset..=self.end_index()).contains(&i) {
            return Err(BadLocation(i));
        }
        self.pos = i;
        Ok(self.current())
    }
    pub fn begin_index(&self) -> usize {
        self.offset
    }
    pub fn end_index(&self) -> usize {
        self.offset + self.count
    }
    pub fn index(&self) -> usize {
        self.pos
    }
    pub fn length(&self) -> usize {
        self.count
    }
    pub fn char_at(&self, i: usize) -> Option<u16> {
        self.as_slice().get(i).copied()
    }
    pub fn sub_sequence(&self, r: Range<usize>) -> Option<Self> {
        self.as_slice().get(r.clone())?;
        Self::new(self.array, self.offset + r.start, r.len())
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UpdatePolicy {
    #[default]
    UpdateWhenOnEdt,
    NeverUpdate,
    AlwaysUpdate,
}
#[derive(Default)]
pub struct DefaultCaret {
    mark: i32,
    dot: i32,
    pub visible: bool,
    pub selection_visible: bool,
    pub blink_rate: u32,
    pub update_policy: UpdatePolicy,
    pub changes: EventListenerList<(i32, i32)>,
}
impl DefaultCaret {
    pub fn mark(&self) -> i32 {
        self.mark
    }
    pub fn dot(&self) -> i32 {
        self.dot
    }
    pub fn selection(&self) -> Range<usize> {
        self.dot.min(self.mark) as usize..self.dot.max(self.mark) as usize
    }
    fn change(
        &mut self,
        op: CaretOperation,
        len: usize,
        a: i32,
        b: i32,
    ) -> Result<(), BadLocation> {
        let (mark, dot, _, _, error) =
            update_caret(op as i32, len as i32, self.mark, self.dot, a, b);
        if error != 0 {
            return Err(BadLocation(a as usize));
        }
        if (self.mark, self.dot) != (mark, dot) {
            self.mark = mark;
            self.dot = dot;
            self.changes.fire((dot, mark));
        }
        Ok(())
    }
    pub fn set_dot(&mut self, len: usize, dot: i32) -> Result<(), BadLocation> {
        self.change(CaretOperation::Set, len, dot, 0)
    }
    pub fn move_dot(&mut self, len: usize, dot: i32) -> Result<(), BadLocation> {
        self.change(CaretOperation::Move, len, dot, 0)
    }
    pub fn select(&mut self, len: usize, start: i32, end: i32) {
        let _ = self.change(CaretOperation::Select, len, start, end);
    }
}
pub struct JTextComponent {
    pub document: PlainDocument,
    pub caret: DefaultCaret,
    pub editable: bool,
    pub enabled: bool,
}
impl Default for JTextComponent {
    fn default() -> Self {
        Self {
            document: Default::default(),
            caret: Default::default(),
            editable: true,
            enabled: true,
        }
    }
}
impl JTextComponent {
    pub fn text(&self) -> &[u16] {
        self.document.text()
    }
    pub fn set_text(&mut self, text: &[u16]) {
        self.document.remove(0, self.text().len()).unwrap();
        self.document.insert(0, text).unwrap();
        self.caret
            .change(CaretOperation::Read, self.text().len(), 0, 0)
            .unwrap();
    }
    pub fn select(&mut self, start: i32, end: i32) {
        self.caret.select(self.text().len(), start, end)
    }
    pub fn select_all(&mut self) {
        self.select(0, self.text().len() as i32)
    }
    pub fn set_caret_position(&mut self, dot: i32) -> Result<(), BadLocation> {
        self.caret.set_dot(self.text().len(), dot)
    }
    pub fn move_caret_position(&mut self, dot: i32) -> Result<(), BadLocation> {
        self.caret.move_dot(self.text().len(), dot)
    }
    pub fn selection_start(&self) -> usize {
        self.caret.selection().start.min(self.text().len())
    }
    pub fn selection_end(&self) -> usize {
        self.caret.selection().end.min(self.text().len())
    }
    pub fn set_selection_start(&mut self, start: i32) {
        self.select(
            start,
            self.selection_end().max(start.max(0) as usize) as i32,
        )
    }
    pub fn set_selection_end(&mut self, end: i32) {
        self.select((self.selection_start() as i32).min(end), end)
    }
    pub fn selected_text(&self) -> Option<&[u16]> {
        let range = self.selection_start()..self.selection_end();
        if range.is_empty() {
            None
        } else {
            self.text().get(range)
        }
    }
    pub fn replace_selection(&mut self, replacement: &[u16]) -> Result<(), BadLocation> {
        let start = self.selection_start();
        self.document.remove(start, self.selection_end() - start)?;
        self.document.insert(start, replacement)?;
        self.set_caret_position((start + replacement.len()) as i32)
    }
    pub fn cut(&mut self) -> Option<Vec<u16>> {
        if !self.editable || !self.enabled {
            return None;
        }
        let data = self.selected_text()?.to_vec();
        self.replace_selection(&[]).ok()?;
        Some(data)
    }
    pub fn paste(&mut self, data: &[u16]) -> Result<(), BadLocation> {
        if self.editable && self.enabled {
            self.replace_selection(data)?;
        }
        Ok(())
    }
}
pub struct JTextArea {
    pub text: JTextComponent,
    pub rows: usize,
    pub columns: usize,
    pub line_wrap: bool,
    pub wrap_style_word: bool,
    pub tab_size: i32,
}
impl Default for JTextArea {
    fn default() -> Self {
        Self::new(&[], 0, 0)
    }
}
impl JTextArea {
    pub fn new(value: &[u16], rows: usize, columns: usize) -> Self {
        let mut text = JTextComponent::default();
        text.set_text(value);
        Self {
            text,
            rows,
            columns,
            line_wrap: false,
            wrap_style_word: false,
            tab_size: 8,
        }
    }
    pub fn line_count(&self) -> usize {
        self.text.document.line_starts().count()
    }
    pub fn line_of_offset(&self, offset: usize) -> Result<usize, BadLocation> {
        self.text.document.line_of_offset(offset)
    }
    pub fn line_start_offset(&self, index: usize) -> Result<usize, BadLocation> {
        Ok(self.text.document.line_bounds(index)?.start)
    }
    pub fn line_end_offset(&self, index: usize) -> Result<usize, BadLocation> {
        Ok(self.text.document.line_bounds(index)?.end)
    }
    pub fn insert(&mut self, text: &[u16], offset: usize) -> Result<(), BadLocation> {
        self.text.document.insert(offset, text)
    }
    pub fn append(&mut self, text: &[u16]) {
        self.insert(text, self.text.text().len()).unwrap()
    }
    pub fn replace_range(
        &mut self,
        text: &[u16],
        start: usize,
        end: usize,
    ) -> Result<(), BadLocation> {
        if start > end || end > self.text.text().len() {
            return Err(BadLocation(end));
        }
        self.text.document.remove(start, end - start)?;
        self.text.document.insert(start, text)
    }
}
pub struct JTextField {
    pub text: JTextComponent,
    pub columns: usize,
    pub horizontal_alignment: Alignment,
    pub visibility: DefaultBoundedRangeModel,
    pub action_command: Option<Vec<u16>>,
    pub actions: EventListenerList<Vec<u16>>,
}
impl Default for JTextField {
    fn default() -> Self {
        Self::new(&[], 0)
    }
}
impl JTextField {
    pub fn new(value: &[u16], columns: usize) -> Self {
        let mut text = JTextComponent::default();
        text.document.filter_newlines = true;
        text.set_text(value);
        Self {
            text,
            columns,
            horizontal_alignment: Alignment::Leading,
            visibility: Default::default(),
            action_command: None,
            actions: Default::default(),
        }
    }
    pub fn scroll_offset(&self) -> i32 {
        self.visibility.state().value
    }
    pub fn set_scroll_offset(&mut self, value: i32) {
        self.visibility.set_value(value)
    }
    pub fn post_action_event(&self) {
        self.actions.fire(
            self.action_command
                .clone()
                .unwrap_or_else(|| self.text.text().to_vec()),
        );
    }
}
pub struct JPasswordField {
    pub field: JTextField,
    pub echo_char: u16,
    pub cut_copy_allowed: bool,
}
impl JPasswordField {
    pub fn new(value: &[u16], columns: usize) -> Self {
        let mut field = JTextField::new(&[], columns);
        field.text.document.set_history_limit(Some(0));
        field.text.set_text(value);
        Self {
            field,
            echo_char: b'*' as u16,
            cut_copy_allowed: false,
        }
    }
    pub fn password(&self) -> Vec<u16> {
        self.field.text.text().to_vec()
    }
    pub fn echo_char_is_set(&self) -> bool {
        self.echo_char != 0
    }
    pub fn copy(&self) -> Option<Vec<u16>> {
        if !self.cut_copy_allowed {
            return None;
        }
        self.field.text.selected_text().map(<[u16]>::to_vec)
    }
    pub fn cut(&mut self) -> Option<Vec<u16>> {
        if self.cut_copy_allowed {
            self.field.text.cut()
        } else {
            None
        }
    }
}
