//! JTable(Object[][], Object[]) retains the supplied rows without copying
//! or padding them to the width of the column names.
use super::TableModel;
use crate::{EventListenerList, TableModelEvent};

pub struct ArrayTableModel<'a, T> {
    pub rows: &'a mut [Vec<Option<T>>],
    pub names: &'a [String],
    pub events: EventListenerList<TableModelEvent>,
}

impl<'a, T> ArrayTableModel<'a, T> {
    pub fn new(rows: &'a mut [Vec<Option<T>>], names: &'a [String]) -> Self {
        Self {
            rows,
            names,
            events: Default::default(),
        }
    }
}

impl<T> TableModel<T> for ArrayTableModel<'_, T> {
    fn row_count(&self) -> usize {
        self.rows.len()
    }
    fn column_count(&self) -> usize {
        self.names.len()
    }
    fn column_name(&self, i: usize) -> String {
        self.names[i].clone()
    }
    fn value_at(&self, row: usize, col: usize) -> Option<&T> {
        self.rows[row][col].as_ref()
    }
    fn is_cell_editable(&self, _: usize, _: usize) -> bool {
        true
    }
    fn set_value_at(&mut self, value: Option<T>, row: usize, col: usize) {
        self.rows[row][col] = value;
        self.events.fire(TableModelEvent::Update {
            first: row,
            last: row,
            column: Some(col),
        });
    }
}
#[test]
fn writes_through_and_keeps_ragged_rows() {
    let mut rows = [vec![Some(4), None], vec![]];
    let names = ["x".to_string()];
    let mut model = ArrayTableModel::new(&mut rows, &names);
    assert_eq!((model.row_count(), model.column_count()), (2, 1));
    model.set_value_at(Some(7), 0, 1);
    assert_eq!(rows, [vec![Some(4), Some(7)], vec![]]);
}
