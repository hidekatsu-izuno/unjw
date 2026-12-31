//! Handwritten models based on java/swing/src/main/java in this repository.
#![forbid(unsafe_code)]
pub mod action;
pub mod border;
mod button;
pub mod choice;
pub mod colorchooser;
pub mod controls;
pub mod desktop;
pub mod defaults;
pub mod event;
pub mod filechooser;
pub mod group_layout;
mod filter;
mod geometry;
mod intervals;
mod laf;
mod layout;
mod list;
pub mod menu;
pub mod managers;
pub mod panes;
pub mod plaf;
pub mod progress;
mod range;
mod selection;
pub mod size_sequence;
mod sort;
pub mod spinner;
pub mod spring;
mod table;
pub mod table_view;
pub mod text;
pub mod timer;
mod tree;
mod tree_selection;
pub mod tree_view;
pub mod undo;
pub mod utilities;
pub mod windows;
pub mod worker;
pub mod transfer;
pub use button::*;
pub use filter::*;
pub use geometry::*;
pub use intervals::*;
pub use laf::*;
pub use layout::*;
pub use list::*;
pub use range::*;
pub use selection::*;
pub use sort::*;
pub use table::*;
pub use text::*;
pub use tree::*;
pub use tree_selection::*;

use std::rc::Rc;
type Callback<E> = Rc<dyn Fn(&E)>;

#[derive(Clone)]
pub struct ListenerId(Rc<()>);

/// Swing dispatches a snapshot, most recently added listener first.
pub struct EventListenerList<E>(std::cell::RefCell<Vec<(ListenerId, Callback<E>)>>);
impl<E> Default for EventListenerList<E> {
    fn default() -> Self {
        Self(Default::default())
    }
}
impl<E> EventListenerList<E> {
    pub fn add(&self, callback: impl Fn(&E) + 'static) -> ListenerId {
        let id = ListenerId(Rc::new(()));
        self.0.borrow_mut().push((id.clone(), Rc::new(callback)));
        id
    }
    pub fn remove(&self, id: &ListenerId) {
        self.0
            .borrow_mut()
            .retain(|(x, _)| !Rc::ptr_eq(&id.0, &x.0));
    }
    pub fn fire(&self, event: E) {
        let snapshot = self.0.borrow().clone();
        for (_, f) in snapshot.iter().rev() {
            f(&event);
        }
    }
}
