//! TableView places each cell in the first unoccupied column, then
//! distributes extra space requested by cells spanning multiple columns.
use crate::SizeRequirements as Size;
#[derive(Clone, Copy)]
pub struct Cell {
    pub rows: usize,
    pub columns: usize,
    pub min: i32,
    pub pref: i32,
}
#[derive(Default)]
pub struct Grid {
    pub columns: Vec<Size>,
    blocked: Vec<usize>,
    multi: Vec<(usize, Cell)>,
}
impl Grid {
    pub fn place(&mut self, row: usize, start: usize, cell: Cell) -> Option<usize> {
        let mut col = start;
        while self.blocked.get(col).is_some_and(|&until| row < until) {
            col += 1;
        }
        let end = col.checked_add(cell.columns)?;
        // One request per column and a signed, 32-bit guest array size.
        if end > i32::MAX as usize / size_of::<Size>() {
            return None;
        }
        if end > self.columns.len() {
            self.columns.try_reserve(end - self.columns.len()).ok()?;
            self.blocked.try_reserve(end - self.blocked.len()).ok()?;
            self.columns.resize(end, Size::new(0, 0, i32::MAX, 0.5));
            self.blocked.resize(end, 0);
        }
        for until in &mut self.blocked[col..end] {
            *until = (*until).max(row + cell.rows);
        }
        if cell.columns == 1 {
            let req = &mut self.columns[col];
            req.minimum = req.minimum.max(cell.min);
            req.preferred = req.preferred.max(cell.pref);
        } else {
            self.multi.push((col, cell));
        }
        Some(col)
    }
    pub fn finish(&mut self) -> (i32, i32, i32) {
        for &(col, cell) in &self.multi {
            let reqs = &mut self.columns[col..col + cell.columns];
            let base = Size::tiled(reqs);
            for (increase, target, current) in [
                (true, cell.min, base.minimum),
                (false, cell.pref, base.preferred),
            ] {
                if target > current {
                    let alloc = Size::tiled_positions(target, reqs, true);
                    for (req, a) in reqs.iter_mut().zip(alloc) {
                        if increase {
                            req.minimum = req.minimum.max(a.span);
                        }
                        req.preferred = req.preferred.max(a.span);
                    }
                }
            }
        }
        // The source widens each sum and narrows the result back to int.
        self.columns
            .iter()
            .fold((0i32, 0i32, 0i32), |(m, p, x), c| {
                (
                    m.wrapping_add(c.minimum),
                    p.wrapping_add(c.preferred),
                    x.wrapping_add(c.maximum),
                )
            })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spanning_cells_reserve_columns() {
        let mut grid = Grid::default();
        let one = Cell {
            rows: 1,
            columns: 1,
            min: 3,
            pref: 7,
        };
        assert_eq!(grid.place(0, 0, Cell { rows: 2, ..one }), Some(0));
        assert_eq!(grid.place(1, 0, one), Some(1));
        assert_eq!(
            grid.place(
                2,
                0,
                Cell {
                    columns: 2,
                    min: 12,
                    pref: 20,
                    ..one
                }
            ),
            Some(0)
        );
        assert_eq!(grid.finish(), (12, 20, -2));
    }
}
