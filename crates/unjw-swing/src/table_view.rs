//! Swing tables, column order, filtering, sorting and coordinate conversion.
pub mod array;
pub mod component;
pub mod editing;
pub mod header;
pub mod keys;
pub mod layout;
pub mod renderers;
mod scrolling;
pub mod selection;
pub mod sorting;
pub mod ui;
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
    /// Native Ord columns use their typed values by default. A heterogeneous
    /// model can request TableStringConverter ordering for an object column.
    fn use_to_string(&self, _column: usize) -> bool {
        false
    }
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
    string_converter: Option<Rc<dyn TableStringConverter<T>>>,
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
            string_converter: None,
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
    pub fn set_string_converter(&mut self, converter: Option<Rc<dyn TableStringConverter<T>>>) {
        self.string_converter = converter;
    }
    pub fn string_converter(&self) -> Option<&Rc<dyn TableStringConverter<T>>> {
        self.string_converter.as_ref()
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
            self.sort_data(model, true);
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
    fn compare(&self, model: &dyn TableModel<T>, as_text: &[bool], a: usize, b: usize) -> Ordering {
        for &SortKey { column, order } in &self.keys {
            if order == SortOrder::Unsorted {
                break;
            }
            let cmp = if let Some(converter) =
                self.string_converter.as_ref().filter(|_| as_text[column])
            {
                converter
                    .to_string(model, a, column)
                    .cmp(&converter.to_string(model, b, column))
            } else {
                match (model.value_at(a, column), model.value_at(b, column)) {
                    (None, None) => Ordering::Equal,
                    (None, _) => Ordering::Less,
                    (_, None) => Ordering::Greater,
                    (Some(x), Some(y)) => match &self.comparators[column] {
                        Some(c) => c(x, y),
                        None => x.cmp(y),
                    },
                }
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
        self.sort_data(model, false);
    }
    fn sort_data(&mut self, model: &dyn TableModel<T>, reuse_filter: bool) {
        let reuse = reuse_filter && self.view.is_some() && self.row_count == model.row_count();
        self.row_count = model.row_count();
        let mut as_text = vec![false; self.comparators.len()];
        if self.string_converter.is_some() {
            for (i, use_text) in as_text.iter_mut().enumerate().rev() {
                *use_text = self.comparators[i].is_none() && model.use_to_string(i);
            }
        }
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
            let mut rows: Vec<_> = if reuse {
                previous.clone().unwrap_or_default()
            } else {
                (0..self.row_count)
                    .filter(|&i| self.filter.as_ref().is_none_or(|f| f(model, i)))
                    .collect()
            };
            rows.sort_by(|&a, &b| self.compare(model, &as_text, a, b));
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
pub struct TableColumn<T = ()> {
    pub cell_renderer: Option<Rc<dyn crate::cells::TableCellRenderer<T>>>,
    pub model_index: usize,
    pub identifier: Option<String>,
    pub header_value: Option<String>,
    pub resizable: bool,
    pub widths: ColumnWidths,
    pub changes: EventListenerList<&'static str>,
}
impl<T> TableColumn<T> {
    pub fn new(model_index: usize, width: i32) -> Self {
        Self {
            cell_renderer: None,
            model_index,
            identifier: None,
            header_value: None,
            resizable: true,
            widths: ColumnWidths::new(width),
            changes: Default::default(),
        }
    }
    pub fn set_cell_renderer(
        &mut self,
        renderer: Option<Rc<dyn crate::cells::TableCellRenderer<T>>>,
    ) {
        match (&self.cell_renderer, &renderer) {
            (None, None) => return,
            (Some(a), Some(b)) if Rc::ptr_eq(a, b) => return,
            _ => (),
        }
        self.cell_renderer = renderer;
        self.changes.fire("cellRenderer")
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
pub struct DefaultTableColumnModel<T = ()> {
    pub columns: Vec<TableColumn<T>>,
    pub selection: DefaultListSelectionModel,
    pub selection_allowed: bool,
    margin: i32,
    pub events: EventListenerList<ColumnEvent>,
}
impl<T> Default for DefaultTableColumnModel<T> {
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
impl<T> DefaultTableColumnModel<T> {
    pub fn add_column(&mut self, column: TableColumn<T>) {
        self.columns.push(column);
        self.events.fire(ColumnEvent::Added(self.columns.len() - 1));
    }
    pub fn remove_column(&mut self, i: usize) -> TableColumn<T> {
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
    pub default_renderer: Option<Rc<dyn crate::cells::TableCellRenderer<T>>>,
    pub auto_resize_mode: AutoResizeMode,
    pub preferred_viewport_size: crate::panes::Dimension,
    pub fills_viewport_height: bool,
    pub viewport_height: Option<i32>,
    pub component: crate::controls::JComponent,
    pub model: DefaultTableModel<T>,
    pub columns: DefaultTableColumnModel<T>,
    pub rows: DefaultListSelectionModel,
    pub sorter: TableRowSorter<T>,
    pub row_margin: i32,
    pub row_selection_allowed: bool,
    pub left_to_right: bool,
    row_height: i32,
    heights: Option<SizeSequence>,
    model_heights: std::collections::BTreeMap<usize, i32>,
    filtered_selection: Option<ModelSelection>,
    pub update_selection_on_sort: bool,
    pub auto_create_columns_from_model: bool,
    editing: Option<EditingCell<T>>,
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
            component: Default::default(),
            row_margin: 1,
            row_selection_allowed: true,
            default_renderer: None,
            auto_resize_mode: AutoResizeMode::default(),
            preferred_viewport_size: crate::panes::Dimension::new(450, 400),
            fills_viewport_height: false,
            viewport_height: None,
            left_to_right: true,
            row_height: 16,
            heights: None,
            model_heights: Default::default(),
            filtered_selection: None,
            update_selection_on_sort: true,
            auto_create_columns_from_model: true,
            editing: None,
        }
    }
    pub fn cell_renderer(&self, column: usize) -> Option<&dyn crate::cells::TableCellRenderer<T>> {
        self.columns.columns[column]
            .cell_renderer
            .as_deref()
            .or(self.default_renderer.as_deref())
    }
    pub fn prepare_renderer(
        &self,
        renderer: &dyn crate::cells::TableCellRenderer<T>,
        row: usize,
        column: usize,
        focused: bool,
        printing: bool,
    ) -> crate::controls::JLabel {
        let (selected, focus) = selection::renderer_state::<std::convert::Infallible>(
            printing,
            || Ok(self.is_cell_selected(row, column)),
            || Ok(self.rows.lead() == Some(row) && self.columns.selection.lead() == Some(column)),
            || Ok(focused),
        )
        .unwrap();
        renderer.render_cell(
            self,
            self.value_at(row, column),
            selected,
            focus,
            row,
            column,
        )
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
        self.table_changed(crate::TableModelEvent::Update {
            first: r,
            last: r,
            column: Some(c),
        });
        true
    }
    pub fn set_row_height(&mut self, height: i32) -> bool {
        if height <= 0 {
            return false;
        }
        self.row_height = height;
        self.heights = None;
        self.model_heights.clear();
        true
    }
    pub fn set_row_height_at(&mut self, i: usize, height: i32) -> bool {
        if height <= 0 || i >= self.row_count() {
            return false;
        }
        let n = self.row_count();
        let model = self.sorter.convert_row_index_to_model(i).unwrap();
        if height == self.row_height {
            self.model_heights.remove(&model);
        } else {
            self.model_heights.insert(model, height);
        }
        self.heights
            .get_or_insert_with(|| SizeSequence::new(n, self.row_height))
            .set_size(i, height);
        true
    }
    pub fn row_at_point(&self, y: i32) -> Option<usize> {
        let y = y.wrapping_sub(self.component.insets().top);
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
        let border = self.component.insets();
        self.columns.column_index_at_x(if self.left_to_right {
            x.wrapping_sub(border.left)
        } else {
            width
                .wrapping_sub(border.right)
                .wrapping_sub(x)
                .wrapping_sub(1)
        })
    }
    pub fn cell_rect(&self, row: usize, column: usize, spacing: bool) -> Rectangle {
        self.cell_bounds(
            i32::try_from(row).unwrap_or(i32::MAX),
            i32::try_from(column).unwrap_or(i32::MAX),
            spacing,
        )
    }
    pub fn cell_bounds(&self, row: i32, column: i32, spacing: bool) -> Rectangle {
        let inset = self.component.insets();
        let bounds = self.component.bounds;
        let mut r = Rectangle::default();
        let valid_row = (row as usize) < self.row_count();
        if valid_row {
            r.height = self.row_height_at(row as usize);
            r.y = inset.top.wrapping_add(self.heights.as_ref().map_or_else(
                || row.wrapping_mul(self.row_height),
                |s| s.position(row as usize),
            ));
        } else if row >= 0 {
            r.y = bounds.height
        }
        if let Some(col) = self.columns.columns.get(column as usize) {
            r.width = col.widths.width;
            let offset = self.columns.columns[..column as usize]
                .iter()
                .fold(0i32, |sum, c| sum.wrapping_add(c.widths.width));
            r.x = if self.left_to_right {
                inset.left.wrapping_add(offset)
            } else {
                bounds
                    .width
                    .wrapping_sub(inset.right)
                    .wrapping_sub(offset)
                    .wrapping_sub(r.width)
            };
            if valid_row && !spacing {
                let dx = r.width.min(self.columns.margin);
                let dy = r.height.min(self.row_margin);
                r.x = r.x.wrapping_add(dx / 2);
                r.y = r.y.wrapping_add(dy / 2);
                r.width = r.width.wrapping_sub(dx);
                r.height = r.height.wrapping_sub(dy);
            }
        } else if self.left_to_right == (column >= 0) {
            r.x = bounds.width
        }
        r
    }
    pub fn is_cell_selected(&self, row: usize, column: usize) -> bool {
        (self.row_selection_allowed || self.columns.selection_allowed)
            && (!self.row_selection_allowed || self.rows.selected().contains(&row))
            && (!self.columns.selection_allowed
                || self.columns.selection.selected().contains(&column))
    }
}

pub struct JTableHeader {
    pub selected_column: usize,
    pub component: crate::controls::JComponent,
    pub reordering_allowed: bool,
    pub resizing_allowed: bool,
    pub dragged_column: Option<usize>,
    pub dragged_distance: i32,
    pub resizing_column: Option<usize>,
    pub update_table_in_real_time: bool,
}
impl Default for JTableHeader {
    fn default() -> Self {
        Self {
            selected_column: 0,
            component: Default::default(),
            reordering_allowed: true,
            resizing_allowed: true,
            dragged_column: None,
            dragged_distance: 0,
            resizing_column: None,
            update_table_in_real_time: true,
        }
    }
}
impl JTableHeader {
    pub fn header_rect<T>(&self, table: &JTable<T>, index: i32) -> Rectangle {
        let bounds = self.component.bounds;
        let ltr = table.left_to_right;
        let columns = &table.columns.columns;
        if index < 0 || index as usize >= columns.len() {
            return Rectangle::new(
                if (index < 0) != ltr { bounds.width } else { 0 },
                0,
                0,
                bounds.height,
            );
        }
        let i = index as usize;
        let w = columns[i].widths.width;
        let before: i32 = columns[..i].iter().map(|c| c.widths.width).sum();
        let insets = table.component.insets();
        let x = if ltr {
            before + insets.left
        } else {
            bounds.width - before - w - insets.right
        };
        Rectangle::new(x, 0, w, bounds.height)
    }
    pub fn column_at_point<T>(&self, table: &JTable<T>, x: i32) -> Option<usize> {
        let insets = table.component.insets();
        table.columns.column_index_at_x(if table.left_to_right {
            x - insets.left
        } else {
            self.component.bounds.width - x - 1 - insets.right
        })
    }
    pub fn resize<T>(&mut self, table: &mut JTable<T>, index: usize, width: i32) -> bool {
        let Some(column) = table.columns.columns.get_mut(index) else {
            return false;
        };
        if !self.resizing_allowed || !column.resizable {
            return false;
        }
        self.resizing_column = Some(index);
        column.set_width(width);
        true
    }
    pub fn drag<T>(&mut self, table: &mut JTable<T>, index: usize, delta: i32) -> bool {
        if !self.reordering_allowed || index >= table.columns.columns.len() {
            return false;
        }
        let mut i = index;
        let mut offset = if table.left_to_right {
            delta
        } else {
            delta.saturating_neg()
        };
        let initial_direction = offset.signum();
        while offset != 0 && offset.signum() == initial_direction {
            let direction = offset.signum();
            let Some(next) = i.checked_add_signed(direction as isize) else {
                break;
            };
            let Some(neighbor) = table.columns.columns.get(next) else {
                break;
            };
            let w = neighbor.widths.width;
            if offset.unsigned_abs() <= (w / 2) as u32 {
                break;
            }
            table.columns.move_column(i, next);
            i = next;
            offset -= direction * w;
        }
        self.dragged_column = Some(i);
        self.dragged_distance = if table.left_to_right {
            offset
        } else {
            offset.saturating_neg()
        };
        true
    }
    pub fn release(&mut self) {
        self.dragged_column = None;
        self.dragged_distance = 0;
        self.resizing_column = None
    }
}
impl<T: Ord> JTable<T> {
    pub fn row_height_at(&self, row: usize) -> i32 {
        self.heights
            .as_ref()
            .map_or(self.row_height, |sizes| sizes.size(row))
    }
    pub fn total_height(&self) -> i32 {
        let n = self.row_count();
        self.heights.as_ref().map_or_else(
            || self.row_height.saturating_mul(n as i32),
            |sizes| sizes.position(n),
        )
    }
    pub fn change_selection(&mut self, row: usize, column: usize, toggle: bool, extend: bool) {
        if row >= self.row_count() || column >= self.column_count() {
            return;
        }
        let selected = self.is_cell_selected(row, column);
        let row_anchor = self.rows.anchor().filter(|&a| a < self.row_count());
        let col_anchor = self
            .columns
            .selection
            .anchor()
            .filter(|&a| a < self.column_count());
        let anchor_row = row_anchor.unwrap_or(0);
        let anchor_col = col_anchor.unwrap_or(0);
        let anchor_selected = row_anchor.is_some()
            && col_anchor.is_some()
            && self.is_cell_selected(anchor_row, anchor_col);
        let op = selection::interval(toggle, extend, selected, anchor_selected);
        let update = |model: &mut DefaultListSelectionModel, index: usize, anchor: usize| {
            let start = if extend { anchor } else { index };
            match op {
                selection::Interval::Set => model.set_interval(start, index),
                selection::Interval::Add => model.add_interval(start, index),
                selection::Interval::Remove => model.remove_interval(start, index),
            }
        };
        update(&mut self.columns.selection, column, anchor_col);
        update(&mut self.rows, row, anchor_row);
    }
    pub fn clear_selection(&mut self) {
        self.filtered_selection = None;
        self.rows.clear();
        self.columns.selection.clear()
    }
    pub fn select_all(&mut self) {
        let (n, m) = (self.row_count(), self.column_count());
        let [rows, cols] = selection::select_axes(
            n as i32,
            m as i32,
            self.row_selection_allowed,
            self.columns.selection_allowed,
        );
        if rows {
            self.rows.select_all_preserving_lead(n);
        }
        if cols {
            self.columns.selection.select_all_preserving_lead(m);
        }
    }
}

pub trait TableColumnModel<T> {
    fn columns(&self) -> &[TableColumn<T>];
    fn add_column(&mut self, column: TableColumn<T>);
    fn remove_column(&mut self, index: usize) -> TableColumn<T>;
    fn move_column(&mut self, from: usize, to: usize);
    fn column_margin(&self) -> i32;
    fn set_column_margin(&mut self, value: i32);
    fn column_index(&self, id: &str) -> Option<usize>;
    fn column_index_at_x(&self, x: i32) -> Option<usize>;
    fn total_column_width(&self) -> i32;
    fn selection_model(&self) -> &DefaultListSelectionModel;
    fn column_count(&self) -> usize {
        self.columns().len()
    }
    fn selected_columns(&self) -> Vec<usize> {
        self.selection_model()
            .selected()
            .iter()
            .copied()
            .filter(|&i| i < self.column_count())
            .collect()
    }
}
impl<T> TableColumnModel<T> for DefaultTableColumnModel<T> {
    fn columns(&self) -> &[TableColumn<T>] {
        &self.columns
    }
    fn add_column(&mut self, column: TableColumn<T>) {
        self.add_column(column)
    }
    fn remove_column(&mut self, index: usize) -> TableColumn<T> {
        self.remove_column(index)
    }
    fn move_column(&mut self, from: usize, to: usize) {
        self.move_column(from, to)
    }
    fn column_margin(&self) -> i32 {
        self.column_margin()
    }
    fn set_column_margin(&mut self, value: i32) {
        self.set_column_margin(value)
    }
    fn column_index(&self, id: &str) -> Option<usize> {
        self.column_index(id)
    }
    fn column_index_at_x(&self, x: i32) -> Option<usize> {
        self.column_index_at_x(x)
    }
    fn total_column_width(&self) -> i32 {
        self.total_column_width()
    }
    fn selection_model(&self) -> &DefaultListSelectionModel {
        &self.selection
    }
}
pub trait RowSorter<T> {
    fn view_row_count(&self) -> usize;
    fn model_row_count(&self) -> usize;
    fn convert_row_index_to_model(&self, index: usize) -> Option<usize>;
    fn convert_row_index_to_view(&self, index: usize) -> Option<usize>;
    fn sort_keys(&self) -> &[SortKey];
    fn set_sort_keys(&mut self, keys: Vec<SortKey>, model: &dyn TableModel<T>) -> bool;
    fn toggle_sort_order(&mut self, column: usize, model: &dyn TableModel<T>);
    fn model_structure_changed(&mut self, model: &dyn TableModel<T>);
    fn all_rows_changed(&mut self, model: &dyn TableModel<T>);
    fn rows_updated(&mut self, model: &dyn TableModel<T>);
    fn listeners(&self) -> &EventListenerList<RowSorterEvent>;
}
impl<T: Ord> RowSorter<T> for DefaultRowSorter<T> {
    fn view_row_count(&self) -> usize {
        self.view_row_count()
    }
    fn model_row_count(&self) -> usize {
        self.model_row_count()
    }
    fn convert_row_index_to_model(&self, index: usize) -> Option<usize> {
        self.convert_row_index_to_model(index)
    }
    fn convert_row_index_to_view(&self, index: usize) -> Option<usize> {
        self.convert_row_index_to_view(index)
    }
    fn sort_keys(&self) -> &[SortKey] {
        self.sort_keys()
    }
    fn set_sort_keys(&mut self, keys: Vec<SortKey>, model: &dyn TableModel<T>) -> bool {
        self.set_sort_keys(keys, model)
    }
    fn toggle_sort_order(&mut self, column: usize, model: &dyn TableModel<T>) {
        self.toggle_sort_order(column, model)
    }
    fn model_structure_changed(&mut self, model: &dyn TableModel<T>) {
        self.model_structure_changed(model)
    }
    fn all_rows_changed(&mut self, model: &dyn TableModel<T>) {
        self.sort(model)
    }
    fn rows_updated(&mut self, model: &dyn TableModel<T>) {
        self.rows_updated(model)
    }
    fn listeners(&self) -> &EventListenerList<RowSorterEvent> {
        &self.changes
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoResizeMode {
    Off,
    NextColumn,
    #[default]
    SubsequentColumns,
    LastColumn,
    AllColumns,
}
enum Distribution {
    Preferred,
    Actual,
    Inverse,
}

/// Interpolate between column bounds, carrying the rounding error to the
/// remaining columns. Inverse layout recomputes preferred widths after a drag.
fn adjust_sizes<T>(columns: &mut [TableColumn<T>], mut target: i64, mode: Distribution) {
    let inverse = matches!(mode, Distribution::Inverse);
    let midpoint = |c: &TableColumn<T>| {
        if matches!(mode, Distribution::Preferred) {
            c.widths.preferred
        } else {
            c.widths.width
        }
    };
    let total: i64 = columns.iter().map(|c| i64::from(midpoint(c))).sum();
    let shrink = (target < total) != inverse;
    let bounds = |c: &TableColumn<T>| {
        if shrink {
            (c.widths.min, midpoint(c))
        } else {
            (midpoint(c), c.widths.max)
        }
    };
    let (mut lower, mut upper) = columns
        .iter()
        .map(bounds)
        .fold((0i64, 0i64), |(x, y), (a, b)| {
            (x + i64::from(a), y + i64::from(b))
        });
    if !inverse {
        target = target.clamp(lower, upper)
    }
    for c in columns {
        let (a, b) = bounds(c);
        let width = if lower == upper {
            a
        } else {
            let f = (target - lower) as f64 / (upper - lower) as f64;
            (f64::from(a) + f * f64::from(b - a) + 0.5).floor() as i64 as i32
        };
        if inverse {
            c.set_preferred_width(width)
        } else {
            c.set_width(width)
        }
        target -= i64::from(width);
        lower -= i64::from(a);
        upper -= i64::from(b)
    }
}
impl<T> JTable<T> {
    pub fn set_auto_resize_mode(
        &mut self,
        mode: AutoResizeMode,
        header: Option<&mut JTableHeader>,
    ) {
        self.auto_resize_mode = mode;
        if mode == AutoResizeMode::LastColumn
            && let Some(h) = header
            && !self.columns.columns.is_empty()
        {
            h.resizing_column = Some(self.columns.columns.len() - 1)
        }
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn tracks_viewport_width(&self) -> bool {
        self.auto_resize_mode != AutoResizeMode::Off
    }
    fn column_space(&self) -> i64 {
        let i = self.component.insets();
        (i64::from(self.component.bounds.width) - i64::from(i.left) - i64::from(i.right)).max(0)
    }
    fn resize_columns(&mut self, resizing: Option<usize>, layout: bool) {
        use AutoResizeMode::*;
        let space = self.column_space();
        let columns = &mut self.columns.columns;
        let Some(index) = resizing else {
            adjust_sizes(columns, space, Distribution::Preferred);
            return;
        };
        let n = columns.len();
        if index >= n {
            return;
        }
        if !layout && self.auto_resize_mode == Off {
            let c = &mut columns[index];
            c.set_preferred_width(c.widths.width);
            return;
        }
        let span = match self.auto_resize_mode {
            Off => 0..0,
            NextColumn => index + 1..(index + 2).min(n),
            SubsequentColumns => index + 1..n,
            LastColumn => n - 1..n,
            AllColumns => 0..n,
        };
        let sum = |columns: &[TableColumn<T>]| {
            columns
                .iter()
                .map(|c| i64::from(c.widths.width))
                .sum::<i64>()
        };
        let target = sum(&columns[span.clone()]) + space - sum(columns);
        adjust_sizes(&mut columns[span], target, Distribution::Actual);
        if layout {
            let remainder = space - sum(columns);
            let c = &mut columns[index];
            let size = (i64::from(c.widths.width) + remainder).clamp(0, i64::from(i32::MAX));
            if remainder != 0 {
                c.set_width(size as i32);
                if self.auto_resize_mode == Off {
                    c.set_preferred_width(c.widths.width)
                }
            }
        }
        let preferred = columns.iter().map(|c| i64::from(c.widths.preferred)).sum();
        adjust_sizes(columns, preferred, Distribution::Inverse);
        if self.auto_resize_mode == Off {
            // columnMarginChanged pins the dragged column to its live width.
            let c = &mut columns[index];
            c.set_preferred_width(c.widths.width);
        }
    }
    pub fn size_columns_to_fit(&mut self, resizing: Option<usize>) {
        self.resize_columns(resizing, false)
    }
    pub fn do_layout(&mut self, header: Option<&JTableHeader>, in_viewport: bool) {
        let resizing = header.and_then(|h| h.resizing_column);
        if resizing.is_none()
            && !self.tracks_viewport_width()
            && in_viewport
            && header.is_some_and(|h| h.dragged_column.is_some())
        {
            return;
        }
        self.resize_columns(resizing, true)
    }
}

struct ModelSelection {
    rows: Vec<usize>,
    anchor: Option<usize>,
    lead: Option<usize>,
    revision: u64,
}
impl<T: Ord> JTable<T> {
    fn change_sort<R>(
        &mut self,
        change: impl FnOnce(&mut TableRowSorter<T>, &DefaultTableModel<T>) -> R,
    ) -> R {
        self.remap_sort(Some, change)
    }
    fn remap_sort<R>(
        &mut self,
        remap: impl Fn(usize) -> Option<usize>,
        change: impl FnOnce(&mut TableRowSorter<T>, &DefaultTableModel<T>) -> R,
    ) -> R {
        let mut saved = self
            .filtered_selection
            .take()
            .filter(|s| s.revision == self.rows.revision);
        if self.update_selection_on_sort && saved.is_none() {
            let model = |row| self.sorter.convert_row_index_to_model(row);
            saved = Some(ModelSelection {
                rows: self
                    .rows
                    .selected()
                    .iter()
                    .copied()
                    .filter_map(model)
                    .collect(),
                anchor: self.rows.anchor().and_then(model),
                lead: self.rows.lead().and_then(model),
                revision: self.rows.revision,
            })
        }
        if let Some(saved) = &mut saved {
            saved.anchor = saved.anchor.and_then(&remap);
            saved.lead = saved.lead.and_then(&remap);
            saved.rows = saved.rows.iter().copied().filter_map(remap).collect();
        }
        let result = change(&mut self.sorter, &self.model);
        if self.editing.is_some() && self.editing_cell().is_none() {
            self.cancel_cell_editing();
        }
        let view = |row| self.sorter.convert_row_index_to_view(row);
        if !self.model_heights.is_empty() {
            let mut heights = SizeSequence::new(self.row_count(), self.row_height);
            for (&model, &height) in &self.model_heights {
                if let Some(i) = view(model) {
                    heights.set_size(i, height)
                }
            }
            self.heights = Some(heights)
        } else {
            self.heights = None;
        }
        if self.update_selection_on_sort
            && let Some(mut saved) = saved
        {
            let selected = saved.rows.iter().copied().filter_map(view).collect();
            self.rows.update(
                saved.anchor.and_then(view),
                saved.lead.and_then(view),
                selected,
            );
            if self.sorter.filter.is_some() {
                saved.revision = self.rows.revision;
                self.filtered_selection = Some(saved)
            }
        }
        self.component.revalidate();
        self.component.repaint();
        result
    }
    pub fn set_row_filter(&mut self, filter: Option<RowFilter<T>>) {
        self.change_sort(|sorter, model| sorter.set_row_filter(filter, model))
    }
    pub fn set_sort_keys(&mut self, keys: Vec<SortKey>) -> bool {
        self.change_sort(|sorter, model| sorter.set_sort_keys(keys, model))
    }
    pub fn toggle_sort_order(&mut self, model_column: usize) {
        self.change_sort(|sorter, model| sorter.toggle_sort_order(model_column, model))
    }
}

struct EditingCell<T> {
    model_row: usize,
    model_column: usize,
    stop: Box<dyn FnMut() -> Result<Option<T>, ()>>,
    cancel: Box<dyn FnOnce()>,
}

#[derive(Clone, Copy)]
pub struct CellPress {
    pub x: i32,
    pub y: i32,
    pub clicks: usize,
}
impl<T: Ord> JTable<T> {
    pub fn editing_cell(&self) -> Option<(usize, usize)> {
        let cell = self.editing.as_ref()?;
        Some((
            self.sorter.convert_row_index_to_view(cell.model_row)?,
            self.convert_column_index_to_view(cell.model_column)?,
        ))
    }
    pub fn editor_bounds(&self) -> Option<Rectangle> {
        let (row, col) = self.editing_cell()?;
        Some(self.cell_rect(row, col, false))
    }
    pub fn cancel_cell_editing(&mut self) {
        if let Some(cell) = self.editing.take() {
            (cell.cancel)();
            self.component.repaint();
        }
    }
    pub fn stop_cell_editing(&mut self) -> bool {
        let Some((row, col)) = self.editing_cell() else {
            self.cancel_cell_editing();
            return true;
        };
        let Ok(value) = (self.editing.as_mut().unwrap().stop)() else {
            return false;
        };
        self.editing = None;
        self.component.repaint();
        self.set_value_at(value, row, col)
    }

    // The model and the editor can have different value types, e.g. an
    // integer in the model edited via UTF-16 text in a JTextField.
    pub fn edit_cell_at<E: crate::cells::TableCellEditor + 'static>(
        &mut self,
        row: usize,
        column: usize,
        press: Option<CellPress>,
        editor: Rc<std::cell::RefCell<E>>,
        prepare: impl FnOnce(Option<&T>) -> E::Value,
        mut read: impl FnMut(E::Value) -> Option<T> + 'static,
    ) -> bool {
        if !self.stop_cell_editing() {
            return false;
        }
        let Some(model_row) = self.sorter.convert_row_index_to_model(row) else {
            return false;
        };
        let Some(model_column) = self.convert_column_index_to_model(column) else {
            return false;
        };
        if press.is_some_and(|p| {
            !self
                .cell_rect(row, column, false)
                .contains(Rectangle::new(p.x, p.y, 1, 1))
        }) || !self.model.is_cell_editable(model_row, model_column)
            || !editor.borrow().is_cell_editable(press.map(|p| p.clicks))
        {
            return false;
        }
        editor
            .borrow_mut()
            .edit_table_cell(prepare(self.model.value_at(model_row, model_column)), None);
        let commit = Rc::clone(&editor);
        self.editing = Some(EditingCell {
            model_row,
            model_column,
            stop: Box::new(move || {
                let mut editor = commit.borrow_mut();
                if !editor.stop_cell_editing() {
                    return Err(());
                }
                Ok(read(editor.cell_editor_value()))
            }),
            cancel: Box::new(move || editor.borrow_mut().cancel_cell_editing()),
        });
        self.component.repaint();
        true
    }
}

impl<T: Ord> JTable<T> {
    pub fn create_default_columns_from_model(&mut self) {
        while self.column_count() > 0 {
            self.columns.remove_column(0);
        }
        for i in 0..self.model.column_count() {
            let mut column = TableColumn::new(i, 75);
            column.header_value = Some(self.model.column_name(i));
            self.columns.add_column(column);
        }
    }
    pub fn insert_row(&mut self, index: usize, row: Vec<Option<T>>) {
        self.model.insert_row(index, row);
        self.table_changed(crate::TableModelEvent::Insert(index, index))
    }
    pub fn remove_row(&mut self, index: usize) {
        self.model.remove_row(index);
        self.table_changed(crate::TableModelEvent::Delete(index, index))
    }
    pub fn set_columns(&mut self, columns: Vec<Option<String>>) {
        self.model.set_columns(columns);
        self.table_changed(crate::TableModelEvent::Structure)
    }
    pub fn table_changed(&mut self, event: crate::TableModelEvent) {
        use crate::TableModelEvent::*;
        match event {
            Structure => {
                self.cancel_cell_editing();
                self.rows.update(None, None, Default::default());
                self.columns
                    .selection
                    .update(None, None, Default::default());
                self.model_heights.clear();
                self.heights = None;
                self.filtered_selection = None;
                self.sorter.model_structure_changed(&self.model);
                if self.auto_create_columns_from_model {
                    self.create_default_columns_from_model()
                }
                self.component.revalidate();
                self.component.repaint();
            }
            Insert(first, last) | Delete(first, last) => {
                let count = last - first + 1;
                let insert = matches!(event, Insert(..));
                let remap = |row: usize| {
                    if row < first {
                        Some(row)
                    } else if insert {
                        Some(row + count)
                    } else if row > last {
                        Some(row - count)
                    } else {
                        None
                    }
                };
                if let Some(cell) = &mut self.editing {
                    if let Some(row) = remap(cell.model_row) {
                        cell.model_row = row
                    } else {
                        self.cancel_cell_editing()
                    }
                }
                self.model_heights = std::mem::take(&mut self.model_heights)
                    .into_iter()
                    .filter_map(|(row, height)| Some((remap(row)?, height)))
                    .collect();
                if self.sorter.view.is_none() {
                    if insert {
                        self.rows.insert_index_interval(first, count, true)
                    } else {
                        self.rows.remove_index_interval(first, last)
                    }
                    self.sorter.sort(&self.model);
                    if let Some(heights) = &mut self.heights {
                        if insert {
                            heights.insert_entries(first, count, self.row_height);
                        } else {
                            heights.remove_entries(first, count);
                        }
                    }
                    self.component.revalidate();
                    self.component.repaint();
                } else {
                    self.remap_sort(remap, |sorter, model| sorter.sort(model))
                }
            }
            Update {
                first,
                last,
                column,
            } => {
                if column.is_none()
                    && self
                        .editing
                        .as_ref()
                        .is_some_and(|cell| (first..=last).contains(&cell.model_row))
                {
                    self.cancel_cell_editing();
                }
                if self.sorter.sorts_on_updates {
                    self.change_sort(|sorter, model| sorter.rows_updated(model))
                } else {
                    self.component.repaint()
                }
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum HeaderAction {
    FocusTable,
    Reveal(Rectangle),
}
impl JTableHeader {
    pub fn perform_action<T: Ord>(
        &mut self,
        table: &mut JTable<T>,
        name: &str,
    ) -> Option<HeaderAction> {
        if self.component.disabled {
            return None;
        }
        if name == "focusTable" {
            return Some(HeaderAction::FocusTable);
        }
        let last = table.column_count().checked_sub(1)?;
        let index = self.selected_column.min(last);
        self.selected_column = index;
        let next = name.ends_with("Right") == table.left_to_right;
        match name {
            "toggleSortOrder" => {
                table.toggle_sort_order(table.convert_column_index_to_model(index)?)
            }
            "resizeLeft" | "resizeRight" => {
                let width = table.columns.columns[index].widths.width;
                if !self.resize(
                    table,
                    index,
                    width.saturating_add(if next { 1 } else { -1 }),
                ) {
                    return None;
                }
            }
            "selectColumnToLeft" | "selectColumnToRight" | "moveColumnLeft" | "moveColumnRight" => {
                let target = if next {
                    (index + 1).min(last)
                } else {
                    index.saturating_sub(1)
                };
                if name.starts_with("move") {
                    if !self.reordering_allowed || target == index {
                        return None;
                    }
                    if !table.stop_cell_editing() {
                        table.cancel_cell_editing()
                    }
                    table.columns.move_column(index, target);
                }
                self.selected_column = target;
            }
            _ => return None,
        }
        self.component.repaint();
        table.component.repaint();
        Some(HeaderAction::Reveal(
            self.header_rect(table, self.selected_column as i32),
        ))
    }
}

/// Rebuild the view columns in model order, retaining the column model and
/// delivering each removal and insertion to its listeners.
pub fn rebuild_columns<E>(
    mut remove_first: impl FnMut() -> Result<bool, E>,
    mut count: impl FnMut() -> Result<i32, E>,
    mut insert: impl FnMut(i32) -> Result<(), E>,
) -> Result<(), E> {
    while remove_first()? {}
    let mut index = 0;
    while index < count()? {
        insert(index)?;
        index += 1;
    }
    Ok(())
}
