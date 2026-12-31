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
use std::{cell::Cell, rc::Rc};
#[derive(Default)]
struct CaretState {
    blink_hidden: Cell<bool>,
    dot: Cell<i32>,
    mark: Cell<i32>,
    policy: Cell<UpdatePolicy>,
    off_dispatch_thread: Cell<bool>,
    changes: Rc<EventListenerList<(i32, i32)>>,
}
impl CaretState {
    fn update(&self, mark: i32, dot: i32) {
        let old = (self.mark.replace(mark), self.dot.replace(dot));
        if old != (mark, dot) {
            self.blink_hidden.set(false);
            self.changes.fire((dot, mark))
        }
    }
    fn document_changed(&self, event: super::DocumentEvent, len: usize, replay: bool) {
        use super::DocumentEvent::*;
        let (mark, dot) = (self.mark.get(), self.dot.get());
        if self.policy.get() == UpdatePolicy::NeverUpdate
            || (self.policy.get() == UpdatePolicy::UpdateWhenOnEdt
                && self.off_dispatch_thread.get())
        {
            if matches!(event, Remove(..)) {
                self.mark.set(mark.min(len as i32));
                self.dot.set(dot.min(len as i32));
            }
            return;
        }
        let shift = |p: i32| {
            let p = p as usize;
            (match event {
                Insert(i, n) if replay => i + n,
                Remove(i, _) if replay => i,
                Insert(i, n) if p >= i => p + n,
                Remove(i, n) if p >= i => i + (p - i).saturating_sub(n),
                _ => p,
            })
            .min(len) as i32
        };
        self.update(shift(mark), shift(dot))
    }
}
pub struct DefaultCaret {
    state: Rc<CaretState>,
    pub visible: bool,
    pub selection_visible: bool,
    pub blink_rate: u32,
    pub changes: Rc<EventListenerList<(i32, i32)>>,
}
impl Default for DefaultCaret {
    fn default() -> Self {
        let state = Rc::new(CaretState::default());
        Self {
            changes: state.changes.clone(),
            state,
            visible: false,
            selection_visible: false,
            blink_rate: 0,
        }
    }
}
impl DefaultCaret {
    pub fn is_active(&self) -> bool {
        self.visible
    }
    pub fn is_visible(&self) -> bool {
        self.visible && !self.state.blink_hidden.get()
    }
    pub fn focus_gained(&mut self) {
        self.set_visible(true);
        self.set_selection_visible(true);
    }
    pub fn focus_lost(&mut self, activation_or_root: bool, temporary: bool, owns_selection: bool) {
        self.set_visible(false);
        self.set_selection_visible(activation_or_root && (temporary || owns_selection));
    }
    /// The host timer posts one tick per coalesced Swing timer event.
    pub fn blink(&self, editable: bool) -> bool {
        if !self.is_active() || !editable || self.blink_rate == 0 {
            return false;
        }
        self.state.blink_hidden.set(!self.state.blink_hidden.get());
        true
    }
    pub fn paint_bounds(
        &self,
        component: &crate::controls::JComponent,
        mut cursor: crate::Rectangle,
    ) -> crate::Rectangle {
        let ratio = component
            .client_property::<f32>("caretAspectRatio")
            .copied()
            .or_else(|| {
                component
                    .client_property::<f64>("caretAspectRatio")
                    .map(|r| *r as f32)
            });
        cursor.width = if let Some(r) = ratio.filter(|&r| r > -1.0) {
            ((cursor.height as f32 * r) as i32).wrapping_add(1)
        } else {
            component
                .client_property::<i32>("caretWidth")
                .copied()
                .filter(|&w| w >= 0)
                .unwrap_or(1)
        };
        cursor.x -= cursor.width >> 1;
        cursor
    }

