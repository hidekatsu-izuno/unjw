use super::{HTMLDocument, Node};
use crate::text::UndoableEdit;
use std::{cell::RefCell, ops::Range};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HtmlChange {
    pub index: usize,
    pub removed: usize,
    pub inserted: usize,
}
pub(super) struct HtmlEdit {
    at: usize,
    affects_base: bool,
    // Only the nodes currently outside the document are kept in history.
    saved: RefCell<(usize, Vec<Node>)>,
}
impl HtmlEdit {
    fn swap(&self, doc: &mut HTMLDocument) {
        let mut state = self.saved.borrow_mut();
        let removed = state.0;
        let nodes = std::mem::take(&mut state.1);
        let inserted = nodes.len();
        let old = doc
            .nodes
            .splice(self.at..self.at + removed, nodes)
            .collect();
        *state = (inserted, old);
        if self.affects_base {
            doc.refresh_base()
        }
        doc.changes.fire(HtmlChange {
            index: self.at,
            removed,
            inserted,
        });
    }
}
impl UndoableEdit<HTMLDocument> for HtmlEdit {
    fn undo(&self, doc: &mut HTMLDocument) {
        self.swap(doc)
    }
    fn redo(&self, doc: &mut HTMLDocument) {
        self.swap(doc)
    }
}
impl HTMLDocument {
    pub(super) fn splice(&mut self, range: Range<usize>, mut nodes: Vec<Node>) {
        let old = &self.nodes[range.clone()];
        let prefix = old.iter().zip(&nodes).take_while(|(a, b)| a == b).count();
        if old.len() == nodes.len() && prefix == old.len() {
            return;
        }
        let suffix = old[prefix..]
            .iter()
            .rev()
            .zip(nodes[prefix..].iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        let at = range.start + prefix;
        let inserted = nodes.len() - prefix - suffix;
        let affects_base = Self::contains_base(&old[prefix..old.len() - suffix])
            || Self::contains_base(&nodes[prefix..prefix + inserted]);
        let saved: Vec<_> = self
            .nodes
            .splice(
                at..range.end - suffix,
                nodes.drain(prefix..prefix + inserted),
            )
            .collect();
        let removed = saved.len();
        if affects_base {
            self.refresh_base()
        }
        self.history.add(HtmlEdit {
            affects_base,
            at,
            saved: RefCell::new((inserted, saved)),
        });
        self.changes.fire(HtmlChange {
            index: at,
            removed,
            inserted,
        })
    }
    pub fn undo(&mut self) -> bool {
        let mut history = std::mem::take(&mut self.history);
        let ok = history.undo(self);
        self.history = history;
        ok
    }
    pub fn redo(&mut self) -> bool {
        let mut history = std::mem::take(&mut self.history);
        let ok = history.redo(self);
        self.history = history;
        ok
    }
    pub fn set_history_limit(&mut self, n: Option<usize>) {
        self.history.set_limit(n)
    }
}
