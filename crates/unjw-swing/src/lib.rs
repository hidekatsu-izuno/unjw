//! Handwritten port of this project’s former java/swing/src/main/java tree.
#![forbid(unsafe_code)]
pub mod accessible;
pub mod action;
pub mod api;
pub mod assets;
pub mod bindings;
pub mod border;
pub mod bundle_aliases;
mod button;
pub mod cells;
pub mod choice;
pub mod colorchooser;
pub mod controls;
pub mod defaults;
pub mod desktop;
pub mod dispatch;
pub mod event;
pub mod filechooser;
mod filter;
mod geometry;
pub mod graphics;
pub mod group_layout;
pub mod internal;
mod intervals;
mod laf;
pub mod layer;
mod layout;
mod list;
pub mod managers;
pub mod menu;
pub mod menu_layout;
pub mod panes;
pub mod plaf;
pub mod printing;
pub mod progress;
mod range;
pub mod scrollbar_ui;
mod selection;
pub mod size_sequence;
pub mod slider_ui;
mod sort;
pub mod spinner;
pub mod spring;
mod table;
pub mod table_view;
pub mod text;
pub mod timer;
pub mod transfer;
mod tree;
mod tree_selection;
pub mod tree_view;
pub mod undo;
pub mod utilities;
pub mod windows;
pub mod worker;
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
    /// java.beans.PropertyChangeSupport uses registration order.
    pub(crate) fn fire_property(&self, event: E) {
        let snapshot = self.0.borrow().clone();
        for (_, f) in snapshot {
            f(&event)
        }
    }
    pub fn fire(&self, event: E) {
        let snapshot = self.0.borrow().clone();
        for (_, f) in snapshot.iter().rev() {
            f(&event);
        }
    }
}
