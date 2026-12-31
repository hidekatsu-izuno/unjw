//! Handwritten models based on java/swing/src/main/java in this repository.
#![forbid(unsafe_code)]
mod button;
mod geometry;
mod intervals;
mod laf;
mod layout;
mod list;
mod range;
mod selection;
mod table;
mod text;
mod tree;
pub use button::*;
pub use geometry::*;
pub use intervals::*;
pub use laf::*;
pub use layout::*;
pub use list::*;
pub use range::*;
pub use selection::*;
pub use table::*;
pub use text::*;
pub use tree::*;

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
