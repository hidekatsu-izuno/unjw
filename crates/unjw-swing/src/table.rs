use super::EventListenerList;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableModelEvent {
    Structure,
    Insert(usize, usize),
    Delete(usize, usize),
    Update {
        first: usize,
        last: usize,
        column: Option<usize>,
    },
}

pub struct DefaultTableModel<T> {
    columns: Vec<Option<String>>,
    rows: Vec<Vec<Option<T>>>,
    pub events: EventListenerList<TableModelEvent>,
}

impl<T> DefaultTableModel<T> {
    pub fn new(rows: usize, columns: usize) -> Self {
        Self {
            columns: vec![None; columns],
            rows: (0..rows).map(|_| Self::fit(vec![], columns)).collect(),
            events: Default::default(),
        }
    }
    fn fit(mut row: Vec<Option<T>>, width: usize) -> Vec<Option<T>> {
        row.resize_with(width, || None);
        row
    }
    pub fn rows(&self) -> &[Vec<Option<T>>] {
        &self.rows
    }
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }
    pub fn column_name(&self, index: usize) -> String {
        if let Some(Some(name)) = self.columns.get(index) {
            return name.clone();
        }
        default_column_name(index)
    }
    pub fn set_columns(&mut self, columns: Vec<Option<String>>) {
        self.columns = columns;
        for row in &mut self.rows {
            row.resize_with(self.columns.len(), || None);
        }
        self.events.fire(TableModelEvent::Structure);
    }
    pub fn set_value_at(&mut self, value: Option<T>, row: usize, column: usize) {
        self.rows[row][column] = value;
        self.events.fire(TableModelEvent::Update {
            first: row,
            last: row,
            column: Some(column),
        });
    }
    pub fn set_row_count(&mut self, count: usize) {
        let old = self.rows.len();
        let Some(event) = row_count_event(old, count) else {
            return;
        };
        self.rows
            .resize_with(count, || Self::fit(vec![], self.columns.len()));
        self.events.fire(event);
    }
    pub fn insert_row(&mut self, index: usize, row: Vec<Option<T>>) {
        self.rows.insert(index, Self::fit(row, self.columns.len()));
        self.events.fire(TableModelEvent::Insert(index, index));
    }
    pub fn remove_row(&mut self, index: usize) {
        self.rows.remove(index);
        self.events.fire(TableModelEvent::Delete(index, index));
    }
    pub fn move_row(&mut self, start: usize, end: usize, to: usize) {
        assert!(start <= end && end < self.rows.len() && to < self.rows.len() - (end - start));
        let (first, last) = move_bounds(start, end, to);
        if to < start {
            self.rows[first..=last].rotate_left(start - to);
        } else {
            self.rows[first..=last].rotate_right(to - start);
        }
        self.events.fire(TableModelEvent::Update {
            first,
            last,
            column: None,
        });
    }
}

/// Structural changes applied to a guest table. The reference storage is
/// supplied by the VM, so it can trace cells and preserve object identity.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum TableEdit {
    Init,
    Rows,
    Columns,
    Insert,
    Remove,
    Move,
    AddColumn,
}
#[derive(Clone, Copy)]
pub struct TableChange {
    pub rows: i32,
    pub columns: i32,
    pub event: Option<TableModelEvent>,
    edit: TableEdit,
    previous: (i32, i32),
    args: (i32, i32, i32),
}