    fn attach(&self, doc: &PlainDocument) -> crate::ListenerId {
        self.attach_updates(&doc.content.caret_updates)
    }
    pub(super) fn attach_updates(
        &self,
        updates: &EventListenerList<(super::DocumentEvent, usize, bool)>,
    ) -> crate::ListenerId {
        let weak = Rc::downgrade(&self.state);
        updates.add(move |&(event, len, replay)| {
            if let Some(state) = weak.upgrade() {
                state.document_changed(event, len, replay)
            }
        })
    }
    pub fn update_policy(&self) -> UpdatePolicy {
        self.state.policy.get()
    }
    pub fn set_update_policy(&self, policy: UpdatePolicy) {
        self.state.policy.set(policy)
    }
    pub fn dot(&self) -> i32 {
        self.state.dot.get()
    }
    pub fn mark(&self) -> i32 {
        self.state.mark.get()
    }
    pub fn selection(&self) -> Range<usize> {
        self.dot().min(self.mark()) as usize..self.dot().max(self.mark()) as usize
    }
    fn change(
        &mut self,
        op: CaretOperation,
        len: usize,
        a: i32,
        b: i32,
    ) -> Result<(), BadLocation> {
        let (mark, dot, _, _, error) =
            update_caret(op as i32, len as i32, self.mark(), self.dot(), a, b);
        if error != 0 {
            return Err(BadLocation(a as usize));
        }
        self.state.update(mark, dot);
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
    caret_listener: crate::ListenerId,
    pub navigation_filter: Option<std::rc::Rc<dyn NavigationFilter>>,
    focused: bool,
    pub highlighter: super::view::DefaultHighlighter,
    pub component: crate::controls::JComponent,
    pub document: PlainDocument,
    pub caret: DefaultCaret,
    pub editable: bool,
    pub enabled: bool,
}
impl Default for JTextComponent {
    fn default() -> Self {
        let document = PlainDocument::default();
        let caret = DefaultCaret::default();
        let caret_listener = caret.attach(&document);
        Self {
            caret_listener,
            navigation_filter: None,
            focused: false,
            highlighter: Default::default(),
            document,
            component: Default::default(),
            caret,
            editable: true,
            enabled: true,
        }
    }
}
impl JTextComponent {
    pub fn is_focus_owner(&self) -> bool {
        self.focused
    }
    fn update_focus(&mut self) {
        if self.enabled {
            self.caret.focus_gained()
        } else {
            self.caret.focus_lost(false, false, false)
        }
        self.component.repaint();
    }
    pub fn focus_gained(&mut self) {
        self.focused = true;
        self.update_focus()
    }
    pub fn focus_lost(&mut self, activation_or_root: bool, temporary: bool, owns_selection: bool) {
        self.focused = false;
        self.caret
            .focus_lost(activation_or_root, temporary, owns_selection);
        self.component.repaint()
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        if self.enabled != enabled {
            self.enabled = enabled;
            self.component.set_enabled(enabled);
            if self.focused {
                self.update_focus()
            }
        }
    }
    pub fn set_editable(&mut self, editable: bool) {
        let old = std::mem::replace(&mut self.editable, editable);
        if old != editable {
            self.component
                .changed("editable", Some(old), Some(editable));
            if self.focused {
                self.update_focus()
            } else {
                self.component.repaint()
            }
        }
    }
    pub fn blink(&self) {
        if self.caret.blink(self.editable) {
            self.component.repaint()
        }
    }
    pub fn add_highlight(
        &mut self,
        range: Range<usize>,
        color: Option<u32>,
    ) -> Result<usize, BadLocation> {
        use super::document::Document;
        if range.end > self.text().len() {
            return Err(BadLocation(range.end));
        }
        let id = self.highlighter.add_highlight(
            self.document.create_position(range.start),
            self.document.create_position(range.end),
            color,
        )?;
        self.component.repaint();
        Ok(id)
    }

    pub fn set_document(&mut self, document: PlainDocument) -> PlainDocument {
        self.document
            .content
            .caret_updates
            .remove(&self.caret_listener);
        self.highlighter.remove_all_highlights();
        self.caret_listener = self.caret.attach(&document);
        let old = std::mem::replace(&mut self.document, document);
        self.caret.state.update(0, 0);
        self.component.revalidate();
        self.component.repaint();
        old
    }
    pub fn set_caret(&mut self, caret: DefaultCaret) -> DefaultCaret {
        self.document
            .content
            .caret_updates
            .remove(&self.caret_listener);
        self.caret_listener = caret.attach(&self.document);
        let mut old = std::mem::replace(&mut self.caret, caret);
        old.set_visible(false);
        if self.focused && self.enabled {
            self.caret.focus_gained()
        }
        self.caret.state.update(0, 0);
        self.component.repaint();
        old
    }

