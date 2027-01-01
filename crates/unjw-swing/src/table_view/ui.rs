//! BasicTableUI and SynthTableUI. Geometry comes from JTable so rows of
//! different heights and columns in display order use the same hit tests.
use crate::Rectangle;
pub mod mouse;
#[cfg(test)]
mod tests;
pub struct Paint {
    pub rows: i32,
    pub columns: i32,
    pub ltr: bool,
    pub horizontal: bool,
    pub vertical: bool,
    pub synth: bool,
}
pub trait TablePaint {
    type Error;
    fn index(&mut self, x: i32, y: i32, column: bool) -> Result<i32, Self::Error>;
    fn drag(&mut self, columns: i32) -> Result<Option<(i32, i32)>, Self::Error>;
    fn rect(&mut self, row: i32, column: i32, spacing: bool) -> Result<Rectangle, Self::Error>;
    fn draw(&mut self, row: i32, column: i32, r: Rectangle) -> Result<(), Self::Error>;
    fn paint(&mut self, p: Paint, v: Rectangle) -> Result<(), Self::Error> {
        if v.width <= 0 || v.height <= 0 || p.rows <= 0 || p.columns <= 0 {
            return Ok(());
        }
        let x = v.x.wrapping_add(v.width - 1);
        let y = v.y.wrapping_add(v.height - 1);
        let first = self.index(v.x, v.y, false)?.max(0);
        let last = self.index(x, y, false)?;
        let last = if last < 0 { p.rows - 1 } else { last };
        let left = self.index(v.x, v.y, true)?;
        let right = self.index(x, y, true)?;
        let (start, end) = if p.ltr { (left, right) } else { (right, left) };
        let start = start.max(0);
        let end = if end < 0 { p.columns - 1 } else { end };
        // Synth draws grid lines above cells, Basic draws them first.
        for grid in [!p.synth, p.synth] {
            if !grid {
                let drag = self.drag(p.columns)?;
                for row in first..=last {
                    for col in start..=end {
                        if drag.is_some_and(|(i, _)| i == col) {
                            continue;
                        }
                        let cell = self.rect(row, col, false)?;
                        self.draw(row, col, cell)?;
                    }
                }
                if let Some((col, dx)) = drag {
                    let mut area = self
                        .rect(first, col, true)?
                        .union(self.rect(last, col, true)?);
                    let mut gap = area;
                    if p.vertical && !p.synth {
                        gap.width = gap.width.wrapping_sub(1);
                    }
                    self.draw(-2, 0, gap)?;
                    area.x = area.x.wrapping_add(dx);
                    self.draw(-3, 0, area)?;
                    if p.vertical {
                        for x in [area.x, area.x.wrapping_add(area.width)] {
                            self.draw(
                                -1,
                                0,
                                Rectangle::new(x.wrapping_sub(1), area.y, 1, area.height),
                            )?;
                        }
                    }
                    for row in first..=last {
                        let mut r = self.rect(row, col, false)?;
                        r.x = r.x.wrapping_add(dx);
                        self.draw(row, col, r)?;
                        if p.horizontal {
                            let b = self.rect(row, col, true)?;
                            self.draw(
                                -1,
                                0,
                                Rectangle::new(
                                    area.x,
                                    b.y.wrapping_add(b.height).wrapping_sub(1),
                                    area.width,
                                    1,
                                ),
                            )?;
                        }
                    }
                }
            } else if p.horizontal || p.vertical {
                let area = self
                    .rect(first, start, true)?
                    .union(self.rect(last, end, true)?);
                if p.horizontal {
                    for row in first..=last {
                        let r = self.rect(row, start, true)?;
                        self.draw(
                            -1,
                            0,
                            Rectangle::new(
                                area.x,
                                r.y.wrapping_add(r.height).wrapping_sub(1),
                                area.width,
                                1,
                            ),
                        )?;
                    }
                }
                if p.vertical {
                    for col in start..=end {
                        let r = self.rect(first, col, true)?;
                        self.draw(
                            -1,
                            0,
                            Rectangle::new(
                                r.x.wrapping_add(r.width).wrapping_sub(1),
                                area.y,
                                1,
                                area.height,
                            ),
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
}
