//! Vertical requirements are shared by measurement and placement. A row
//! containing a CONSTANT_DESCENT component tracks its lower edge on resize.
use super::*;

#[derive(Default, Clone)]
pub(super) struct Row {
    ascent: i32,
    descent: i32,
    active: bool,
    from_bottom: bool,
}

impl Row {
    fn line(&self, space: i64) -> i64 {
        if self.from_bottom {
            space - i64::from(self.descent)
        } else {
            i64::from(self.ascent)
        }
    }
}

pub(super) enum Alignment {
    On {
        ascent: i32,
        descent: i32,
        behavior: i32,
        next: i32,
        min_height: i32,
    },
    Above(i32, i32),
    Below(i32, i32),
    None,
}

impl Alignment {
    pub(super) fn read<T>(
        c: &mut Caller<'_, T>,
        tags: &GuestArray,
        index: u32,
        anchor: i32,
        height: i32,
        min_height: i32,
        margins: Size,
    ) -> Result<Self> {
        let [top, bottom] = margins;
        let mut tag = |slot: u32| {
            tags.get(&mut *c, index * 3 + slot)?
                .i32()
                .context("GridBag baseline")
        };
        Ok(match anchor {
            256 | 512 | 768 => {
                let base = tag(0)?;
                if base < 0 {
                    return Ok(Self::None);
                }
                let ascent = top.saturating_add(base);
                Self::On {
                    ascent,
                    descent: height.saturating_sub(ascent),
                    behavior: tag(1)?,
                    next: tag(2)?,
                    min_height,
                }
            }
            1024 | 1280 | 1536 => Self::Above(height.saturating_sub(bottom), bottom),
            1792 | 2048 | 2304 => Self::Below(top, height.saturating_sub(top)),
            _ => Self::None,
        })
    }

    fn row(&self, cell: &Cell) -> usize {
        match self {
            Self::On { behavior: 1, .. } => (cell.end[1] - 1) as usize,
            _ => cell.pos[1] as usize,
        }
    }

    pub(super) fn required(&self, cell: &Cell, rows: &[Row]) -> i32 {
        let row = &rows[self.row(cell)];
        let (up, down) = match *self {
            Self::On {
                ascent,
                behavior: 1,
                ..
            } if cell.end[1] - cell.pos[1] > 1 => (ascent, row.descent),
            Self::On { descent, .. } if cell.end[1] - cell.pos[1] > 1 => (row.ascent, descent),
            Self::On { .. } => (row.ascent, row.descent),
            Self::Above(up, _) if row.active => (up, row.descent),
            Self::Below(_, down) if row.active => (row.ascent, down),
            _ => return cell.needed[1],
        };
        up.saturating_add(down)
    }

    pub(super) fn query(
        &self,
        cell: &Cell,
        rows: &[Row],
        space: i64,
        top: i64,
        bottom: i64,
    ) -> Option<[i64; 4]> {
        let Self::On {
            behavior: 3,
            ascent,
            ..
        } = *self
        else {
            return None;
        };
        let row = &rows[self.row(cell)];
        let line = row.line(space);
        Some([
            i64::from(ascent) - top,
            line - top,
            space - line - bottom,
            top,
        ])
    }

    pub(super) fn place(
        &self,
        cell: &Cell,
        rows: &[Row],
        space: i64,
        top: i64,
        bottom: i64,
        stretch: bool,
    ) -> Option<(i64, i64)> {
        let row = &rows[self.row(cell)];
        if !row.active {
            return None;
        }
        let line = row.line(space);
        let natural = i64::from(cell.needed[1]) - top - bottom;
        Some(match *self {
            Self::Above(..) => {
                let start = if stretch { top } else { line - natural };
                (start, line - start)
            }
            Self::Below(..) => (
                line,
                if stretch {
                    space - line - bottom
                } else {
                    natural
                },
            ),
            Self::On {
                behavior: 1,
                descent,
                min_height,
                ..
            } => {
                let end = line + i64::from(descent) - bottom;
                let start = if stretch {
                    top
                } else {
                    end - i64::from(min_height)
                };
                (start, end - start)
            }
            Self::On {
                ascent,
                behavior,
                next,
                min_height,
                ..
            } => {
                let base = i64::from(ascent) - top;
                let start = line - base;
                let min = i64::from(min_height);
                if !stretch {
                    (start, natural.min(space - top - bottom))
                } else if behavior == 2 {
                    let pad = i64::from((natural % 2 == 0) != (base == i64::from(next)));
                    let center = base - (natural + pad) / 2;
                    let mut grow = 2 * (start - top).min(space - start - min - bottom);
                    if grow > 0 && (min + pad + grow) / 2 + center != line {
                        grow -= 1;
                    }
                    (line - (min + grow + pad) / 2 - center, min + grow)
                } else {
                    (start, min.max(space - start - bottom))
                }
            }
            Self::None => return None,
        })
    }
}

pub(super) fn collect(cells: &[Cell], count: usize) -> Vec<Row> {
    let mut rows = vec![Row::default(); count];
    for cell in cells {
        let row = &mut rows[cell.alignment.row(cell)];
        let (up, down) = match cell.alignment {
            Alignment::On {
                ascent,
                descent,
                behavior,
                ..
            } => {
                row.active = true;
                row.from_bottom |= behavior == 1;
                if cell.end[1] - cell.pos[1] == 1 {
                    (ascent, descent)
                } else if behavior == 1 {
                    (0, descent)
                } else {
                    (ascent, 0)
                }
            }
            Alignment::Above(a, d) | Alignment::Below(a, d) => (a, d),
            Alignment::None => continue,
        };
        row.ascent = row.ascent.max(up);
        row.descent = row.descent.max(down);
    }
    rows
}