    pub fn edit_document<R>(
        &mut self,
        on_dispatch_thread: bool,
        edit: impl FnOnce(&mut PlainDocument) -> R,
    ) -> R {
        let flag = &self.caret.state.off_dispatch_thread;
        struct Restore<'a>(&'a Cell<bool>, bool);
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                self.0.set(self.1)
            }
        }
        let _restore = Restore(flag, flag.replace(!on_dispatch_thread));
        edit(&mut self.document)
    }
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
        let len = self.text().len() as i32;
        let start = start.clamp(0, len);
        let end = end.clamp(start, len);
        if self.navigation_filter.is_some() {
            if self.set_caret_position(start).is_ok() {
                let _ = self.move_caret_position(end);
            }
        } else {
            self.caret.select(len as usize, start, end)
        }
    }
    pub fn select_all(&mut self) {
        self.select(0, self.text().len() as i32)
    }
    pub fn set_caret_position(&mut self, dot: i32) -> Result<(), BadLocation> {
        let len = self.text().len();
        if dot < 0 || dot as usize > len {
            return Err(BadLocation(dot as usize));
        }
        if let Some(filter) = &self.navigation_filter {
            filter.set_dot(&mut self.caret, len, dot)
        } else {
            self.caret.set_dot(len, dot)
        }
    }
    pub fn move_caret_position(&mut self, dot: i32) -> Result<(), BadLocation> {
        let len = self.text().len();
        if dot < 0 || dot as usize > len {
            return Err(BadLocation(dot as usize));
        }
        if let Some(filter) = &self.navigation_filter {
            filter.move_dot(&mut self.caret, len, dot)
        } else {
            self.caret.move_dot(len, dot)
        }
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
    explicit_tab_size: Option<i32>,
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
            explicit_tab_size: None,
        }
    }
    pub fn set_tab_size(&mut self, size: i32) {
        self.explicit_tab_size = Some(size);
        self.text.document.tab_size = Some(size);
        self.tab_size = size;
        self.text.component.revalidate();
        self.text.component.repaint();
    }
    pub fn set_document(&mut self, mut doc: PlainDocument) -> PlainDocument {
        if let Some(size) = self.explicit_tab_size {
            doc.tab_size = Some(size)
        }
        self.tab_size = doc.tab_size.unwrap_or(8);
        self.text.set_document(doc)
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
    pub actions: Rc<EventListenerList<Vec<u16>>>,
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
    pub fn set_document(&mut self, mut doc: PlainDocument) -> PlainDocument {
        doc.filter_newlines = true;
        self.text.set_document(doc)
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

use crate::action::KeyStroke;
use std::collections::HashMap;
pub struct Keymap<A> {
    pub name: Option<String>,
    pub parent: Option<Rc<Self>>,
    pub default_action: Option<Rc<A>>,
    bindings: HashMap<KeyStroke, Rc<A>>,
}
impl<A> Keymap<A> {
    pub fn new(name: Option<String>, parent: Option<Rc<Self>>) -> Self {
        Self {
            name,
            parent,
            default_action: None,
            bindings: HashMap::new(),
        }
    }
    pub fn default_action(&self) -> Option<Rc<A>> {
        self.default_action
            .clone()
            .or_else(|| self.parent.as_ref()?.default_action())
    }
    pub fn action(&self, key: &KeyStroke) -> Option<Rc<A>> {
        self.bindings
            .get(key)
            .cloned()
            .or_else(|| self.parent.as_ref()?.action(key))
    }
    pub fn is_locally_defined(&self, key: &KeyStroke) -> bool {
        self.bindings.contains_key(key)
    }
    pub fn add_action_for_key_stroke(&mut self, key: KeyStroke, action: Rc<A>) {
        self.bindings.insert(key, action);
    }
    pub fn remove_key_stroke_binding(&mut self, key: &KeyStroke) {
        self.bindings.remove(key);
    }
    pub fn remove_bindings(&mut self) {
        self.bindings.clear()
    }
    pub fn bound_key_strokes(&self) -> impl Iterator<Item = &KeyStroke> {
        self.bindings.keys()
    }
    pub fn bound_actions(&self) -> impl Iterator<Item = &Rc<A>> {
        self.bindings.values()
    }
    pub fn key_strokes_for_action(&self, action: &Rc<A>) -> Vec<KeyStroke> {
        let mut keys: Vec<_> = self
            .bindings
            .iter()
            .filter(|(_, a)| Rc::ptr_eq(a, action))
            .map(|(key, _)| key.clone())
            .collect();
        if let Some(p) = &self.parent {
            let mut from_parent = p.key_strokes_for_action(action);
            let count = from_parent.len();
            from_parent.retain(|k| !self.is_locally_defined(k));
            if from_parent.len() < count {
                from_parent.reverse()
            }
            keys.extend(from_parent)
        }
        keys
    }
}
pub trait Caret {
    fn dot(&self) -> i32;
    fn mark(&self) -> i32;
    fn set_dot(&mut self, len: usize, dot: i32) -> Result<(), BadLocation>;
    fn move_dot(&mut self, len: usize, dot: i32) -> Result<(), BadLocation>;
    fn set_visible(&mut self, visible: bool);
    fn set_selection_visible(&mut self, visible: bool);
    fn set_blink_rate(&mut self, rate: u32);
}
impl Caret for DefaultCaret {
    fn dot(&self) -> i32 {
        self.dot()
    }
    fn mark(&self) -> i32 {
        self.mark()
    }
    fn set_dot(&mut self, len: usize, dot: i32) -> Result<(), BadLocation> {
        DefaultCaret::set_dot(self, len, dot)
    }
    fn move_dot(&mut self, len: usize, dot: i32) -> Result<(), BadLocation> {
        DefaultCaret::move_dot(self, len, dot)
    }
    fn set_visible(&mut self, visible: bool) {
        self.state.blink_hidden.set(false);
        self.visible = visible
    }
    fn set_selection_visible(&mut self, visible: bool) {
        self.selection_visible = visible
    }
    fn set_blink_rate(&mut self, rate: u32) {
        if rate == 0 {
            self.state.blink_hidden.set(false)
        }
        self.blink_rate = rate
    }
}
pub trait NavigationFilter {
    fn set_dot(&self, bypass: &mut dyn Caret, len: usize, dot: i32) -> Result<(), BadLocation> {
        bypass.set_dot(len, dot)
    }
    fn move_dot(&self, bypass: &mut dyn Caret, len: usize, dot: i32) -> Result<(), BadLocation> {
        bypass.move_dot(len, dot)
    }
    fn next_visual_position(
        &self,
        position: i32,
        bias: crate::plaf::Bias,
        direction: i32,
        ui: &dyn Fn(i32, crate::plaf::Bias, i32) -> Option<(i32, crate::plaf::Bias)>,
    ) -> Option<(i32, crate::plaf::Bias)> {
        ui(position, bias, direction)
    }
}

/// Segment borrows its array in Rust. Only scratch arrays used for noncontiguous
/// document reads need to be pooled.
#[derive(Default)]
pub struct SegmentCache {
    arrays: std::cell::RefCell<Vec<Vec<u16>>>,
}
impl SegmentCache {
    pub fn with_segment<R>(
        &self,
        read: impl FnOnce(&mut Vec<u16>),
        visit: impl FnOnce(&mut Segment<'_>) -> R,
    ) -> R {
        let mut array = self.arrays.borrow_mut().pop().unwrap_or_default();
        read(&mut array);
        let result = visit(&mut Segment::new(&array, 0, array.len()).unwrap());
        array.clear();
        self.arrays.borrow_mut().push(array);
        result
    }
}
