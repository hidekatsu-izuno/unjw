//! Row positioning for JTree. A fixed height requires measuring only the
//! target row. Variable-height layouts measure visible rows in model order.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub count: i32,
    pub height: i32,
    pub width: i32,
    pub root_visible: bool,
    pub handles: bool,
    pub rtl: bool,
    pub top: i32,
    pub leading: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub row: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    Row(i32),
    Closest,
    Hit,
}
impl Layout {
    pub fn locate<E>(
        &self,
        query: Query,
        x: i32,
        y: i32,
        mut measure: impl FnMut(i32) -> Result<(i32, i32, i32), E>,
    ) -> Result<Option<Bounds>, E> {
        if self.count <= 0 {
            return Ok(None);
        }
        let requested = if let Query::Row(i) = query {
            if i < 0 || i >= self.count {
                return Ok(None);
            }
            Some(i)
        } else if self.height > 0 {
            Some((y.saturating_sub(self.top) / self.height).clamp(0, self.count - 1))
        } else {
            None
        };
        let start = if self.height > 0 {
            requested.unwrap_or(0)
        } else {
            0
        };
        let mut top = self.top.wrapping_add(start.wrapping_mul(self.height));
        for row in start..self.count {
            let (depth, width, preferred_height) = measure(row)?;
            let height = if self.height > 0 {
                self.height
            } else {
                preferred_height.max(0)
            };
            let bottom = top.wrapping_add(height);
            if requested.map_or(y < bottom || row == self.count - 1, |wanted| row == wanted) {
                let indent = (depth + i32::from(self.handles) - i32::from(!self.root_visible))
                    .wrapping_mul(20);
                let edge = self.leading.wrapping_add(indent);
                let left = if self.rtl {
                    self.width.wrapping_sub(edge).wrapping_sub(width)
                } else {
                    edge
                };
                if query == Query::Hit
                    && (x < left || x >= left.wrapping_add(width) || y < top || y >= bottom)
                {
                    return Ok(None);
                }
                return Ok(Some(Bounds {
                    row,
                    x: left,
                    y: top,
                    width,
                    height,
                }));
            }
            top = bottom;
        }
        Ok(None)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum EditorGeometry {
    Preferred,
    Layout,
    IconY,
    Hit,
    Clicks,
}
pub fn editor_geometry(op: i32, a: i32, b: i32, c: i32, d: i32, e: i32, f: i32) -> (i32, i32) {
    use EditorGeometry::*;
    match op {
        n if n == Preferred as i32 => (a.wrapping_add(c).wrapping_add(5).max(100), b.max(d).max(e)),
        n if n == Layout as i32 => (if c == 0 { b } else { 0 }, a.wrapping_sub(b)),
        n if n == IconY as i32 => {
            let text_y = b / 2 - c / 2;
            let top = text_y.min(0);
            let total_height = b.max(text_y.wrapping_add(c)).wrapping_sub(top);
            (a / 2 - (top + total_height / 2), 0)
        }
        n if n == Hit as i32 => {
            let hit = d >= c.wrapping_sub(5)
                || if e != 0 {
                    a < b.wrapping_add(c).wrapping_sub(d).wrapping_add(5) && a > b.wrapping_add(5)
                } else {
                    a > b.wrapping_add(d)
                };
            (i32::from(hit), 0)
        }
        n if n == Clicks as i32 => (
            i32::from(a != 0 || b != 0 && c > 2 && d != 0),
            i32::from(b != 0 && c == 1 && d != 0 && e != 0 && f != 0),
        ),
        _ => (0, 0),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn layout() -> Layout {
        Layout {
            count: 3,
            height: 0,
            width: 100,
            root_visible: true,
            handles: false,
            rtl: false,
            top: 3,
            leading: 2,
        }
    }
    #[test]
    fn variable_height_hit_testing_and_closest_path() {
        let measure = |row| Ok::<_, ()>((row, 30, 10 + row));
        assert_eq!(
            layout().locate(Query::Hit, 22, 13, measure).unwrap(),
            Some(Bounds {
                row: 1,
                x: 22,
                y: 13,
                width: 30,
                height: 11
            })
        );
        assert_eq!(layout().locate(Query::Hit, 52, 13, measure).unwrap(), None);
        assert_eq!(
            layout()
                .locate(Query::Closest, 500, 500, measure)
                .unwrap()
                .unwrap()
                .row,
            2
        );
        assert_eq!(
            layout()
                .locate(Query::Closest, -500, -500, measure)
                .unwrap()
                .unwrap()
                .row,
            0
        );
    }
    #[test]
    fn fixed_height_skips_other_rows_and_mirrors_indent() {
        let layout = Layout {
            height: 20,
            rtl: true,
            root_visible: false,
            ..layout()
        };
        let result = layout
            .locate(Query::Row(2), 0, 0, |row| {
                assert_eq!(row, 2);
                Ok::<_, ()>((2, 30, 100))
            })
            .unwrap();
        assert_eq!(
            result,
            Some(Bounds {
                row: 2,
                x: 48,
                y: 43,
                width: 30,
                height: 20
            })
        );
    }
    #[test]
    fn editor_accounts_for_icon_and_text() {
        assert_eq!(
            editor_geometry(EditorGeometry::Preferred as i32, 32, 18, 12, 20, 27, 0),
            (100, 27)
        );
        assert_eq!(
            editor_geometry(EditorGeometry::Layout as i32, 80, 12, 1, 0, 0, 0),
            (0, 68)
        );
        assert_eq!(
            editor_geometry(EditorGeometry::Hit as i32, 31, 20, 80, 12, 0, 0),
            (0, 0)
        );
    }
}
