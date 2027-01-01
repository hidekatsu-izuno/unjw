//! JTableHeader coordinates. A header can have its own width, a different
//! column model from its table and an orientation independent of the table.
pub mod keys;
pub mod paint;
use crate::Rectangle;

#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    pub width: i32,
    pub height: i32,
    /// The associated table width when automatic resizing is active,
    /// otherwise the width of the header.
    pub rtl_width: i32,
    pub left_to_right: bool,
    pub left: i32,
    pub right: i32,
}
impl Geometry {
    fn offset(self) -> i32 {
        if self.left_to_right {
            self.left
        } else {
            self.right.wrapping_neg()
        }
    }
    pub fn model_x(self, x: i32) -> i32 {
        let x = x.wrapping_sub(self.offset());
        if self.left_to_right {
            x
        } else {
            self.rtl_width.wrapping_sub(x).wrapping_sub(1)
        }
    }
    pub fn rect<E>(
        self,
        column: i32,
        count: i32,
        mut width: impl FnMut(i32) -> Result<i32, E>,
    ) -> Result<Rectangle, E> {
        if column < 0 || column >= count {
            let x = match (column < 0, self.left_to_right) {
                (true, false) => self.rtl_width,
                (false, true) => self.width,
                _ => 0,
            };
            return Ok(Rectangle::new(x, 0, 0, self.height));
        }
        let mut start = 0i32;
        for index in 0..column {
            start = start.wrapping_add(width(index)?);
        }
        if !self.left_to_right {
            start = self
                .rtl_width
                .wrapping_sub(start)
                .wrapping_sub(width(column)?);
        }
        Ok(Rectangle::new(
            start.wrapping_add(self.offset()),
            0,
            width(column)?,
            self.height,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const HEADER: Geometry = Geometry {
        width: 200,
        height: 18,
        rtl_width: 180,
        left_to_right: true,
        left: 4,
        right: 7,
    };
    fn rect(h: Geometry, i: i32) -> Rectangle {
        h.rect(i, 3, |i| Ok::<_, ()>([25, 35, 45][i as usize]))
            .unwrap()
    }
    #[test]
    fn column_edges_correspond_to_hit_testing() {
        for left_to_right in [true, false] {
            let h = Geometry {
                left_to_right,
                ..HEADER
            };
            let r = rect(h, 1);
            assert_eq!(
                r,
                Rectangle::new(if left_to_right { 29 } else { 113 }, 0, 35, 18)
            );
            assert_eq!(h.model_x(r.x), if left_to_right { 25 } else { 59 });
            assert_eq!(h.model_x(r.x + 34), if left_to_right { 59 } else { 25 });
        }
    }
    #[test]
    fn invalid_columns_return_zero_width_without_insets_or_model_access() {
        let rtl = Geometry {
            left_to_right: false,
            ..HEADER
        };
        assert_eq!(rect(HEADER, -1), Rectangle::new(0, 0, 0, 18));
        assert_eq!(rect(HEADER, 3), Rectangle::new(200, 0, 0, 18));
        assert_eq!(rect(rtl, -1), Rectangle::new(180, 0, 0, 18));
        assert_eq!(rect(rtl, 3), Rectangle::new(0, 0, 0, 18));
    }
}
