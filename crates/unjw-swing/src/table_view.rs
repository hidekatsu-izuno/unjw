//! Swing tables, column order, filtering, sorting and coordinate conversion.
use crate::{
    ColumnWidths, DefaultListSelectionModel, DefaultTableModel, EventListenerList, Rectangle,
    size_sequence::SizeSequence,
};
use std::{cmp::Ordering, rc::Rc};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
    Unsorted,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortKey {
    pub column: usize,
    pub order: SortOrder,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowSorterEvent {
    SortOrderChanged,
    Sorted(Vec<usize>),
}
pub trait TableModel<T> {
    fn row_count(&self) -> usize;
    fn column_count(&self) -> usize;
    fn column_name(&self, i: usize) -> String {
        crate::default_column_name(i)
    }
    fn value_at(&self, row: usize, column: usize) -> Option<&T>;
    fn set_value_at(&mut self, value: Option<T>, row: usize, column: usize);
    fn is_cell_editable(&self, _row: usize, _column: usize) -> bool {
        false
    }
    fn find_column(&self, name: &str) -> Option<usize> {
        (0..self.column_count()).find(|&i| self.column_name(i) == name)
    }
}
impl<T> TableModel<T> for DefaultTableModel<T> {
    fn row_count(&self) -> usize {
        self.rows().len()
    }
    fn column_count(&self) -> usize {
        self.column_count()
    }
    fn column_name(&self, i: usize) -> String {
        self.column_name(i)
    }
    fn value_at(&self, row: usize, column: usize) -> Option<&T> {
        self.rows()[row][column].as_ref()
    }
    fn set_value_at(&mut self, value: Option<T>, row: usize, column: usize) {
        self.set_value_at(value, row, column)
    }
    fn is_cell_editable(&self, _: usize, _: usize) -> bool {
        true
    }
}
pub trait TableStringConverter<T> {
    fn to_string(&self, model: &dyn TableModel<T>, row: usize, column: usize) -> String;
}
pub type RowFilter<T> = Rc<dyn Fn(&dyn TableModel<T>, usize) -> bool>;
pub type Comparator<T> = Rc<dyn Fn(&T, &T) -> Ordering>;
pub struct DefaultRowSorter<T> {
    pub changes: EventListenerList<RowSorterEvent>,
    pub sorts_on_updates: bool,
    max_sort_keys: usize,
    keys: Vec<SortKey>,
    sortable: Vec<bool>,
    comparators: Vec<Option<Comparator<T>>>,
    filter: Option<RowFilter<T>>,
    view: Option<Vec<usize>>,
    inverse: Vec<Option<usize>>,
    row_count: usize,
}
pub type TableRowSorter<T> = DefaultRowSorter<T>;
impl<T: Ord> DefaultRowSorter<T> {
    pub fn new(model: &dyn TableModel<T>) -> Self {
        Self {
            changes: Default::default(),
            sorts_on_updates: false,
            max_sort_keys: 3,
            keys: vec![],
            sortable: vec![true; model.column_count()],
            comparators: vec![None; model.column_count()],
            filter: None,
            view: None,
            inverse: vec![],
            row_count: model.row_count(),
        }
    }
    pub fn set_sortable(&mut self, i: usize, value: bool) {
        self.sortable[i] = value
    }
    pub fn is_sortable(&self, i: usize) -> bool {
        self.sortable[i]
    }
    pub fn set_comparator(&mut self, i: usize, c: Option<Comparator<T>>) {
        self.comparators[i] = c
    }
    pub fn set_max_sort_keys(&mut self, n: usize) -> bool {
        if n == 0 {
            return false;
        }
        self.max_sort_keys = n;
        true
    }
    pub fn max_sort_keys(&self) -> usize {
        self.max_sort_keys
    }
    pub fn set_row_filter(&mut self, filter: Option<RowFilter<T>>, model: &dyn TableModel<T>) {
        self.filter = filter;
        self.sort(model);
    }
    pub fn sort_keys(&self) -> &[SortKey] {
        &self.keys
    }
    pub fn set_sort_keys(&mut self, keys: Vec<SortKey>, model: &dyn TableModel<T>) -> bool {
        if keys.iter().any(|k| k.column >= model.column_count()) {
            return false;
        }
        if keys != self.keys {
            self.keys = keys;
            self.changes.fire(RowSorterEvent::SortOrderChanged);
            self.sort(model);
        }
        true
    }
    pub fn toggle_sort_order(&mut self, column: usize, model: &dyn TableModel<T>) {
        if !self.is_sortable(column) {
            return;
        }
        let order = if self.keys.first()
            == Some(&SortKey {
                column,
                order: SortOrder::Ascending,
            }) {
            SortOrder::Descending
        } else {
            SortOrder::Ascending
        };
        let mut keys = self.keys.clone();
        if let Some(i) = keys.iter().rposition(|k| k.column == column) {
            keys.remove(i);
        }
        keys.insert(0, SortKey { column, order });
        keys.truncate(self.max_sort_keys);
        self.set_sort_keys(keys, model);
    }
    pub fn view_row_count(&self) -> usize {
        self.view.as_ref().map_or(self.row_count, Vec::len)
    }
    pub fn model_row_count(&self) -> usize {
        self.row_count
    }
    pub fn convert_row_index_to_model(&self, i: usize) -> Option<usize> {
        match &self.view {
            Some(rows) => rows.get(i).copied(),
            None => (i < self.row_count).then_some(i),
        }
    }
    pub fn convert_row_index_to_view(&self, i: usize) -> Option<usize> {
        if self.view.is_none() {
            (i < self.row_count).then_some(i)
        } else {
            self.inverse.get(i).copied().flatten()
        }
    }
    fn compare(&self, model: &dyn TableModel<T>, a: usize, b: usize) -> Ordering {
        for &SortKey { column, order } in &self.keys {
            if order == SortOrder::Unsorted {
                break;
            }
            let cmp = match (model.value_at(a, column), model.value_at(b, column)) {
                (None, None) => Ordering::Equal,
                (None, _) => Ordering::Less,
                (_, None) => Ordering::Greater,
                (Some(x), Some(y)) => match &self.comparators[column] {
                    Some(c) => c(x, y),
                    None => x.cmp(y),
                },
            };
            if cmp != Ordering::Equal {
                return if order == SortOrder::Descending {
                    cmp.reverse()
                } else {
                    cmp
                };
            }
        }
        a.cmp(&b)
    }
    pub fn sort(&mut self, model: &dyn TableModel<T>) {
        self.row_count = model.row_count();
        let previous = self.view.take();
        self.inverse.clear();
        if self.filter.is_none()
            && self
                .keys
                .first()
                .is_none_or(|k| k.order == SortOrder::Unsorted)
        {
            if previous.is_none() {
                return;
            }
        } else {
            let mut rows: Vec<_> = (0..self.row_count)
                .filter(|&i| self.filter.as_ref().is_none_or(|f| f(model, i)))
                .collect();
            rows.sort_by(|&a, &b| self.compare(model, a, b));
            self.inverse.resize(self.row_count, None);
            for (index, &row) in rows.iter().enumerate() {
                self.inverse[row] = Some(index);
            }
            self.view = Some(rows);
        }
        self.changes
            .fire(RowSorterEvent::Sorted(previous.unwrap_or_default()));
    }
    pub fn model_structure_changed(&mut self, model: &dyn TableModel<T>) {
        self.sortable = vec![true; model.column_count()];
        self.comparators = vec![None; model.column_count()];
        self.view = None;
        if !self.keys.is_empty() {
            self.keys.clear();
            self.changes.fire(RowSorterEvent::SortOrderChanged);
        }
        self.sort(model)
    }
    pub fn rows_updated(&mut self, model: &dyn TableModel<T>) {
        if self.sorts_on_updates {
            self.sort(model);
        }
    }
}
pub struct TableColumn {
    pub model_index: usize,
    pub identifier: Option<String>,
    pub header_value: Option<String>,
    pub resizable: bool,
    pub widths: ColumnWidths,
    pub changes: EventListenerList<&'static str>,
}
impl TableColumn {
    pub fn new(model_index: usize, width: i32) -> Self {
        Self {
            model_index,
            identifier: None,
            header_value: None,
            resizable: true,
            widths: ColumnWidths::new(width),
            changes: Default::default(),
        }
    }
    pub fn identifier(&self) -> Option<&str> {
        self.identifier.as_deref().or(self.header_value.as_deref())
    }
    fn update(&mut self, new: ColumnWidths) {
        let old = std::mem::replace(&mut self.widths, new);
        for (name, a, b) in [
            ("width", old.width, new.width),
            ("preferredWidth", old.preferred, new.preferred),
            ("minWidth", old.min, new.min),
            ("maxWidth", old.max, new.max),
        ] {
            if a != b {
                self.changes.fire(name)
            }
        }
    }
    pub fn set_width(&mut self, value: i32) {
        let mut w = self.widths;
        w.width = value.clamp(w.min, w.max);
        self.update(w)
    }
    pub fn set_preferred_width(&mut self, value: i32) {
        let mut w = self.widths;
        w.preferred = value.clamp(w.min, w.max);
        self.update(w)
    }
    pub fn set_min_width(&mut self, value: i32) {
        let mut w = self.widths;
        w.set_min(value);
        self.update(w)
    }
    pub fn set_max_width(&mut self, value: i32) {
        let mut w = self.widths;
        w.set_max(value);
        self.update(w)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnEvent {
    Added(usize),
    Removed(usize),
    Moved(usize, usize),
    MarginChanged,
}
pub struct DefaultTableColumnModel {
    pub columns: Vec<TableColumn>,
    pub selection: DefaultListSelectionModel,
    pub selection_allowed: bool,
    margin: i32,
    pub events: EventListenerList<ColumnEvent>,
}
impl Default for DefaultTableColumnModel {
    fn default() -> Self {
        Self {
            columns: vec![],
            selection: Default::default(),
            selection_allowed: false,
            margin: 1,
            events: Default::default(),
        }
    }
}
impl DefaultTableColumnModel {
    pub fn add_column(&mut self, column: TableColumn) {
        self.columns.push(column);
        self.events.fire(ColumnEvent::Added(self.columns.len() - 1));
    }
    pub fn remove_column(&mut self, i: usize) -> TableColumn {
        let column = self.columns.remove(i);
        self.remap_selection(|v| {
            if v == i {
                None
            } else {
                Some(v - usize::from(v > i))
            }
        });
        self.events.fire(ColumnEvent::Removed(i));
        column
    }
    fn remap_selection(&mut self, map: impl Fn(usize) -> Option<usize>) {
        let selected: Vec<_> = self
            .selection
            .selected()
            .iter()
            .copied()
            .filter_map(map)
            .collect();
        self.selection.clear();
        for i in selected {
            self.selection.add_interval(i, i);
        }
    }
    pub fn move_column(&mut self, from: usize, to: usize) {
        if from != to {
            let c = self.columns.remove(from);
            self.columns.insert(to, c);
            self.remap_selection(|i| {
                Some(if i == from {
                    to
                } else if from < i && i <= to {
                    i - 1
                } else if to <= i && i < from {
                    i + 1
                } else {
                    i
                })
            });
        }
        self.events.fire(ColumnEvent::Moved(from, to));
    }
    pub fn column_margin(&self) -> i32 {
        self.margin
    }
    pub fn set_column_margin(&mut self, margin: i32) {
        if self.margin != margin {
            self.margin = margin;
            self.events.fire(ColumnEvent::MarginChanged);
        }
    }
    pub fn column_index(&self, id: &str) -> Option<usize> {
        self.columns.iter().position(|c| c.identifier() == Some(id))
    }
    pub fn column_index_at_x(&self, mut x: i32) -> Option<usize> {
        if x < 0 {
            return None;
        }
        self.columns.iter().position(|c| {
            x -= c.widths.width;
            x < 0
        })
    }
    pub fn total_column_width(&self) -> i32 {
        self.columns
            .iter()
            .fold(0i32, |sum, c| sum.wrapping_add(c.widths.width))
    }
}
pub struct JTable<T> {
    pub model: DefaultTableModel<T>,
    pub columns: DefaultTableColumnModel,
    pub rows: DefaultListSelectionModel,
    pub sorter: TableRowSorter<T>,
    pub row_margin: i32,
    pub row_selection_allowed: bool,
    pub left_to_right: bool,
    row_height: i32,
    heights: Option<SizeSequence>,
}
impl<T: Ord> JTable<T> {
    pub fn new(model: DefaultTableModel<T>) -> Self {
        let mut columns = DefaultTableColumnModel::default();
        for i in 0..model.column_count() {
            let mut c = TableColumn::new(i, 75);
            c.header_value = Some(model.column_name(i));
            columns.add_column(c);
        }
        let sorter = TableRowSorter::new(&model);
        Self {
            model,
            columns,
            rows: Default::default(),
            sorter,
            row_margin: 1,
            row_selection_allowed: true,
            left_to_right: true,
            row_height: 16,
            heights: None,
        }
    }
    pub fn row_count(&self) -> usize {
        self.sorter.view_row_count()
    }
    pub fn column_count(&self) -> usize {
        self.columns.columns.len()
    }
    pub fn convert_column_index_to_view(&self, index: usize) -> Option<usize> {
        self.columns
            .columns
            .iter()
            .position(|c| c.model_index == index)
    }
    pub fn convert_column_index_to_model(&self, index: usize) -> Option<usize> {
        Some(self.columns.columns.get(index)?.model_index)
    }
    pub fn value_at(&self, row: usize, column: usize) -> Option<&T> {
        self.model.value_at(
            self.sorter.convert_row_index_to_model(row)?,
            self.convert_column_index_to_model(column)?,
        )
    }
    pub fn set_value_at(&mut self, value: Option<T>, row: usize, column: usize) -> bool {
        let Some(r) = self.sorter.convert_row_index_to_model(row) else {
            return false;
        };
        let Some(c) = self.convert_column_index_to_model(column) else {
            return false;
        };
        self.model.set_value_at(value, r, c);
        self.sorter.rows_updated(&self.model);
        true
    }
    pub fn set_row_height(&mut self, height: i32) -> bool {
        if height <= 0 {
            return false;
        }
        self.row_height = height;
        self.heights = None;
        true
    }
    pub fn set_row_height_at(&mut self, i: usize, height: i32) -> bool {
        if height <= 0 || i >= self.row_count() {
            return false;
        }
        let n = self.row_count();
        self.heights
            .get_or_insert_with(|| SizeSequence::new(n, self.row_height))
            .set_size(i, height);
        true
    }
    pub fn row_at_point(&self, y: i32) -> Option<usize> {
        if y < 0 {
            return None;
        }
        let i = self
            .heights
            .as_ref()
            .map_or_else(|| (y / self.row_height) as usize, |s| s.index(y));
        (i < self.row_count()).then_some(i)
    }
    pub fn column_at_point(&self, x: i32, width: i32) -> Option<usize> {
        self.columns
            .column_index_at_x(if self.left_to_right { x } else { width - x - 1 })
    }
    pub fn cell_rect(&self, row: usize, column: usize, spacing: bool) -> Rectangle {
        let y = self
            .heights
            .as_ref()
            .map_or_else(|| row as i32 * self.row_height, |s| s.position(row));
        let h = self
            .heights
            .as_ref()
            .map_or(self.row_height, |s| s.size(row));
        let w = self.columns.columns[column].widths.width;
        let x: i32 = self.columns.columns[..column]
            .iter()
            .map(|c| c.widths.width)
            .sum();
        let x = if self.left_to_right {
            x
        } else {
            self.columns.total_column_width() - x - w
        };
        let dx = if spacing {
            0
        } else {
            w.min(self.columns.margin)
        };
        let dy = if spacing { 0 } else { h.min(self.row_margin) };
        Rectangle::new(x + dx / 2, y + dy / 2, w - dx, h - dy)
    }
    pub fn is_cell_selected(&self, row: usize, column: usize) -> bool {
        (self.row_selection_allowed || self.columns.selection_allowed)
            && (!self.row_selection_allowed || self.rows.selected().contains(&row))
            && (!self.columns.selection_allowed
                || self.columns.selection.selected().contains(&column))
    }
}
