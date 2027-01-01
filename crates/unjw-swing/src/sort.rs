//! Stable merge sort for a view of a filtered table. The model owns the
//! comparator, which may call back into application code. Yield at each
//! comparison with both model row indices, keeping only four integer cursors.
pub trait RowBuffers {
    type Error;
    fn len(&self, scratch: bool) -> usize;
    fn read(&mut self, scratch: bool, i: usize) -> Result<i32, Self::Error>;
    fn write(&mut self, scratch: bool, i: usize, row: i32) -> Result<(), Self::Error>;
}
#[derive(Default, Clone, Copy)]
pub struct MergeCursor {
    pub width: usize,
    pub dest: usize,
    pub left: usize,
    pub right: usize,
}
impl MergeCursor {
    /// Start with width zero. The returned pair is passed to the Java
    /// comparator. Completion leaves the inverse in the scratch buffer.
    pub fn advance<B: RowBuffers>(
        &mut self,
        rows: &mut B,
        comparison: i32,
    ) -> Result<Option<(i32, i32)>, B::Error> {
        let n = rows.len(false);
        let mut result = if self.width == 0 {
            self.width = 1;
            self.right = n.min(1);
            None
        } else {
            Some(comparison)
        };
        while self.width < n {
            let scratch = self.width.trailing_zeros() & 1 != 0;
            let span = 2 * self.width;
            let begin = self.dest / span * span;
            let mid = (begin + self.width).min(n);
            let end = (begin + span).min(n);
            let take_left = if self.left >= mid {
                false
            } else if self.right >= end {
                true
            } else if let Some(cmp) = result.take() {
                cmp <= 0
            } else {
                return Ok(Some((
                    rows.read(scratch, self.left)?,
                    rows.read(scratch, self.right)?,
                )));
            };
            let index = if take_left {
                let i = self.left;
                self.left += 1;
                i
            } else {
                let i = self.right;
                self.right += 1;
                i
            };
            let value = rows.read(scratch, index)?;
            rows.write(!scratch, self.dest, value)?;
            self.dest += 1;
            if self.dest == end {
                if end == n {
                    self.width = span;
                    self.dest = 0;
                }
                self.left = self.dest;
                self.right = (self.left + self.width).min(n);
            }
        }
        if self.width.trailing_zeros() & 1 != 0 {
            for i in 0..n {
                let value = rows.read(true, i)?;
                rows.write(false, i, value)?;
            }
        }
        for i in 0..rows.len(true) {
            rows.write(true, i, -1)?;
        }
        for i in 0..n {
            let model = rows.read(false, i)?;
            rows.write(true, model as usize, i as i32)?;
        }
        Ok(None)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    impl RowBuffers for [Vec<i32>; 2] {
        type Error = ();
        fn len(&self, s: bool) -> usize {
            self[usize::from(s)].len()
        }
        fn read(&mut self, s: bool, i: usize) -> Result<i32, ()> {
            Ok(self[usize::from(s)][i])
        }
        fn write(&mut self, s: bool, i: usize, v: i32) -> Result<(), ()> {
            self[usize::from(s)][i] = v;
            Ok(())
        }
    }
    #[test]
    fn stable_filtered_view_and_inverse() {
        for n in 0..130 {
            let mut order: Vec<i32> = (0..n).filter(|i| i % 4 != 2).collect();
            let mut buffers = [order.clone(), vec![0; n as usize]];
            let key = |i: i32| (i * 103 + 9) % 11;
            order.sort_by_key(|&i| key(i));
            let mut cursor = MergeCursor::default();
            let mut cmp = 0;
            while let Some((a, b)) = cursor.advance(&mut buffers, cmp).unwrap() {
                cmp = key(a) - key(b);
            }
            assert_eq!(buffers[0], order);
            for i in 0..n {
                assert_eq!(
                    buffers[1][i as usize],
                    order.iter().position(|&v| v == i).map_or(-1, |j| j as i32)
                );
            }
        }
    }
}

use crate::table_view::SortOrder;

/// Per-sort snapshot of column conversions and comparators. A model may
/// compute its column classes dynamically, so resolve them afresh for each
/// sort, in the same order as DefaultRowSorter.
pub struct RowComparisons<C> {
    columns: Vec<ComparisonColumn<C>>,
}
struct ComparisonColumn<C> {
    index: i32,
    order: SortOrder,
    as_text: bool,
    comparator: C,
}

impl<C> RowComparisons<C> {
    pub fn prepare<H, E>(
        host: &mut H,
        column_count: i32,
        key_count: i32,
        mut use_text: impl FnMut(&mut H, i32) -> Result<bool, E>,
        mut column: impl FnMut(&mut H, i32) -> Result<(i32, SortOrder), E>,
        mut comparator: impl FnMut(&mut H, i32) -> Result<C, E>,
    ) -> Result<Self, E> {
        let mut text = Vec::new();
        for i in (0..column_count).rev() {
            text.push(use_text(host, i)?);
        }
        text.reverse();
        let mut columns = Vec::new();
        for i in 0..key_count {
            let (index, order) = column(host, i)?;
            if i == 0 && order == SortOrder::Unsorted {
                break;
            }
            let comparator = comparator(host, index)?;
            columns.push(ComparisonColumn {
                index,
                order,
                as_text: text.get(index as usize).copied().unwrap_or(false),
                comparator,
            });
        }
        Ok(Self { columns })
    }
    pub fn is_unsorted(&self) -> bool {
        self.columns.is_empty()
    }
    /// Read the live pair of row values lazily. Equal keys always fall back
    /// to *model* order, including when the previous view was descending.
    pub fn compare<E, V>(
        &self,
        a: i32,
        b: i32,
        mut values: impl FnMut(i32, bool) -> Result<(Option<V>, Option<V>), E>,
        mut compare: impl FnMut(&C, V, V) -> Result<i32, E>,
    ) -> Result<i32, E> {
        for k in &self.columns {
            if k.order == SortOrder::Unsorted {
                break;
            }
            let mut result = match values(k.index, k.as_text)? {
                (None, None) => 0,
                (None, Some(_)) => -1,
                (Some(_), None) => 1,
                (Some(x), Some(y)) => compare(&k.comparator, x, y)?,
            };
            if result != 0 {
                if k.order == SortOrder::Descending {
                    result = result.wrapping_neg();
                }
                return Ok(result);
            }
        }
        Ok(a.wrapping_sub(b))
    }
}
#[cfg(test)]
mod comparison_tests {
    use super::*;
    #[test]
    fn conversions_and_comparators_are_cached_in_model_order() {
        let mut calls = vec![];
        let policy = RowComparisons::prepare(
            &mut calls,
            3,
            2,
            |log, i| {
                log.push(i);
                Ok::<_, ()>(i == 0)
            },
            |_, i| {
                Ok(if i == 0 {
                    (1, SortOrder::Descending)
                } else {
                    (0, SortOrder::Ascending)
                })
            },
            |log, i| {
                log.push(10 + i);
                Ok(i)
            },
        )
        .unwrap();
        assert_eq!(calls, [2, 1, 0, 11, 10]);
        let result = policy.compare(
            1,
            3,
            |i, text| {
                assert_eq!(text, i == 0);
                Ok::<_, ()>(if i == 0 {
                    (None, Some(4))
                } else {
                    (Some(2), Some(2))
                })
            },
            |cmp, x, y| {
                assert_eq!(*cmp, 1);
                Ok(x - y)
            },
        );
        assert_eq!(result, Ok(-1));
        assert_eq!(
            policy.compare(
                3,
                1,
                |_, _| Ok::<_, ()>((None, None)),
                |_, _: i32, _| unreachable!()
            ),
            Ok(2)
        );
        assert_eq!(
            policy.compare(
                3,
                1,
                |_, _| Ok::<_, ()>((None, Some(1))),
                |_, _, _| unreachable!()
            ),
            Ok(1)
        );
    }
}

#[cfg(test)]
mod table_converter_tests {
    use crate::table_view::{TableModel, TableRowSorter, TableStringConverter};
    use std::{cell::Cell, rc::Rc};
    struct Data([i32; 4]);
    impl TableModel<i32> for Data {
        fn row_count(&self) -> usize {
            self.0.len()
        }
        fn column_count(&self) -> usize {
            1
        }
        fn use_to_string(&self, _: usize) -> bool {
            true
        }
        fn value_at(&self, r: usize, _: usize) -> Option<&i32> {
            self.0.get(r)
        }
        fn set_value_at(&mut self, value: Option<i32>, r: usize, _: usize) {
            self.0[r] = value.unwrap();
        }
    }
    struct Text;
    impl TableStringConverter<i32> for Text {
        fn to_string(&self, model: &dyn TableModel<i32>, row: usize, column: usize) -> String {
            model.value_at(row, column).unwrap().to_string()
        }
    }
    #[test]
    fn converter_orders_object_columns_and_reuses_filter_when_keys_change() {
        let data = Data([11, 2, 30, 4]);
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let mut sorter = TableRowSorter::new(&data);
        sorter.set_string_converter(Some(Rc::new(Text)));
        sorter.set_row_filter(
            Some(Rc::new(move |_, row| {
                count.set(count.get() + 1);
                row != 3
            })),
            &data,
        );
        sorter.toggle_sort_order(0, &data);
        assert_eq!(sorter.convert_row_index_to_model(0), Some(0));
        assert_eq!(calls.get(), 4);
        sorter.set_comparator(0, Some(Rc::new(i32::cmp)));
        sorter.sort(&data);
        assert_eq!(sorter.convert_row_index_to_model(0), Some(1));
        assert_eq!(calls.get(), 8);
        sorter.set_comparator(0, None);
        sorter.set_string_converter(None);
        sorter.sort(&data);
        assert_eq!(sorter.convert_row_index_to_model(0), Some(1));
    }
}
