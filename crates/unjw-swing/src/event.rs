//! javax.swing.event. Sources and payloads can be shared handles (e.g. Rc)
//! when a listener needs to retain the identity of a mutable Java object.
pub use crate::EventListenerList;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum AncestorKind {
    Added = 1,
    Removed = 2,
    Moved = 3,
}
#[derive(Debug, Clone)]
pub struct AncestorEvent<S, C> {
    pub component: S,
    pub kind: AncestorKind,
    pub ancestor: C,
    pub ancestor_parent: Option<C>,
}
#[derive(Debug, Clone)]
pub struct CaretEvent<S> {
    pub source: S,
    pub dot: i32,
    pub mark: i32,
}
#[derive(Debug, Clone)]
pub struct ChangeEvent<S> {
    pub source: S,
}
#[derive(Debug, Clone)]
pub struct MenuEvent<S> {
    pub source: S,
}
#[derive(Debug, Clone)]
pub struct PopupMenuEvent<S> {
    pub source: S,
}
#[derive(Debug, Clone)]
pub struct UndoableEditEvent<S, E> {
    pub source: S,
    pub edit: E,
}
#[derive(Debug, Clone)]
pub struct MenuKeyEvent<K, P, M> {
    pub key_event: K,
    pub path: Rc<[P]>,
    pub manager: M,
}
#[derive(Debug, Clone)]
pub struct MenuDragMouseEvent<K, P, M> {
    pub mouse_event: K,
    pub path: Rc<[P]>,
    pub manager: M,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentEventType {
    Insert,
    Remove,
    Change,
}
#[derive(Debug, Clone)]
pub struct ElementChange<E> {
    pub element: E,
    pub index: usize,
    pub children_removed: Vec<E>,
    pub children_added: Vec<E>,
}
#[derive(Debug, Clone)]
pub struct DocumentEvent<D, E> {
    pub document: D,
    pub offset: usize,
    pub length: usize,
    pub kind: DocumentEventType,
    pub changes: Vec<ElementChange<E>>,
}
impl<D, E: PartialEq> DocumentEvent<D, E> {
    pub fn get_change(&self, element: &E) -> Option<&ElementChange<E>> {
        self.changes.iter().find(|c| &c.element == element)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HyperlinkEventType {
    Entered,
    Exited,
    Activated,
}
#[derive(Debug, Clone)]
pub struct HyperlinkEvent<S, U, E, I> {
    pub source: S,
    pub kind: HyperlinkEventType,
    pub url: Option<U>,
    pub description: Option<String>,
    pub source_element: Option<E>,
    pub input_event: Option<I>,
}
#[derive(Debug, Clone)]
pub struct InternalFrameEvent<F> {
    pub source: F,
    pub id: i32,
}
impl<F> InternalFrameEvent<F> {
    pub const FIRST: i32 = 25549;
    pub const LAST: i32 = 25555;
    pub fn param_string(&self) -> &'static str {
        match self.id {
            25549 => "INTERNAL_FRAME_OPENED",
            25550 => "INTERNAL_FRAME_CLOSING",
            25551 => "INTERNAL_FRAME_CLOSED",
            25552 => "INTERNAL_FRAME_ICONIFIED",
            25553 => "INTERNAL_FRAME_DEICONIFIED",
            25554 => "INTERNAL_FRAME_ACTIVATED",
            25555 => "INTERNAL_FRAME_DEACTIVATED",
            _ => "unknown type",
        }
    }
}
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListDataKind {
    ContentsChanged = 0,
    IntervalAdded = 1,
    IntervalRemoved = 2,
}
#[derive(Debug, Clone)]
pub struct ListDataEvent<S> {
    pub source: S,
    pub kind: ListDataKind,
    pub index0: i32,
    pub index1: i32,
}
impl<S> ListDataEvent<S> {
    pub fn new(source: S, kind: ListDataKind, a: i32, b: i32) -> Self {
        Self {
            source,
            kind,
            index0: a.min(b),
            index1: a.max(b),
        }
    }
}
#[derive(Debug, Clone)]
pub struct ListSelectionEvent<S> {
    pub source: S,
    pub first_index: i32,
    pub last_index: i32,
    pub value_is_adjusting: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowSorterEventType {
    SortOrderChanged,
    Sorted,
}
#[derive(Debug, Clone)]
pub struct RowSorterEvent<S> {
    pub source: S,
    pub kind: RowSorterEventType,
    pub previous_view_to_model: Vec<i32>,
}
impl<S> RowSorterEvent<S> {
    pub fn previous_row_count(&self) -> usize {
        self.previous_view_to_model.len()
    }
    pub fn convert_previous_row_index_to_model(&self, index: i32) -> i32 {
        self.previous_view_to_model
            .get(index as usize)
            .copied()
            .unwrap_or(-1)
    }
}
#[derive(Debug, Clone)]
pub struct TableColumnModelEvent<S> {
    pub source: S,
    pub from_index: i32,
    pub to_index: i32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum TableChangeKind {
    Insert = 1,
    Update = 0,
    Delete = -1,
}
#[derive(Debug, Clone)]
pub struct TableModelEvent<S> {
    pub source: S,
    pub first_row: i32,
    pub last_row: i32,
    pub column: i32,
    pub kind: TableChangeKind,
}
impl<S> TableModelEvent<S> {
    pub const ALL_COLUMNS: i32 = -1;
    pub const HEADER_ROW: i32 = -1;
    pub fn new(source: S) -> Self {
        Self {
            source,
            first_row: 0,
            last_row: i32::MAX,
            column: -1,
            kind: TableChangeKind::Update,
        }
    }
    pub fn rows(source: S, first_row: i32, last_row: i32, kind: TableChangeKind) -> Self {
        Self {
            first_row,
            last_row,
            kind,
            ..Self::new(source)
        }
    }
    pub fn cell(source: S, row: i32, column: i32) -> Self {
        Self {
            first_row: row,
            last_row: row,
            column,
            ..Self::new(source)
        }
    }
}
#[derive(Debug, Clone)]
pub struct TreeExpansionEvent<S, P> {
    pub source: S,
    pub path: P,
}
#[derive(Debug, Clone)]
pub struct TreeModelEvent<S, P, N> {
    pub source: S,
    pub path: Option<P>,
    pub child_indices: Option<Vec<i32>>,
    pub children: Option<Vec<N>>,
}
impl<S, P, N> TreeModelEvent<S, P, N> {
    pub fn structure(source: S, path: Option<P>) -> Self {
        Self {
            source,
            path,
            child_indices: Some(vec![]),
            children: None,
        }
    }
}
#[derive(Debug, Clone)]
pub struct TreeSelectionEvent<S, P> {
    pub source: S,
    pub paths: Rc<[P]>,
    pub are_new: Rc<[bool]>,
    pub old_lead: Option<P>,
    pub new_lead: Option<P>,
}
impl<S, P> TreeSelectionEvent<S, P> {
    pub fn single(
        source: S,
        path: P,
        added: bool,
        old_lead: Option<P>,
        new_lead: Option<P>,
    ) -> Self {
        Self {
            source,
            paths: Rc::from([path]),
            are_new: Rc::from([added]),
            old_lead,
            new_lead,
        }
    }
    pub fn path(&self) -> Option<&P> {
        self.paths.first()
    }
    pub fn is_added_index(&self, i: usize) -> Option<bool> {
        self.are_new.get(i).copied()
    }
    pub fn is_added_path(&self, path: &P) -> Option<bool>
    where
        P: PartialEq,
    {
        self.is_added_index(self.paths.iter().rposition(|p| p == path)?)
    }
    pub fn clone_with_source<T>(&self, source: T) -> TreeSelectionEvent<T, P>
    where
        P: Clone,
    {
        TreeSelectionEvent {
            source,
            paths: self.paths.clone(),
            are_new: self.are_new.clone(),
            old_lead: self.old_lead.clone(),
            new_lead: self.new_lead.clone(),
        }
    }
}

pub trait AncestorListener<E> {
    fn ancestor_added(&self, e: &E);
    fn ancestor_removed(&self, e: &E);
    fn ancestor_moved(&self, e: &E);
}
pub trait CaretListener<E> {
    fn caret_update(&self, e: &E);
}
pub trait ChangeListener<E> {
    fn state_changed(&self, e: &E);
}
pub trait CellEditorListener<E> {
    fn editing_stopped(&self, e: &E);
    fn editing_canceled(&self, e: &E);
}
pub trait DocumentListener<E> {
    fn insert_update(&self, e: &E);
    fn remove_update(&self, e: &E);
    fn changed_update(&self, e: &E);
}
pub trait HyperlinkListener<E> {
    fn hyperlink_update(&self, e: &E);
}
pub trait ListDataListener<E> {
    fn interval_added(&self, e: &E);
    fn interval_removed(&self, e: &E);
    fn contents_changed(&self, e: &E);
}
pub trait ListSelectionListener<E> {
    fn value_changed(&self, e: &E);
}
pub trait MenuDragMouseListener<E> {
    fn menu_drag_mouse_entered(&self, e: &E);
    fn menu_drag_mouse_exited(&self, e: &E);
    fn menu_drag_mouse_dragged(&self, e: &E);
    fn menu_drag_mouse_released(&self, e: &E);
}
pub trait MenuKeyListener<E> {
    fn menu_key_typed(&self, e: &E);
    fn menu_key_pressed(&self, e: &E);
    fn menu_key_released(&self, e: &E);
}
pub trait MenuListener<E> {
    fn menu_selected(&self, e: &E);
    fn menu_deselected(&self, e: &E);
    fn menu_canceled(&self, e: &E);
}
pub trait PopupMenuListener<E> {
    fn popup_menu_will_become_visible(&self, e: &E);
    fn popup_menu_will_become_invisible(&self, e: &E);
    fn popup_menu_canceled(&self, e: &E);
}
pub trait RowSorterListener<E> {
    fn sorter_changed(&self, e: &E);
}
pub trait TableColumnModelListener<E, C, S> {
    fn column_added(&self, e: &E);
    fn column_removed(&self, e: &E);
    fn column_moved(&self, e: &E);
    fn column_margin_changed(&self, e: &C);
    fn column_selection_changed(&self, e: &S);
}
pub trait TableModelListener<E> {
    fn table_changed(&self, e: &E);
}
pub trait TreeExpansionListener<E> {
    fn tree_expanded(&self, e: &E);
    fn tree_collapsed(&self, e: &E);
}
pub trait TreeModelListener<E> {
    fn tree_nodes_changed(&self, e: &E);
    fn tree_nodes_inserted(&self, e: &E);
    fn tree_nodes_removed(&self, e: &E);
    fn tree_structure_changed(&self, e: &E);
}
pub trait TreeSelectionListener<E> {
    fn value_changed(&self, e: &E);
}
pub trait TreeWillExpandListener<E, Veto> {
    fn tree_will_expand(&self, e: &E) -> Result<(), Veto>;
    fn tree_will_collapse(&self, e: &E) -> Result<(), Veto>;
}
pub trait UndoableEditListener<E> {
    fn undoable_edit_happened(&self, e: &E);
}

// Both adapter classes in the local source intentionally ignore callbacks
// until a subclass overrides them.
pub trait InternalFrameListener<E> {
    fn internal_frame_opened(&self, _: &E) {}
    fn internal_frame_closing(&self, _: &E) {}
    fn internal_frame_closed(&self, _: &E) {}
    fn internal_frame_iconified(&self, _: &E) {}
    fn internal_frame_deiconified(&self, _: &E) {}
    fn internal_frame_activated(&self, _: &E) {}
    fn internal_frame_deactivated(&self, _: &E) {}
}
pub struct InternalFrameAdapter;
impl<E> InternalFrameListener<E> for InternalFrameAdapter {}
pub trait MouseInputListener<E> {
    fn mouse_clicked(&self, _: &E) {}
    fn mouse_pressed(&self, _: &E) {}
    fn mouse_released(&self, _: &E) {}
    fn mouse_entered(&self, _: &E) {}
    fn mouse_exited(&self, _: &E) {}
    fn mouse_dragged(&self, _: &E) {}
    fn mouse_moved(&self, _: &E) {}
}
pub struct MouseInputAdapter;
impl<E> MouseInputListener<E> for MouseInputAdapter {}
pub struct SwingPropertyChangeSupport<E> {
    pub listeners: Rc<EventListenerList<E>>,
    pub notify_on_edt: bool,
}
impl<E: 'static> SwingPropertyChangeSupport<E> {
    pub fn new(notify_on_edt: bool) -> Self {
        Self {
            listeners: Rc::default(),
            notify_on_edt,
        }
    }
    pub fn fire_property_change(
        &self,
        event: E,
        on_edt: bool,
        invoke_later: impl FnOnce(Box<dyn FnOnce()>),
    ) {
        if self.notify_on_edt && !on_edt {
            let list = self.listeners.clone();
            invoke_later(Box::new(move || list.fire(event)));
        } else {
            self.listeners.fire(event);
        }
    }
}
