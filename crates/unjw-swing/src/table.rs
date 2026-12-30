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
    pub fn column_name(&self, mut index: usize) -> String {
        if let Some(Some(name)) = self.columns.get(index) {
            return name.clone();
        }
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
        if old == count {
            return;
        }
        self.rows
            .resize_with(count, || Self::fit(vec![], self.columns.len()));
        self.events.fire(if count > old {
            TableModelEvent::Insert(old, count - 1)
        } else {
            TableModelEvent::Delete(count, old - 1)
        });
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
        let first = start.min(to);
        let last = start.max(to) + (end - start);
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