impl TableChange {
    pub fn new(op: i32, rows: i32, cols: i32, a: i32, b: i32, c: i32) -> Option<Self> {
        use TableEdit::*;
        use TableModelEvent as E;
        let edit = [Init, Rows, Columns, Insert, Remove, Move, AddColumn]
            .get(op as usize)
            .copied()?;
        if rows < 0 || cols < 0 || a < 0 {
            return None;
        }
        rows.checked_mul(cols)?;
        let (height, width, event) = match edit {
            Init if b >= 0 => (a, b, None),
            Rows => (a, cols, row_count_event(rows as usize, a as usize)),
            AddColumn => (rows.max(a), cols.checked_add(1)?, Some(E::Structure)),
            Columns => (rows, a, Some(E::Structure)),
            Insert if a <= rows => (
                rows.checked_add(1)?,
                cols,
                Some(E::Insert(a as usize, a as usize)),
            ),
            Remove if a < rows => (rows - 1, cols, Some(E::Delete(a as usize, a as usize))),
            Move if a <= b && b < rows && c >= 0 && c < rows - (b - a) => {
                let (first, last) = move_bounds(a as usize, b as usize, c as usize);
                (
                    rows,
                    cols,
                    Some(E::Update {
                        first,
                        last,
                        column: None,
                    }),
                )
            }
            _ => return None,
        };
        height.checked_mul(width)?;
        Some(Self {
            rows: height,
            columns: width,
            event,
            edit,
            previous: (rows, cols),
            args: (a, b, c),
        })
    }
    pub fn source(&self, row: i32, col: i32) -> Option<i32> {
        let (a, b, c) = self.args;
        let (height, width) = self.previous;
        if !(0..self.rows).contains(&row) || !(0..width.min(self.columns)).contains(&col) {
            return None;
        }
        let src = match self.edit {
            TableEdit::Init => return None,
            TableEdit::Insert if row == a => return None,
            TableEdit::Insert if row > a => row - 1,
            TableEdit::Remove if row >= a => row + 1,
            TableEdit::Move if row >= a.min(c) && row <= a.max(c) + (b - a) => {
                let first = a.min(c);
                let span = (a - c).abs() + (b - a) + 1;
                first
                    + ((i64::from(row - first) + i64::from(a - c)).rem_euclid(i64::from(span))
                        as i32)
            }
            _ => row,
        };
        (src < height).then(|| src * width + col)
    }
}
fn row_count_event(old: usize, count: usize) -> Option<TableModelEvent> {
    match old.cmp(&count) {
        std::cmp::Ordering::Less => Some(TableModelEvent::Insert(old, count - 1)),
        std::cmp::Ordering::Greater => Some(TableModelEvent::Delete(count, old - 1)),
        std::cmp::Ordering::Equal => None,
    }
}
fn move_bounds(start: usize, end: usize, to: usize) -> (usize, usize) {
    (start.min(to), start.max(to) + (end - start))
}

/// Width and preferred width are independent and share the same bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColumnWidths {
    pub width: i32,
    pub preferred: i32,
    pub min: i32,
    pub max: i32,
}
impl ColumnWidths {
    pub fn new(width: i32) -> Self {
        let width = width.max(0);
        Self {
            width,
            preferred: width,
            min: 15.min(width),
            max: i32::MAX,
        }
    }
    pub fn set_min(&mut self, min: i32) {
        self.min = min.clamp(0, self.max);
        self.width = self.width.max(self.min);
        self.preferred = self.preferred.max(self.min);
    }
    pub fn set_max(&mut self, max: i32) {
        self.max = max.max(self.min);
        self.width = self.width.min(self.max);
        self.preferred = self.preferred.min(self.max);
    }
}
pub fn update_column(
    op: i32,
    value: i32,
    width: i32,
    preferred: i32,
    min: i32,
    max: i32,
) -> (i32, i32, i32, i32) {
    let min = min.max(0);
    let max = max.max(min);
    let mut col = ColumnWidths {
        width,
        preferred,
        min,
        max,
    };
    match op {
        0 => col = ColumnWidths::new(value),
        1 => col.width = value.clamp(min, max),
        2 => col.preferred = value.clamp(min, max),
        3 => col.set_min(value),
        4 => col.set_max(value),
        _ => {}
    }
    (col.width, col.preferred, col.min, col.max)
}

/// Spreadsheet labels used by AbstractTableModel.
pub fn default_column_name(mut index: usize) -> String {
    let mut letters = Vec::new();
    loop {
        letters.push((b'A' + (index % 26) as u8) as char);
        if index < 26 {
            break;
        }
        index = index / 26 - 1;
    }
    letters.into_iter().rev().collect()
}

pub trait AbstractTableModel<T>: crate::table_view::TableModel<T> {
    fn listeners(&self) -> &EventListenerList<TableModelEvent>;
    fn fire_table_changed(&self, event: TableModelEvent) {
        self.listeners().fire(event)
    }
    fn fire_table_structure_changed(&self) {
        self.fire_table_changed(TableModelEvent::Structure)
    }
    fn fire_table_rows_inserted(&self, first: usize, last: usize) {
        self.fire_table_changed(TableModelEvent::Insert(first, last))
    }
    fn fire_table_rows_deleted(&self, first: usize, last: usize) {
        self.fire_table_changed(TableModelEvent::Delete(first, last))
    }
    fn fire_table_rows_updated(&self, first: usize, last: usize) {
        self.fire_table_changed(TableModelEvent::Update {
            first,
            last,
            column: None,
        })
    }
    fn fire_table_cell_updated(&self, row: usize, column: usize) {
        self.fire_table_changed(TableModelEvent::Update {
            first: row,
            last: row,
            column: Some(column),
        })
    }
    fn fire_table_data_changed(&self) {
        self.fire_table_rows_updated(0, i32::MAX as usize)
    }
}
impl<T> AbstractTableModel<T> for DefaultTableModel<T> {
    fn listeners(&self) -> &EventListenerList<TableModelEvent> {
        &self.events
    }
}
