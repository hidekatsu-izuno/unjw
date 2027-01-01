//! BasicTableHeaderUI's traversal is shared by Metal and Synth. The model
//! owns column identity and supplies widths in the current view order.
use crate::Rectangle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Gap,
    DragBackground,
    Cell(i32),
}

pub trait HeaderPaint {
    type Error;
    fn count(&mut self) -> Result<i32, Self::Error>;
    fn column_at(&mut self, x: i32, y: i32) -> Result<i32, Self::Error>;
    fn rect(&mut self, index: i32) -> Result<Rectangle, Self::Error>;
    fn column(&mut self, index: i32) -> Result<(i32, bool), Self::Error>;
    fn drag_distance(&mut self) -> Result<i32, Self::Error>;
    fn draw(&mut self, layer: Layer, rect: Rectangle) -> Result<(), Self::Error>;

    fn paint(
        &mut self,
        ltr: bool,
        clip: Option<Rectangle>,
        dragging: bool,
    ) -> Result<(), Self::Error> {
        let count = self.count()?;
        if count <= 0 {
            return Ok(());
        }
        let (mut first, mut last) = if let Some(clip) = clip {
            let left = clip.x;
            let right = left.wrapping_add(clip.width).wrapping_sub(1);
            let min = self.column_at(if ltr { left } else { right }, clip.y)?;
            let max = self.column_at(if ltr { right } else { left }, clip.y)?;
            (
                if min == -1 { 0 } else { min },
                if max == -1 { count - 1 } else { max },
            )
        } else {
            (0, count - 1)
        };
        // Paint left-to-right on screen even for a right-to-left header.
        if first <= last {
            let mut rect = self.rect(if ltr { first } else { last })?;
            while first <= last {
                let index = if ltr { first } else { last };
                let (width, dragged) = self.column(index)?;
                rect.width = width;
                if !dragged {
                    self.draw(Layer::Cell(index), rect)?;
                }
                rect.x = rect.x.wrapping_add(width);
                if ltr {
                    first += 1;
                } else {
                    last -= 1;
                }
            }
        }
        // The dragged column may start outside the clip and land inside it.
        // Resolve its view index again after renderer callbacks.
        if dragging {
            for i in 0..self.count()? {
                if self.column(i)?.1 {
                    let mut rect = self.rect(i)?;
                    self.draw(Layer::Gap, rect)?;
                    rect.x = rect.x.wrapping_add(self.drag_distance()?);
                    self.draw(Layer::DragBackground, rect)?;
                    self.draw(Layer::Cell(i), rect)?;
                    break;
                }
            }
        }
        Ok(())
    }
}

pub trait HeaderMetrics {
    type Error;
    fn count(&mut self) -> Result<i32, Self::Error>;
    fn width(&mut self, column: i32) -> Result<i32, Self::Error>;
    fn default_renderer(&mut self, column: i32) -> Result<bool, Self::Error>;
    fn has_title(&mut self, column: i32) -> Result<bool, Self::Error>;
    fn measure(&mut self, column: i32) -> Result<i32, Self::Error>;

    fn size(&mut self, left: i32, right: i32) -> Result<(i32, i32), Self::Error> {
        let mut width = i64::from(left) + i64::from(right);
        for column in 0..self.count()? {
            width += i64::from(self.width(column)?);
        }
        let mut height = 0;
        let mut measured_default = false;
        for column in 0..self.count()? {
            let default = self.default_renderer(column)?;
            if default && measured_default {
                continue;
            }
            let h = self.measure(column)?;
            height = height.max(h);
            if default && h > 0 && self.has_title(column)? {
                measured_default = true;
            }
        }
        Ok((width.min(i64::from(i32::MAX)) as i32, height))
    }
    fn baseline(&mut self) -> Result<i32, Self::Error> {
        let mut baseline = -1;
        for column in 0..self.count()? {
            let b = self.measure(column)?;
            if b >= 0 {
                if baseline != -1 && b != baseline {
                    return Ok(-1);
                }
                baseline = b;
            }
        }
        Ok(baseline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Mock {
        rtl: bool,
        dragged: Option<i32>,
        log: Vec<(Layer, i32)>,
        measured: Vec<i32>,
    }
    impl HeaderPaint for Mock {
        type Error = ();
        fn count(&mut self) -> Result<i32, ()> {
            Ok(4)
        }
        fn column_at(&mut self, x: i32, _: i32) -> Result<i32, ()> {
            Ok(if self.rtl { 3 - x / 20 } else { x / 20 })
        }
        fn rect(&mut self, i: i32) -> Result<Rectangle, ()> {
            Ok(Rectangle::new(
                if self.rtl { 3 - i } else { i } * 20,
                0,
                20,
                18,
            ))
        }
        fn column(&mut self, i: i32) -> Result<(i32, bool), ()> {
            Ok((20, self.dragged == Some(i)))
        }
        fn drag_distance(&mut self) -> Result<i32, ()> {
            Ok(25)
        }
        fn draw(&mut self, layer: Layer, rect: Rectangle) -> Result<(), ()> {
            self.log.push((layer, rect.x));
            Ok(())
        }
    }
    #[test]
    fn clipped_and_dragged_columns_use_screen_order() {
        use Layer::*;
        let mut h = Mock {
            rtl: true,
            dragged: Some(3),
            ..Default::default()
        };
        h.paint(false, Some(Rectangle::new(20, 0, 40, 18)), true)
            .unwrap();
        assert_eq!(
            h.log,
            [
                (Cell(2), 20),
                (Cell(1), 40),
                (Gap, 0),
                (DragBackground, 25),
                (Cell(3), 25)
            ]
        );
        h.log.clear();
        h.rtl = false;
        h.dragged = Some(1);
        h.paint(true, None, true).unwrap();
        assert_eq!(
            h.log,
            [
                (Cell(0), 0),
                (Cell(2), 40),
                (Cell(3), 60),
                (Gap, 20),
                (DragBackground, 45),
                (Cell(1), 45)
            ]
        );
    }
    impl HeaderMetrics for Mock {
        type Error = ();
        fn count(&mut self) -> Result<i32, ()> {
            Ok(4)
        }
        fn width(&mut self, _: i32) -> Result<i32, ()> {
            Ok(i32::MAX)
        }
        fn default_renderer(&mut self, i: i32) -> Result<bool, ()> {
            Ok(i != 3)
        }
        fn has_title(&mut self, i: i32) -> Result<bool, ()> {
            Ok(i != 0)
        }
        fn measure(&mut self, i: i32) -> Result<i32, ()> {
            self.measured.push(i);
            Ok([12, 12, 12, 18][i as usize])
        }
    }
    #[test]
    fn repeated_default_height_is_skipped_after_first_nonempty_title() {
        let mut m = Mock::default();
        assert_eq!(m.size(2, 3), Ok((i32::MAX, 18)));
        assert_eq!(m.measured, [0, 1, 3]);
        assert_eq!(m.baseline(), Ok(-1));
    }
}
