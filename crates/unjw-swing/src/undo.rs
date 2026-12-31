//! javax.swing.undo. Edits own their target, so a single history can contain
//! unrelated documents, state snapshots and nested groups.
use crate::{EventListenerList, history_window};
use std::{cell::RefCell, collections::HashMap, hash::Hash, rc::Rc};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CannotUndoException;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CannotRedoException;
pub type Edit = Rc<RefCell<dyn UndoableEdit>>;
pub trait UndoableEdit {
    fn undo(&mut self) -> Result<(), CannotUndoException>;
    fn redo(&mut self) -> Result<(), CannotRedoException>;
    fn can_undo(&self) -> bool;
    fn can_redo(&self) -> bool;
    fn die(&mut self);
    fn is_significant(&self) -> bool {
        true
    }
    fn add_edit(&mut self, _: &Edit) -> bool {
        false
    }
    fn replace_edit(&mut self, _: &Edit) -> bool {
        false
    }
    fn presentation_name(&self) -> &str {
        ""
    }
    fn undo_presentation_name(&self) -> String {
        label("Undo", self.presentation_name())
    }
    fn redo_presentation_name(&self) -> String {
        label("Redo", self.presentation_name())
    }
}
fn label(verb: &str, name: &str) -> String {
    if name.is_empty() {
        verb.into()
    } else {
        format!("{verb} {name}")
    }
}
#[derive(Debug, Clone)]
pub struct AbstractUndoableEdit {
    alive: bool,
    has_been_done: bool,
    pub name: String,
    pub significant: bool,
}
impl Default for AbstractUndoableEdit {
    fn default() -> Self {
        Self {
            alive: true,
            has_been_done: true,
            name: String::new(),
            significant: true,
        }
    }
}
impl UndoableEdit for AbstractUndoableEdit {
    fn can_undo(&self) -> bool {
        self.alive && self.has_been_done
    }
    fn can_redo(&self) -> bool {
        self.alive && !self.has_been_done
    }
    fn undo(&mut self) -> Result<(), CannotUndoException> {
        if !self.can_undo() {
            return Err(CannotUndoException);
        }
        self.has_been_done = false;
        Ok(())
    }
    fn redo(&mut self) -> Result<(), CannotRedoException> {
        if !self.can_redo() {
            return Err(CannotRedoException);
        }
        self.has_been_done = true;
        Ok(())
    }
    fn die(&mut self) {
        self.alive = false
    }
    fn presentation_name(&self) -> &str {
        &self.name
    }
    fn is_significant(&self) -> bool {
        self.significant
    }
}
pub struct CompoundEdit {
    state: AbstractUndoableEdit,
    edits: Vec<Edit>,
    in_progress: bool,
}
impl Default for CompoundEdit {
    fn default() -> Self {
        Self {
            state: Default::default(),
            edits: vec![],
            in_progress: true,
        }
    }
}
impl CompoundEdit {
    pub fn end(&mut self) {
        self.in_progress = false
    }
    pub fn is_in_progress(&self) -> bool {
        self.in_progress
    }
    pub fn last_edit(&self) -> Option<&Edit> {
        self.edits.last()
    }
    pub fn edits(&self) -> &[Edit] {
        &self.edits
    }
    fn refresh_name(&mut self) {
        self.state.name = self
            .edits
            .last()
            .map(|e| e.borrow().presentation_name().to_owned())
            .unwrap_or_default();
    }
}
impl UndoableEdit for CompoundEdit {
    fn can_undo(&self) -> bool {
        !self.in_progress && self.state.can_undo()
    }
    fn can_redo(&self) -> bool {
        !self.in_progress && self.state.can_redo()
    }
    fn undo(&mut self) -> Result<(), CannotUndoException> {
        if !self.can_undo() {
            return Err(CannotUndoException);
        }
        self.state.undo()?;
        for edit in self.edits.iter().rev() {
            edit.borrow_mut().undo()?;
        }
        Ok(())
    }
    fn redo(&mut self) -> Result<(), CannotRedoException> {
        if !self.can_redo() {
            return Err(CannotRedoException);
        }
        self.state.redo()?;
        for edit in &self.edits {
            edit.borrow_mut().redo()?;
        }
        Ok(())
    }
    fn die(&mut self) {
        for edit in self.edits.iter().rev() {
            edit.borrow_mut().die();
        }
        self.state.die();
    }
    fn is_significant(&self) -> bool {
        self.edits.iter().any(|e| e.borrow().is_significant())
    }
    fn add_edit(&mut self, edit: &Edit) -> bool {
        if !self.in_progress {
            return false;
        }
        if let Some(last) = self.edits.last() {
            if last.borrow_mut().add_edit(edit) {
                self.refresh_name();
                return true;
            }
            if edit.borrow_mut().replace_edit(last) {
                self.edits.pop();
            }
        }
        self.edits.push(edit.clone());
        self.refresh_name();
        true
    }
    fn presentation_name(&self) -> &str {
        self.state.presentation_name()
    }
    fn undo_presentation_name(&self) -> String {
        self.last_edit()
            .map_or_else(|| "Undo".into(), |e| e.borrow().undo_presentation_name())
    }
    fn redo_presentation_name(&self) -> String {
        self.last_edit()
            .map_or_else(|| "Redo".into(), |e| e.borrow().redo_presentation_name())
    }
}
pub struct UndoManager {
    group: CompoundEdit,
    index_of_next_add: usize,
    limit: i32,
}
impl Default for UndoManager {
    fn default() -> Self {
        Self {
            group: Default::default(),
            index_of_next_add: 0,
            limit: 100,
        }
    }
}
impl UndoManager {
    pub fn limit(&self) -> i32 {
        self.limit
    }
    pub fn set_limit(&mut self, n: i32) -> bool {
        if !self.group.in_progress {
            return false;
        }
        self.limit = n;
        self.trim_for_limit();
        true
    }
    pub fn discard_all_edits(&mut self) {
        for e in self.group.edits.drain(..) {
            e.borrow_mut().die();
        }
        self.index_of_next_add = 0;
        self.group.refresh_name();
    }
    fn trim_edits(&mut self, start: usize, end: usize) {
        for edit in self.group.edits.drain(start..end).rev() {
            edit.borrow_mut().die();
        }
        if self.index_of_next_add > start {
            self.index_of_next_add = self
                .index_of_next_add
                .saturating_sub(end - start)
                .max(start);
        }
        self.group.refresh_name();
    }
    fn trim_for_limit(&mut self) {
        let len = self.group.edits.len();
        let (start, end) = history_window(len as i32, self.index_of_next_add as i32, self.limit);
        self.trim_edits(end as usize, len);
        self.trim_edits(0, start as usize);
    }
    pub fn end(&mut self) {
        self.group.end();
        self.trim_edits(self.index_of_next_add, self.group.edits.len());
    }
    fn undo_index(&self) -> Option<usize> {
        self.group.edits[..self.index_of_next_add]
            .iter()
            .rposition(|e| e.borrow().is_significant())
    }
    fn redo_index(&self) -> Option<usize> {
        self.group.edits[self.index_of_next_add..]
            .iter()
            .position(|e| e.borrow().is_significant())
            .map(|i| i + self.index_of_next_add)
    }
    pub fn edit_to_be_undone(&self) -> Option<&Edit> {
        self.group.edits.get(self.undo_index()?)
    }
    pub fn edit_to_be_redone(&self) -> Option<&Edit> {
        self.group.edits.get(self.redo_index()?)
    }
    pub fn can_undo_or_redo(&self) -> bool {
        if self.index_of_next_add == self.group.edits.len() {
            self.can_undo()
        } else {
            self.can_redo()
        }
    }
    pub fn undo_or_redo(&mut self) -> Result<(), UndoError> {
        if self.index_of_next_add == self.group.edits.len() {
            self.undo().map_err(UndoError::Undo)
        } else {
            self.redo().map_err(UndoError::Redo)
        }
    }
    pub fn undo_or_redo_presentation_name(&self) -> String {
        if self.index_of_next_add == self.group.edits.len() {
            self.undo_presentation_name()
        } else {
            self.redo_presentation_name()
        }
    }
    pub fn undoable_edit_happened(&mut self, edit: &Edit) {
        self.add_edit(edit);
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum UndoError {
    Undo(CannotUndoException),
    Redo(CannotRedoException),
}
impl UndoableEdit for UndoManager {
    fn can_undo(&self) -> bool {
        if self.group.in_progress {
            self.edit_to_be_undone()
                .is_some_and(|e| e.borrow().can_undo())
        } else {
            self.group.can_undo()
        }
    }
    fn can_redo(&self) -> bool {
        if self.group.in_progress {
            self.edit_to_be_redone()
                .is_some_and(|e| e.borrow().can_redo())
        } else {
            self.group.can_redo()
        }
    }
    fn undo(&mut self) -> Result<(), CannotUndoException> {
        if !self.group.in_progress {
            return self.group.undo();
        }
        let target = self.undo_index().ok_or(CannotUndoException)?;
        while self.index_of_next_add > target {
            self.index_of_next_add -= 1;
            self.group.edits[self.index_of_next_add]
                .borrow_mut()
                .undo()?;
        }
        Ok(())
    }
    fn redo(&mut self) -> Result<(), CannotRedoException> {
        if !self.group.in_progress {
            return self.group.redo();
        }
        let target = self.redo_index().ok_or(CannotRedoException)?;
        while self.index_of_next_add <= target {
            let i = self.index_of_next_add;
            self.index_of_next_add += 1;
            self.group.edits[i].borrow_mut().redo()?;
        }
        Ok(())
    }
    fn add_edit(&mut self, edit: &Edit) -> bool {
        if !self.group.in_progress {
            return false;
        }
        self.trim_edits(self.index_of_next_add, self.group.edits.len());
        let accepted = self.group.add_edit(edit);
        self.index_of_next_add = self.group.edits.len();
        self.trim_for_limit();
        accepted
    }
    fn die(&mut self) {
        self.group.die()
    }
    fn is_significant(&self) -> bool {
        self.group.is_significant()
    }
    fn presentation_name(&self) -> &str {
        self.group.presentation_name()
    }
    fn undo_presentation_name(&self) -> String {
        if !self.group.in_progress {
            return self.group.undo_presentation_name();
        }
        self.edit_to_be_undone()
            .filter(|e| e.borrow().can_undo())
            .map_or_else(|| "Undo".into(), |e| e.borrow().undo_presentation_name())
    }
    fn redo_presentation_name(&self) -> String {
        if !self.group.in_progress {
            return self.group.redo_presentation_name();
        }
        self.edit_to_be_redone()
            .filter(|e| e.borrow().can_redo())
            .map_or_else(|| "Redo".into(), |e| e.borrow().redo_presentation_name())
    }
}
pub trait StateEditable {
    type Key: Eq + Hash;
    type Value: PartialEq;
    fn store_state(&self) -> HashMap<Self::Key, Self::Value>;
    fn restore_state(&mut self, state: &HashMap<Self::Key, Self::Value>);
}
pub struct StateEdit<T: StateEditable> {
    object: Rc<RefCell<T>>,
    pre_state: HashMap<T::Key, T::Value>,
    post_state: HashMap<T::Key, T::Value>,
    state: AbstractUndoableEdit,
}
impl<T: StateEditable> StateEdit<T> {
    pub fn new(object: Rc<RefCell<T>>, name: String) -> Self {
        let pre_state = object.borrow().store_state();
        let mut state = AbstractUndoableEdit::default();
        state.name = name;
        Self {
            object,
            pre_state,
            post_state: HashMap::new(),
            state,
        }
    }
    pub fn end(&mut self) {
        self.post_state = self.object.borrow().store_state();
        self.pre_state.retain(|k, v| {
            if self.post_state.get(k) == Some(v) {
                self.post_state.remove(k);
                false
            } else {
                true
            }
        });
    }
}
impl<T: StateEditable> UndoableEdit for StateEdit<T> {
    fn undo(&mut self) -> Result<(), CannotUndoException> {
        self.state.undo()?;
        self.object.borrow_mut().restore_state(&self.pre_state);
        Ok(())
    }
    fn redo(&mut self) -> Result<(), CannotRedoException> {
        self.state.redo()?;
        self.object.borrow_mut().restore_state(&self.post_state);
        Ok(())
    }
    fn can_undo(&self) -> bool {
        self.state.can_undo()
    }
    fn can_redo(&self) -> bool {
        self.state.can_redo()
    }
    fn die(&mut self) {
        self.state.die()
    }
    fn presentation_name(&self) -> &str {
        self.state.presentation_name()
    }
}
#[derive(Default)]
pub struct UndoableEditSupport {
    pub listeners: EventListenerList<Edit>,
    update_level: usize,
    compound: Option<CompoundEdit>,
}
impl UndoableEditSupport {
    pub fn update_level(&self) -> usize {
        self.update_level
    }
    pub fn post_edit(&mut self, edit: Edit) {
        if let Some(group) = &mut self.compound {
            group.add_edit(&edit);
        } else {
            self.listeners.fire(edit);
        }
    }
    pub fn begin_update(&mut self) {
        if self.update_level == 0 {
            self.compound = Some(CompoundEdit::default());
        }
        self.update_level += 1;
    }
    pub fn end_update(&mut self) -> bool {
        if self.update_level == 0 {
            return false;
        }
        self.update_level -= 1;
        if self.update_level == 0 {
            let mut edit = self.compound.take().unwrap();
            edit.end();
            self.listeners.fire(Rc::new(RefCell::new(edit)));
        }
        true
    }
}
