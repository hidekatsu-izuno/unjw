//! Resize live TableColumnModel instances using the same interpolation as
//! native tables. Each phase reads the widths again after notifying listeners.
use super::{AutoResizeMode, Distribution, TableColumn, adjust_sizes};
use crate::ColumnWidths;

pub trait Columns {
    type Error;
    fn count(&mut self) -> Result<usize, Self::Error>;
    fn resizing(&mut self, i: usize) -> Result<bool, Self::Error>;
    fn widths(&mut self, i: usize) -> Result<ColumnWidths, Self::Error>;
    fn set(&mut self, i: usize, width: i32, preferred: bool) -> Result<(), Self::Error>;
    fn preferred_space(&mut self) -> Result<i32, Self::Error>;

    fn resize(
        &mut self,
        mode: i32,
        space: i32,
        layout: bool,
        index: i32,
    ) -> Result<(), Self::Error> {
        use AutoResizeMode::*;
        let mode = match mode {
            1 => NextColumn,
            2 => SubsequentColumns,
            3 => LastColumn,
            4 => AllColumns,
            _ => Off,
        };
        let n = self.count()?;
        let mut resizing = usize::try_from(index).ok();
        if layout {
            for i in 0..n {
                if self.resizing(i)? {
                    resizing = Some(i);
                    break;
                }
            }
        }
        let snapshot = |host: &mut Self| -> Result<Vec<TableColumn<()>>, Self::Error> {
            (0..n)
                .map(|i| {
                    let mut column = TableColumn::new(i, 0);
                    column.widths = host.widths(i)?;
                    Ok(column)
                })
                .collect()
        };
        let sum = |columns: &[TableColumn<()>]| {
            columns
                .iter()
                .map(|col| col.widths.width as i64)
                .sum::<i64>()
        };
        let available = i64::from(space.max(0));
        let mut columns = snapshot(self)?;
        let Some(index) = resizing else {
            adjust_sizes(&mut columns, available, Distribution::Preferred);
            for (i, col) in columns.iter().enumerate() {
                self.set(i, col.widths.width, false)?;
            }
            return Ok(());
        };
        if index >= n {
            return Ok(());
        }
        if mode == Off && !layout {
            return self.set(index, columns[index].widths.width, true);
        }
        let range = match mode {
            Off => 0..0,
            NextColumn => index + 1..(index + 2).min(n),
            SubsequentColumns => index + 1..n,
            LastColumn => n - 1..n,
            AllColumns => 0..n,
        };
        let target = sum(&columns[range.clone()]) + available - sum(&columns);
        adjust_sizes(&mut columns[range.clone()], target, Distribution::Actual);
        for i in range {
            self.set(i, columns[i].widths.width, false)?;
        }
        if layout {
            columns = snapshot(self)?;
            let remainder = available - sum(&columns);
            if remainder != 0 {
                let width = columns[index].widths.width.wrapping_add(remainder as i32);
                self.set(index, width, false)?;
                if mode == Off {
                    let actual = self.widths(index)?.width;
                    self.set(index, actual, true)?;
                }
            }
        }
        let preferred = self.preferred_space()?.max(0);
        columns = snapshot(self)?;
        adjust_sizes(&mut columns, i64::from(preferred), Distribution::Inverse);
        for (i, col) in columns.iter().enumerate() {
            self.set(i, col.widths.preferred, true)?;
        }
        if mode == Off {
            let width = self.widths(index)?.width;
            self.set(index, width, true)?;
        }
        Ok(())
    }
}
pub fn extent<E>(
    n: i32,
    insets: i32,
    mut width: impl FnMut(i32) -> Result<i32, E>,
) -> Result<i32, E> {
    let mut total = 0i64;
    for i in 0..n {
        total += i64::from(width(i)?);
    }
    Ok((total.abs() + i64::from(insets)).min(i64::from(i32::MAX)) as i32)
}

