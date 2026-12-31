//! Table layout for text documents. Cells can span multiple rows and columns.
use super::{
    BadLocation,
    view::{ChildView, View},
};
use crate::{
    Rectangle as Rect, SizeRequirements as Size,
    border::Graphics,
    panes::{Dimension, Point},
    plaf::Bias,
};
use std::ops::Range;

pub struct TableCell<'a> {
    pub child: ChildView<'a>,
    pub row_span: usize,
    pub column_span: usize,
}
#[derive(Default)]
pub struct TableView<'a> {
    pub rows: Vec<Vec<TableCell<'a>>>,
}
struct Grid {
    columns: Vec<Size>,
    rows: Vec<Size>,
    positions: Vec<(Range<usize>, Range<usize>)>,
}
fn expand(target: &mut [Size], desired: Size) {
    if target.len() == 1 {
        let s = &mut target[0];
        s.minimum = s.minimum.max(desired.minimum);
        s.preferred = s.preferred.max(desired.preferred);
        s.maximum = s.maximum.max(desired.maximum);
        return;
    }
    let total = Size::tiled(target);
    if desired.minimum > total.minimum {
        for r in target.iter_mut() {
            r.maximum = r.maximum.max(desired.maximum)
        }
        for (s, a) in Size::tiled_positions(desired.minimum, target, true)
            .into_iter()
            .zip(target.iter_mut())
        {
            a.minimum = a.minimum.max(s.span);
            a.preferred = a.preferred.max(a.minimum);
            a.maximum = a.maximum.max(a.preferred);
        }
    }
    if desired.preferred > total.preferred {
        for (s, a) in Size::tiled_positions(desired.preferred, target, true)
            .into_iter()
            .zip(target.iter_mut())
        {
            a.preferred = a.preferred.max(s.span);
            a.maximum = a.maximum.max(a.preferred)
        }
    }
}
impl TableView<'_> {
    fn grid(&self) -> Grid {
        let mut occupied = vec![];
        let mut positions = vec![];
        for (y, row) in self.rows.iter().enumerate() {
            let mut x = 0;
            for cell in row {
                let w = cell.column_span.max(1);
                let bottom = y.saturating_add(cell.row_span.max(1)).min(self.rows.len());
                while occupied.get(x).is_some_and(|&end| end > y) {
                    x += 1
                }
                let right = x + w;
                if right > occupied.len() {
                    occupied.resize(right, 0)
                }
                occupied[x..right].fill(bottom);
                positions.push((x..right, y..bottom));
                x = right;
            }
        }
        let empty = Size::new(0, 0, 0, 0.5);
        let mut columns = vec![empty; occupied.len()];
        let mut rows = vec![empty; self.rows.len()];
        for single in [true, false] {
            for (cell, (x, y)) in self.rows.iter().flatten().zip(&positions) {
                if (x.len() == 1) == single {
                    expand(&mut columns[x.clone()], cell.child.horizontal)
                }
                if (y.len() == 1) == single {
                    expand(&mut rows[y.clone()], cell.child.vertical)
                }
            }
        }
        Grid {
            columns,
            rows,
            positions,
        }
    }
    pub fn column_requirements(&self) -> Vec<Size> {
        self.grid().columns
    }
    pub fn allocations(&self, r: Rect) -> Vec<Rect> {
        let grid = self.grid();
        let cols = Size::tiled_positions(r.width, &grid.columns, true);
        let rows = Size::tiled_positions(r.height, &grid.rows, true);
        grid.positions
            .into_iter()
            .map(|(x, y)| {
                let left = cols[x.start].offset;
                let top = rows[y.start].offset;
                let right = cols[x.end - 1];
                let bottom = rows[y.end - 1];
                Rect::new(
                    r.x + left,
                    r.y + top,
                    right.offset + right.span - left,
                    bottom.offset + bottom.span - top,
                )
            })
            .collect()
    }
}
impl View for TableView<'_> {
    fn preferred_size(&self) -> Dimension {
        let grid = self.grid();
        Dimension::new(
            Size::tiled(&grid.columns).preferred,
            Size::tiled(&grid.rows).preferred,
        )
    }
    fn model_to_view(&self, pos: usize, r: Rect, bias: Bias) -> Result<Rect, BadLocation> {
        let at = if bias == Bias::Backward {
            pos.saturating_sub(1)
        } else {
            pos
        };
        let (i, cell) = self
            .rows
            .iter()
            .flatten()
            .enumerate()
            .find(|(_, cell)| cell.child.range.contains(&at))
            .ok_or(BadLocation(pos))?;
        cell.child
            .view
            .model_to_view(pos - cell.child.range.start, self.allocations(r)[i], bias)
    }
    fn view_to_model(&self, p: Point, r: Rect) -> (usize, Bias) {
        let distance = |v: i32, start: i32, span: i32| {
            i64::from(
                start
                    .saturating_sub(v)
                    .max(v.saturating_sub(start.saturating_add(span).saturating_sub(1)))
                    .max(0),
            )
        };
        let Some((cell, rect)) = self
            .rows
            .iter()
            .flatten()
            .zip(self.allocations(r))
            .min_by_key(|(_, rect)| {
                distance(p.x, rect.x, rect.width) + distance(p.y, rect.y, rect.height)
            })
        else {
            return (0, Bias::Forward);
        };
        let (pos, bias) = cell.child.view.view_to_model(p, rect);
        (
            cell.child.range.start + pos.min(cell.child.range.len()),
            bias,
        )
    }
    fn paint(
        &self,
        g: &mut dyn Graphics,
        r: Rect,
        selection: Range<usize>,
        fg: u32,
        selected: u32,
    ) {
        for (cell, rect) in self.rows.iter().flatten().zip(self.allocations(r)) {
            let child = &cell.child;
            let local = |pos: usize| pos.saturating_sub(child.range.start).min(child.range.len());
            child.view.paint(
                g,
                rect,
                local(selection.start)..local(selection.end),
                fg,
                selected,
            )
        }
    }
}