/// Distances are measured from the leading edge, including right-to-left tables.
pub struct Scroll {
    pub vertical: bool,
    pub direction: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub left_to_right: bool,
    pub row_height: i32,
    pub rows: i32,
    pub variable: bool,
    pub table_width: i32,
}
impl Scroll {
    pub fn increment<E>(
        &self,
        block: bool,
        mut index: impl FnMut(i32, i32, bool) -> Result<i32, E>,
        mut cell: impl FnMut(i32, bool) -> Result<(i32, i32), E>,
    ) -> Result<i32, E> {
        let vertical = self.vertical;
        let rtl = !self.left_to_right;
        let left = if rtl {
            self.table_width
                .wrapping_sub(self.x)
                .wrapping_sub(self.width)
        } else {
            self.x
        };
        let (start, size) = if vertical {
            (self.y, self.height)
        } else {
            (left, self.width)
        };
        let mut at = |distance: i32| {
            let (x, y) = if vertical {
                (left, distance)
            } else {
                (distance, self.y)
            };
            let x = if rtl {
                self.table_width.wrapping_sub(x).wrapping_sub(1)
            } else {
                x
            };
            index(x, y, vertical)
        };
        let mut bounds = |i| -> Result<(i32, i32), E> {
            let (pos, length) = cell(i, vertical)?;
            Ok((
                if rtl && !vertical {
                    self.table_width.wrapping_sub(pos).wrapping_sub(length)
                } else {
                    pos
                },
                length,
            ))
        };
        if !block {
            let i = at(start)?;
            if i < 0 {
                return Ok(if vertical { self.row_height } else { 100 });
            }
            let (edge, length) = bounds(i)?;
            let hidden = start.wrapping_sub(edge).wrapping_abs();
            if hidden == 0 && self.direction < 0 {
                for j in (0..i).rev() {
                    let (_, length) = bounds(j)?;
                    if length != 0 {
                        return Ok(length);
                    }
                }
                return Ok(0);
            }
            return Ok(if self.direction > 0 || hidden == 0 {
                length.wrapping_sub(hidden)
            } else {
                hidden
            });
        }
        if vertical && (self.rows == 0 || (!self.variable && bounds(at(start)?)?.0 == start)) {
            let rh = self.row_height;
            return Ok(if rh > 0 { rh.max(size / rh * rh) } else { size });
        }
        if self.rows == 0 {
            return Ok(size);
        }
        let edge = if self.direction < 0 {
            let target = start.wrapping_sub(size);
            let i = at(target)?;
            if i < 0 {
                return Ok(start.wrapping_abs());
            }
            let (a, b) = bounds(i)?;
            let end = a.wrapping_add(b);
            if end >= start || target == a { a } else { end }
        } else {
            let target = start.wrapping_add(size);
            let i = at(target.wrapping_sub(1))?;
            if i < 0 {
                return Ok(size);
            }
            let (a, b) = bounds(i)?;
            let end = a.wrapping_add(b);
            if a <= start || target == end { end } else { a }
        };
        Ok(edge.wrapping_sub(start).wrapping_abs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn widths_saturate_before_returning_to_java() {
        assert_eq!(extent(3, 5, |_| Ok::<_, ()>(i32::MAX)).unwrap(), i32::MAX);
    }
    #[test]
    fn scroll_units_follow_rtl_and_skip_hidden_columns() {
        let mut scroll = Scroll {
            vertical: false,
            direction: -1,
            x: 40,
            y: 0,
            width: 60,
            height: 10,
            left_to_right: false,
            row_height: 16,
            rows: 1,
            variable: false,
            table_width: 140,
        };
        let at = |x, _, _| {
            assert_eq!(x, 99);
            Ok::<_, ()>(2)
        };
        let rect = |i, _| {
            Ok::<_, ()>(match i {
                0 => (100, 40),
                1 => (100, 0),
                _ => (0, 100),
            })
        };
        assert_eq!(scroll.increment(false, at, rect).unwrap(), 40);
        scroll.direction = 1;
        assert_eq!(scroll.increment(false, at, rect).unwrap(), 100);
    }
}
